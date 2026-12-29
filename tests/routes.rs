//! The rocket's pups: small rockets that carry crops between the planets by themselves. No crop is
//! ever lost or doubled, wherever a save is written, and the farmer can always fly.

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

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

/// All three planets known and nobody at work, so that no crop is added or eaten.
fn idle(start: &str) -> World {
    let mut world = at(start);
    world.robots.clear();
    world.strollers.clear();
    world
}

/// Every crop there is, by its kind: in the stores, and in the pups.
fn all(w: &World) -> [u32; CROPS] {
    Crop::ALL.map(|c| {
        let stores = (0..PLANETS as u32).map(|p| w.stored_on(p, c));
        let pups = w.pups.iter().map(|p| p.load[c as usize]);
        stores.chain(pups).sum()
    })
}

/// A number below `n`.
fn pick(rng: &mut Rng, n: u32) -> u32 {
    ((rng.f32() * n as f32) as u32).min(n - 1)
}

fn again(w: &World) -> World {
    World::load(1, Tuning::default(), &w.save().unwrap()).unwrap()
}

fn route(what: Freight, from: u32, to: u32) -> Route {
    Route {
        what,
        from,
        to,
        full: true,
        until: 9,
    }
}

/// One pup alone, down on `on`, with this route and off it goes.
fn alone(route: Route, on: u32) -> World {
    let mut world = idle("route");
    world.pups.truncate(1);
    world.flown = 1;
    world.pups[0] = Pup {
        route,
        on: true,
        at: At::Down { planet: on },
        load: [0; CROPS],
        sat: 0,
        brought: 0,
    };
    world
}

fn stock(world: &mut World, planet: u32, crop: Crop, n: u32) {
    if world.planet == planet {
        world.store[crop as usize] = n;
    } else {
        let left = world.away.iter_mut().find(|l| l.planet == planet).unwrap();
        left.store[crop as usize] = n;
    }
}

#[test]
fn every_start_of_the_pups_steps_and_draws() {
    for start in [
        "route",
        "main_route",
        "routes",
        "route_first",
        "route_stars",
    ] {
        let mut world = at(start);
        for _ in 0..40 {
            hold(&mut world, Input::NONE, 30);
            let mut list = DrawList::default();
            world.draw(&mut list);
            assert!(!list.is_empty(), "{start} draws nothing");
        }
    }
}

/// Three pups fly at once for ten minutes, their routes are changed all the time, the farmer flies
/// about too, and every few seconds the game is saved and loaded: the crops are all still there.
#[test]
fn no_crop_is_ever_lost_or_doubled() {
    let runs = (0..4).map(|seed| {
        std::thread::spawn(move || {
            let mut world = idle(["route", "main_route"][seed as usize % 2]);
            let mut rng = Rng::new(seed);
            for planet in 0..3 {
                for crop in Crop::PAIRS[planet as usize] {
                    stock(&mut world, planet, crop, 300);
                }
            }
            let was = all(&world);
            let (mut mid, mut trips) = (0, 0);
            for i in 1..60 * 60 * 10 {
                let events = hold(&mut world, Input::NONE, 1);
                trips += events
                    .iter()
                    .filter(|e| matches!(e, Event::PupDown { n, .. } if *n > 0))
                    .count();
                if i % 7 == 0 {
                    assert_eq!(all(&world), was, "step {i}");
                }
                if i % 1201 == 0 {
                    let k = pick(&mut rng, 3) as usize;
                    let from = pick(&mut rng, 3);
                    let pup = &mut world.pups[k];
                    pup.route = Route {
                        what: Freight::all(0)[pick(&mut rng, 4) as usize],
                        from,
                        to: (from + 1 + pick(&mut rng, 2)) % 3,
                        full: rng.chance(0.3),
                        until: pick(&mut rng, 4) as u8,
                    };
                    pup.on = rng.chance(0.85);
                }
                if i % 173 == 0 {
                    mid += world.pups.iter().filter(|p| p.aboard() > 0).count();
                    world = again(&world);
                    world.robots.clear();
                    assert_eq!(all(&world), was, "loaded at step {i}");
                }
                if i % 3001 == 0 {
                    let to = (world.planet + 1 + pick(&mut rng, 2)) % 3;
                    fly(&mut world, to);
                    assert_eq!(all(&world), was, "flown at step {i}");
                }
            }
            assert!(mid > 20, "only {mid} saves with crops in the air");
            assert!(trips > 15, "only {trips} trips");
        })
    });
    let runs: Vec<_> = runs.collect();
    runs.into_iter().for_each(|t| t.join().unwrap());
}

