//! Robots built from parts: the bench, what each part is good for, and what a save keeps.

mod common;
use common::*;
use engine::prelude::*;
use space_farmer::*;
use std::collections::BTreeMap;

fn at(start: &str) -> World {
    World::new(
        1,
        Tuning {
            start: start.into(),
            ..Tuning::default()
        },
    )
}

fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step(&input, &mut events);
        world.check_invariants().unwrap();
    }
    events
}

const A: Input = Input {
    a: true,
    ..Input::NONE
};
const B: Input = Input {
    b: true,
    ..Input::NONE
};

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

fn make(body: RobotBody, mover: Mover) -> Make {
    Make {
        body,
        mover,
        coat: 0,
        name: 0,
        clean: 1.0,
        irons: [0.0; 3],
    }
}

/// A robot of parts at work, somewhere.
fn worker(world: &mut World, body: RobotBody, mover: Mover, kind: Kind, order: Order) -> usize {
    let id = world.ids.next_id();
    let mut r = Robot::built(
        id,
        kind,
        make(body, mover),
        world.forge_at() + vec2(0.0, 40.0),
    );
    r.order = order;
    r.ordered = true;
    r.age = 1000;
    world.robots.push(r);
    world.robots.len() - 1
}

/// How much one robot gets done by itself in two minutes: a chore a point, on a farm where
/// there is always more to do.
fn done_by(planet: &str, body: RobotBody, mover: Mover, kind: Kind, order: Order) -> f32 {
    let mut world = at(planet);
    world.robots.clear();
    world.crates = [Crops::NONE; 2];
    let me = worker(&mut world, body, mover, kind, order);
    let mut events = Vec::new();
    let mut done = 0.0;
    let crops = world.pair();
    for step in 0..7200 {
        for (i, tile) in world.tiles.iter_mut().enumerate() {
            let crop = crops[i % 2];
            match kind {
                Kind::Waterer => {
                    // it dries as it would
                    if tile.crop.is_none() || tile.stage >= RIPE {
                        tile.clear();
                        tile.tilled = true;
                        tile.plant(crops[0]);
                        tile.stage = 1;
                    }
                }
                Kind::Picker => {
                    // each is ripe again some while after
                    if tile.crop.is_none() && (step + i * 37) % 900 == 0 || step == 0 {
                        tile.clear();
                        tile.tilled = true;
                        tile.plant(crop);
                        tile.stage = RIPE;
                    }
                    tile.grown = 0.0;
                }
                Kind::Planter => {
                    let bare = (step + i * 37) % 900 == 0 || step == 0;
                    if bare {
                        tile.clear();
                        tile.tilled = true;
                    }
                }
                _ => {}
            }
        }
        if kind == Kind::Hauler {
            // a crate that fills as fast as a good crew fills it
            if step % 12 == 0 && world.crates[order.crate_ as usize][crops[0]] < 40 {
                world.crates[order.crate_ as usize][crops[0]] += 1;
            }
        }
        if kind == Kind::Picker {
            world.crates = [Crops::NONE; 2];
        }
        let was = (world.cargo.sum()) as f32;
        let planted = world.tiles.iter().filter(|t| t.crop.is_some()).count();
        let from = events.len();
        world.robots[me].wear = 0.0;
        world.step(&Input::NONE, &mut events);
        for event in &events[from..] {
            done += match event {
                Event::Watered { .. } if kind == Kind::Waterer => 1.0,
                Event::Picked { .. } if kind == Kind::Picker => 1.0,
                _ => 0.0,
            };
        }
        if kind == Kind::Planter {
            let now = world.tiles.iter().filter(|t| t.crop.is_some()).count();
            done += now.saturating_sub(planted) as f32;
        }
        if kind == Kind::Hauler {
            done += (world.cargo.sum()) as f32 - was;
        }
    }
    if kind == Kind::Picker {
        // what is still in its basket is not brought in
        done -= world.robots[me].loaded() as f32;
    }
    done
}

