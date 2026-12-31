//! One thing at a time: chores, orders, the plow, the weld and what the pictures hold.

mod common;
use common::*;
use engine::prelude::*;
use space_farmer::*;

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

/// Every start, so a name that is dropped is noticed.
const STARTS: [&str; 45] = [
    "digs",
    "digs_page",
    "digs_farm",
    "digs_metal",
    "mouth",
    "cave",
    "hall",
    "works",
    "works2",
    "title",
    "farm",
    "growing",
    "robots",
    "orders",
    "tractor",
    "weld",
    "full",
    "launch",
    "end",
    "landing",
    "meadow",
    "parts",
    "parts_page",
    "parts_weld",
    "crew",
    "crew_orders",
    "moss_crew",
    "bell",
    "bell_deep",
    "bell_bed",
    "bell_page",
    "moss_bell",
    "moss_deep",
    "moss_bed",
    "fetch",
    "cellar",
    "bedroom",
    "raid",
    "raid_bed",
    "moss_raid",
    "chips_first",
    "chips",
    "smart",
    "smart_page",
    "smart_crew",
];

#[test]
fn every_start_steps_and_draws() {
    for start in STARTS {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 90);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
    }
}

#[test]
fn every_model_sheet_draws() {
    for sheet in SHEETS {
        let mut world = at(&format!("sheet:{sheet}"));
        hold(&mut world, Input::NONE, 40);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{sheet} draws nothing");
    }
}

#[test]
fn motion_leaves_the_random_numbers_alone() {
    // a picked crop throws earth, an oiled robot throws stars: neither may change what comes
    let mut world = at("robots");
    let rng = world.rng.clone();
    world.farmer.pos = world.map().crates[0] + vec2(30.0, 20.0);
    world.robots[0].wear = 1.0;
    world.robots[0].pos = world.farmer.pos + vec2(20.0, 4.0);
    let events = hold(&mut world, A, 200);
    assert!(events.len() > 5, "nothing happened");
    assert!(!world.fx.is_empty(), "nothing flew");
    assert_eq!(world.rng, rng);
}

#[test]
fn one_button_plants_waters_and_picks() {
    let mut world = at("farm");
    world.farmer.pos = world.map().tile_at(20) + vec2(0.0, 4.0);
    world.farmer.facing = Facing::Down;
    let tile = |w: &World| w.tiles[20].clone();
    hold(&mut world, A, 1);
    assert_eq!(tile(&world).crop, Some(Crop::Melon));
    hold(&mut world, A, 40);
    assert!(tile(&world).wet > 0.0 && world.farmer.can < world.tuning.can);
    world.tiles[20].stage = RIPE;
    world.tiles[20].wet = 0.0;
    hold(&mut world, Input::NONE, 30);
    hold(&mut world, A, 1);
    assert_eq!(
        (tile(&world).crop, world.farmer.basket),
        (None, Crops::pair(0, [1, 0]))
    );
}

/// The words on the lesson's banner.
fn asked(world: &World) -> &'static str {
    world.lessons.now(LESSONS).map_or("", |now| now.step.name)
}

#[test]
fn the_first_lessons_come_one_at_a_time() {
    let mut world = at("farm");
    // the seed swapped early skips nothing
    hold(
        &mut world,
        Input {
            b: true,
            ..Input::NONE
        },
        5,
    );
    assert_eq!(asked(&world), "first_plant");
    for tile in 0..6 {
        world.tiles[tile].crop = Some(Crop::Melon);
        hold(&mut world, Input::NONE, 1);
        let next = if tile < 5 { "first_row" } else { "first_water" };
        assert_eq!(asked(&world), next);
    }
    for tile in &mut world.tiles[..4] {
        tile.wet = 20.0;
    }
    hold(&mut world, Input::NONE, 1);
    assert_eq!(asked(&world), "first_can");
    world.fills = 1;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(asked(&world), "first_ripe");
    world.tiles[0].stage = RIPE;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(asked(&world), "first_pick");
    world.farmer.basket = Crops::pair(world.planet, [4, 0]);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(asked(&world), "first_load");
}

