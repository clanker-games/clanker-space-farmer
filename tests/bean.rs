//! The skybean: what it wants of all five farms, who carries that to it, the hoops, the presents,
//! and the flower. No crop is ever lost on the way, and nobody has to have any part in it.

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

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

fn again(w: &World) -> World {
    World::load(1, Tuning::default(), &w.save().unwrap()).unwrap()
}

/// Bare fields everywhere, and only robots that carry: no crop is added or eaten.
fn idle(start: &str) -> World {
    let mut world = at(start);
    for tile in &mut world.tiles {
        tile.clear();
    }
    for left in &mut world.away {
        for tile in &mut left.tiles {
            tile.clear();
        }
        left.robots.clear();
    }
    world.crates = [Crops::NONE; 2];
    world.robots.retain(|r| r.kind == Kind::Hauler);
    world.strollers.clear();
    world
}

/// Every crop there is, by its kind: in the stores, in the pups, and what the bean has had.
fn all(w: &World) -> [u32; CROPS] {
    Crop::ALL.map(|c| {
        let stores = (0..PLANETS as u32).map(|p| w.stored_on(p, c));
        let pups = w.pups.iter().map(|p| p.load[c as usize]);
        stores.chain(pups).sum::<u32>() + w.bean.given[c as usize]
    })
}

/// As much of everything as the growth under way lacks lies in the store, and what the neighbors
/// ask for besides.
fn stock(w: &mut World) {
    let lacks = w.bean_lacks();
    for (n, lacks) in w.store.iter_mut().zip(lacks) {
        *n += lacks + 60;
    }
}

/// The farmer fills it and welds its hoop, by buttons alone.
fn grows(w: &mut World) -> Vec<Event> {
    let was = w.bean.grown;
    stock(w);
    w.farmer.pos = w.bean_at().unwrap() + vec2(-46.0, 34.0);
    let mut events = Vec::new();
    for i in 0..60 * 60 {
        let input = match w.scene {
            Scene::Weld => weld(w),
            _ => Input {
                a: i % 20 == 0,
                ..Input::NONE
            },
        };
        events.extend(hold(w, input, 1));
        if w.bean.grown > was && w.scene == Scene::Farm {
            events.extend(hold(w, Input::NONE, 60 * 4));
            return events;
        }
    }
    panic!("it never grew: {:?} in {:?}", w.bean, w.scene);
}

fn grew(events: &[Event]) -> Vec<u32> {
    let n = events.iter().filter_map(|e| match e {
        Event::BeanGrew { n } => Some(*n),
        _ => None,
    });
    n.collect()
}

#[test]
fn every_start_of_the_bean_steps_and_draws() {
    for start in [
        "bean_first",
        "bean",
        "bean_page",
        "bean_page_last",
        "bean_weld",
        "bean_last",
        "bean_open",
        "bean_farm",
        "bean_stars",
        "sheet:bean",
    ] {
        let mut world = at(start);
        for _ in 0..20 {
            hold(&mut world, Input::NONE, 30);
            let mut list = DrawList::default();
            world.draw(&mut list);
            assert!(!list.is_empty(), "{start} draws nothing");
        }
    }
}

/// The parcel is for whoever has stood on all five planets, and it lies there until it is planted.
#[test]
fn the_parcel_comes_once_every_planet_is_known() {
    let mut world = at("main");
    hold(&mut world, Input::NONE, 60 * 5);
    assert!(!world.bean.came, "one planet is still to be seen");
    assert!(world.keeper().is_none());
    let mut world = at("bean_first");
    let events = hold(&mut world, Input::NONE, 60 * 20);
    let came = events.iter().filter(|e| matches!(e, Event::BeanCame));
    assert_eq!(came.count(), 1);
    assert!(world.bean.came && !world.bean.planted);
    world.farmer.pos = world.bean_at().unwrap() + vec2(-46.0, 34.0);
    assert_eq!(world.chore(), Ok(Chore::PlantBean));
    let mut events = press(&mut world, A);
    events.extend(hold(&mut world, Input::NONE, 60));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::BeanPlanted { .. }))
    );
    assert!(world.bean.planted);
    assert_eq!(world.keeper(), Some(Who::Dash));
}

