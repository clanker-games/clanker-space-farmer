//! Orders that go deeper: "only when", and a second order. What each rule waits for, that nothing
//! changes for a robot without a chip, and what a farm does by them that it could not before.

mod common;

use common::order;
use engine::prelude::*;
use space_farmer::*;

const ANY: What = What::Either;

fn tuning(start: &str) -> Tuning {
    Tuning {
        start: start.into(),
        goal: 10_000,
        next_goal: 10_000,
        main_goal: 10_000,
        dry_goal: 10_000,
        dark_goal: 10_000,
        ..Tuning::default()
    }
}

/// One order or two.
type Told = (Order, Option<Order>);

/// A farm with nothing in store, whose first robots are told so.
fn farm(start: &str, told: &[Told]) -> World {
    let mut world = World::new(1, tuning(start));
    world.flown = 0b11111;
    world.asked = 0b11111;
    world.cargo = Crops::pair(world.planet, [0, 0]);
    world.store = [0; CROPS];
    (world.by_hand, world.by_robots) = (0, 0);
    world.crates = [Crops::NONE; 2];
    for (robot, &(order, also)) in world.robots.iter_mut().zip(told) {
        robot.order = order;
        robot.also = also;
        robot.ordered = true;
    }
    world
}

fn run(world: &mut World, seconds: u32) {
    let mut events = Vec::new();
    for _ in 0..seconds * 60 {
        world.step(&Input::NONE, &mut events);
        events.clear();
    }
    world.check_invariants().unwrap();
}

fn when(order: Order, when: When, so: bool) -> Order {
    Order {
        rule: Some(Rule { when, so }),
        ..order
    }
}

fn then(order: Order, place: u8) -> Order {
    Order {
        then: Some(Then::Go(place)),
        ..order
    }
}

/// Everybody in every field, and one crate for all: the plainest farm there is, whose planter
/// goes by `plants`.
fn everywhere(plants: Told) -> [Told; 4] {
    let every = order(ANY, 3, 0, 0, false, false);
    [
        (every, None),
        (every, None),
        plants,
        (then(order(ANY, 0, 0, 0, false, false), 1), None),
    ]
}

/// "Plant the first crop, only when the rocket is short of it. Otherwise, plant the second."
fn evens_out() -> Told {
    let every = |what| order(what, 3, 0, 0, false, false);
    let first = when(every(What::Melons), When::Rocket, false);
    (first, Some(when(every(What::Berries), When::Needed, false)))
}

/// What the old orders could not say: a farm nobody touches keeps both crops level, whatever
/// grows there and however each of them does it.
#[test]
fn a_farm_evens_out_its_two_crops_by_itself() {
    let minutes = 16;
    let farms: Vec<_> = ["robots", "meadow", "main", "dry", "dark"]
        .into_iter()
        .map(|start| {
            std::thread::spawn(move || {
                let brings = |plants: Told| {
                    let mut world = farm(start, &everywhere(plants));
                    run(&mut world, minutes * 60);
                    world.cargo.of(world.planet)
                };
                let old = brings((order(What::Melons, 3, 0, 0, false, false), None));
                (start, old, brings(evens_out()))
            })
        })
        .collect();
    for farm in farms {
        let (start, old, new) = farm.join().unwrap();
        println!("{start}: {old:?} with one order, {new:?} with a rule and a second");
        let scarcer = |cargo: [u32; 2]| cargo[0].min(cargo[1]);
        assert!(scarcer(new) >= scarcer(old) * 3, "{start}");
        assert!(
            scarcer(new) * 5 >= new[0].max(new[1]) * 4,
            "{start} {new:?}"
        );
    }
}

/// A picker with two orders sorts what it picks, each crop into a crate of its own.
#[test]
fn a_picker_sorts_the_crops_into_two_crates() {
    let mut told = everywhere(evens_out());
    told[1] = (
        order(What::Berries, 3, 0, 1, false, false),
        Some(order(What::Melons, 3, 0, 0, false, false)),
    );
    let mut world = farm("meadow", &told[..2]);
    // nobody carries anything away
    world.robots.truncate(3);
    world.robots[1].load = Crops::NONE;
    // also once there is no more room in the first
    run(&mut world, 240);
    let [red, blue] = world.crates.map(|c| c.of(world.planet));
    assert!(red[0] >= 6 && blue[1] >= 6, "{red:?} {blue:?}");
    assert_eq!((red[1], blue[0]), (0, 0), "{red:?} {blue:?}");
}