/// The places a robot of each kind may be sent to.
fn sites() -> Vec<(&'static str, &'static str, Kind, Order)> {
    let o = |field, pond, crate_| order(What::Either, field, pond, crate_, false, false);
    let p = |field| order(What::Melons, field, 0, 0, false, false);
    vec![
        (
            "water north, star pond",
            "robots",
            Kind::Waterer,
            o(0, 0, 0),
        ),
        ("water north, far pond", "robots", Kind::Waterer, o(0, 1, 0)),
        (
            "water south, near pond",
            "robots",
            Kind::Waterer,
            o(1, 1, 0),
        ),
        ("water the long row", "robots", Kind::Waterer, o(2, 1, 0)),
        ("moss: water, far pond", "meadow", Kind::Waterer, o(0, 0, 0)),
        ("pick north, red", "robots", Kind::Picker, o(0, 0, 0)),
        ("pick north, blue", "robots", Kind::Picker, o(0, 0, 1)),
        ("pick south, blue", "robots", Kind::Picker, o(1, 0, 1)),
        ("pick the row, blue", "robots", Kind::Picker, o(2, 0, 1)),
        ("pick everywhere, blue", "robots", Kind::Picker, o(3, 0, 1)),
        ("moss: pick, far crate", "meadow", Kind::Picker, o(0, 0, 1)),
        ("plant south", "robots", Kind::Planter, p(1)),
        ("plant everywhere", "robots", Kind::Planter, p(3)),
        ("haul red", "robots", Kind::Hauler, o(0, 0, 0)),
        ("haul blue", "robots", Kind::Hauler, o(0, 0, 1)),
    ]
}

/// What every mix gets done at every place, in the order of `mixes`.
fn table() -> Vec<(&'static str, Vec<f32>)> {
    let rows: Vec<_> = sites()
        .into_iter()
        .map(|(name, start, kind, order)| {
            std::thread::spawn(move || {
                let done = |(body, mover)| done_by(start, body, mover, kind, order);
                (name, mixes().map(done).collect())
            })
        })
        .collect();
    rows.into_iter().map(|row| row.join().unwrap()).collect()
}

fn mixes() -> impl Iterator<Item = (RobotBody, Mover)> {
    RobotBody::ALL
        .into_iter()
        .flat_map(|body| Mover::ALL.map(|mover| (body, mover)))
}

/// `cargo test --test parts write_the_table -- --ignored --nocapture` prints what every mix gets
/// done in two minutes at every place, to tune the parts by.
#[test]
#[ignore = "it prints a table to tune by"]
fn write_the_table() {
    print!("{:>26}", "");
    for (body, mover) in mixes() {
        print!(
            " {}{}",
            &format!("{body:?}")[..2],
            &format!("{mover:?}")[..2]
        );
    }
    println!();
    for (name, all) in table() {
        let best = all.iter().copied().fold(0.0, f32::max);
        print!("{name:>26}");
        for n in all {
            print!(" {n:>3.0}{}", if n >= best * 0.98 { '*' } else { ' ' });
        }
        println!();
    }
}

/// No mix is the best everywhere, and every body and every mover is the best somewhere, or as
/// good as the best.
#[test]
fn no_mix_is_always_the_best() {
    let table = table();
    let near_best = |row: &[f32], share: f32| -> Vec<bool> {
        let best = row.iter().copied().fold(0.0, f32::max);
        row.iter().map(|&n| n >= best * share).collect()
    };
    let wins: Vec<Vec<bool>> = table.iter().map(|(_, row)| near_best(row, 0.97)).collect();
    for (i, mix) in mixes().enumerate() {
        let won = wins.iter().filter(|row| row[i]).count();
        assert!(won * 2 <= table.len(), "{mix:?} is best {won} times");
        // and none is of no use anywhere
        let good = |(_, row): &(_, Vec<f32>)| near_best(row, 0.6)[i];
        assert!(table.iter().any(good), "{mix:?} is good at nothing");
    }
    for body in RobotBody::ALL {
        let wins = wins
            .iter()
            .any(|row| mixes().zip(row).any(|(m, &won)| won && m.0 == body));
        assert!(wins, "{body:?} is best nowhere");
    }
    for mover in Mover::ALL {
        let wins = wins
            .iter()
            .any(|row| mixes().zip(row).any(|(m, &won)| won && m.1 == mover));
        assert!(wins, "{mover:?} is best nowhere");
    }
}