/// A game saved with a pup in the air goes on as the one that was not.
#[test]
fn a_save_in_the_middle_of_a_flight_goes_on_as_it_was() {
    let mut world = alone(route(Freight::First, 1, 2), 1);
    stock(&mut world, 1, Crop::Vine, 45);
    stock(&mut world, 2, Crop::Vine, 3);
    hold(&mut world, Input::NONE, 400);
    assert!(matches!(world.pups[0].at, At::Up { gone, .. } if gone > 200));
    assert_eq!(world.pups[0].load[Crop::Vine as usize], 20);
    assert_eq!(world.stored_on(1, Crop::Vine), 25);
    assert_eq!(world.stored_on(2, Crop::Vine), 3);
    let mut other = again(&world);
    assert_eq!(other.pups, world.pups);
    for _ in 0..40 {
        hold(&mut world, Input::NONE, 100);
        hold(&mut other, Input::NONE, 100);
        assert_eq!(other.pups, world.pups);
        assert_eq!(all(&other), all(&world));
    }
    // two full loads, and five that wait for more
    assert_eq!(world.stored_on(2, Crop::Vine), 43);
    assert_eq!(
        world.pup_does(0),
        PupDoes::Waits(Waits::Short { n: 5, of: 20 })
    );
}

/// A pup takes nothing from the farmer but crops in store: the big rocket flies whenever they
/// like, and lands among what was brought.
#[test]
fn the_farmer_flies_whenever_they_like() {
    let mut world = alone(route(Freight::Both, 0, 2), 0);
    stock(&mut world, 0, Crop::Melon, 50);
    stock(&mut world, 0, Crop::Berry, 50);
    let was = world.stored_on(2, Crop::Melon) + world.stored_on(2, Crop::Berry);
    hold(&mut world, Input::NONE, 300);
    assert!(world.pups[0].down_on().is_none());
    // to where it is bound for, and then to where it came from
    fly(&mut world, 2);
    hold(&mut world, Input::NONE, 60 * 60);
    let there = |w: &World| w.stored_on(2, Crop::Melon) + w.stored_on(2, Crop::Berry);
    assert!(there(&world) >= was + 40, "{} there", there(&world));
    fly(&mut world, 0);
    hold(&mut world, Input::NONE, 60 * 60 * 3);
    assert_eq!(world.pup_does(0), PupDoes::Waits(Waits::Empty));
}

/// It stops at as many as it was told, counts what is on its way, and goes on when some are gone.
#[test]
fn a_pup_stops_when_there_is_enough() {
    for full in [true, false] {
        let mut world = alone(
            Route {
                full,
                until: 0,
                ..route(Freight::First, 1, 2)
            },
            1,
        );
        let of = world.tuning.pup_until[0];
        stock(&mut world, 1, Crop::Vine, 500);
        stock(&mut world, 2, Crop::Vine, 0);
        world.pups.push(Pup {
            on: true,
            ..world.pups[0].clone()
        });
        world.flown = 0b11;
        for _ in 0..60 * 4 {
            hold(&mut world, Input::NONE, 60);
            assert!(world.stored_on(2, Crop::Vine) <= of);
        }
        assert_eq!(world.stored_on(2, Crop::Vine), of);
        assert_eq!(world.pup_does(0), PupDoes::Waits(Waits::Enough));
        stock(&mut world, 2, Crop::Vine, of - 20);
        hold(&mut world, Input::NONE, 60 * 40);
        assert_eq!(world.stored_on(2, Crop::Vine), of);
    }
}

/// What the neighbors ask for goes to them and no more of it, and what is asked for where it
/// lies stays there.
#[test]
fn a_pup_brings_what_is_asked_for() {
    let mut world = alone(route(Freight::Asked, 1, 2), 1);
    // Crumb, on the main planet, wants melons for her first pie there
    world.town.told[Ask::FirstPie as usize].stage = Stage::Taken;
    for crop in Crop::ALL {
        stock(&mut world, 1, crop, 30);
        stock(&mut world, 2, crop, 0);
    }
    let wants = world.wanted_on(2);
    let n: u32 = wants.iter().sum();
    assert!(n > 0 && n < 60, "{wants:?}");
    hold(&mut world, Input::NONE, 200);
    // on its way it is wanted no more
    assert!(world.wanted_on(2).iter().sum::<u32>() < n);
    hold(&mut world, Input::NONE, 60 * 60 * 4);
    for crop in Crop::ALL {
        let want = wants[crop as usize];
        assert_eq!(world.stored_on(2, crop), want.min(30), "{crop:?}");
    }
    assert_eq!(world.pup_does(0), PupDoes::Waits(Waits::NobodyAsks));
}