/// Its own load is delivered by the order it was picked for, though the first has work again.
#[test]
fn what_it_holds_goes_where_its_order_says() {
    let mut world = farm("robots", &[]);
    let picker = &mut world.robots[1];
    picker.order = when(order(What::Melons, 3, 0, 0, false, false), When::You, false);
    picker.also = Some(when(
        order(What::Berries, 3, 0, 1, false, false),
        When::Needed,
        true,
    ));
    picker.load = Crops::pair(world.planet, [0, 3]);
    picker.at_also = true;
    world.robots[1].order.rule = Some(Rule::default());
    let mut events = Vec::new();
    for _ in 0..60 * 30 {
        world.step(&Input::NONE, &mut events);
        if world.crates[1].of(world.planet)[1] > 0 {
            break;
        }
        assert!(
            world.crates[0].of(world.planet)[0] == 0,
            "it went for the melons first"
        );
    }
    assert!(
        world.crates[1].of(world.planet)[1] >= 3,
        "{:?}",
        world.crates
    );
}

/// Steps until a robot says that it waits, or gives up.
fn naps(world: &mut World, robot: usize) -> Option<Nap> {
    let mut events = Vec::new();
    for _ in 0..60 * 20 {
        world.step(&Input::NONE, &mut events);
        if world.robots[robot].nap.is_some() {
            return world.robots[robot].nap;
        }
    }
    None
}

fn until(when: When, so: bool) -> Option<Nap> {
    Some(Nap::Until(Rule { when, so }))
}

#[test]
fn a_hauler_waits_for_its_crate() {
    let haul = order(ANY, 0, 0, 0, false, false);
    let mut world = farm("robots", &[]);
    world.robots.drain(..3);
    world.robots[0].load = Crops::NONE;
    world.robots[0].order = when(haul, When::RedCrate, true);
    let half = world.crate_room() / 2;
    world.crates = [[half - 1, 0], [0, 0]].map(|n| Crops::pair(world.planet, n));
    assert_eq!(naps(&mut world, 0), until(When::RedCrate, true));
    assert_eq!(world.crates[0].of(world.planet)[0], half - 1);
    world.crates[0][Crop::Berry] = 1;
    run(&mut world, 30);
    // it took one load, and with that the crate is no longer half full
    let left: u32 = world.crates[0].sum();
    assert_eq!(left, half - world.tuning.hauler_load);
    assert_eq!(world.robots[0].nap, until(When::RedCrate, true));
}

#[test]
fn a_picker_stops_before_the_crate_runs_over() {
    let mut world = farm("robots", &[]);
    world.robots.truncate(2);
    world.robots.remove(0);
    world.robots[0].order = when(order(ANY, 3, 0, 0, false, false), When::RedCrate, false);
    world.robots[0].load = Crops::NONE;
    let half = world.crate_room() / 2;
    world.crates = [[half + 1, 0], [0, 0]].map(|n| Crops::pair(world.planet, n));
    assert_eq!(naps(&mut world, 0), until(When::RedCrate, false));
    assert_eq!(world.robots[0].loaded(), 0);
    // half is half empty too
    world.crates[0].of(world.planet)[0] = half;
    run(&mut world, 60);
    assert!(world.crates[0].sum() > half);
}

#[test]
fn it_waits_for_the_night_and_for_the_morning() {
    for so in [false, true] {
        let mut world = farm("robots", &[]);
        world.robots.truncate(1);
        world.robots[0].order = when(order(ANY, 3, 0, 0, false, false), When::Sky, so);
        for (share, night) in [(0.1, false), (0.9, true)] {
            world.town.life.time = share * world.tuning.day;
            world.robots[0].start_over();
            let naps = naps(&mut world, 0) == until(When::Sky, so);
            assert_eq!(naps, night == so, "at {share}, told {so}");
        }
    }
}