/// Every mix can do every chore on both planets, anywhere it can be sent, and is never held up
/// by what stands in the way.
#[test]
fn every_mix_does_its_job_on_both_planets() {
    let jobs: Vec<_> = ["robots", "meadow"]
        .into_iter()
        .flat_map(|start| mixes().map(move |(body, mover)| (start, body, mover)))
        .map(|(start, body, mover)| {
            std::thread::spawn(move || {
                for kind in [Kind::Waterer, Kind::Picker, Kind::Planter, Kind::Hauler] {
                    for (field, pond, crate_) in [(0, 0, 1), (1, 1, 0), (2, 1, 1)] {
                        let what = if kind == Kind::Planter {
                            What::Melons
                        } else {
                            What::Either
                        };
                        let order = order(what, field, pond, crate_, false, false);
                        let done = done_by(start, body, mover, kind, order);
                        assert!(
                            done >= 20.0,
                            "{body:?} {mover:?} {kind:?} did {done} at {start}, {order:?}"
                        );
                    }
                }
            })
        })
        .collect();
    for job in jobs {
        job.join().unwrap();
    }
}

/// It looks after whoever squeaks, the most worn first, and goes back to the bench for more.
#[test]
fn an_oiler_keeps_the_others_going() {
    for (body, mover) in mixes() {
        let mut world = at("robots");
        for (r, wear) in world.robots.iter_mut().zip([0.5, 0.9, 0.1, 0.6]) {
            r.wear = wear;
        }
        let mut order = Order::first(Kind::Oiler);
        order.crew = None;
        let me = worker(&mut world, body, mover, Kind::Oiler, order);
        world.robots[me].can = 1;
        let mut greased = Vec::new();
        for _ in 0..60 * 90 {
            let mut events = Vec::new();
            world.step(&Input::NONE, &mut events);
            world.check_invariants().unwrap();
            greased.extend(
                events
                    .into_iter()
                    .filter(|e| matches!(e, Event::Greased { .. })),
            );
        }
        assert!(
            greased.len() >= 3,
            "{body:?} {mover:?} oiled {}",
            greased.len()
        );
        assert!(world.robots.iter().all(|r| r.wear < 0.45));
        assert_eq!(world.robots[me].wear, 0.0, "it never wants for oil");
        // so Gasket's favor can be done with an oil can about
        assert_eq!(world.town.oiled, greased.len() as u32);
    }
}

/// Ten minutes of eight robots of parts beside the first four, and nobody is ever stuck: each
/// finishes a chore or says why it waits.
#[test]
fn nobody_in_a_crew_gets_stuck() {
    for start in ["crew", "moss_crew"] {
        let mut world = at(start);
        let mut last = vec![0; world.robots.len()];
        let mut was = vec![0.0; world.robots.len()];
        for step in 0..60 * 600 {
            world.step(&Input::NONE, &mut Vec::new());
            for (i, r) in world.robots.iter().enumerate() {
                if r.nap.is_some() || was[i] > 0.0 && r.work == 0.0 {
                    last[i] = step;
                }
                was[i] = r.work;
                let since = (step - last[i]) / 60;
                assert!(since < 25, "{:?} {:?} is stuck at {start}", r.made, r.kind);
            }
        }
        world.check_invariants().unwrap();
        assert!(
            world.robots.iter().all(|r| r.wear < 0.95),
            "the oiler keeps up"
        );
    }
}

/// Told to look after one trade, it lets the others squeak.
#[test]
fn an_oiler_minds_whom_it_is_told_to() {
    let mut world = at("robots");
    for r in &mut world.robots {
        r.wear = 0.8;
    }
    let mut order = Order::first(Kind::Oiler);
    order.crew = Some(Kind::Picker);
    worker(&mut world, RobotBody::Tin, Mover::Legs, Kind::Oiler, order);
    hold(&mut world, Input::NONE, 60 * 40);
    assert!(world.robots[1].wear < 0.4, "the picker was oiled");
    assert!(world.robots[0].wear > 0.8, "the waterer was not");
}

