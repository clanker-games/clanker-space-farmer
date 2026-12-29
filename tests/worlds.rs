//! Flying between the planets: what stands on a farm that is left stays as it was, the robots who
//! were not told to stay and the tools come along, and an old save loads on any of them. How a
//! farm goes on with nobody there is in `afar.rs`.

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
const B: Input = Input {
    b: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};
const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

/// The star map is open, on a farm whose rocket has flown before.
fn map_open(world: &mut World) {
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    world.farmer.driving = false;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Fly));
    press(world, A);
    assert_eq!(world.scene, Scene::Stars);
    hold(world, Input::NONE, 14);
}

/// All there is on a farm. Seconds are left out: one or two steps go by between the landing and
/// the look at it.
fn farm(w: &World) -> String {
    let look = |all: &[Placed]| -> Vec<_> {
        all.iter()
            .map(|p| (p.piece, p.cell, p.turn, p.paint, p.on))
            .collect()
    };
    let tiles: Vec<_> = w
        .tiles
        .iter()
        .map(|t| (t.crop, t.stage, t.picks, t.tilled, t.quirks))
        .collect();
    let rigs: Vec<_> = (0..3)
        .flat_map(|f| w.mine.rigs(f).iter().map(|r| r.bolts))
        .collect();
    format!(
        "{tiles:?}\n{:?} {:?}\n{:?} {}\n{:?}\n{:?} {} {}\n{} {rigs:?} {}",
        w.crates,
        w.cargo,
        (w.tractor.strength, w.tractor.welds),
        w.round > 0,
        look(&w.decor.placed),
        look(&w.home.placed),
        w.home.paper,
        w.home.boards,
        w.mine.cleared,
        w.strollers.len(),
    )
}

#[test]
fn every_new_start_of_the_planets_steps_and_draws() {
    for start in [
        "main",
        "main_road",
        "main_town",
        "main_night",
        "mark:0",
        "mark:1",
        "mark:2",
        "mark:3",
        "mark:4",
        "mark:6",
        "home:0",
        "home:1",
        "home:2",
        "main_street",
        "main_stall",
        "main_stars",
        "arrive",
        "stars",
        "home",
        "home_decorate",
    ] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 90);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
    }
}

/// Away for a good while, on both of the other planets, with every robot along: crops grew and
/// dropped their seeds, and all else is as it was left.
#[test]
fn what_stands_on_a_farm_that_is_left_stays() {
    let all: Vec<_> = [
        "garden",
        "crew",
        "fetch",
        "quirks",
        "bell_deep",
        "moss_deep",
    ]
    .map(|start| {
        std::thread::spawn(move || {
            let mut world = at(start);
            let home = world.planet;
            let [near, far] = [1, 2].map(|k| (home + k) % PLANETS as u32);
            hold(&mut world, Input::NONE, 60 * 5);
            fly(&mut world, near);
            fly(&mut world, home);
            hold(&mut world, Input::NONE, 60 * 20);
            // nothing on its way: what a robot carries goes into a crate for the flight
            for r in &mut world.robots {
                (r.load, r.odds) = (Crops::NONE, Odds::default());
            }
            map_open(&mut world);
            for r in &mut world.robots {
                (r.load, r.odds) = (Crops::NONE, Odds::default());
            }
            let was = farm(&world);
            let grew = world.tiles.iter().filter(|t| t.crop.is_some()).count();
            let walks = world.tiles.iter().any(|t| t.quirks.has(Quirk::Strolling));
            fly(&mut world, far);
            hold(&mut world, Input::NONE, 60 * 60);
            fly(&mut world, near);
            hold(&mut world, Input::NONE, 60 * 60);
            fly(&mut world, home);
            let is = farm(&world);
            // the tiles come first, and then the crates, where a crop that strolls may be by now
            let from = if walks { 2 } else { 1 };
            for (a, b) in was.lines().zip(is.lines()).skip(from) {
                assert_eq!(a, b, "{start}");
            }
            if !walks {
                let grows = world.tiles.iter().filter(|t| t.crop.is_some()).count();
                assert!(grows >= grew, "{start}: {grew} crops, then {grows}");
            }
        })
    })
    .into_iter()
    .collect();
    all.into_iter().for_each(|t| t.join().unwrap());
}