/// "Only when you are away": it leaves the farm to the farmer, and sees to it once they are gone.
#[test]
fn it_waits_until_the_farmer_is_gone() {
    for so in [false, true] {
        let mut world = farm("meadow", &everywhere(evens_out()));
        let picker = &mut world.robots[1];
        picker.load = Crops::NONE;
        picker.job = None;
        picker.order = when(picker.order, When::You, so);
        world.crates = [Crops::NONE; 2];
        for r in &mut world.robots {
            r.stays = true;
        }
        let mut events = Vec::new();
        for _ in 0..60 * 60 {
            world.step(&Input::NONE, &mut events);
        }
        let here = events
            .iter()
            .filter(|e| matches!(e, Event::Picked { .. }))
            .count();
        assert_eq!(here > 0, so, "{here} picked with the farmer there");
        let was = world.cargo;
        common::fly(&mut world, 2);
        run(&mut world, 120);
        let left = &world.away[0];
        let came = left.cargo.sum() - was.sum();
        assert_eq!(came > 12, !so, "{came} came in with the farmer gone");
    }
}

/// What each kind waits for of its own.
#[test]
fn each_kind_has_a_rule_of_its_own() {
    // ten are ripe: then it sees to all of them, not only to the first
    let mut world = farm("robots", &[]);
    world.robots.truncate(2);
    world.robots.remove(0);
    let ripe = |world: &mut World, n: usize| {
        let crop = world.pair()[0];
        for (i, tile) in world.tiles[..PLOT].iter_mut().enumerate() {
            tile.tilled = true;
            tile.crop = Some(crop);
            tile.stage = if i < n { RIPE } else { 0 };
            (tile.grown, tile.wet) = (0.0, 0.0);
        }
    };
    world.robots[0].order = when(order(ANY, 0, 0, 0, false, false), When::Own, false);
    world.robots[0].load = Crops::NONE;
    ripe(&mut world, 9);
    assert_eq!(naps(&mut world, 0), until(When::Own, false));
    ripe(&mut world, 10);
    run(&mut world, 60);
    assert!(world.tiles[..PLOT].iter().all(|t| t.stage < RIPE));
    // bare ground, the same way round
    let mut world = farm("robots", &[]);
    world.robots.drain(..2);
    world.robots.truncate(1);
    world.robots[0].order = when(order(What::Melons, 0, 0, 0, false, false), When::Own, false);
    for (i, tile) in world.tiles[..PLOT].iter_mut().enumerate() {
        tile.tilled = true;
        tile.crop = (i >= 9).then_some(Crop::Berry);
        tile.stage = 0;
    }
    assert_eq!(naps(&mut world, 0), until(When::Own, false));
    world.tiles[9].crop = None;
    run(&mut world, 60);
    assert!(world.tiles[..PLOT].iter().all(|t| t.crop.is_some()));
    // bone dry ground: what is only drying is left
    let mut world = farm("robots", &[]);
    world.robots.truncate(1);
    world.robots[0].can = 9;
    let ground = |world: &mut World, wet: f32| {
        for tile in &mut world.tiles {
            tile.tilled = false;
            tile.crop = None;
            tile.stage = 0;
        }
        world.tiles[4].tilled = true;
        world.tiles[4].crop = Some(Crop::Berry);
        world.tiles[4].wet = wet;
    };
    let water = order(ANY, 0, 0, 0, false, false);
    // steps until it waters what is nowhere near dry yet
    let mut waters_after = |order: Order| {
        world.robots[0].order = order;
        world.robots[0].can = 9;
        ground(&mut world, 12.0);
        let mut events = Vec::new();
        (1..60 * 60).find(|_| {
            world.step(&Input::NONE, &mut events);
            events.iter().any(|e| matches!(e, Event::Watered { .. }))
        })
    };
    let early = waters_after(water).unwrap();
    let late = waters_after(when(water, When::Own, false)).unwrap();
    assert!(late > early + 60 * 5, "{early} and {late}");
}

#[test]
fn an_oiler_leaves_who_only_squeaks() {
    let mut world = farm("crew", &[]);
    let oiler = world
        .robots
        .iter()
        .position(|r| r.kind == Kind::Oiler)
        .unwrap();
    let rest = order(ANY, 0, 0, 0, false, false);
    for r in &mut world.robots {
        r.order = when(r.order, When::You, false);
        r.wear = 0.5;
        r.load = Crops::NONE;
        r.job = None;
        if r.made.is_some() {
            r.ways = None;
        }
    }
    world.robots[oiler].order = when(rest, When::Own, false);
    assert_eq!(naps(&mut world, oiler), until(When::Own, false));
    world.robots[0].wear = 0.9;
    run(&mut world, 40);
    assert!(world.robots[0].wear < 0.1, "{}", world.robots[0].wear);
}