#[test]
fn the_box_opens_with_enough_in_the_rocket() {
    let mut world = at("robots");
    assert!(!world.forge.open, "the start holds less");
    world.farmer.pos = world.forge_at() + vec2(0.0, 40.0);
    hold(&mut world, Input::NONE, 2);
    let [farm, n] = world.tuning.bench_at;
    assert_eq!(world.chore(), Err(Some(Stuck::Nailed([farm, n]))));
    assert!(farm == 2 && world.farms() == 1, "not on the first planet");
    // back from another
    world.flown = 0b10;
    world.cargo = Crops::pair(world.planet, [n / 2, n - n / 2 - 1]);
    [world.by_hand, world.by_robots] = [n - 1, 0];
    let mut events = hold(&mut world, Input::NONE, 60 * 60);
    events.retain(|e| *e == Event::ForgeOpened);
    assert_eq!(events.len(), 1, "a crop more opens it, once");
    assert!(world.forge.open);
    let there: u32 = world.forge.drawers.iter().sum();
    assert_eq!(there, 9, "parts for three robots lie in it");
    let tools: u32 = world.forge.drawers[7..].iter().sum();
    assert_eq!(tools, 3);
}

/// Points at a place on the page and clicks it.
fn click(world: &mut World, place: u32) -> Vec<Event> {
    let at = forge_place(place).center();
    let to = |mouse_left| Input {
        pointer: Some((at.x as i32, at.y as i32)),
        mouse_left,
        ..Input::NONE
    };
    let mut events = hold(world, to(false), 10);
    events.extend(hold(world, to(true), 1));
    events.extend(hold(world, to(false), 1));
    events
}

/// Closes the weld as a steady hand would.
fn weld(world: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..60 * 60 {
        if world.scene != Scene::Weld {
            break;
        }
        let input = common::weld(world);
        world.step(&input, &mut events);
        world.check_invariants().unwrap();
    }
    assert_ne!(world.scene, Scene::Weld, "the weld is never closed");
    events
}

fn build(world: &mut World, parts: [RobotPart; 3]) -> Vec<Event> {
    if world.scene != Scene::Forge {
        press(world, A);
        hold(world, Input::NONE, 20);
    }
    assert_eq!(world.scene, Scene::Forge);
    for part in parts {
        click(world, part.index() as u32);
    }
    let mut events = click(world, WELD_IT);
    if world.scene == Scene::Weld {
        hold(world, Input::NONE, 20);
        events.extend(weld(world));
        hold(world, Input::NONE, 20);
    }
    events
}

const ROWING: [RobotPart; 3] = [
    RobotPart::Body(RobotBody::Barrel),
    RobotPart::Mover(Mover::Wheel),
    RobotPart::Tool(Kind::Hauler),
];

#[test]
fn a_robot_is_built_and_told_what_to_do() {
    let mut world = at("parts");
    let cogs = world.town.cogs;
    let events = build(&mut world, ROWING);
    assert!(events.iter().any(|e| matches!(e, Event::Built { .. })));
    // the body and the wheel lay in their drawers, and the hooks were bought
    let hooks = world.tuning.price_of(ROWING[2]);
    assert_eq!(world.town.cogs, cogs - hooks);
    assert!(ROWING.iter().all(|p| world.forge.drawers[p.index()] == 0));
    assert_eq!((world.robots.len(), world.crew().count()), (5, 1));
    let new = world.robots[4].clone();
    let made = new.made.unwrap();
    assert_eq!((made.body, made.mover), (RobotBody::Barrel, Mover::Wheel));
    assert!(made.clean > 0.9, "{made:?}");
    assert_eq!(new.kind, Kind::Hauler);
    assert!(!new.ordered);
    // its order is on the second page, and it says nothing of the wind
    let blanks = new.order.blanks(new.trade());
    assert!(!blanks.contains(&Blank::Wind), "{blanks:?}");
    let mut left = 200;
    while world.scene != Scene::Farm && left > 0 {
        press(&mut world, B);
        hold(&mut world, Input::NONE, 10);
        left -= 1;
    }
    assert_eq!(world.scene, Scene::Farm);
    let start = Input {
        start: true,
        ..Input::NONE
    };
    press(&mut world, start);
    hold(&mut world, Input::NONE, 20);
    assert_eq!(world.scene, Scene::Orders);
    assert_eq!(world.choice.0, 4, "the new one is asked about first");
    press(&mut world, B);
    hold(&mut world, Input::NONE, 60 * 60);
    assert!(world.robots[4].ordered);
    assert!(world.by_robots > 0);
}