#[test]
fn a_hundred_crops_earn_the_big_can() {
    let mut world = at("robots");
    world.robots.clear();
    let earns = world.tuning.big_can_at[1];
    let tip = |world: &mut World, short: u32| {
        world.cargo = Crops::pair(world.planet, [earns - 1 - short, 0]);
        (world.by_hand, world.by_robots) = (earns - 1 - short, 0);
        world.farmer.pos = HOPPER + vec2(20.0, 24.0);
        world.farmer.basket = Crops::pair(world.planet, [1, 0]);
        world.farmer.can = 2;
        let events = hold(world, A, 1);
        assert_eq!(
            world.farmer.basket.of(world.planet),
            [0, 0],
            "nothing was tipped"
        );
        hold(world, Input::NONE, 60);
        events.iter().filter(|e| **e == Event::BigCan).count()
    };
    assert_eq!(tip(&mut world, 1), 0);
    assert_eq!((world.farmer.can, world.can_room()), (2, world.tuning.can));
    // it comes full, and only once
    assert_eq!(tip(&mut world, 0), 1);
    assert_eq!(world.farmer.can, world.tuning.big_can);
    assert_eq!(tip(&mut world, 0), 0);
    // a pond fills all of it
    let (pond, size) = world.map().ponds[0];
    world.farmer.pos = pond + vec2(0.0, size.y + 24.0);
    let events = hold(&mut world, A, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Filled { .. })));
    assert_eq!(world.farmer.can, world.tuning.big_can);
}

#[test]
fn a_bellvine_gives_three_pickings_and_a_melon_one() {
    let picks = |start: &str| {
        let mut world = at(start);
        world.robots.clear();
        let crop = world.pair()[0];
        for tile in &mut world.tiles {
            tile.clear();
        }
        world.tiles[20].plant(crop);
        world.farmer.pos = world.map().tile_at(20) + vec2(0.0, 4.0);
        let mut picks = 0;
        while world.tiles[20].crop.is_some() {
            world.tiles[20].stage = RIPE;
            hold(&mut world, Input::NONE, 30);
            hold(&mut world, A, 1);
            picks += 1;
        }
        assert_eq!(world.farmer.basket.of(world.planet), [picks, 0]);
        picks
    };
    assert_eq!(picks("farm"), 1);
    assert_eq!(picks("landing"), 3);
}

#[test]
fn a_ripe_bellvine_drops_no_seed() {
    let mut world = at("landing");
    world.robots.clear();
    for (tile, crop) in [(1, Crop::Vine), (PLOT + 1, Crop::Root)] {
        world.tiles[tile].plant(crop);
        world.tiles[tile].stage = RIPE;
    }
    let seconds = world.tuning.reseed as u32 + 1;
    hold(&mut world, Input::NONE, seconds * 60);
    let crops = |field: usize| {
        let tiles = &world.tiles[field * PLOT..][..PLOT];
        tiles.iter().filter(|t| t.crop.is_some()).count()
    };
    assert_eq!((crops(0), crops(1)), (1, 2));
}

#[test]
fn it_says_when_the_rocket_has_enough_bellvines() {
    let mut world = at("landing");
    world.robots.iter_mut().for_each(|r| r.ordered = true);
    world.cargo = Crops::pair(world.planet, [world.goal(), 40]);
    (world.by_hand, world.by_robots) = (0, world.goal() + 40);
    hold(&mut world, Input::NONE, 2);
    assert_eq!(asked(&world), "next_roots");
    world.robots[2].order.what = What::Berries;
    world.robots[2].order.own = false;
    hold(&mut world, Input::NONE, 1);
    assert_ne!(asked(&world), "next_roots");
}