/// The tower on Biscuit: with it under half the waterer leaves the water to the pipes.
#[test]
fn a_waterer_minds_the_tower() {
    let mut world = farm("dry_first", &[]);
    assert_eq!(world.planet, DRY);
    world.robots.retain(|r| r.kind == Kind::Waterer);
    world.robots[0].order = when(order(ANY, 3, 1, 0, false, false), When::Tower, true);
    world.robots[0].ordered = true;
    world.robots[0].can = 0;
    world.tuning.pump = [0.0; 4];
    world.water.works.level = world.tuning.tower_holds * 0.4;
    assert_eq!(naps(&mut world, 0), until(When::Tower, true));
    world.water.works.level = world.tuning.tower_holds * 0.9;
    world.robots[0].nap = None;
    run(&mut world, 20);
    assert!(world.robots[0].nap != until(When::Tower, true));
}

/// A waterer with two orders takes them in turns, a canful each, from a pond each.
#[test]
fn a_waterer_takes_its_two_orders_in_turns() {
    let mut world = farm("robots", &[]);
    world.robots.truncate(1);
    world.robots[0].order = order(ANY, 0, 0, 0, false, false);
    world.robots[0].also = Some(order(ANY, 1, 1, 0, false, false));
    world.robots[0].can = 0;
    for tile in &mut world.tiles[..PLOT * 2] {
        tile.tilled = true;
        tile.crop = Some(Crop::Berry);
        (tile.stage, tile.wet) = (0, 0.0);
    }
    let mut events = Vec::new();
    for _ in 0..60 * 100 {
        world.step(&Input::NONE, &mut events);
    }
    let fields = world.map().fields;
    let mut cans: Vec<(usize, usize)> = Vec::new();
    for event in &events {
        if let Event::Watered { x, y, .. } = *event {
            let far = |f: usize| {
                world
                    .globe()
                    .distance(vec2(x, y), fields[f] + vec2(120.0, 60.0))
            };
            let field = usize::from(far(1) < far(0));
            match cans.last_mut() {
                Some((f, n)) if *f == field => *n += 1,
                _ => cans.push((field, 1)),
            }
        }
    }
    let can = world.tuning.robot_can as usize;
    assert!(
        cans.len() >= 3 && cans[..2] == [(0, can), (1, can)],
        "{cans:?}"
    );
}

#[test]
fn the_box_comes_once_the_rocket_has_flown() {
    let mut world = World::new(
        1,
        Tuning {
            start: "robots".into(),
            ..Tuning::default()
        },
    );
    let mut events = Vec::new();
    world.cargo = Crops::pair(world.planet, [60, 40]);
    (world.by_hand, world.by_robots) = (0, 100);
    for _ in 0..60 {
        world.step(&Input::NONE, &mut events);
    }
    assert!(!world.forge.chips.open, "not on the first planet");
    let mut world = World::new(
        1,
        Tuning {
            start: "chips_first".into(),
            ..Tuning::default()
        },
    );
    assert!(!world.forge.chips.open);
    // back from two more, with enough in this rocket but for the next few crops
    let [farm, n] = world.tuning.chips_at;
    world.flown = 0b1101;
    assert_eq!(world.farms(), farm);
    world.cargo = Crops::pair(world.planet, [n / 2, n - n / 2 - 1]);
    (world.by_hand, world.by_robots) = (0, n - 1);
    events.clear();
    for _ in 0..60 * 20 {
        world.step(&Input::NONE, &mut events);
    }
    assert!(world.forge.chips.open);
    let came = events
        .iter()
        .filter(|e| matches!(e, Event::ChipsCame))
        .count();
    assert_eq!((came, world.forge.chips.spare), (1, world.tuning.chips));
}

/// One press with nothing held after it.
fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = Vec::new();
    world.step(&input, &mut events);
    world.step(&Input::NONE, &mut events);
    events
}