/// Robots that went to fetch ore again and again are called out for a flight, all of them come
/// along, and they go on with it as soon as the farmer is back.
#[test]
fn a_crew_that_fetches_goes_on_after_a_flight() {
    let mut world = at("fetch");
    world.crew.plan.errand = Errand::Fetch;
    world.crew.plan.again = true;
    let (robots, crew) = (world.robots.len(), world.crew.who);
    let seats = crew.iter().flatten().count();
    assert!(world.rings(&mut Vec::new()));
    // in the cave, and on the way there
    hold(&mut world, Input::NONE, 60 * 14);
    assert!(world.crew.out.is_some());
    fly(&mut world, 2);
    assert!(world.crew.out.is_none(), "nothing is set up here");
    assert_eq!(world.robots.len(), robots);
    assert_eq!(world.crew.who.iter().flatten().count(), seats);
    assert!(world.robots.iter().all(|r| r.trip.is_none()));
    let ore = world.mine.ore;
    hold(&mut world, Input::NONE, 60 * 60);
    assert!(world.crew.out.is_none());
    assert_eq!(world.mine.ore, ore);
    fly(&mut world, 0);
    let trips = world.crew.trips;
    assert!(world.crew.out.is_some(), "they stay at home");
    for _ in 0..60 * 60 * 6 {
        hold(&mut world, Input::NONE, 1);
        if world.crew.trips > trips && world.mine.ore != ore {
            break;
        }
    }
    let got: u32 = world.mine.ore.iter().sum();
    assert!(got > ore.iter().sum(), "{ore:?}, then {:?}", world.mine.ore);
    // on Cushion they have a cave and a bell of its own, and nothing is cleared there yet
    fly(&mut world, 1);
    assert!(!world.mine.cleared && world.mouth().is_some());
    world.farmer.pos = world.bell_front().unwrap();
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Ring));
}

/// A crew sent to clear a floor breaks off for a flight, and can be sent again.
#[test]
fn a_crew_that_fights_is_called_out_and_can_go_again() {
    let mut world = at("bell");
    assert!(world.rings(&mut Vec::new()));
    hold(&mut world, Input::NONE, 60 * 22);
    let robots = world.robots.len();
    fly(&mut world, 2);
    assert!(world.crew.out.is_none());
    fly(&mut world, 0);
    assert_eq!(world.robots.len(), robots);
    assert!(world.crew.out.is_none());
    assert!(world.rings(&mut Vec::new()));
}

/// What the ore did for the robots goes where they go, and the extractors stay.
#[test]
fn what_the_ore_did_comes_along() {
    let mut world = at("fetch");
    world.mine.ore = [40, 200, 3, 5];
    let steps = |w: &World| [Ore::Shard, Ore::Ember, Ore::Curl].map(|ore| w.boon_step(ore));
    let had = steps(&world);
    assert!(had.iter().any(|&n| n > 0));
    fly(&mut world, 2);
    assert_eq!(steps(&world), had);
}

/// Each robot does on each planet what it was told there.
#[test]
fn robots_know_what_they_were_told_where() {
    let mut world = at("robots");
    // what they do when there is nothing to do they learn by the way
    let told = |w: &World| -> Vec<Order> {
        let all = w.robots.iter();
        all.map(|r| Order {
            then: None,
            ..r.order
        })
        .collect()
    };
    let before = told(&world);
    fly(&mut world, 1);
    assert!(world.robots.iter().all(|r| !r.ordered), "they ask first");
    for r in &mut world.robots {
        r.order.field = 1;
        r.ordered = true;
    }
    fly(&mut world, 0);
    assert_eq!(told(&world), before);
    assert!(world.robots.iter().all(|r| r.ordered));
    // and a save knows it too
    world = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    fly(&mut world, 1);
    assert!(world.robots.iter().all(|r| r.ordered && r.order.field == 1));
}