/// Stopped in the air it lands what it has and rests there. Stopped as it loads it puts all of
/// it back.
#[test]
fn a_pup_that_is_stopped_puts_everything_down() {
    let mut world = alone(route(Freight::Second, 1, 0), 1);
    stock(&mut world, 1, Crop::Root, 33);
    let had = world.stored_on(0, Crop::Root);
    while world.pups[0].aboard() == 0 {
        hold(&mut world, Input::NONE, 1);
    }
    assert_eq!(world.stored(Crop::Root), 13);
    world.pups[0].on = false;
    hold(&mut world, Input::NONE, 2);
    assert_eq!((world.stored(Crop::Root), world.pups[0].aboard()), (33, 0));
    world.pups[0].on = true;
    while world.pups[0].down_on().is_some() {
        hold(&mut world, Input::NONE, 1);
    }
    world.pups[0].on = false;
    hold(&mut world, Input::NONE, 60 * 40);
    assert_eq!(world.stored_on(0, Crop::Root), had + 20);
    assert_eq!(world.pups[0].down_on(), Some(0));
    assert_eq!(world.pup_does(0), PupDoes::Rests);
    // turned round while it stands there, it brings them back
    world.pups[0].route = route(Freight::Second, 1, 0);
    world.pups[0].on = true;
    hold(&mut world, Input::NONE, 60 * 20);
    assert_eq!(world.pups[0].down_on(), Some(1));
}

/// The first pup comes with the first flight, and another with each further rocket filled. It
/// does nothing until it is told to.
#[test]
fn a_pup_comes_for_each_rocket_filled() {
    let mut world = at("robots");
    hold(&mut world, Input::NONE, 60);
    assert!(world.pups.is_empty());
    fly(&mut world, 1);
    let events = hold(&mut world, Input::NONE, 60 * 8);
    assert!(events.contains(&Event::PupCame { n: 1 }), "nobody came");
    assert_eq!((world.pups.len(), world.pup_does(0)), (1, PupDoes::NoRoute));
    assert_eq!((world.pups[0].route.from, world.pups[0].route.to), (0, 1));
    hold(&mut world, Input::NONE, 60 * 30);
    assert_eq!(world.pups[0].down_on(), Some(1));
    // `fly` fills the rocket here too; the second comes on the next planet
    fly(&mut world, 2);
    hold(&mut world, Input::NONE, 60 * 20);
    assert_eq!(world.pups.len(), 1 + usize::from(world.flown == 0b11));
}

/// By the rings with A, a press on the button, and it is off. The star map leads there as well,
/// and back.
#[test]
fn a_route_is_given_with_the_buttons() {
    let mut world = at("route_first");
    world.farmer.pos = world.ring(0) + vec2(0.0, 26.0);
    world.farmer.busy = 0.0;
    hold(&mut world, Input::NONE, 30);
    assert_eq!(world.chore(), Ok(Chore::Routes));
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Routes);
    hold(&mut world, Input::NONE, 12);
    // to its button, which is chosen already
    press(&mut world, A);
    assert!(world.pups[0].on);
    // and one blank back: how many it is to bring
    let was = world.pups[0].route;
    press(&mut world, LEFT);
    press(&mut world, A);
    assert_eq!(world.pups[0].route.until, was.until + 1);
    let events = press(&mut world, B);
    assert!(events.contains(&Event::PanelClosed { ordered: false }));
    assert_eq!(world.scene, Scene::Farm);

    // this rocket was filled once, too
    world.flown |= 0b10;
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    world.farmer.basket = Crops::pair(world.planet, [0, 0]);
    hold(&mut world, Input::NONE, 30);
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Stars);
    hold(&mut world, Input::NONE, 14);
    let to = world.stars.as_ref().unwrap().to;
    let turned = world.map_open;
    assert!(turned < 30, "the farms face whoever opens the map");
    for _ in 0..=world.loadable().len() {
        press(&mut world, DOWN);
    }
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Routes, "A flies from the last row");
    hold(&mut world, Input::NONE, 12);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Stars);
    assert_eq!(world.stars.as_ref().unwrap().to, to);
    assert!(world.map_open > turned + 12, "the planets jump back");
    hold(&mut world, Input::NONE, 14);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
}