/// The page's own way: down to a robot, along to its socket, and through the new blanks.
#[test]
fn a_chip_is_fitted_by_the_buttons_and_its_order_told() {
    let (a, b) = (
        Input {
            a: true,
            ..Input::NONE
        },
        Input {
            b: true,
            ..Input::NONE
        },
    );
    let right = Input {
        right: true,
        ..Input::NONE
    };
    let down = Input {
        down: true,
        ..Input::NONE
    };
    let up = Input {
        up: true,
        ..Input::NONE
    };
    let mut world = World::new(1, tuning("chips"));
    for _ in 0..12 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    let cogs = world.town.cogs;
    // the page opens at the planter's first socket
    let blanks = world.robots[2].order.blanks(Kind::Planter).len() as u32;
    assert_eq!(world.choice, (2, blanks));
    let events = press(&mut world, a);
    assert!(events.contains(&Event::Fitted { chip: Chip::Maybe }));
    assert_eq!((world.town.cogs, world.forge.chips.spare), (cogs, [1, 1]));
    // on to what is new
    assert_eq!(world.choice, (2, blanks));
    let told = |w: &World| w.robots[2].order.rule.unwrap();
    assert_eq!(told(&world), Rule::default());
    for _ in 0..3 {
        press(&mut world, a);
    }
    assert_eq!(told(&world).when, When::Rocket);
    press(&mut world, right);
    press(&mut world, a);
    assert!(told(&world).so);
    // the other socket is the last there is
    press(&mut world, right);
    press(&mut world, a);
    assert!(world.robots[2].has_chip(Chip::Also));
    let first = world.robots[2].order.blanks(Kind::Planter).len() as u32;
    assert_eq!(world.choice, (2, first));
    // up into its first order, down again, and on to the next robot
    press(&mut world, up);
    assert_eq!(world.choice, (2, 0));
    press(&mut world, down);
    assert_eq!(world.choice, (2, first));
    press(&mut world, a);
    assert_ne!(
        world.robots[2].also.unwrap().what,
        world.robots[2].order.what
    );
    press(&mut world, down);
    assert_eq!(world.choice, (3, 0));
    press(&mut world, up);
    assert_eq!(world.choice, (2, first));
    // the second of a kind costs what it says, and without the cogs there is none
    world.choice = (
        0,
        world.robots[0].order.blanks(Kind::Waterer).len() as u32 + 1,
    );
    press(&mut world, a);
    assert!(world.robots[0].has_chip(Chip::Also));
    assert_eq!(world.town.cogs, cogs - world.tuning.chip_prices[1]);
    world.town.cogs = 1;
    world.choice = (
        1,
        world.robots[1].order.blanks(Kind::Picker).len() as u32 + 1,
    );
    let events = press(&mut world, a);
    assert!(events.contains(&Event::Refused) && world.robots[1].also.is_none());
    press(&mut world, b);
    assert_eq!(world.scene, Scene::Farm);
    world.check_invariants().unwrap();
}

/// And the same by the mouse, wherever the page has put it.
#[test]
fn a_chip_is_fitted_by_a_click() {
    let mut world = World::new(1, tuning("chips"));
    let click = |world: &mut World, x: i32, y: i32| {
        let at = Input {
            pointer: Some((x, y)),
            ..Input::NONE
        };
        let mut events = Vec::new();
        world.step(
            &Input {
                mouse_left: true,
                ..at
            },
            &mut events,
        );
        world.step(&at, &mut events);
        events
    };
    for _ in 0..12 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    // the sockets beside the first robot's picture
    assert!(click(&mut world, 229, 160).contains(&Event::Fitted { chip: Chip::Maybe }));
    assert!(click(&mut world, 229, 200).contains(&Event::Fitted { chip: Chip::Also }));
    assert!(world.robots[0].has_chip(Chip::Maybe) && world.robots[0].has_chip(Chip::Also));
    // a filled one is no button
    assert!(click(&mut world, 229, 160).is_empty());
}