/// The load comes out of one store and goes into the other, and never holds more than the
/// rocket does.
#[test]
fn a_load_goes_from_store_to_store() {
    let mut world = at("robots");
    fly(&mut world, 2);
    fly(&mut world, 0);
    world.store = [90, 33, 0, 0, 0, 0, 0, 0, 0, 0];
    // no planet is waiting to be picked
    world.opened = 0b1_1110;
    map_open(&mut world);
    let load = world.stars.as_ref().unwrap().load;
    assert_eq!(load.iter().sum::<u32>(), world.hold());
    // fewer melons, then more berries, and no more than there is room for
    press(&mut world, DOWN);
    for _ in 0..3 {
        press(&mut world, LEFT);
    }
    press(&mut world, DOWN);
    for _ in 0..12 {
        press(&mut world, RIGHT);
    }
    let s = world.stars.clone().unwrap();
    let had = [Crop::Melon, Crop::Berry].map(|c| world.left(s.to).map_or(0, |l| l.stored(c)));
    assert_eq!(s.load[0], load[0] - 15);
    assert!(s.load.iter().sum::<u32>() <= world.hold());
    assert!(s.load[1] > load[1]);
    hold(&mut world, A, 1);
    hold(&mut world, Input::NONE, CROSSING + LANDING + 4);
    assert_eq!((world.planet, world.landing), (s.to, 0));
    assert_eq!(world.stored(Crop::Melon), had[0] + s.load[0]);
    assert_eq!(world.stored(Crop::Berry), had[1] + s.load[1]);
    let left = world.left(0).unwrap();
    assert_eq!(left.stored(Crop::Melon), 90 - s.load[0]);
    assert_eq!(left.stored(Crop::Berry), 33 - s.load[1]);
}

/// Whoever only looks at the map goes nowhere, and nothing is changed by it.
#[test]
fn a_look_at_the_map_changes_nothing() {
    let mut world = at("robots");
    fly(&mut world, 1);
    fly(&mut world, 0);
    hold(&mut world, Input::NONE, 60);
    world.farmer.basket = Crops::pair(world.planet, [0, 0]);
    map_open(&mut world);
    let (was, store) = (farm(&world), world.store);
    hold(&mut world, B, 1);
    assert_eq!((world.scene, world.planet), (Scene::Farm, 0));
    assert_eq!((farm(&world), world.store), (was, store));
}

/// Four homes, each with its own paper and its own things in it, and a save knows them all.
#[test]
fn every_home_keeps_what_was_put_there() {
    let mut world = at("robots");
    for planet in [0, 1, 2, 3] {
        if world.planet != planet {
            fly(&mut world, planet);
        }
        for piece in [Piece::Gramophone, Piece::Checkers] {
            world.decor.store[piece as usize] += 1;
            world.decor.got[piece as usize] += 1;
        }
        world.home.paper = planet as u8 + 1;
        world.home.boards = 3 - planet as u8;
        let door = world.map().houses.iter().find(|h| h.0 == House::Home);
        world.farmer.pos = doorstep(House::Home, door.unwrap().1) + vec2(0.0, 30.0);
        for v in &mut world.town.folk {
            v.place = Where::Home;
        }
        hold(
            &mut world,
            Input {
                up: true,
                ..Input::NONE
            },
            20,
        );
        assert_eq!(world.chore(), Ok(Chore::GoIn(House::Home)));
        press(&mut world, A);
        hold(&mut world, Input::NONE, 30);
        for (piece, x) in [(Piece::Gramophone, 300.0), (Piece::Checkers, 400.0)] {
            let at = vec2(x + planet as f32 * 24.0, 320.0);
            let cell = cell_for(INDOORS, piece, 0, at);
            world.put(piece, 0, 0, cell, &mut Vec::new()).unwrap();
        }
        assert!(world.decor.placed.is_empty(), "it stands outside");
        press(&mut world, B);
        hold(&mut world, Input::NONE, 30);
        assert_eq!(world.scene, Scene::Farm);
    }
    world = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    for planet in [1, 0, 3, 2] {
        fly(&mut world, planet);
        assert_eq!(
            (world.home.paper, world.home.boards),
            (planet as u8 + 1, 3 - planet as u8)
        );
        let at = |piece: Piece| {
            let p = world.home.placed.iter().find(|p| p.piece == piece);
            p.map(|p| p.cell)
        };
        let want = vec2(300.0 + planet as f32 * 24.0, 320.0);
        assert_eq!(
            at(Piece::Gramophone),
            Some(cell_for(INDOORS, Piece::Gramophone, 0, want))
        );
        assert!(at(Piece::Checkers).is_some());
    }
}