/// The farm says that there is a bench, how to use it, and that a new robot wants an order.
#[test]
fn the_lesson_goes_from_the_bench_to_the_order() {
    let mut world = at("parts");
    let says = |w: &World| w.lessons.now(LESSONS).map(|now| now.step.name);
    hold(&mut world, Input::NONE, 30);
    assert_eq!(says(&world), Some("build_bench"));
    press(&mut world, A);
    hold(&mut world, Input::NONE, 20);
    assert_eq!(says(&world), Some("build_robot"));
    build(&mut world, ROWING);
    assert_eq!(says(&world), Some("build_order"));
    for r in &mut world.robots {
        r.ordered = true;
    }
    hold(&mut world, Input::NONE, 30);
    assert_eq!(says(&world), None);
}

/// Everything on the page can be reached with the arrows alone.
#[test]
fn the_page_is_walked_with_the_arrows() {
    let mut world = at("crew");
    world.farmer.pos = world.forge_at() + vec2(-4.0, 42.0);
    hold(&mut world, Input::NONE, 2);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 20);
    assert_eq!(world.scene, Scene::Forge);
    let places = world.forge_places() as usize;
    let ways = [
        Input {
            left: true,
            ..Input::NONE
        },
        Input {
            right: true,
            ..Input::NONE
        },
        Input {
            up: true,
            ..Input::NONE
        },
        Input {
            down: true,
            ..Input::NONE
        },
    ];
    let mut seen = vec![false; places];
    let mut next = vec![world.pick];
    while let Some(place) = next.pop() {
        if std::mem::replace(&mut seen[place as usize], true) {
            continue;
        }
        for way in ways {
            let mut from = world.clone();
            from.pick = place;
            press(&mut from, way);
            next.push(from.pick);
        }
    }
    // the way to what is made of metal is there once there is some
    assert_eq!(seen[SMITH as usize], world.knows_metal());
    // and who welds, once there is a choice
    assert_eq!(seen[WHO_WELDS as usize], world.mender().is_some());
    let lost: Vec<usize> = (0..places)
        .filter(|&i| !seen[i] && i != SMITH as usize && i != WHO_WELDS as usize)
        .collect();
    assert!(lost.is_empty(), "no way leads to {lost:?}");
}

#[test]
fn walking_away_from_the_weld_loses_nothing() {
    let mut world = at("parts_page");
    hold(&mut world, Input::NONE, 20);
    let (forge, cogs) = (world.forge.drawers, world.town.cogs);
    click(&mut world, WELD_IT);
    assert_eq!(world.scene, Scene::Weld);
    hold(&mut world, Input::NONE, 20);
    press(&mut world, B);
    hold(&mut world, Input::NONE, 60);
    assert_ne!(world.scene, Scene::Weld);
    assert_eq!((world.forge.drawers, world.town.cogs), (forge, cogs));
    assert_eq!(world.crew().count(), 0);
}

/// Three have light. A fourth needs a windmill, and that needs cogs.
#[test]
fn a_windmill_gives_light_for_one_more() {
    let mut world = at("parts");
    world.town.cogs = 200;
    let mix = |body, mover, tool| {
        [
            RobotPart::Body(body),
            RobotPart::Mover(mover),
            RobotPart::Tool(tool),
        ]
    };
    for body in RobotBody::ALL {
        build(&mut world, mix(body, Mover::Legs, Kind::Waterer));
    }
    assert_eq!(world.crew().count(), 3);
    let cogs = world.town.cogs;
    let events = build(&mut world, ROWING);
    assert!(events.contains(&Event::Refused));
    assert_eq!((world.crew().count(), world.town.cogs), (3, cogs));
    let price = world.mill_costs().unwrap();
    world.town.cogs = price - 1;
    click(&mut world, WELD_IT + 1);
    assert_eq!((world.forge.mills, world.town.cogs), (0, price - 1));
    world.town.cogs = price + 50;
    let events = click(&mut world, WELD_IT + 1);
    assert!(events.contains(&Event::MillUp));
    assert_eq!((world.forge.mills, world.town.cogs), (1, 50));
    assert!(world.mill_costs().unwrap() > price, "each costs more");
    build(&mut world, ROWING);
    assert_eq!(world.crew().count(), 4);
    let names: std::collections::BTreeSet<u8> =
        world.crew().map(|r| r.made.unwrap().name).collect();
    assert_eq!(names.len(), 4, "no two have one name");
}

