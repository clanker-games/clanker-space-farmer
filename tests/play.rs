//! The whole game, played by a bot: that it can be finished, how long it takes, and that the
//! robots take over the work.

mod common;
use common::*;
use engine::prelude::*;
use space_farmer::*;

struct Played {
    world: World,
    /// Seconds until each robot woke, the furrow closed and the rocket was full.
    woke: Vec<u32>,
    round: u32,
    full: u32,
}

fn play(mut bot: Bot, seed: u64, minutes: u32) -> Played {
    let mut world = World::new(
        seed,
        Tuning {
            start: "title".into(),
            ..Tuning::default()
        },
    );
    let mut events = Vec::new();
    let mut taken = Vec::new();
    let mut out = Played {
        world: world.clone(),
        woke: Vec::new(),
        round: 0,
        full: 0,
    };
    for step in 0..minutes * 3600 {
        events.clear();
        let input = bot.input(&world);
        world.step(&input, &mut events);
        taken.push(input);
        if step % 30 == 0 {
            world.check_invariants().unwrap();
        }
        for event in &events {
            match event {
                Event::Woke { .. } => out.woke.push(world.steps / 60),
                Event::Round => out.round = world.steps / 60,
                Event::Full => out.full = world.steps / 60,
                _ => {}
            }
        }
        if std::env::var("TRACE").is_ok() && step % 3600 == 0 {
            println!(
                "{:4}s at {:?} {:?} holds {:?} can {} {:?} cargo {:?} crates {:?} planted {} ripe {} naps {:?} wear {:?}",
                world.steps / 60,
                (world.farmer.pos.x / T, world.farmer.pos.y / T),
                world.chore(),
                world.farmer.basket,
                world.farmer.can,
                world.scene,
                world.cargo,
                world.crates,
                world.tiles.iter().filter(|t| t.crop.is_some()).count(),
                world.tiles.iter().filter(|t| t.ripe().is_some()).count(),
                world.robots.iter().map(|r| r.nap).collect::<Vec<_>>(),
                world
                    .robots
                    .iter()
                    .map(|r| (r.wear * 10.0) as u32)
                    .collect::<Vec<_>>(),
            );
        }
        if world.scene == Scene::End {
            break;
        }
    }
    println!(
        "woke {:?}  round {}  full {}  by hand {}  by robots {}",
        out.woke, out.round, out.full, world.by_hand, world.by_robots
    );
    // RECORD=file writes the buttons as a script, for `sim run --input` to draw
    if let Ok(file) = std::env::var("RECORD") {
        std::fs::write(file, script(&taken)).unwrap();
    }
    out.world = world;
    out
}

/// The buttons of a run as `sim`'s inline script.
fn script(inputs: &[Input]) -> String {
    let token = |i: &Input| {
        let held = [
            (i.left, "left"),
            (i.right, "right"),
            (i.up, "up"),
            (i.down, "down"),
            (i.a, "a"),
            (i.b, "b"),
            (i.start, "start"),
            (i.mouse_left, "mouse_left"),
        ];
        let mut out: String = held
            .iter()
            .filter(|h| h.0)
            .map(|h| h.1)
            .collect::<Vec<_>>()
            .join("+");
        if let Some((x, y)) = i.pointer {
            out = format!("{}@{x},{y}", if out.is_empty() { "wait" } else { &out });
        }
        if out.is_empty() {
            "wait".to_string()
        } else {
            out
        }
    };
    let mut out: Vec<(String, u32)> = Vec::new();
    for input in inputs {
        let token = token(input);
        match out.last_mut() {
            Some(last) if last.0 == token => last.1 += 1,
            _ => out.push((token, 1)),
        }
    }
    out.iter()
        .map(|(token, n)| format!("{token}:{n}"))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn a_whole_game_ends_in_a_launch() {
    let played = play(Bot::new(), 1, 40);
    assert_eq!(played.world.scene, Scene::End);
    assert!(played.round > 0, "the furrow never went round");
    assert!(
        (6 * 60..16 * 60).contains(&played.full),
        "full after {} seconds",
        played.full
    );
}

#[test]
fn by_hand_alone_it_takes_longer() {
    let mut bot = Bot::new();
    bot.idle = 25;
    bot.robots = false;
    bot.tractor = false;
    let hand = play(bot, 1, 60);
    let mut bot = Bot::new();
    bot.idle = 25;
    let both = play(bot, 1, 40);
    assert!(
        hand.full > both.full + 90,
        "by hand {} s, with robots {} s",
        hand.full,
        both.full
    );
}

/// Crops a minute that four robots bring in, with nobody's help, under these orders.
fn robots_alone(orders: [Order; 4], minutes: u32) -> f32 {
    let mut world = World::new(
        1,
        Tuning {
            start: "robots".into(),
            goal: 10_000,
            ..Tuning::default()
        },
    );
    world.cargo = [0, 0];
    (world.by_hand, world.by_robots) = (0, 0);
    world.crates = [[0; 2]; 2];
    for (robot, order) in world.robots.iter_mut().zip(orders) {
        robot.order = order;
    }
    let mut events = Vec::new();
    for _ in 0..minutes * 3600 {
        world.step(&Input::NONE, &mut events);
        events.clear();
    }
    world.check_invariants().unwrap();
    let naps: Vec<_> = world.robots.iter().map(|r| r.nap).collect();
    println!(
        "{:.1} a minute, crates {:?}, naps {naps:?}",
        world.by_robots as f32 / minutes as f32,
        world.crates
    );
    world.by_robots as f32 / minutes as f32
}

/// Once all four are at work the farmer may put their feet up.
#[test]
fn the_robots_take_over() {
    let mut bot = Bot::new();
    bot.idle = 25;
    bot.rests = true;
    bot.orders[0] = order(What::Either, 3, 1, 0, false, false);
    bot.orders[1] = order(What::Either, 3, 0, 0, false, false);
    let played = play(bot, 1, 40);
    assert_eq!(played.world.scene, Scene::End);
    assert!(
        played.world.by_robots > played.world.by_hand,
        "{} by hand",
        played.world.by_hand
    );
}

#[test]
fn robots_run_the_farm_alone() {
    let either = What::Either;
    let north = robots_alone(
        [
            order(either, 0, 0, 0, false, false),
            order(either, 0, 0, 0, false, false),
            order(What::Melons, 0, 0, 0, true, false),
            order(either, 0, 0, 0, false, false),
        ],
        6,
    );
    let south = robots_alone(
        [
            order(either, 1, 1, 0, false, false),
            order(either, 1, 0, 0, false, false),
            order(What::Berries, 1, 0, 0, false, false),
            order(either, 0, 0, 0, false, false),
        ],
        6,
    );
    let every = robots_alone(
        [
            order(either, 3, 1, 0, false, false),
            order(either, 3, 0, 0, false, false),
            order(What::Melons, 3, 0, 0, true, false),
            order(either, 0, 0, 0, false, false),
        ],
        6,
    );
    let ring = robots_alone(
        [
            order(either, 2, 1, 1, false, false),
            order(either, 2, 0, 1, false, false),
            order(What::Melons, 2, 0, 1, true, false),
            order(either, 0, 0, 1, false, false),
        ],
        6,
    );
    let wind = robots_alone(
        [
            order(either, 2, 1, 1, false, false),
            order(either, 2, 0, 1, false, false),
            order(What::Melons, 2, 0, 1, true, false),
            order(either, 0, 0, 1, true, true),
        ],
        6,
    );
    for rate in [north, south, every, ring, wind] {
        assert!(rate > 5.0, "{rate}");
    }
}
