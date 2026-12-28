//! The dark planet: a crop in the light grows, one in the dark sleeps and takes no harm. Lamps
//! are taken from a rack, stood by a row or sent strolling along it, and a lighthouse looks round
//! over one of the fields.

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

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

fn again(w: &World) -> World {
    World::load(1, Tuning::default(), &w.save().unwrap()).unwrap()
}

/// The planet with nobody about and nothing growing, and the farmer far from every bed.
fn bare() -> World {
    let mut world = at("dark_first");
    world.robots.clear();
    world.pups.clear();
    world
        .town
        .folk
        .iter_mut()
        .for_each(|v| v.place = Where::Away);
    world.tiles.iter_mut().for_each(Tile::clear);
    world.farmer.busy = 0.0;
    world
}

fn put(world: &mut World, at: Vec2) {
    world.farmer.pos = at;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
}

/// Takes a lamp off the rack, and stands it at a place or sends it strolling from there.
fn stand(world: &mut World, to: Vec2, strolls: bool) -> Vec<Event> {
    let rack = world.rack().unwrap() + vec2(0.0, 18.0);
    // nobody stands in line for a word
    (world.town.folk.iter_mut()).for_each(|v| v.place = Where::Away);
    put(world, rack);
    assert_eq!(world.chore(), Ok(Chore::Unhook));
    press(world, A);
    assert!(world.night.held);
    put(world, to);
    assert_eq!(world.chore(), Ok(Chore::Stand));
    let events = press(world, if strolls { B } else { A });
    assert!(!world.night.held);
    events
}

/// Beside the last row of the first field, by its first tiles.
fn beside(world: &World) -> Vec2 {
    world.map().fields[0] + vec2(1.0 * T, 2.0 * 72.0 + 42.0)
}

/// Two tiles of that row: one the lamp there lights, and one it does not.
const NEAR: usize = 13;
const FAR: usize = 17;

fn sown(world: &mut World, tile: usize, crop: Crop) {
    world.tiles[tile].plant(crop);
    world.tiles[tile].wet = 1000.0;
}

#[test]
fn every_start_of_the_dark_planet_steps_and_draws() {
    let starts = [
        "dark",
        "dark_lamp",
        "dark_ring",
        "dark_street",
        "dark_mill",
        "dark_first",
        "dark_land",
        "dark_stars",
        "dark_tunesday",
        "dark_snoozeday",
        "home:4",
        "mark:9",
    ];
    let all = starts.map(|start| {
        std::thread::spawn(move || {
            let mut world = at(start);
            assert_eq!(world.planet, DARK, "{start}");
            hold(&mut world, Input::NONE, 60 * 4);
            let mut list = DrawList::default();
            world.draw(&mut list);
            assert!(!list.is_empty(), "{start} draws nothing");
            let back = again(&world);
            assert_eq!(back.night.works, world.night.works, "{start}");
            assert_eq!(back.save().unwrap(), world.save().unwrap(), "{start}");
        })
    });
    all.into_iter().for_each(|t| t.join().unwrap());
}

/// Only here is it dark: everywhere else there is no lamp, and light changes nothing.
#[test]
fn it_is_dark_on_one_planet_only() {
    for (start, planet) in [("farm", 0), ("meadow", 1), ("main", MAIN), ("dry", DRY)] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 30);
        assert_eq!(world.planet, planet);
        assert!(!world.is_dark() && world.rack().is_none() && world.lighthouse().is_none());
        assert!(world.pools().is_empty() && world.beam().is_none());
        assert_eq!(world.asleep(), 0);
        assert_eq!(world.night.works, Lights::default());
    }
    let world = at("dark");
    assert!(world.is_dark() && world.rack().is_some() && world.lighthouse().is_some());
}

/// What a lamp shines on grows, and beside it what it does not reach sleeps, dry or not.
#[test]
fn a_crop_grows_by_lamplight_only() {
    let mut world = bare();
    for tile in [NEAR, FAR] {
        sown(&mut world, tile, Crop::Blue);
    }
    put(&mut world, DOOR);
    hold(&mut world, Input::NONE, 60 * 20);
    assert_eq!([world.tiles[NEAR].stage, world.tiles[FAR].stage], [0, 0]);
    assert_eq!(world.tiles[NEAR].wet, 1000.0, "it drank in its sleep");
    assert_eq!(world.asleep(), 2);
    let spot = beside(&world);
    let events = stand(&mut world, spot, false);
    let stood = |e: &Event| matches!(e, Event::LampStood { strolls: false, .. });
    assert!(events.iter().any(stood));
    put(&mut world, DOOR);
    hold(&mut world, Input::NONE, 60 * 60 * 2);
    assert_eq!(world.tiles[NEAR].stage, RIPE);
    assert_eq!(world.tiles[FAR].stage, 0);
    assert!(world.sleeps(FAR) && !world.sleeps(NEAR));
    // and it wakes as soon as there is light
    world.farmer.pos = world.map().tile_at(FAR);
    hold(&mut world, Input::NONE, 2);
    assert!(!world.sleeps(FAR), "the farmer's own hat lights it");
}