#[test]
fn a_pinkroot_grows_dry_and_nobody_waters_it() {
    let mut world = at("landing");
    world.robots.retain(|r| r.kind == Kind::Waterer);
    world.robots[0].ordered = true;
    for i in 0..PLOT {
        world.tiles[i].plant(Crop::Root);
    }
    let seconds = world.tuning.root_stage as u32 + 1;
    let events = hold(&mut world, Input::NONE, seconds * 60);
    assert!(!events.iter().any(|e| matches!(e, Event::Watered { .. })));
    assert_eq!(world.robots[0].nap, Some(Nap::NothingDry));
    assert!(world.tiles[..PLOT].iter().all(|t| t.stage == 1));
    world.farmer.pos = world.map().tile_at(8);
    assert_eq!(world.chore(), Err(Some(Stuck::Growing)));
}

#[test]
fn the_rocket_flies_on_with_what_was_won() {
    let mut world = at("end");
    let told = world.robots[2].order;
    fly(&mut world, 1);
    assert_eq!((world.planet, world.scene), (1, Scene::Farm));
    assert_eq!((world.cargo, world.steps), (Crops::NONE, 1));
    assert_eq!(world.farmer.can, world.tuning.big_can);
    assert_eq!(world.robots.len(), 4);
    assert_eq!(world.robots[2].order.field, told.field);
    assert!(world.robots.iter().all(|r| !r.ordered));
    hold(&mut world, Input::NONE, 2);
    assert_eq!(asked(&world), "next_told");
    // and from the first planet's end one may stay instead, and lose nothing
    let mut world = at("end");
    hold(&mut world, Input::NONE, 100);
    let b = Input {
        b: true,
        ..Input::NONE
    };
    let had = world.cargo;
    hold(&mut world, b, 1);
    assert_eq!((world.planet, world.scene), (0, Scene::Farm));
    // it is full for good, and flies whenever they like
    assert_eq!((world.cargo, world.full()), (had, false));
    assert!(world.has_flown());
    assert_eq!((world.news, world.farmer.facing), (None, Facing::Down));
    hold(&mut world, Input::NONE, 30);
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Fly));
    assert_eq!(asked(&world), "");
}

/// The launcher's time played: what waits for a press with nothing to do is not, and every page
/// of the farm is.
#[test]
fn only_what_waits_for_a_press_is_no_time_played() {
    let mut world = at("title");
    hold(&mut world, Input::NONE, 30);
    assert_eq!((world.scene, world.in_play(0)), (Scene::Title, false));
    hold(&mut world, A, 1);
    assert_eq!((world.scene, world.in_play(0)), (Scene::Farm, true));
    // the launch runs by itself, and its card waits
    let mut world = at("launch");
    while world.scene == Scene::Launch {
        assert!(world.in_play(0));
        hold(&mut world, Input::NONE, 1);
    }
    assert_eq!((world.scene, world.in_play(0)), (Scene::End, false));
    hold(&mut world, Input::NONE, 100);
    assert!(!world.in_play(0));
    let mut stays = world.clone();
    hold(&mut world, A, 1);
    assert_eq!((world.scene, world.in_play(0)), (Scene::Stars, true));
    let b = Input {
        b: true,
        ..Input::NONE
    };
    hold(&mut stays, b, 1);
    assert_eq!((stays.scene, stays.in_play(0)), (Scene::Farm, true));
    // the flower opens by itself, and then waits
    let mut world = at("bean_open");
    hold(&mut world, Input::NONE, 360);
    assert_eq!((world.scene, world.in_play(0)), (Scene::Flower, true));
    hold(&mut world, Input::NONE, 20);
    assert_eq!((world.scene, world.in_play(0)), (Scene::Flower, false));
    hold(&mut world, A, 1);
    assert_eq!((world.scene, world.in_play(0)), (Scene::Farm, true));
    for (start, scene) in [
        ("orders", Scene::Orders),
        ("weld", Scene::Weld),
        ("talk", Scene::Talk),
        ("shop", Scene::Shop),
        ("notes", Scene::Notes),
        ("stars", Scene::Stars),
        ("bean_page", Scene::Bean),
        ("cave", Scene::Cave),
    ] {
        let world = at(start);
        assert_eq!((world.scene, world.in_play(0)), (scene, true), "{start}");
    }
}

#[test]
fn b_swaps_the_seed() {
    let mut world = at("farm");
    hold(
        &mut world,
        Input {
            b: true,
            ..Input::NONE
        },
        5,
    );
    assert_eq!(world.farmer.seed, Crop::Berry);
}