/// Chips go where their robot goes, and lie in the box again once it is taken apart.
#[test]
fn a_chip_is_never_lost() {
    let mut world = World::new(1, tuning("smart_crew"));
    world.flown = 0b11111;
    world.asked = 0b11111;
    let built = world.robots.iter().position(|r| r.made.is_some()).unwrap();
    world.robots[built].order.rule = Some(Rule::default());
    let has = |w: &World| {
        let fitted = |chip: Chip| w.everybody().filter(|r| r.has_chip(chip)).count() as u32;
        Chip::ALL.map(|chip| fitted(chip) + w.forge.chips.spare[chip as usize])
    };
    let all = has(&world);
    let (order, also) = (world.robots[2].order, world.robots[2].also);
    // there and back, with a load and a save on the way
    common::fly(&mut world, DRY);
    run(&mut world, 3);
    assert_eq!(has(&world), all);
    // it knows where it is: what it was told goes on here until it is told anew
    let waterer = &mut world.robots[0];
    waterer.order.rule = Some(Rule {
        when: When::Tower,
        so: true,
    });
    waterer.ordered = true;
    let save = world.save().unwrap();
    let mut world = World::load(9, tuning("title"), &save).unwrap();
    assert_eq!(world.save().unwrap(), save);
    assert_eq!(has(&world), all);
    common::fly(&mut world, 1);
    assert_eq!((world.robots[2].order, world.robots[2].also), (order, also));
    assert_eq!(world.robots[0].order.rule, Some(Rule::default()));
    // no tower anywhere else
    common::fly(&mut world, 2);
    assert!(world.robots.iter().all(|r| {
        r.orders()
            .all(|o| o.rule.is_none_or(|r| r.when != When::Tower))
    }));
    // and the bench gives back what it takes apart
    let id = world
        .robots
        .iter()
        .find(|r| r.made.is_some() && r.has_chip(Chip::Maybe))
        .unwrap()
        .id;
    let at = world.crew().position(|r| r.id == id).unwrap() as u32;
    let mut events = Vec::new();
    world.farmer.pos = world.forge_at() + vec2(0.0, 40.0);
    world.scene = Scene::Forge;
    world.scene_age = 100;
    world.pick = CREW + at;
    for _ in 0..2 {
        events.extend(press(
            &mut world,
            Input {
                a: true,
                ..Input::NONE
            },
        ));
    }
    assert!(events.contains(&Event::TookApart), "{events:?}");
    assert_eq!(has(&world), all);
    world.check_invariants().unwrap();
}

/// A save from the day before there were chips: every robot is told what it was, near and far,
/// nobody has a chip, and the box is there with the next crops that come in.
#[test]
fn a_save_from_before_chips_opens_as_it_was() {
    let text = include_str!("saves/five_away.json");
    let raw: serde_json::Value = serde_json::from_str(text).unwrap();
    let save: Save = serde_json::from_str(text).unwrap();
    let mut world = World::load(1, Tuning::default(), &save).unwrap();
    let mut farms = vec![(&raw["robots"], &world.robots)];
    for (left, was) in world.away.iter().zip(raw["away"].as_array().unwrap()) {
        farms.push((&was["robots"], &left.robots));
    }
    let mut n = 0;
    for (was, now) in farms {
        for (was, now) in was.as_array().unwrap().iter().zip(now) {
            let order: Order = serde_json::from_value(was["order"].clone()).unwrap();
            assert_eq!((order, now.has_chip(Chip::Maybe)), (now.order, false));
            assert!(now.also.is_none());
            n += 1;
        }
    }
    assert!(n >= 8 && n == world.everybody().count(), "{n}");
    assert_eq!(world.forge.chips, Chips::default());
    world.farmer.pos = DOOR + vec2(74.0, 40.0);
    let n = world.tuning.chips_at[1];
    let more = n.saturating_sub(world.cargo.sum());
    let has = world.cargo.of(world.planet);
    world.cargo = Crops::pair(world.planet, [has[0] + more, has[1]]);
    world.by_hand += more;
    run(&mut world, 60);
    assert_eq!(world.forge.chips.spare, world.tuning.chips);
    assert!(
        world
            .everybody()
            .all(|r| Chip::ALL.iter().all(|&chip| !r.has_chip(chip)))
    );
}

/// A farm with chips brings in the same with the farmer there and gone, to the crop.
#[test]
fn chips_work_the_same_on_a_farm_left_behind() {
    let start = || {
        let mut world = World::new(1, tuning("smart"));
        world.flown = 0b11111;
        world.asked = 0b11111;
        for r in &mut world.robots {
            r.stays = true;
            r.wear = 0.0;
        }
        world
    };
    let was = start().cargo;
    let came = |cargo: Crops| Crop::pair(1).map(|crop| cargo[crop] - was[crop]);
    let mut here = start();
    run(&mut here, 300);
    let mut gone = start();
    common::fly(&mut gone, 2);
    run(&mut gone, 300);
    let (here, gone) = (came(here.cargo), came(gone.away[0].cargo));
    println!("{here:?} with the farmer there, {gone:?} without");
    let sum = |c: [u32; 2]| (c[0] + c[1]) as f32;
    assert!(sum(here) > 60.0);
    // the neighbors who come by, and the farmer's own store, are all that differs
    assert!((sum(here) - sum(gone)).abs() < sum(here) * 0.1);
}