/// A bluetip nods off as its light goes, and two lamps hurry it. A moonleek goes on for a while.
#[test]
fn the_crops_of_the_dark_planet_have_ways_of_their_own() {
    let k = Tuning::default();
    let grows = |crop: Crop, lamps: usize, seconds: u32| {
        let mut world = bare();
        sown(&mut world, NEAR, crop);
        let spot = beside(&world);
        for i in 0..lamps {
            stand(&mut world, spot + vec2(i as f32 * 60.0, 0.0), false);
        }
        put(&mut world, DOOR);
        world.tiles[NEAR].grown = 0.0;
        world.tiles[NEAR].stage = 0;
        hold(&mut world, Input::NONE, seconds * 60);
        world.tiles[NEAR].grown
    };
    let (one, two) = (grows(Crop::Blue, 1, 3), grows(Crop::Blue, 2, 3));
    assert!((one - 3.0).abs() < 0.1, "{one}");
    assert!((two - 3.0 * k.tip_two).abs() < 0.2, "{two}");
    let leek = grows(Crop::Leek, 2, 3);
    assert!((leek - 3.0).abs() < 0.1, "two lamps are one to it: {leek}");
    // the light goes away again
    let lasts = |crop: Crop| {
        let mut world = bare();
        sown(&mut world, FAR, crop);
        let tile = world.map().tile_at(FAR);
        put(&mut world, tile);
        world.tiles[FAR].grown = 0.0;
        world.farmer.pos = DOOR;
        let mut steps = 0;
        while !world.sleeps(FAR) {
            hold(&mut world, Input::NONE, 1);
            steps += 1;
        }
        steps as f32 / 60.0
    };
    assert!(lasts(Crop::Blue) < 0.5);
    assert!((lasts(Crop::Leek) - k.leek_keeps).abs() < 0.2);
}

/// One that glows needs no lamp, only patience, and a lantern of the farmer's is a lamp too.
#[test]
fn a_glow_or_a_lantern_will_do() {
    let mut world = bare();
    sown(&mut world, FAR, Crop::Blue);
    world.tiles[FAR].quirks = Quirks::of(&[Quirk::Glowing]);
    world.tiles[FAR].grown = 0.0;
    put(&mut world, DOOR);
    hold(&mut world, Input::NONE, 60 * 4);
    let half = Tuning::default().own_light;
    let grown = world.tiles[FAR].grown;
    assert!((grown - 4.0 * half).abs() < 0.1, "{grown}");
    assert!(!world.sleeps(FAR));
    let mut world = bare();
    sown(&mut world, FAR, Crop::Blue);
    world.decor.begun = true;
    world.decor.got[Piece::Lantern as usize] = 1;
    world.decor.store[Piece::Lantern as usize] = 1;
    let spot = world.map().tile_at(FAR) + vec2(0.0, 58.0);
    let placed = (0..5).any(|k| {
        let cell = cell_for(
            world.globe(),
            Piece::Lantern,
            0,
            spot + vec2(k as f32 * 12.0, 0.0),
        );
        world
            .put(Piece::Lantern, 0, 0, cell, &mut Vec::new())
            .is_ok()
    });
    assert!(placed, "a lantern fits nowhere by the row");
    put(&mut world, DOOR);
    hold(&mut world, Input::NONE, 30);
    assert!(!world.sleeps(FAR));
    // and it goes on shining while the farmer is elsewhere
    fly(&mut world, 1);
    hold(&mut world, Input::NONE, 60 * 5);
    let left = world.left(DARK).unwrap();
    assert!(left.tiles[FAR].lit > 0.0);
}