#[test]
fn a_dry_crop_waits_and_a_wet_one_grows() {
    let mut world = at("farm");
    for (tile, wet) in [(0, 0.0), (1, 20.0)] {
        world.tiles[tile].crop = Some(Crop::Melon);
        world.tiles[tile].wet = wet;
    }
    let seconds = world.tuning.stage as u32 + 1;
    hold(&mut world, Input::NONE, seconds * 60);
    assert_eq!((world.tiles[0].stage, world.tiles[1].stage), (0, 1));
}

#[test]
fn a_ripe_crop_left_alone_seeds_the_tile_beside_it() {
    let mut world = at("farm");
    world.tiles[3].crop = Some(Crop::Berry);
    world.tiles[3].stage = RIPE;
    let seconds = world.tuning.reseed as u32 + 1;
    hold(&mut world, Input::NONE, seconds * 60);
    assert_eq!(world.tiles[4].crop, Some(Crop::Berry));
}

/// One robot alone on the farm, told `order`.
fn lone(kind: Kind, order: Order) -> World {
    let mut world = at("robots");
    world.robots.retain(|r| r.kind == kind);
    world.robots[0].order = order;
    world.robots[0].load = Crops::NONE;
    world.crates = [Crops::NONE; 2];
    world
}

#[test]
fn a_planter_swaps_crops_from_row_to_row() {
    let mut world = lone(Kind::Planter, order(What::Berries, 1, 0, 0, true, false));
    for tile in &mut world.tiles {
        tile.crop = None;
        tile.stage = 0;
    }
    hold(&mut world, Input::NONE, 60 * 60);
    for tile in PLOT..PLOT * 2 {
        let want = if row_of(tile) == 1 {
            Crop::Melon
        } else {
            Crop::Berry
        };
        assert_eq!(world.tiles[tile].crop, Some(want), "tile {tile}");
    }
    assert!(
        world.tiles[..PLOT].iter().all(|t| t.crop.is_none()),
        "it was told the south field"
    );
}

#[test]
fn a_picker_told_to_leaves_some_for_seed() {
    let ripen = |world: &mut World| {
        for tile in &mut world.tiles[..PLOT] {
            tile.crop = Some(Crop::Melon);
            tile.stage = RIPE;
            tile.grown = -1000.0;
        }
    };
    let left = |own: bool| {
        let mut world = lone(Kind::Picker, order(What::Either, 0, 0, 0, own, false));
        ripen(&mut world);
        hold(&mut world, Input::NONE, 60 * 60);
        world.tiles[..PLOT]
            .iter()
            .filter(|t| t.ripe().is_some())
            .count()
    };
    assert_eq!(left(false), 0);
    assert_eq!(left(true), 5);
}

#[test]
fn a_picker_picks_only_what_it_is_told() {
    let mut world = lone(Kind::Picker, order(What::Berries, 0, 0, 1, false, false));
    for (i, tile) in world.tiles[..PLOT].iter_mut().enumerate() {
        tile.crop = Some(if i % 2 == 0 { Crop::Melon } else { Crop::Berry });
        tile.stage = RIPE;
        tile.grown = -1000.0;
    }
    hold(&mut world, Input::NONE, 60 * 60);
    assert!(
        world.tiles[..PLOT]
            .iter()
            .all(|t| t.ripe() == Some(Crop::Melon) || t.crop.is_none())
    );
    assert_eq!(
        world.crates.map(|c| c.of(0)),
        [[0, 0], [0, 9]],
        "the blue crate has them"
    );
}

#[test]
fn a_hauler_waits_for_ten_when_told_to() {
    let carried = |own: bool| {
        let mut world = lone(Kind::Hauler, order(What::Either, 0, 0, 0, own, false));
        world.crates[0] = Crops::pair(world.planet, [4, 3]);
        hold(&mut world, Input::NONE, 60 * 20);
        world.crates[0]
    };
    assert_eq!(carried(false), Crops::NONE);
    assert_eq!(carried(true), Crops::pair(0, [4, 3]));
}