/// Saves as the game wrote them when there were two planets of one size and only one way to
/// fly, or three planets: the farm, the town, the friends, the robots and what stands about
/// are all still there, and the way is open to wherever it was not.
#[test]
fn a_save_from_fewer_planets_loads() {
    for (name, text) in OLD {
        let mut world = World::load(1, Tuning::default(), &saved(text)).unwrap();
        world.check_invariants().unwrap();
        let old: std::collections::BTreeMap<String, Save> = saved(text).read().unwrap();
        let cargo: [u32; 2] = old["cargo"].read().unwrap();
        assert_eq!(world.cargo.of(world.planet), cargo, "{name}");
        // what lies in the rocket can be sent on
        if let Some(store) = old.get("store") {
            let store: Vec<u32> = store.read().unwrap();
            assert_eq!(world.store[..store.len()], store, "{name}");
        } else {
            for crop in world.pair() {
                assert!(world.stored(crop) <= cargo[crop.index()], "{name}");
            }
        }
        let robots: Vec<Save> = old["robots"].read().unwrap();
        assert_eq!(world.robots.len(), robots.len(), "{name}");
        let tiles: Vec<std::collections::BTreeMap<String, Save>> = old["tiles"].read().unwrap();
        let grew = tiles.iter().filter(|t| t["crop"].json() != "null").count();
        let grows = world.tiles.iter().filter(|t| t.crop.is_some()).count();
        assert_eq!(grows, grew, "{name}");
        let town: std::collections::BTreeMap<String, Save> = old["town"].read().unwrap();
        let cogs: u32 = town["cogs"].read().unwrap();
        assert_eq!(world.town.cogs, cogs, "{name}");
        // and it can be played on, on any planet
        hold(&mut world, Input::NONE, 60 * 20);
        let here = world.planet;
        assert!(here == 0 || world.has_flown() || world.flown != 0, "{name}");
        for k in 1..=WILD as u32 {
            fly(&mut world, (here + k) % WILD as u32);
            hold(&mut world, Input::NONE, 60 * 4);
        }
        assert_eq!(world.planet, here);
        let back = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
        assert_eq!(back.save().unwrap(), world.save().unwrap(), "{name}");
    }
}

fn saved(text: &str) -> Save {
    serde_json::from_str(text).unwrap()
}

const OLD: &[(&str, &str)] = &[
    ("town", include_str!("saves/town.json")),
    ("yours", include_str!("saves/yours.json")),
    ("fetch", include_str!("saves/fetch.json")),
    ("moss_deep", include_str!("saves/moss_deep.json")),
    ("moss_quirks", include_str!("saves/moss_quirks.json")),
    // when there were three planets and six crops, with pups on their routes
    ("three_pups", include_str!("saves/three_pups.json")),
    ("three_main", include_str!("saves/three_main.json")),
    ("three_farm", include_str!("saves/three_farm.json")),
];

/// Any buttons at all, on the star map, at home and everywhere the rocket goes.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    for (seed, start) in [
        "stars",
        "home",
        "home_decorate",
        "main",
        "main_town",
        "arrive",
    ]
    .into_iter()
    .enumerate()
    {
        let mut world = at(start);
        let mut rng = Rng::new(seed as u64 + 11);
        let mut input = Input::NONE;
        let mut flights = 0;
        for i in 0..60 * 60 {
            if rng.chance(0.2) {
                input = Input {
                    a: rng.chance(0.5),
                    b: rng.chance(0.12),
                    up: rng.chance(0.3),
                    down: rng.chance(0.3),
                    left: rng.chance(0.3),
                    right: rng.chance(0.3),
                    start: rng.chance(0.03),
                    mouse_left: rng.chance(0.1),
                    pointer: rng
                        .chance(0.5)
                        .then(|| ((rng.f32() * 1280.0) as i32, (rng.f32() * 720.0) as i32)),
                    ..Input::NONE
                };
            }
            if i % 900 == 0 && world.scene == Scene::Farm && !world.farmer.driving {
                world.farmer.pos = DOOR + vec2(0.0, 20.0);
            }
            let was = world.planet;
            world.step(&input, &mut Vec::new());
            world.check_invariants().unwrap();
            flights += u32::from(world.planet != was);
            if i % 30 == 0 {
                world.draw(&mut DrawList::default());
            }
        }
        println!("{start}: {flights} flights");
    }
}