#[test]
#[ignore = "a search to tune by"]
fn search() {
    let starts = ["meadow", "main", "dry", "robots", "dark"];
    let start = std::env::var("START").unwrap_or("meadow".into());
    assert!(starts.contains(&start.as_str()));
    let n: u64 = std::env::var("N").map_or(200, |n| n.parse().unwrap());
    let minutes = 16;
    let measure = |told: &[Told]| {
        let mut w = farm(&start, told);
        run(&mut w, minutes * 60);
        w.cargo.of(w.planet)
    };
    // every old order there is, at random
    let threads: Vec<_> = (0..4u64)
        .map(|k| {
            let start = start.clone();
            std::thread::spawn(move || {
                let mut best: Vec<([u32; 2], [Order; 4])> = Vec::new();
                for i in 0..n / 4 {
                    let mut rng = Rng::new(k * 1000 + i + 1);
                    let told: [Order; 4] = std::array::from_fn(|j| {
                        let field = rng.index(4) as u8;
                        let pond = rng.index(2) as u8;
                        let crate_ = rng.index(2) as u8;
                        let what = if j == 2 {
                            [What::Melons, What::Berries][rng.index(2)]
                        } else {
                            [What::Melons, What::Berries, ANY, ANY][rng.index(4)]
                        };
                        let own = rng.index(2) == 1;
                        let mut o = order(what, field, pond, crate_, own, false);
                        if j == 3 {
                            o.then = Some(Then::Go(1 - crate_));
                        } else if field != 3 && rng.index(2) == 1 {
                            o.then = Some(Then::Go((field + 1 + rng.index(2) as u8) % 3));
                        }
                        o
                    });
                    let mut w = farm(&start, &told.map(|o| (o, None)));
                    run(&mut w, minutes * 60);
                    best.push((w.cargo.of(w.planet), told));
                }
                best.sort_by_key(|(c, _)| std::cmp::Reverse(c[0].min(c[1])));
                best.truncate(5);
                best
            })
        })
        .collect();
    let mut all: Vec<_> = threads
        .into_iter()
        .flat_map(|t| t.join().unwrap())
        .collect();
    all.sort_by_key(|(c, _)| std::cmp::Reverse(c[0].min(c[1])));
    for (cargo, told) in all.iter().take(5) {
        println!(
            "old {cargo:?} {}",
            told.map(|o| format!(
                "{:?} f{} c{} own{} then{:?}",
                o.what, o.field, o.crate_, o.own, o.then
            ))
            .join(" | ")
        );
    }
    for (name, told) in smart() {
        println!("{name}: {:?}", measure(&told));
    }
}

/// Farms to set against them, by name.
fn smart() -> Vec<(&'static str, Vec<Told>)> {
    let needed = |order: Order| when(order, When::Needed, false);
    let short = |order: Order, second: bool| when(order, When::Rocket, second);
    let every = |what, crate_| order(what, 3, 0, crate_, false, false);
    let old = (order(What::Melons, 3, 0, 0, false, false), None);
    // the picker sorts them into two crates, and first what the rocket is short of
    let sorts = (
        short(every(What::Berries, 1), true),
        Some(needed(every(What::Melons, 0))),
    );
    let hauls = (
        when(order(ANY, 0, 0, 1, false, false), When::BlueCrate, true),
        Some(needed(then(order(ANY, 0, 0, 0, false, false), 1))),
    );
    let with = |picker: Option<Told>, hauler: Option<Told>| {
        let mut told = everywhere(evens_out());
        told[1] = picker.unwrap_or(told[1]);
        told[3] = hauler.unwrap_or(told[3]);
        told.to_vec()
    };
    vec![
        ("one order each", everywhere(old).to_vec()),
        ("the planter evens out", with(None, None)),
        ("and the picker sorts", with(Some(sorts), None)),
        (
            "and the hauler minds the crates",
            with(Some(sorts), Some(hauls)),
        ),
    ]
}