/// The lighthouse alone keeps every moonleek of its field awake, and no bluetip.
#[test]
fn the_lighthouse_keeps_a_field_of_moonleeks_awake() {
    let slept = |crop: Crop| {
        let mut world = bare();
        for tile in 18..36 {
            sown(&mut world, tile, crop);
        }
        put(&mut world, DOOR);
        let round = (Tuning::default().beam_round * 60.0) as u32;
        hold(&mut world, Input::NONE, round);
        let mut most = 0;
        for _ in 0..round {
            hold(&mut world, Input::NONE, 1);
            most = most.max(world.asleep());
        }
        most
    };
    assert_eq!(slept(Crop::Leek), 0);
    assert!(slept(Crop::Blue) >= 12);
}

/// A larger lens costs cogs and lights more at a time, and there is an end to them.
#[test]
fn lenses_and_lamps_can_be_bought() {
    let mut world = bare();
    let lens = world.lighthouse().unwrap() + vec2(0.0, 20.0);
    put(&mut world, lens);
    world.town.cogs = 0;
    assert!(matches!(world.chore(), Err(Some(Stuck::Cogs(_)))));
    world.town.cogs = 1000;
    let mut reach = world.beam().unwrap().1.reach.x;
    for n in 1..LENSES as u32 {
        put(&mut world, lens);
        assert!(matches!(world.chore(), Ok(Chore::Lens(_))));
        let events = press(&mut world, A);
        assert!(events.contains(&Event::Lensed { n }), "{events:?}");
        let now = world.beam().unwrap().1.reach.x;
        assert!(now > reach);
        reach = now;
    }
    put(&mut world, lens);
    assert_eq!(world.chore(), Err(Some(Stuck::BestLens)));
    // the rack sells one only once it is empty
    let row = |i: usize| vec2(3.0 * T + i as f32 * 1.6 * T, RING_Y + 44.0);
    let all = Tuning::default().lamps as usize + MORE_LAMPS;
    for i in 0..all {
        let rack = world.rack().unwrap() + vec2(0.0, 18.0);
        put(&mut world, rack);
        if world.racked() == 0 {
            assert!(matches!(world.chore(), Ok(Chore::MoreLamp(_))), "{i}");
            press(&mut world, A);
        }
        stand(&mut world, row(i), false);
    }
    assert_eq!(world.night.works.lamps.len(), all);
    let rack = world.rack().unwrap() + vec2(0.0, 18.0);
    put(&mut world, rack);
    assert_eq!(world.chore(), Err(Some(Stuck::AllLamps)));
}

/// A lamp can be taken up again and hung back, and none is lost or doubled on the way.
#[test]
fn a_lamp_goes_out_and_comes_back() {
    let mut world = bare();
    let spot = beside(&world);
    let all = Tuning::default().lamps;
    let count = |w: &World| w.racked() + w.night.works.lamps.len() as u32 + u32::from(w.night.held);
    stand(&mut world, spot, false);
    assert_eq!((count(&world), world.racked()), (all, all - 1));
    put(&mut world, spot);
    assert_eq!(world.chore(), Ok(Chore::Lift(0)));
    press(&mut world, A);
    assert!(world.night.held && world.night.works.lamps.is_empty());
    let rack = world.rack().unwrap() + vec2(0.0, 18.0);
    put(&mut world, rack);
    assert_eq!(world.chore(), Ok(Chore::Hang));
    press(&mut world, A);
    assert_eq!((count(&world), world.racked()), (all, all));
    // a hand that stays on the button does one thing and not thirty
    let mut world = bare();
    stand(&mut world, spot, false);
    put(&mut world, spot);
    let events = hold(&mut world, A, 60 * 3);
    let lamp = |e: &&Event| matches!(e, Event::LampTaken { .. } | Event::LampStood { .. });
    let n = events.iter().filter(lamp).count();
    assert!(n <= 1, "{n} times up or down: {events:?}");
}