#[test]
fn with_the_wind_it_goes_round_the_planet() {
    let mut world = lone(Kind::Hauler, order(What::Either, 0, 0, 1, false, true));
    world.crates[1] = Crops::pair(world.planet, [90, 90]);
    world.robots[0].pos = world.map().crates[1];
    let mut east = 0.0;
    for _ in 0..60 * 60 {
        let was = world.robots[0].pos;
        hold(&mut world, Input::NONE, 1);
        let step = world.globe().delta(was, world.robots[0].pos).x;
        assert!(step > -3.0, "it flew west");
        east += step;
    }
    assert!(east > W * 1.5, "only {east} pixels east");
}

#[test]
fn a_robot_goes_on_to_its_next_field_and_the_first_comes_first() {
    let then = |then| Order {
        then: Some(then),
        ..order(What::Either, 0, 0, 0, false, false)
    };
    let dry = |world: &mut World| {
        for tile in &mut world.tiles {
            tile.clear();
            tile.wet = 0.0;
        }
        for i in [0, 1, PLOT, PLOT + 1] {
            world.tiles[i].plant(Crop::Melon);
        }
    };
    let watered = |next: Then| {
        let mut world = lone(Kind::Waterer, then(next));
        dry(&mut world);
        world.robots[0].can = 9;
        // it stands by the second field, and still sees to the first before it
        world.robots[0].pos = world.map().tile_at(PLOT) + vec2(0.0, 30.0);
        let events = hold(&mut world, Input::NONE, 60 * 14);
        let mut fields = Vec::new();
        for event in &events {
            if let Event::Watered { y, .. } = event {
                fields.push(u8::from(*y > 12.0 * T));
            }
        }
        fields
    };
    assert_eq!(watered(Then::Rest), [0, 0]);
    assert_eq!(watered(Then::Go(1)), [0, 0, 1, 1]);
}

#[test]
fn a_waterer_with_two_fields_shares_its_water() {
    let mut world = lone(
        Kind::Waterer,
        Order {
            then: Some(Then::Go(1)),
            ..order(What::Either, 0, 0, 0, false, false)
        },
    );
    let mut fields = [0, 0];
    for _ in 0..60 * 90 {
        // more than one robot can keep wet
        for tile in &mut world.tiles[..PLOT * 2] {
            tile.plant(Crop::Melon);
            tile.stage = 1;
        }
        for event in hold(&mut world, Input::NONE, 1) {
            if let Event::Watered { y, .. } = event {
                fields[usize::from(y > 12.0 * T)] += 1;
            }
        }
    }
    let [north, south] = fields;
    assert!(north >= south && south * 2 > north, "{fields:?}");
}

#[test]
fn no_vine_is_left_for_seed_it_never_drops() {
    let left = |start: &str| {
        let mut world = at(start);
        let crop = world.pair()[0];
        world.robots.retain(|r| r.kind == Kind::Picker);
        world.robots[0].order = order(What::Either, 0, 0, 0, true, false);
        world.robots[0].ordered = true;
        for tile in &mut world.tiles {
            tile.clear();
        }
        world.tiles[1].plant(crop);
        world.tiles[1].stage = RIPE;
        let events = hold(&mut world, Input::NONE, 60 * 12);
        !events.iter().any(|e| matches!(e, Event::Picked { .. }))
    };
    assert!(left("robots"));
    assert!(!left("meadow"));
}

#[test]
fn the_tractor_is_taught_again_where_it_is_cracked_again() {
    let mut world = at("robots");
    world.robots.iter_mut().for_each(|r| r.ordered = true);
    // welded, and only begun on the long row
    world.tractor.welds = 1;
    world.round = 0;
    for tile in &mut world.tiles[PLOT * 2 + 3..] {
        tile.clear();
        tile.tilled = false;
    }
    hold(&mut world, Input::NONE, 2);
    let step = |w: &World| {
        w.lessons
            .taken
            .iter()
            .find(|t| t.lesson == "tractor")
            .map(|t| t.step)
    };
    assert_eq!(step(&world), Some(2));
    fly(&mut world, 1);
    hold(&mut world, Input::NONE, 1);
    assert!(step(&world).unwrap_or(0) == 0);
}