/// From the parcel to the flower: what each growth wants, and what comes with it. It is saved and
/// loaded after every one.
#[test]
fn it_grows_five_times_and_every_growth_has_its_present() {
    let mut world = at("bean_first");
    hold(&mut world, Input::NONE, 60);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 60);
    let k = world.tuning.clone();
    let (lights, holds) = (world.power(), world.pup_hold());
    assert_eq!(world.pups_due(), 3);
    for n in 1..=GROWTHS as u32 {
        let wants: u32 = world.bean_wants().iter().sum();
        let row: u32 = k.bean[n as usize - 1].iter().sum();
        assert_eq!(wants, row * 2, "both crops of every farm");
        assert_eq!(world.keeper(), Some(KEEPERS[n as usize - 1]));
        assert!(!world.in_flower());
        let events = grows(&mut world);
        assert_eq!(grew(&events), [n]);
        world = again(&world);
        assert_eq!(world.bean.grown, n);
        assert!(world.bean.hoops[n as usize - 1] > 0.0);
        assert_eq!(world.bean_had().0, 0, "the next one begins with nothing");
        assert_eq!(world.pups_due(), 4);
        let more = [0, 0, k.bean_lights[0], k.bean_lights[0]];
        let more = more.get(n as usize).copied();
        let more = more.unwrap_or(k.bean_lights[0] + k.bean_lights[1]);
        assert_eq!(world.power(), (lights + more).min(12), "after growth {n}");
        let pods = if n >= 3 { k.bean_pods } else { 0 };
        assert_eq!(world.pup_hold(), holds + pods);
    }
    assert!(world.in_flower() && world.bean.seen);
    assert!(world.keeper().is_none());
    assert_eq!(world.bean_wants(), [0; CROPS]);
    // from then on it is there to be looked at
    world.farmer.pos = world.bean_at().unwrap() + vec2(-46.0, 34.0);
    world.farmer.busy = 0.0;
    assert_eq!(world.chore(), Ok(Chore::Flower));
    // and the fourth pup comes down
    let events = hold(&mut world, Input::NONE, 60 * 30);
    let fourth = Event::PupCame { n: 4 };
    assert!(world.pups.len() == 4 || events.contains(&fourth));
}

/// Robots with nothing to do carry it over, with the farmer there and with the farmer away, and
/// wherever a save is written no crop is lost and none is there twice.
#[test]
fn robots_carry_and_no_crop_is_lost() {
    for away in [false, true] {
        let mut world = idle("bean");
        for pup in &mut world.pups {
            pup.on = false;
        }
        stock(&mut world);
        if away {
            for r in &mut world.robots {
                r.stays = true;
            }
            world.farmer.basket = Crops::pair(world.planet, [0, 0]);
            fly(&mut world, 1);
        }
        let had = world.bean_had().0;
        let there = all(&world);
        let mut rng = Rng::new(7);
        for _ in 0..40 {
            // a save sets it back to the store at worst, with nothing in its arms
            let steps = 60 + (rng.f32() * 540.0) as u32;
            hold(&mut world, Input::NONE, steps);
            assert_eq!(all(&world), there, "away: {away}");
            world = again(&world);
            assert_eq!(all(&world), there, "loaded, away: {away}");
        }
        let now = world.bean_had().0;
        assert!(now > had + 20, "away: {away}, from {had} to {now}");
        assert!(world.bean.carried > 120);
    }
}

/// Full and without a hoop it takes no more, told not to they leave it alone, and what a neighbor
/// asks for stays in the store.
#[test]
fn robots_leave_what_is_not_theirs_to_give() {
    let mut world = idle("bean");
    world.pups.clear();
    stock(&mut world);
    world.bean.helped = false;
    let had = world.bean_had().0;
    hold(&mut world, Input::NONE, 60 * 60);
    assert_eq!(world.bean_had().0, had);
    world.bean.helped = true;
    world.bean.given = world.bean_wants();
    let there = world.store;
    hold(&mut world, Input::NONE, 60 * 60);
    assert_eq!(world.bean.given, world.bean_wants());
    assert!(world.store.iter().zip(there).all(|(now, was)| *now >= was));
    assert!(world.robots.iter().all(|r| r.lends.is_none()));
}

/// A pup told to bring whatever is asked for brings what the bean lacks, from wherever it is.
#[test]
fn a_pup_brings_what_it_lacks() {
    let mut world = idle("bean");
    world.robots.clear();
    world.pups.truncate(1);
    world.pups[0] = Pup {
        route: Route {
            what: Freight::Asked,
            from: 3,
            to: 2,
            full: false,
            until: 9,
        },
        on: true,
        at: At::Down { planet: 3 },
        load: [0; CROPS],
        sat: 0,
        brought: 0,
    };
    for left in &mut world.away {
        left.store = [0; CROPS];
        if left.planet == 3 {
            for crop in Crop::PAIRS[3] {
                left.store[crop as usize] = 200;
            }
        }
    }
    world.store = [0; CROPS];
    let lacks = world.bean_lacks();
    hold(&mut world, Input::NONE, 60 * 60 * 5);
    for crop in Crop::PAIRS[3] {
        let c = crop as usize;
        let came = world.store[c];
        assert!(came >= lacks[c], "{crop:?}: {came} of {}", lacks[c]);
        assert!(came < lacks[c] + 40, "{crop:?}: {came} of {}", lacks[c]);
    }
}