/// Taken apart, its parts can be used again and what it carried is not lost.
#[test]
fn taking_one_apart_loses_nothing() {
    let mut world = at("crew");
    world.farmer.pos = world.forge_at() + vec2(-4.0, 42.0);
    hold(&mut world, Input::NONE, 2);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 20);
    let i = world
        .robots
        .iter()
        .position(|r| r.made.is_some() && r.loaded() > 0);
    let r = world.robots[i.unwrap()].clone();
    let nth = world.crew().position(|c| c.id == r.id).unwrap() as u32;
    let made = r.made.unwrap();
    let there = |w: &World| w.crates.iter().map(Crops::sum).sum::<u32>();
    let (crops, drawers) = (there(&world), world.forge.drawers);
    let place = CREW + nth;
    click(&mut world, place);
    assert!(world.robots.iter().any(|o| o.id == r.id), "it asks first");
    let events = click(&mut world, place);
    assert!(events.contains(&Event::TookApart));
    assert!(world.robots.iter().all(|o| o.id != r.id));
    assert_eq!(there(&world), crops + r.loaded());
    for part in [
        RobotPart::Body(made.body),
        RobotPart::Mover(made.mover),
        RobotPart::Tool(r.kind),
    ] {
        assert_eq!(world.forge.drawers[part.index()], drawers[part.index()] + 1);
    }
    // the four that came with the rocket are not on the page at all
    assert_eq!(world.robots.iter().filter(|r| r.made.is_none()).count(), 4);
}

/// A clean weld lasts longer than a botched one, and legs longest of all.
#[test]
fn a_clean_weld_needs_less_oil() {
    let world = at("robots");
    let life = |mover, clean| {
        let make = Make {
            clean,
            ..make(RobotBody::Tin, mover)
        };
        world.lasts_for(&make, Kind::Waterer).unwrap()
    };
    assert!(life(Mover::Wheel, 1.0) > life(Mover::Wheel, 0.0) * 2.0);
    assert!(life(Mover::Legs, 1.0) > life(Mover::Wheel, 1.0));
    assert!(life(Mover::Wheel, 1.0) > world.lasts(&Robot::new(9, Kind::Waterer)));
}

type Fields = BTreeMap<String, Save>;

#[test]
fn a_save_keeps_the_bench_and_its_robots() {
    for start in ["parts", "crew", "moss_crew", "crew_orders", "parts_page"] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 60 * 9);
        let save = world.save().unwrap();
        let back = World::load(1, Tuning::default(), &save).unwrap();
        assert_eq!(back.save().unwrap(), save, "{start}");
        assert_eq!(back.forge.drawers, world.forge.drawers);
        assert_eq!(back.forge.mills, world.forge.mills);
        assert_eq!(back.robots.len(), world.robots.len());
        for (a, b) in back.robots.iter().zip(&world.robots) {
            assert_eq!((a.kind, a.made, a.order), (b.kind, b.made, b.order));
            assert_eq!((a.load, a.can, a.wear), (b.load, b.can, b.wear));
        }
        back.check_invariants().unwrap();
    }
}