/// Seconds the farmer, or the tractor under them, takes along these places.
fn along(world: &mut World, way: &[Vec2]) -> f32 {
    let mut steps = 0;
    for &to in way {
        while let Some(input) = Bot::toward(world, to, 24.0) {
            hold(world, input, 1);
            steps += 1;
            assert!(steps < 60 * 60, "never at {to:?}");
        }
    }
    steps as f32 / 60.0
}

/// How far it is round each planet, and to town: farther each time, and quick by tractor.
#[test]
fn each_planet_is_a_longer_way_round() {
    let mut laps = Vec::new();
    for planet in 0..WILD as u32 {
        let mut world = at("robots");
        if planet > 0 {
            fly(&mut world, planet);
        }
        // along a row with nothing in it
        let blocks = world.map().blocks();
        let globe = world.globe();
        let clear = |y: f32| {
            blocks
                .iter()
                .all(|&(at, r)| globe.delta(vec2(at.x, y), at).y.abs() > r.y + 4.0)
        };
        let rows = (0..globe.h as u32 / 4).map(|i| i as f32 * 4.0);
        let y = rows.into_iter().find(|&y| clear(y)).unwrap_or(RING_Y);
        world.farmer.pos = vec2(10.0, y);
        let mut far = 0.0;
        let mut steps = 0;
        while far < globe.w {
            let was = world.farmer.pos;
            hold(&mut world, RIGHT, 1);
            far += globe.delta(was, world.farmer.pos).x;
            steps += 1;
        }
        laps.push(steps as f32 / 60.0);
        println!("{}: {} s round", planet_name(planet), laps[planet as usize]);
    }
    assert!((8.0..9.0).contains(&laps[0]), "{laps:?}");
    // the dry one is larger than the mossy one, and no main planet
    assert!(laps[1] < laps[3] && laps[3] < laps[2], "{laps:?}");
    assert!(
        laps[1] > laps[0] * 1.4 && laps[2] > laps[0] * 2.4,
        "{laps:?}"
    );
    // from the rocket to town, on foot and on the tractor
    let mut world = at("main");
    let road = world.map().roads[0];
    world.farmer.pos = DOOR + vec2(30.0, 40.0);
    let walk = along(&mut world, road);
    let mut world = at("main");
    world.tractor.pos = road[1];
    world.farmer.driving = true;
    let ride = along(&mut world, &road[1..]);
    println!("to town {walk} s on foot, {ride} s by tractor");
    assert!(
        (8.0..14.0).contains(&walk) && ride < walk * 0.75,
        "{walk} {ride}"
    );
}