/// No robot and no crop on the farm takes any notice of them.
#[test]
fn a_farm_grows_the_same_with_or_without_pups() {
    for start in ["route", "main_route"] {
        let mut with = at(start);
        let mut without = at(start);
        for pup in &mut without.pups {
            pup.on = false;
        }
        hold(&mut with, Input::NONE, 60 * 90);
        hold(&mut without, Input::NONE, 60 * 90);
        assert_eq!(with.tiles, without.tiles, "{start}");
        assert_eq!(with.rng, without.rng, "{start}");
        assert_eq!(with.cargo, without.cargo, "{start}");
        let there = |w: &World| -> Vec<Vec2> { w.robots.iter().map(|r| r.pos).collect() };
        assert_eq!(there(&with), there(&without), "{start}");
    }
}

/// While the farmer is in the cave, or decorates, the pups fly on.
#[test]
fn pups_fly_on_whatever_the_farmer_does() {
    let mut world = at("route");
    let gone = |w: &World| match w.pups[2].at {
        At::Up { gone, .. } => gone,
        At::Down { .. } => 0,
    };
    let was = gone(&world);
    world.farmer.pos = world.map().cave.unwrap() + vec2(5.0, 30.0);
    world.tractor.welds = 1;
    world.mine.visits = 1;
    hold(&mut world, Input::NONE, 2);
    if world.chore() == Ok(Chore::Enter) {
        press(&mut world, A);
        assert_eq!(world.scene, Scene::Cave);
    }
    hold(&mut world, Input::NONE, 60);
    assert!(gone(&world) >= was + 60);
}

/// A pup or its route that no game would have written is refused.
#[test]
fn a_save_with_an_impossible_route_is_refused() {
    let good = idle("route");
    assert!(World::load(1, Tuning::default(), &good.save().unwrap()).is_ok());
    for change in [
        |p: &mut Pup| p.route.to = p.route.from,
        |p: &mut Pup| p.route.from = 7,
        |p: &mut Pup| p.at = At::Down { planet: 7 },
    ] {
        let mut world = good.clone();
        change(&mut world.pups[0]);
        assert!(World::load(1, Tuning::default(), &world.save().unwrap()).is_err());
    }
}

/// Saves from before there were pups: they load, and the pups they are owed come by themselves.
#[test]
fn an_old_save_gets_its_pups() {
    for text in [
        include_str!("saves/town.json"),
        include_str!("saves/moss_deep.json"),
    ] {
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        assert!(world.pups.is_empty());
        let to = (world.planet + 1) % PLANETS as u32;
        fly(&mut world, to);
        for _ in 0..60 {
            hold(&mut world, Input::NONE, 60);
            if world.pups.len() == world.pups_due() {
                break;
            }
        }
        assert_eq!(world.pups.len(), world.pups_due());
        assert!(!world.pups.is_empty());
        let back = again(&world);
        assert_eq!(back.pups, world.pups);
    }
}

/// Any buttons at all, on the page and on the farm.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    let runs = ["routes", "route", "main_route", "route_first"]
        .into_iter()
        .enumerate()
        .map(|(seed, start)| {
            std::thread::spawn(move || {
                let mut world = at(start);
                let mut rng = Rng::new(seed as u64 + 5);
                let mut input = Input::NONE;
                for i in 0..60 * 60 {
                    if rng.chance(0.25) {
                        input = Input {
                            a: rng.chance(0.5),
                            b: rng.chance(0.06),
                            up: rng.chance(0.3),
                            down: rng.chance(0.3),
                            left: rng.chance(0.3),
                            right: rng.chance(0.3),
                            mouse_left: rng.chance(0.15),
                            mouse_right: rng.chance(0.1),
                            pointer: rng
                                .chance(0.6)
                                .then(|| ((rng.f32() * 1280.0) as i32, (rng.f32() * 720.0) as i32)),
                            ..Input::NONE
                        };
                    }
                    if i % 700 == 0 && world.scene == Scene::Farm && !world.farmer.driving {
                        world.farmer.pos = world.ring(1) + vec2(0.0, 26.0);
                    }
                    world.step(&input, &mut Vec::new());
                    world.check_invariants().unwrap();
                    if i % 30 == 0 {
                        world.draw(&mut DrawList::default());
                    }
                    if i % 600 == 0 {
                        again(&world).check_invariants().unwrap();
                    }
                }
            })
        });
    let runs: Vec<_> = runs.collect();
    runs.into_iter().for_each(|t| t.join().unwrap());
}