/// A save as the game wrote it before there was a bench: the four robots and their orders are
/// as they were, and the box is open if the rocket holds enough.
#[test]
fn a_save_from_before_the_bench_loads() {
    for start in ["robots", "farm", "meadow"] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 60 * 5);
        let mut old: Fields = world.save().unwrap().read().unwrap();
        assert!(old.remove("forge").is_some());
        let mut robots: Vec<Fields> = old["robots"].read().unwrap();
        for r in &mut robots {
            assert!(r.remove("made").is_some());
            let mut order: Fields = r["order"].read().unwrap();
            assert!(order.remove("crew").is_some());
            r.insert("order".into(), Save::of(&order));
        }
        old.insert("robots".into(), Save::of(&robots));
        let mut back = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
        assert!(!back.forge.open, "{start}");
        assert_eq!(back.robots.len(), world.robots.len());
        for (a, b) in back.robots.iter().zip(&world.robots) {
            assert_eq!((a.kind, a.order, a.ordered), (b.kind, b.order, b.ordered));
            assert_eq!(
                (a.pos, a.load, a.can, a.wear),
                (b.pos, b.load, b.can, b.wear)
            );
            assert_eq!(a.made, None);
        }
        hold(&mut back, Input::NONE, 60 * 20);
    }
}

/// A piece set down where the bench now stands goes back in its box.
#[test]
fn an_old_garden_makes_room_for_the_bench() {
    let mut world = at("decorated");
    let placed = world.decor.placed.len();
    let mut old: Fields = world.save().unwrap().read().unwrap();
    let mut decor: Fields = old["decor"].read().unwrap();
    let mut pieces: Vec<Fields> = decor["placed"].read().unwrap();
    let cell = cell_for(world.globe(), Piece::Bench, 0, world.forge_at());
    let i = world
        .decor
        .placed
        .iter()
        .position(|p| p.piece == Piece::Bench);
    let i = i.unwrap();
    pieces[i].insert("cell".into(), Save::of(&cell));
    decor.insert("placed".into(), Save::of(&pieces));
    old.insert("decor".into(), Save::of(&decor));
    let back = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
    assert_eq!(back.decor.placed.len(), placed - 1);
    assert_eq!(
        back.decor.stored(Piece::Bench),
        world.decor.stored(Piece::Bench) + 1
    );
    world = back;
    hold(&mut world, Input::NONE, 60);
}

/// The bench, its windmills and everybody it built come along to the next planet.
#[test]
fn the_crew_flies_along() {
    let mut world = at("crew");
    let who: Vec<(Kind, Option<Make>)> = world.robots.iter().map(|r| (r.kind, r.made)).collect();
    let (mills, drawers) = (world.forge.mills, world.forge.drawers);
    fly(&mut world, 1);
    hold(&mut world, Input::NONE, 60 * 20);
    let now: Vec<(Kind, Option<Make>)> = world.robots.iter().map(|r| (r.kind, r.made)).collect();
    assert_eq!(now, who);
    assert_eq!((world.forge.mills, world.forge.drawers), (mills, drawers));
    assert!(world.forge.open);
}

/// Whoever walks sets its foot down where it stays: what it rolls or steps is as far as it goes.
#[test]
fn a_crew_takes_nothing_from_the_random_numbers() {
    let mut world = at("crew");
    world.tiles.iter_mut().for_each(|t| t.clear());
    let rng = world.rng.clone();
    hold(&mut world, Input::NONE, 60 * 20);
    assert_eq!(world.rng, rng);
}

/// Any buttons at all, anywhere near the bench: nothing breaks.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    for (seed, start) in [
        "parts",
        "parts_page",
        "parts_weld",
        "crew",
        "crew_orders",
        "moss_crew",
    ]
    .into_iter()
    .enumerate()
    {
        let mut world = at(start);
        if start == "crew" {
            world.farmer.pos = world.forge_at() + vec2(-4.0, 42.0);
        }
        let mut rng = Rng::new(seed as u64 + 11);
        let mut input = Input::NONE;
        for i in 0..60 * 60 {
            if rng.chance(0.2) {
                input = Input {
                    a: rng.chance(0.5),
                    b: rng.chance(0.1),
                    up: rng.chance(0.3),
                    down: rng.chance(0.3),
                    left: rng.chance(0.3),
                    right: rng.chance(0.3),
                    start: rng.chance(0.03),
                    ..Input::NONE
                };
                if rng.chance(0.1) {
                    input = input.holding(Act::of(World::ACTIONS, "paint"));
                }
            }
            world.step(&input, &mut Vec::new());
            world.check_invariants().unwrap();
            if i % 30 == 0 {
                world.draw(&mut DrawList::default());
            }
        }
    }
}