#[test]
fn the_time_to_fill_the_rocket_stops_when_it_is_full() {
    let mut world = at("robots");
    world.robots.clear();
    let goal = world.goal();
    world.cargo = Crops::pair(world.planet, [goal, goal - 1]);
    (world.by_hand, world.by_robots) = (0, goal * 2 - 1);
    world.farmer.pos = HOPPER + vec2(20.0, 24.0);
    world.farmer.basket = Crops::pair(world.planet, [0, 1]);
    let events = hold(&mut world, A, 1);
    assert!(events.contains(&Event::Full));
    let filled = world.filled;
    assert!(filled > 0);
    hold(&mut world, Input::NONE, 300);
    let loaded = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert_eq!((world.filled, loaded.filled), (filled, filled));
    assert!(world.steps > filled + 200);
}

#[test]
fn robots_loaded_in_the_doorway_still_walk_out_of_it() {
    let mut world = at("end");
    fly(&mut world, 1);
    let mut loaded = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    hold(&mut loaded, Input::NONE, 90);
    hold(&mut world, Input::NONE, 90);
    for (a, b) in loaded.robots.iter().zip(&world.robots) {
        assert!((a.pos - b.pos).length() < 1.0, "{:?} {:?}", a.pos, b.pos);
        assert!((a.pos - DOOR).length() > 40.0);
    }
}

#[test]
fn a_hauler_told_to_empties_both_crates() {
    let left = |then: Option<Then>| {
        let mut world = lone(
            Kind::Hauler,
            Order {
                then,
                ..order(What::Either, 0, 0, 0, false, false)
            },
        );
        world.crates = [[3, 2], [4, 4]].map(|n| Crops::pair(world.planet, n));
        hold(&mut world, Input::NONE, 60 * 40);
        world.crates
    };
    assert_eq!(left(None).map(|c| c.of(0)), [[0, 0], [4, 4]]);
    assert_eq!(left(Some(Then::Rest)).map(|c| c.of(0)), [[0, 0], [4, 4]]);
    assert_eq!(left(Some(Then::Go(1))).map(|c| c.of(0)), [[0, 0], [0, 0]]);
}

#[test]
fn the_robots_learn_the_word_once() {
    let mut world = at("robots");
    assert!(world.robots.iter().all(|r| r.order.then.is_none()));
    // back from another planet
    world.flown = 0b10;
    world.cargo = Crops::pair(world.planet, [world.tuning.then_at[1] - 1, 0]);
    (world.by_hand, world.by_robots) = (world.cargo.of(world.planet)[0], 0);
    world.farmer.pos = HOPPER + vec2(20.0, 24.0);
    world.farmer.basket = Crops::pair(world.planet, [1, 0]);
    let events = hold(&mut world, A, 60 * 5);
    let learned = events.iter().filter(|e| **e == Event::Learned).count();
    assert_eq!(learned, 1);
    assert!(
        world
            .robots
            .iter()
            .all(|r| r.order.then == Some(Then::Rest))
    );
    // one is told where to go on, and the lesson is over
    assert_eq!(asked(&world), "then_order");
    world.robots[0].order.then = Some(Then::Go(1));
    hold(&mut world, Input::NONE, 1);
    assert_ne!(asked(&world), "then_order");
}

#[test]
fn a_worn_robot_is_slow_and_oil_mends_it() {
    let far = |wear: f32| {
        let mut world = lone(Kind::Waterer, order(What::Either, 0, 1, 0, false, false));
        world.robots[0].wear = wear;
        world.robots[0].can = 0;
        let from = world.robots[0].pos;
        hold(&mut world, Input::NONE, 60);
        world.globe().distance(from, world.robots[0].pos)
    };
    assert!(
        far(1.0) > 20.0 && far(1.0) < far(0.0) * 0.7,
        "{} {}",
        far(1.0),
        far(0.0)
    );
    let mut world = at("robots");
    world.robots[3].wear = 1.0;
    world.farmer.pos = vec2(20.0 * T, 11.0 * T);
    world.robots[3].pos = world.farmer.pos + vec2(20.0, 0.0);
    world.robots[3].ordered = false;
    hold(&mut world, A, 1);
    assert!(world.robots[3].wear < 0.1);
}