/// Two hang on a limestalk, which drinks for two, and a cloudberry grows by night.
#[test]
fn the_crops_of_the_main_planet_have_ways_of_their_own() {
    let bare = |crop: Crop, night: bool| {
        let mut world = at("main");
        world.robots.clear();
        world.farmer.pos = world.square();
        for tile in &mut world.tiles {
            tile.clear();
        }
        world.tiles[0].plant(crop);
        world.tiles[0].wet = 40.0;
        world.town.life.time = if night { 0.9 } else { 0.1 } * world.tuning.day;
        hold(&mut world, Input::NONE, 60 * 4);
        (
            40.0 - world.tiles[0].wet,
            world.tiles[0].stage as f32 * 100.0 + world.tiles[0].grown,
        )
    };
    let (stalk, cloud) = (bare(Crop::Stalk, false), bare(Crop::Cloud, false));
    assert!(
        (stalk.0 / cloud.0 - 2.0).abs() < 0.05,
        "{} and {}",
        stalk.0,
        cloud.0
    );
    let mut world = at("main");
    let stage = |w: &World, crop| w.stage_for(crop, Quirks::default());
    world.town.life.time = 0.1 * world.tuning.day;
    let day = (stage(&world, Crop::Cloud), stage(&world, Crop::Stalk));
    world.town.life.time = 0.95 * world.tuning.day;
    assert_eq!(world.part(), Part::Night);
    let night = (stage(&world, Crop::Cloud), stage(&world, Crop::Stalk));
    assert_eq!((day.0 / 2.0, day.1), night);
    // two of them in the basket for one plant
    world.robots.clear();
    for tile in &mut world.tiles {
        tile.clear();
    }
    world.tiles[0].plant(Crop::Stalk);
    world.tiles[0].stage = RIPE;
    world.farmer.basket = Crops::pair(world.planet, [0, 0]);
    world.farmer.pos = world.map().tile_at(0) + vec2(0.0, 6.0);
    world.farmer.busy = 0.0;
    hold(&mut world, Input::NONE, 1);
    press(&mut world, A);
    assert_eq!(world.farmer.basket.of(world.planet), [2, 0]);
}

/// The market pays for what was flown in, out of the store by the rocket.
#[test]
fn the_market_longs_for_what_does_not_grow_there() {
    let mut world = at("main_stall");
    let crop = world.longed_for();
    assert!(crop.planet() != 2);
    world.store = [0; CROPS];
    let row = world.deals().iter().position(|&d| d == Deal::Far).unwrap();
    hold(&mut world, Input::NONE, 10);
    for _ in 0..row {
        press(&mut world, DOWN);
    }
    let cogs = world.town.cogs;
    assert!(press(&mut world, A).contains(&Event::Refused));
    world.store[crop as usize] = 6;
    let deal = Deal::Far;
    assert!(press(&mut world, A).contains(&Event::Traded { deal }));
    assert_eq!((world.store[crop as usize], world.town.cogs), (2, cogs + 8));
}

/// Off the farm on the tractor, down the road past the windmill and the lake, and in at the pie
/// shop, with the buttons alone. RECORD=file writes them as a script, for `sim run --script`.
#[test]
fn a_ride_to_town() {
    let mut world = at("main");
    let mut taken = Vec::new();
    let mut go = |world: &mut World, input: Input| {
        world.step(&input, &mut Vec::new());
        world.check_invariants().unwrap();
        taken.push(input);
    };
    for _ in 0..40 {
        go(&mut world, Input::NONE);
    }
    let seat = world.tractor.pos + vec2(-10.0, 30.0);
    let road = world.map().roads[0];
    let door = world.map().houses.iter().find(|h| h.0 == House::Pies);
    let door = doorstep(House::Pies, door.unwrap().1);
    let far = |w: &World| w.globe().distance(w.farmer.pos, w.map().roads[0][9]);
    let from = far(&world);
    for (way, then) in [
        (vec![seat], A),
        (road[1..].to_vec(), A),
        (vec![door + vec2(0.0, 60.0), door + vec2(0.0, 18.0)], A),
    ] {
        for at in way {
            let mut steps = 0;
            while let Some(input) = Bot::toward(&world, at, 12.0) {
                go(&mut world, input);
                steps += 1;
                assert!(steps < 60 * 30, "never at {at:?}");
            }
        }
        for _ in 0..6 {
            go(&mut world, Input::NONE);
        }
        go(&mut world, then);
        for _ in 0..24 {
            go(&mut world, Input::NONE);
        }
    }
    assert!(from > 1500.0, "{from}");
    assert_eq!(world.scene, Scene::Inside);
    assert_eq!(world.inside.as_ref().unwrap().room().house, House::Pies);
    for _ in 0..70 {
        go(&mut world, Input::NONE);
    }
    if let Ok(file) = std::env::var("RECORD") {
        std::fs::write(file, script(&taken)).unwrap();
    }
}