/// A robot built from the first press to its first crop, at the pace of somebody who looks.
/// RECORD=file writes the buttons as a script, for `sim run --set start=parts --input` to draw.
#[test]
fn from_the_box_to_the_first_crop() {
    let mut world = at("parts");
    let mut taken = Vec::new();
    let mut events = Vec::new();
    let mut go = |world: &mut World, input: Input, steps: u32| {
        for _ in 0..steps {
            world.step(&input, &mut events);
            taken.push(input);
        }
    };
    let point = |at: Vec2, mouse_left| Input {
        pointer: Some((at.x as i32, at.y as i32)),
        mouse_left,
        ..Input::NONE
    };
    go(&mut world, Input::NONE, 50);
    go(&mut world, A, 2);
    go(&mut world, Input::NONE, 50);
    assert_eq!(world.scene, Scene::Forge);
    let look = [
        RobotPart::Body(RobotBody::Barrel),
        RobotPart::Mover(Mover::Balloon),
        RobotPart::Mover(Mover::Wheel),
        RobotPart::Body(RobotBody::Thimble),
        RobotPart::Tool(Kind::Oiler),
        RobotPart::Tool(Kind::Picker),
        RobotPart::Mover(Mover::Spring),
    ];
    for part in look {
        let at = forge_place(part.index() as u32).center();
        go(&mut world, point(at, false), 14);
        go(&mut world, point(at, true), 3);
        go(&mut world, point(at, false), 45);
    }
    // the picture takes a click for another color
    let stage = vec2(210.0, 250.0);
    for _ in 0..2 {
        go(&mut world, point(stage, false), 14);
        go(&mut world, point(stage, true), 3);
    }
    go(&mut world, point(stage, false), 40);
    let at = forge_place(WELD_IT).center();
    go(&mut world, point(at, false), 25);
    go(&mut world, point(at, true), 3);
    assert_eq!(world.scene, Scene::Weld);
    for _ in 0..60 * 60 {
        if world.scene != Scene::Weld {
            break;
        }
        let input = common::weld(&world);
        go(&mut world, input, 1);
    }
    go(&mut world, Input::NONE, 70);
    if world.scene == Scene::Forge {
        go(&mut world, B, 2);
    }
    go(&mut world, Input::NONE, 40);
    assert_eq!(world.scene, Scene::Farm);
    let start = Input {
        start: true,
        ..Input::NONE
    };
    go(&mut world, start, 2);
    go(&mut world, Input::NONE, 60);
    assert_eq!((world.scene, world.choice.0), (Scene::Orders, 4));
    // pick what is ripe in the long row, and bring it to the blue crate
    let blanks = world.robots[4].order.blanks(world.robots[4].trade());
    let right = Input {
        right: true,
        ..Input::NONE
    };
    for blank in blanks {
        let presses = match blank {
            Blank::Field => 2,
            Blank::Crate => 1,
            _ => 0,
        };
        for _ in 0..presses {
            go(&mut world, A, 2);
            go(&mut world, Input::NONE, 28);
        }
        go(&mut world, right, 2);
        go(&mut world, Input::NONE, 14);
    }
    go(&mut world, Input::NONE, 40);
    go(&mut world, B, 2);
    go(&mut world, Input::NONE, 20);
    let order = world.robots[4].order;
    assert_eq!((order.field, order.crate_), (2, 1));
    // after it, to see it at work
    for _ in 0..60 * 14 {
        let to = world.robots[4].pos + vec2(-70.0, 30.0);
        let input = Bot::toward(&world, to, 50.0).unwrap_or(Input::NONE);
        go(&mut world, input, 1);
    }
    assert!(world.by_robots > 0);
    let picked = |e: &&Event| matches!(e, Event::Picked { .. });
    assert!(events.iter().filter(picked).count() > 0);
    if let Ok(file) = std::env::var("RECORD") {
        std::fs::write(file, script(&taken)).unwrap();
    }
}