#[test]
fn the_furrow_runs_round_and_meets_its_start() {
    let mut world = at("tractor");
    let events = hold(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
        60 * 12,
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Plowed { .. }))
            .count(),
        world.map().ring()
    );
    assert_eq!(events.iter().filter(|e| **e == Event::Round).count(), 1);
}

#[test]
fn a_poor_weld_cracks_on_the_way() {
    let mut world = at("tractor");
    world.tractor.strength = 7;
    let events = hold(
        &mut world,
        Input {
            right: true,
            ..Input::NONE
        },
        60 * 12,
    );
    assert!(events.iter().any(|e| matches!(e, Event::Cracked { .. })));
    assert_eq!(
        world.tiles[PLOT * 2..].iter().filter(|t| t.tilled).count(),
        7
    );
    assert!(world.tractor.broken() && !world.farmer.driving);
}

#[test]
fn the_weld_can_be_done_with_the_mouse_or_the_keys() {
    let mut mouse = at("weld");
    let mut keys = at("weld");
    for _ in 0..60 * 40 {
        let input = weld(&mouse);
        hold(&mut mouse, input, 1);
        let input = match &keys.weld {
            Some(k) if k.done == 0 => {
                // toward the next spot that lacks metal
                let spot = (0..=SEAM).find(|&i| k.metal[i] < 1.0).unwrap_or(SEAM);
                let e = k.points[spot] - k.torch;
                let on = k.torch.distance(k.points[spot]) < 30.0 || k.metal[0] > 0.5;
                Input {
                    a: on,
                    right: e.x > 3.0,
                    left: e.x < -3.0,
                    down: e.y > 3.0,
                    up: e.y < -3.0,
                    ..Input::NONE
                }
            }
            _ => Input::NONE,
        };
        hold(&mut keys, input, 1);
    }
    for (name, world) in [("mouse", mouse), ("keys", keys)] {
        assert!(
            world.weld.is_none() && world.tractor.strength > 24,
            "{name}: it holds {}",
            world.tractor.strength
        );
    }
}

#[test]
fn a_click_on_a_blank_turns_it() {
    let mut world = at("orders");
    hold(&mut world, Input::NONE, 10);
    // the first blank of the waterer's sentence stands about here
    let over = Input {
        pointer: Some((420, 170)),
        ..Input::NONE
    };
    hold(&mut world, over, 2);
    hold(
        &mut world,
        Input {
            mouse_left: true,
            ..over
        },
        2,
    );
    assert_eq!(
        (world.scene, world.robots[0].order.field),
        (Scene::Orders, 1)
    );
}

#[test]
fn a_square_planet_plays_too() {
    let mut world = World::new(
        1,
        Tuning {
            start: "robots".into(),
            wrap: Wrap::Square,
            ..Tuning::default()
        },
    );
    hold(
        &mut world,
        Input {
            up: true,
            ..Input::NONE
        },
        60 * 20,
    );
}

#[test]
fn a_run_is_the_same_every_time() {
    let script = Script::parse_inline(
        "a:1 wait:20 left+a:60 down+a:60 left+a:120 up+a:60 right:200 start:1 wait:20 b:1 wait:200",
    )
    .unwrap();
    for start in ["title", "robots"] {
        let run = Run::<World>::new(
            1,
            Tuning {
                start: start.into(),
                ..Tuning::default()
            },
            script.clone(),
        );
        check_determinism(&run).unwrap();
        check_restore(&run).unwrap();
    }
}

#[test]
fn the_asset_list_holds_every_file() {
    let mut files: Vec<String> = std::fs::read_dir("assets")
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    files.sort();
    let listed: Vec<String> = World::ASSETS.iter().map(|a| a.name.to_string()).collect();
    assert_eq!(files, listed);
}