/// The repair robot puts the hoop on, once it was shown a good weld.
#[test]
fn a_torch_welds_the_hoop_as_well_as_it_was_shown() {
    let mut world = idle("bean");
    world.robots.clear();
    let make = Make {
        body: RobotBody::Tin,
        mover: Mover::Legs,
        coat: 1,
        name: 20,
        clean: 0.9,
        irons: [0.0; 3],
    };
    let at = world.forge_at() + vec2(-40.0, 44.0);
    let id = world.ids.next_id();
    let mut r = Robot::built(id, Kind::Mender, make, at);
    (r.ordered, r.age, r.nap) = (true, 1000, None);
    world.robots.push(r);
    world.tractor.strength = 20;
    world.bean.given = world.bean_wants();
    world.forge.best = [0.0; 3];
    hold(&mut world, Input::NONE, 60 * 40);
    assert_eq!(world.bean.grown, 2, "nobody has shown it how");
    world.forge.best = [0.88, 0.0, 0.0];
    let events = hold(&mut world, Input::NONE, 60 * 90);
    assert_eq!(grew(&events), [3]);
    assert!((world.bean.hoops[2] - 0.88).abs() < 0.01);
}

/// In its light everything grows faster, here and on a farm that was left.
#[test]
fn crops_grow_faster_in_flower() {
    let takes = |grown: u32| {
        let mut world = idle("bean");
        world.robots.clear();
        world.bean.grown = grown;
        world.bean.given = [0; CROPS];
        world.bean.seen = true;
        world.quilt.open = true;
        let crop = world.pair()[0];
        world.tiles[0].plant(crop);
        for n in 0..60 * 60 * 10 {
            world.tiles[0].wet = 9.0;
            hold(&mut world, Input::NONE, 1);
            if world.tiles[0].stage >= RIPE {
                return n as f32;
            }
        }
        panic!("it never ripened");
    };
    let faster = takes(4) / takes(5);
    let flower = Tuning::default().flower;
    assert!((faster - flower).abs() < 0.03, "{faster} times as fast");
}

/// Any buttons at all, near it, on its page, at its hoop and under the flower.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    let starts = [
        "bean_first",
        "bean",
        "bean_page_last",
        "bean_weld",
        "bean_last",
        "bean_open",
    ];
    for (seed, start) in starts.into_iter().enumerate() {
        let mut world = at(start);
        let mut rng = Rng::new(seed as u64 + 3);
        let mut input = Input::NONE;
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
            if i % 600 == 0 && world.scene == Scene::Farm && !world.farmer.driving {
                world.farmer.pos = BEAN_AT + vec2(-46.0, 34.0);
            }
            hold(&mut world, input, 1);
            if i % 900 == 0 {
                again(&world).check_invariants().unwrap();
            }
        }
    }
}

const OLD: &[(&str, &str)] = &[
    ("town", include_str!("saves/town.json")),
    ("yours", include_str!("saves/yours.json")),
    ("fetch", include_str!("saves/fetch.json")),
    ("moss_deep", include_str!("saves/moss_deep.json")),
    ("moss_quirks", include_str!("saves/moss_quirks.json")),
    ("three_pups", include_str!("saves/three_pups.json")),
    ("three_main", include_str!("saves/three_main.json")),
    ("three_farm", include_str!("saves/three_farm.json")),
    ("four_dry", include_str!("saves/four_dry.json")),
    ("four_routes", include_str!("saves/four_routes.json")),
    ("five_dark", include_str!("saves/five_dark.json")),
    ("five_away", include_str!("saves/five_away.json")),
];

/// Every save from before it opens and plays on. Whoever had been everywhere already finds the
/// parcel on Roundabout, and nobody else hears of it.
#[test]
fn old_saves_open_and_find_the_parcel() {
    let mut found = 0;
    for (name, text) in OLD {
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        assert_eq!(world.bean, Bean::default(), "{name}");
        hold(&mut world, Input::NONE, 60 * 20);
        let everywhere = (0..WILD as u32).all(|p| world.been(p));
        if !everywhere {
            assert!(!world.bean.came, "{name}");
            continue;
        }
        if world.planet != 2 {
            fly(&mut world, 2);
        }
        hold(&mut world, Input::NONE, 60 * 40);
        assert!(world.bean.came, "{name}");
        found += 1;
    }
    println!("{found} saves had been everywhere");
}

/// Something may stand on the plot in an old save: it waits in the box, and none is lost.
#[test]
fn a_piece_on_the_plot_goes_back_in_its_box() {
    let mut world = at("bean_first");
    let piece = Piece::ALL[0];
    world.decor.got[piece as usize] += 1;
    let cell = cell_at(
        world.globe(),
        (BEAN_AT.x / CELL) as i32,
        (BEAN_AT.y / CELL) as i32,
    );
    world.decor.placed.push(Placed {
        piece,
        cell,
        turn: 0,
        paint: 0,
        on: false,
        since: 9.0,
        touched: 9.0,
    });
    world.check_invariants().unwrap();
    let had = world.decor.got[piece as usize];
    let world = again(&world);
    assert!(world.decor.placed.iter().all(|p| p.cell != cell));
    assert_eq!(world.decor.got[piece as usize], had);
}