/// It strolls to both ends, lights what it passes, and hops only forward: while its feet are on
/// the ground they stay where they are.
#[test]
fn a_lamp_strolls_along_a_row() {
    let mut world = bare();
    let spot = vec2(20.0 * T, RING_Y + 44.0);
    let events = stand(&mut world, spot, true);
    let sent = |e: &Event| matches!(e, Event::LampStood { strolls: true, .. });
    assert!(events.iter().any(sent), "{events:?}");
    put(&mut world, DOOR);
    let lamp = world.night.works.lamps[0];
    assert!(lamp.ends[0] > 2.0 * T && lamp.ends[1] > 2.0 * T, "{lamp:?}");
    let (mut least, mut most) = (0.0f32, 0.0f32);
    let mut was = world.lamp_hops(&lamp);
    let mut turns = 0;
    let round = (lamp.ends[0] + lamp.ends[1]) * 2.0 / Tuning::default().lamp_speed;
    for _ in 0..(round * 60.0) as u32 + 60 {
        hold(&mut world, Input::NONE, 1);
        let now = world.lamp_hops(&lamp);
        let by = world.globe().delta(was.0, now.0).x;
        if by.abs() > 0.001 {
            assert!(by.signum() == now.1 || by.signum() == was.1, "it slid back");
            assert!(now.2 > 0.0 || was.2 > 0.0, "it slid on the ground by {by}");
        }
        assert!(by.abs() < 4.0, "it leapt {by} in one step");
        turns += u32::from(now.1 != was.1);
        let off = world.globe().delta(lamp.at, now.0).x;
        (least, most) = (least.min(off), most.max(off));
        // the light goes with it
        let light = world.lamp_at(&lamp).0;
        assert!(world.globe().distance(light, now.0) <= HOP);
        was = now;
    }
    assert!((least + lamp.ends[0]).abs() < 1.0 && (most - lamp.ends[1]).abs() < 1.0);
    assert!(turns >= 2);
}

/// Nothing stands in a bed or in a wall, wherever the farmer tries.
#[test]
fn a_lamp_stands_only_where_there_is_room() {
    let mut world = bare();
    let rack = world.rack().unwrap() + vec2(0.0, 18.0);
    put(&mut world, rack);
    press(&mut world, A);
    let mut rng = Rng::new(5);
    let (mut fits, mut not) = (0, 0);
    let wide = world.globe();
    for _ in 0..4000 {
        world.farmer.pos = vec2(rng.range_f32(0.0, wide.w), rng.range_f32(0.0, wide.h));
        let Some(at) = world.lamp_spot() else {
            not += 1;
            continue;
        };
        fits += 1;
        assert!(world.lamp_fits(at));
        for i in 0..world.tiles.len() {
            let e = wide.delta(world.map().tile_at(i), at);
            assert!(e.x.abs() > 20.0 || e.y.abs() > 20.0, "in tile {i}");
        }
    }
    assert!(fits > not * 3, "{fits} fit and {not} do not");
    // every row has a place beside it
    for i in 0..world.tiles.len() {
        world.farmer.pos = world.map().tile_at(i);
        let at = world.lamp_spot().expect("beside each tile");
        assert!(wide.distance(at, world.farmer.pos) < 60.0);
    }
}

/// The lamps, the lens and what is asleep are there after a flight and in a save.
#[test]
fn lamps_stay_through_flights_and_saves() {
    let mut world = at("dark");
    world.night.works.lens = 2;
    world.night.works.more = 3;
    hold(&mut world, Input::NONE, 90);
    assert_eq!(again(&world).night.works, world.night.works);
    let kept = |w: &Lights| (w.lamps.clone(), w.lens, w.more);
    let was = kept(&world.night.works);
    for to in [0, DRY] {
        fly(&mut world, to);
        assert!(world.night.works.lamps.is_empty());
        hold(&mut world, Input::NONE, 60 * 5);
        world = again(&world);
        assert_eq!(kept(&world.left(DARK).unwrap().lights), was);
    }
    fly(&mut world, DARK);
    assert_eq!(kept(&world.night.works), was);
    // and one in hand hangs in the rack
    let mut world = at("dark_lamp");
    hold(&mut world, Input::NONE, 20);
    assert!(world.night.held);
    let out = world.night.works.lamps.len() as u32;
    let all = world.tuning.lamps + world.night.works.more;
    let back = again(&world);
    assert!(!back.night.held);
    assert_eq!(back.racked(), all - out);
    let mut world = back;
    fly(&mut world, 0);
    fly(&mut world, DARK);
    assert_eq!(world.racked(), all - out);
}

/// A save with a lamp that is nowhere, or a lens nobody sells, is refused.
#[test]
fn a_save_with_impossible_lamps_is_refused() {
    let good = at("dark");
    let bad = [
        |w: &mut Lights| w.lamps[0].at = vec2(-90.0, 1e7),
        |w: &mut Lights| w.lens = 9,
        |w: &mut Lights| w.more = 99,
    ];
    for (i, change) in bad.into_iter().enumerate() {
        let mut world = good.clone();
        change(&mut world.night.works);
        let save = world.save().unwrap();
        assert!(World::load(1, Tuning::default(), &save).is_err(), "{i}");
    }
}

