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

/// The second planet, from the landing: bellvines in the north and pinkroots in the south.
#[test]
fn the_next_planet_can_be_filled_too() {
    let mut bot = Bot::new();
    bot.flies_on = true;
    bot.idle = 25;
    let mut world = World::new(1, Tuning::default());
    let mut events = Vec::new();
    let (mut landed, mut bench, mut then) = (0, 0, 0);
    for step in 0..60 * 60 * 40 {
        if world.planet == 1 && landed == 0 {
            landed = step;
            bot.orders = [
                order(What::Either, 0, 0, 0, false, false),
                order(What::Either, 3, 0, 0, false, false),
                order(What::Berries, 1, 0, 0, false, false),
                order(What::Either, 0, 0, 0, false, false),
            ];
        }
        let input = bot.input(&world);
        events.clear();
        world.step(&input, &mut events);
        if step % 30 == 0 {
            world.check_invariants().unwrap();
        }
        if events.contains(&Event::ForgeOpened) {
            bench = world.steps / 60;
        }
        if events.contains(&Event::Learned) {
            then = world.steps / 60;
        }
        if world.planet == 1 && world.scene == Scene::End {
            break;
        }
    }
    println!(
        "next planet: bench {bench}  then {then}  round {}  full {}  by hand {}  by robots {}",
        world.round / 60,
        world.steps / 60,
        world.by_hand,
        world.by_robots
    );
    assert_eq!((world.planet, world.scene), (1, Scene::End));
    assert!(
        0 < bench && bench < then,
        "the bench first, and the word later"
    );
    assert!(
        (5 * 60..16 * 60).contains(&(world.steps / 60)),
        "{} seconds",
        world.steps / 60
    );
}

/// The whole game with the bench in it: as soon as its box is open the bot builds three of its
/// own, tells them what to do, and takes them along to the next planet.
#[test]
fn a_player_builds_robots_and_takes_them_along() {
    let mut bot = Bot::new();
    bot.idle = 25;
    bot.flies_on = true;
    let any = order(What::Either, 3, 1, 1, false, false);
    bot.builds = vec![
        (RobotBody::Barrel, Mover::Legs, Kind::Waterer, any),
        (RobotBody::Thimble, Mover::Spring, Kind::Picker, any),
        (RobotBody::Tin, Mover::Wheel, Kind::Oiler, any),
    ];
    let mut world = World::new(
        1,
        Tuning {
            start: "title".into(),
            ..Tuning::default()
        },
    );
    let mut events = Vec::new();
    let (mut opened, mut built) = (0, Vec::new());
    for step in 0..60 * 60 * 40 {
        let input = bot.input(&world);
        events.clear();
        world.step(&input, &mut events);
        if step % 30 == 0 {
            world.check_invariants().unwrap();
        }
        for event in &events {
            match event {
                Event::ForgeOpened => opened = world.steps / 60,
                Event::Built { .. } => built.push(world.steps / 60),
                _ => {}
            }
        }
        if world.planet == 1 && world.scene == Scene::End {
            break;
        }
    }
    println!("the box opened at {opened} s, and they were built at {built:?}");
    assert_eq!((world.planet, world.scene), (1, Scene::End));
    assert_eq!(built.len(), 3);
    assert_eq!(world.crew().filter(|r| r.ordered).count(), 3);
    assert!(world.crew().all(|r| r.made.unwrap().clean > 0.8));
}

/// Put away and taken up again every minute, the farm still fills the rocket.
#[test]
fn a_game_saved_and_loaded_goes_on() {
    let tuning = || Tuning {
        start: "title".into(),
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning());
    let mut bot = Bot::new();
    let mut events = Vec::new();
    let mut loads = 0;
    for step in 1..20 * 3600 {
        let input = bot.input(&world);
        world.step(&input, &mut events);
        if step % 3600 == 0 && world.scene == Scene::Farm {
            let save = world.save().unwrap();
            let next = World::load(step, tuning(), &save).unwrap();
            assert_eq!(next.save().unwrap(), save);
            assert_eq!(
                (next.cargo, &next.crates, next.robots.len(), next.steps),
                (world.cargo, &world.crates, world.robots.len(), world.steps)
            );
            world = next;
            loads += 1;
        }
        if world.scene == Scene::End {
            break;
        }
    }
    assert_eq!(world.scene, Scene::End);
    assert!(loads >= 5, "loaded only {loads} times");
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
    let cargo = alone_at("robots", orders, minutes);
    (cargo[0] + cargo[1]) as f32 / minutes as f32
}

/// What they bring in of each crop, from a start.
fn alone_at(start: &str, orders: [Order; 4], minutes: u32) -> [u32; 2] {
    let mut world = World::new(
        1,
        Tuning {
            start: start.into(),
            goal: 10_000,
            next_goal: 10_000,
            ..Tuning::default()
        },
    );
    world.cargo = Crops::pair(world.planet, [0, 0]);
    (world.by_hand, world.by_robots) = (0, 0);
    world.crates = [Crops::NONE; 2];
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
    world.cargo.of(world.planet)
}

/// The rocket is as full as its scarcer crop. On the second planet vines grow back and roots do
/// not, so a planter that leads with roots fills it far sooner than one that plants vines first.
#[test]
fn orders_that_know_the_crops_do_better() {
    let either = What::Either;
    let with = |planter: Order| {
        let cargo = alone_at(
            "meadow",
            [
                order(either, 3, 0, 0, false, false),
                order(either, 3, 0, 0, false, false),
                planter,
                order(either, 0, 0, 0, false, false),
            ],
            // it takes a while to show: they find the fields half grown
            16,
        );
        println!("{cargo:?}");
        cargo[0].min(cargo[1])
    };
    let careless = with(order(What::Melons, 3, 0, 0, true, false));
    let knowing = with(Order {
        then: Some(Then::Go(1)),
        ..order(What::Berries, 0, 0, 0, true, false)
    });
    assert!(
        knowing as f32 > careless as f32 * 1.25,
        "{knowing} with roots first, {careless} with vines"
    );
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