/// A save written when the planet was new opens as it was then, whatever changes later: its lamps
/// stand where they stood, and it goes on from there.
#[test]
fn a_save_from_the_first_days_of_the_planet_opens() {
    let text = include_str!("saves/five_dark.json");
    let save: Save = serde_json::from_str(text).unwrap();
    let mut world = World::load(1, Tuning::default(), &save).unwrap();
    world.check_invariants().unwrap();
    assert_eq!(world.planet, DARK);
    let lamps = &world.night.works.lamps;
    assert_eq!(lamps.len(), 4);
    assert_eq!(lamps.iter().filter(|l| l.strolls).count(), 1);
    assert!(world.tiles.iter().any(|t| t.crop == Some(Crop::Leek)));
    hold(&mut world, Input::NONE, 60 * 30);
    world.draw(&mut DrawList::default());
}

/// Robots do all they do elsewhere, and leave what sleeps alone: with lamps out the rocket fills,
/// and faster than without.
#[test]
fn robots_farm_by_lamplight() {
    let brings = |start: &'static str, lamps: bool| {
        std::thread::spawn(move || {
            let mut world = at(start);
            world.farmer.pos = DOOR + vec2(0.0, 20.0);
            if !lamps {
                world.night.works.lamps.clear();
            }
            for r in &mut world.robots {
                r.order.field = 3;
            }
            let was: u32 = world.cargo.iter().sum();
            hold(&mut world, Input::NONE, 60 * 60 * 5);
            world.cargo.iter().sum::<u32>() - was
        })
    };
    let (with, without) = (brings("dark", true), brings("dark", false));
    let (with, without) = (with.join().unwrap(), without.join().unwrap());
    println!("{with} crops with four lamps, {without} with none");
    assert!(with > 60, "{with}");
    assert!(
        with > without * 5 / 4,
        "{with} with lamps, {without} without"
    );
}

/// Once, when every crop of a planted farm is awake, it is news.
#[test]
fn the_whole_farm_awake_is_news_once() {
    let mut world = bare();
    for tile in 0..36 {
        sown(&mut world, tile, Crop::Leek);
        world.tiles[tile].quirks = Quirks::of(&[Quirk::Glowing]);
    }
    let events = hold(&mut world, Input::NONE, 60 * 4);
    let awake = |events: &[Event]| events.iter().filter(|e| **e == Event::AllAwake).count();
    assert_eq!(awake(&events), 1);
    let mut world = again(&world);
    assert_eq!(awake(&hold(&mut world, Input::NONE, 60 * 4)), 0);
}

/// The first steps on the planet: each is shown, and each is done by doing it.
#[test]
fn the_first_steps_teach_the_lamps() {
    let mut world = at("dark_first");
    world.robots.clear();
    hold(&mut world, Input::NONE, 60 * 2);
    let says = |w: &World, what: &str| {
        let on = w.lessons.now(LESSONS).map(|now| now.step.text.to_string());
        assert!(on.as_ref().is_some_and(|on| on.contains(what)), "{on:?}");
    };
    says(&world, "Take a lamp");
    let rack = world.rack().unwrap() + vec2(0.0, 18.0);
    put(&mut world, rack);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 60);
    says(&world, "Carry it to a row");
    let to = beside(&world);
    put(&mut world, to);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 60);
    says(&world, "where its light falls");
}

/// Everybody comes together of an evening here too, all week.
#[test]
fn a_week_of_evenings_on_the_dark_planet() {
    let mut world = at("dark");
    world.town.life.time = 0.0;
    let mut days = Vec::new();
    let mut steps = 0;
    while days.len() < 7 && steps < 60 * 60 * 90 {
        hold(&mut world, Input::NONE, 1);
        steps += 1;
        if let Some(day) = world.gathering()
            && !days.contains(&day)
            && world.about().filter(|v| v.is_at(Spot::Evening)).count() >= 3
        {
            world.draw(&mut DrawList::default());
            days.push(day);
        }
        if world.part() == Part::Night
            && world.gathering().is_none()
            && world.town.life.time < world.tuning.day - 1.0
        {
            world.town.life.time = world.tuning.day - 1.0;
        }
    }
    println!("{days:?} in {} s", steps / 60);
    assert!(days.len() >= 6, "{days:?}");
}

/// Any buttons at all, with a lamp in hand as often as not.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    let runs = ["dark", "dark_lamp", "dark_first", "dark_land"]
        .into_iter()
        .enumerate()
        .map(|(seed, start)| {
            std::thread::spawn(move || {
                let mut world = at(start);
                let mut rng = Rng::new(seed as u64 + 41);
                let mut input = Input::NONE;
                let mut stood = 0;
                for i in 0..60 * 60 {
                    if rng.chance(0.15) {
                        input = Input {
                            a: rng.chance(0.4),
                            b: rng.chance(0.06),
                            up: rng.chance(0.35),
                            down: rng.chance(0.35),
                            left: rng.chance(0.35),
                            right: rng.chance(0.35),
                            start: rng.chance(0.01),
                            ..Input::NONE
                        };
                    }
                    if i % 500 == 0 && world.scene == Scene::Farm && !world.farmer.driving {
                        world.farmer.pos = world.rack().unwrap() + vec2(0.0, 18.0);
                    }
                    if world.planet != DARK {
                        break;
                    }
                    let mut events = Vec::new();
                    world.step(&input, &mut events);
                    let new = |e: &&Event| matches!(e, Event::LampStood { .. });
                    stood += events.iter().filter(new).count();
                    world.check_invariants().unwrap();
                    if i % 30 == 0 {
                        world.draw(&mut DrawList::default());
                    }
                    if i % 600 == 0 {
                        again(&world).check_invariants().unwrap();
                    }
                }
                println!("{start}: {stood} lamps stood");
            })
        });
    let runs: Vec<_> = runs.collect();
    runs.into_iter().for_each(|t| t.join().unwrap());
}

/// Down on the planet, a lamp by a row and seeds in its light, and another sent for a stroll
/// along the long row, with the buttons alone. RECORD=file writes them as a script, for
/// `sim run --script`.
#[test]
fn a_first_row_by_the_buttons_alone() {
    let mut world = at("dark_land");
    let mut taken = Vec::new();
    let mut go = |world: &mut World, input: Input| {
        world.step(&input, &mut Vec::new());
        world.check_invariants().unwrap();
        taken.push(input);
    };
    let walk = |world: &mut World, to: Vec2, near: f32, go: &mut dyn FnMut(&mut World, Input)| {
        let mut steps = 0;
        while let Some(input) = Bot::toward(world, to, near) {
            go(world, input);
            steps += 1;
            assert!(
                steps < 60 * 30,
                "never at {to:?}, but {:?}",
                world.farmer.pos
            );
        }
        for _ in 0..14 {
            go(world, Input::NONE);
        }
    };
    for _ in 0..240 {
        go(&mut world, Input::NONE);
    }
    let rack = world.rack().unwrap() + vec2(0.0, 18.0);
    let first = beside(&world) + vec2(3.0 * T, 0.0);
    for (to, input, held) in [
        (rack, A, true),
        (first, A, false),
        (rack, A, true),
        (vec2(17.0 * T, RING_Y - 38.0), B, false),
    ] {
        walk(&mut world, to, 8.0, &mut go);
        println!("{:?} at {to:?}", world.chore());
        go(&mut world, input);
        for _ in 0..24 {
            go(&mut world, Input::NONE);
        }
        assert_eq!(world.night.held, held, "at {to:?}");
    }
    let lamps = &world.night.works.lamps;
    assert_eq!((lamps.len(), lamps[1].strolls), (2, true));
    // along the row in its light, planting and then watering
    let row = 13..18;
    for _ in 0..2 {
        for t in row.clone() {
            let to = world.map().tile_at(t) + vec2(0.0, 4.0);
            let mut steps = 0;
            while let Some(input) = Bot::toward(&world, to, 10.0) {
                go(&mut world, input);
                steps += 1;
                assert!(steps < 60 * 30, "never at {to:?}");
            }
            for _ in 0..70 {
                let tile = &world.tiles[t];
                if tile.crop.is_none() || tile.wet <= 0.0 {
                    go(&mut world, A);
                }
            }
        }
    }
    let to = world.map().tile_at(15) + vec2(0.0, 130.0);
    walk(&mut world, to, 10.0, &mut go);
    for _ in 0..600 {
        go(&mut world, Input::NONE);
    }
    let grows = row.filter(|&t| world.tiles[t].stage > 0).count();
    assert!(grows >= 4, "{grows} grow");
    if let Ok(file) = std::env::var("RECORD") {
        std::fs::write(file, script(&taken)).unwrap();
    }
}
