//! The old lamp works under Nightcap: lamps that are wound up, moths that can't leave them alone,
//! dust that comes together again, and Mothilda; the young moths that light the farm once she has
//! gone; and the metal from there, cut and welded on robots and the tractor.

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

/// In there, with the small ones gone already and Mothilda fast asleep.
fn quiet(start: &str) -> World {
    let mut world = at(start);
    world.mine.pests = waves(world.planet, 0);
    world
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

fn count(events: &[Event], pass: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| pass(e)).count()
}

fn den(world: &mut World) -> &mut Den {
    world.den.as_mut().unwrap()
}

/// Lights a lamp, whoever did it.
fn light(world: &mut World, i: usize) {
    let burns = world.tuning.wick_burns;
    let wick = &mut den(world).wicks[i];
    (wick.left, wick.cool, wick.since) = (burns, 0.0, 0.0);
}

#[test]
fn every_start_steps_and_draws() {
    for start in [
        "metal",
        "metal_boss",
        "metal_works",
        "metal_mouth",
        "metal_bell",
        "metal_raid",
        "metal_farm",
        "metal_work",
        "metal_bench",
        "metal_cut",
        "metal_weld",
    ] {
        let mut world = at(start);
        for _ in 0..8 {
            hold(&mut world, Input::NONE, 40);
            let mut list = DrawList::default();
            world.draw(&mut list);
            assert!(!list.is_empty(), "{start} draws nothing");
        }
    }
}

/// One swing winds a lamp up. It burns, goes out by itself, and has to cool.
#[test]
fn a_swing_winds_up_a_lamp() {
    let mut world = quiet("metal");
    let lamp = wicks(DARK)[4];
    den(&mut world).pos = lamp + vec2(0.0, 40.0);
    let i = den(&mut world).wicks.iter().position(|w| w.at == lamp);
    let wick = |w: &World| w.den.as_ref().unwrap().wicks[i.unwrap()];
    assert!(wick(&world).ready());
    let mut events = hold(&mut world, A, 1);
    events.extend(hold(&mut world, Input::NONE, 40));
    assert_eq!(count(&events, |e| matches!(e, Event::WickLit { .. })), 1);
    assert!(wick(&world).lit());
    let burns = (world.tuning.wick_burns * 60.0) as u32;
    let events = hold(&mut world, Input::NONE, burns);
    assert_eq!(count(&events, |e| matches!(e, Event::WickOut { .. })), 1);
    // a swing does nothing for it now
    assert!(!wick(&world).lit() && !wick(&world).ready());
    let mut events = hold(&mut world, A, 1);
    events.extend(hold(&mut world, Input::NONE, 40));
    assert_eq!(count(&events, |e| matches!(e, Event::WickLit { .. })), 0);
    let cools = (world.tuning.wick_cools * 60.0) as u32;
    hold(&mut world, Input::NONE, cools);
    assert!(wick(&world).ready());
}

/// A moth near a lit lamp flies at it and drops, and one in the dark does not.
#[test]
fn a_moth_cannot_leave_a_lamp_alone() {
    let dazed = |lit: bool| {
        let mut world = at("metal");
        den(&mut world).pos = lairs(floor_plan(DARK, 0))[0] - vec2(140.0, 20.0);
        let mut events = Vec::new();
        for n in 0..60 * 9 {
            den(&mut world).safe = 9.0;
            if lit && n % 60 == 0 {
                for i in 0..den(&mut world).wicks.len() {
                    light(&mut world, i);
                }
            }
            events.extend(hold(&mut world, Input::NONE, 1));
        }
        count(&events, |e| matches!(e, Event::Dazzled { .. }))
    };
    assert_eq!(dazed(false), 0);
    println!("{}", dazed(true));
    assert!(dazed(true) >= 2);
}

/// In the dark a wrench only blows a dust bunny apart. By lamplight it is done for.
#[test]
fn dust_comes_together_again_but_by_lamplight() {
    let blows = |lit: bool| {
        let mut world = at("metal");
        // the second lot, where the most of them are
        world.mine.pests = 1;
        let lair = lairs(floor_plan(DARK, 0))[1];
        den(&mut world).pos = lair + vec2(130.0, 0.0);
        let (mut puffs, mut gone) = (0, 0);
        for n in 0..60 * 40 {
            den(&mut world).safe = 9.0;
            if lit {
                for i in 0..den(&mut world).wicks.len() {
                    light(&mut world, i);
                }
            }
            let near = {
                let den = den(&mut world);
                den.pests.retain(|p| p.kind == Vermin::Fluff);
                let at = den.pos;
                for p in &mut den.pests {
                    if p.act == Antic::Flat {
                        // it never misses: only the light counts here
                        p.act = Antic::Roam;
                    }
                }
                den.pests.iter().any(|p| p.pos.distance(at) < 70.0)
            };
            let events = hold(
                &mut world,
                Input {
                    a: near && n % 2 == 0,
                    ..Input::NONE
                },
                1,
            );
            puffs += count(&events, |e| matches!(e, Event::Puffed { .. }));
            gone += count(&events, |e| matches!(e, Event::Swatted { .. }));
        }
        (puffs, gone)
    };
    let (dark, bright) = (blows(false), blows(true));
    assert!(dark.0 > 2 && dark.1 == 0, "in the dark {dark:?}");
    assert!(bright.1 >= 2, "by lamplight {bright:?}");
}

/// A lit lamp is more than Mothilda can resist: it costs her more than any wrench does, and she
/// lies there for the farmer.
#[test]
fn mothilda_flies_into_a_lit_lamp() {
    let mut world = quiet("metal_boss");
    let (full, ram) = (world.brute_hits(0), world.tuning.ram);
    let mut events = Vec::new();
    // up she gets
    den(&mut world).rouse = 0.0;
    let foe = den(&mut world).foe.as_mut().unwrap();
    (foe.act, foe.spent, foe.high) = (Brutal::Stomp, 0.0, 90.0);
    let from = foe.pos;
    den(&mut world).pos = from + vec2(-40.0, 420.0);
    let near = |w: &Wick| w.at.distance(from);
    let wicks = den(&mut world).wicks.clone();
    let i = (0..wicks.len())
        .min_by(|&a, &b| near(&wicks[a]).total_cmp(&near(&wicks[b])))
        .unwrap();
    light(&mut world, i);
    for _ in 0..60 * 6 {
        den(&mut world).safe = 9.0;
        events.extend(hold(&mut world, Input::NONE, 1));
        if events.iter().any(|e| matches!(e, Event::Dazzled { .. })) {
            break;
        }
    }
    let foe = den(&mut world).foe.clone().unwrap();
    assert_eq!(foe.left, full - ram, "{foe:?}");
    assert!(foe.open() && foe.held > 0.0, "{foe:?}");
    assert!(!den(&mut world).wicks[i].lit());
}

/// Her wings push whoever is there and blow the lamps out, and hurt nobody.
#[test]
fn her_wings_only_blow() {
    let mut world = quiet("metal_boss");
    den(&mut world).rouse = 0.0;
    let foe = den(&mut world).foe.as_mut().unwrap();
    (foe.act, foe.spent, foe.high) = (Brutal::Stomp, 0.0, 90.0);
    // the next time it is her wings
    foe.turns = 2;
    let at = foe.pos + vec2(0.0, 110.0);
    den(&mut world).pos = at;
    let hearts = den(&mut world).hearts;
    let mut lit = Vec::new();
    let mut blown = false;
    for _ in 0..60 * 5 {
        let foe = den(&mut world).foe.clone().unwrap();
        if foe.lash && !foe.landed && lit.is_empty() {
            for i in 0..den(&mut world).wicks.len() {
                if den(&mut world).wicks[i].at.distance(foe.pos) < 300.0 {
                    light(&mut world, i);
                    lit.push(i);
                }
            }
        }
        let events = hold(&mut world, Input::NONE, 1);
        blown |= events.iter().any(|e| matches!(e, Event::Gusted { .. }));
        if blown {
            break;
        }
    }
    assert!(blown && !lit.is_empty());
    hold(&mut world, Input::NONE, 12);
    let den = den(&mut world);
    assert!(lit.iter().all(|&i| !den.wicks[i].lit()));
    assert!(den.pos.distance(at) > 25.0, "{:?} from {at:?}", den.pos);
    assert_eq!(den.hearts, hearts);
}

/// She comes down where somebody stood as she let go: who steps aside loses nothing.
#[test]
fn she_comes_down_where_you_stood() {
    let run = |aside: bool| {
        let mut world = quiet("metal_boss");
        den(&mut world).rouse = 0.0;
        let hearts = den(&mut world).hearts;
        let foe = den(&mut world).foe.as_mut().unwrap();
        (foe.act, foe.spent) = (Brutal::Stomp, 0.0);
        let at = foe.pos + vec2(0.0, 240.0);
        den(&mut world).pos = at;
        for _ in 0..60 * 8 {
            let foe = den(&mut world).foe.clone().unwrap();
            let comes = foe.act == Brutal::Swipe && !foe.landed;
            let input = Input {
                down: comes && aside,
                ..Input::NONE
            };
            let events = hold(&mut world, input, 1);
            if events.iter().any(|e| matches!(e, Event::Flopped { .. })) {
                let foe = den(&mut world).foe.clone().unwrap();
                assert!(foe.open(), "{foe:?}");
                return hearts - den(&mut world).hearts;
            }
        }
        panic!("she never came down");
    };
    assert_eq!((run(true), run(false)), (0, 1));
}

/// Crops that something lights, and those that sleep.
fn awake(world: &World) -> usize {
    (0..world.tiles.len())
        .filter(|&i| world.tiles[i].crop.is_some() && !world.sleeps(i))
        .count()
}

/// With the works cleared, three young moths move up to the farm, and crops wake where they are.
#[test]
fn the_young_moths_light_the_farm() {
    let mut world = quiet("metal_boss");
    world.tuning.hearts = 99;
    den(&mut world).hearts = 99;
    let mut bot = Bot::new();
    for _ in 0..60 * 120 {
        if world.mine.cleared {
            break;
        }
        let input = bot.input(&world);
        hold(&mut world, input, 1);
    }
    assert!(world.mine.cleared);
    let n = world.tuning.moths as usize;
    assert_eq!(world.night.works.moths.len(), n);
    world.den = None;
    world.scene = Scene::Farm;
    // full fields, and nobody at work who would change them
    world.robots.clear();
    let mut without = world.clone();
    for w in [&mut world, &mut without] {
        for tile in &mut w.tiles {
            tile.clear();
            tile.tilled = true;
            tile.plant(Crop::PAIRS[DARK as usize][0]);
            tile.wet = 30.0;
        }
    }
    without.night.works.moths.clear();
    // time to get there
    hold(&mut world, Input::NONE, 60 * 14);
    hold(&mut without, Input::NONE, 60 * 14);
    assert!(world.night.works.moths.iter().all(|m| m.shines));
    let (with, plain) = (awake(&world), awake(&without));
    assert!(with >= plain + 9, "{with} awake with them, {plain} without");
    // no two of them light the same crops
    let moths = &world.night.works.moths;
    for (i, a) in moths.iter().enumerate() {
        for b in &moths[..i] {
            assert!(world.globe().distance(a.to, b.to) > 90.0, "{moths:?}");
        }
    }
    // a save holds them
    let again = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert_eq!(again.night.works.moths.len(), n);
    // and they keep at it while the farmer is on another planet
    world.flown = 0b11111;
    fly(&mut world, 0);
    hold(&mut world, Input::NONE, 60 * 5);
    let left = world.away.iter().find(|l| l.planet == DARK).unwrap();
    assert!(left.mine.cleared);
    fly(&mut world, DARK);
    assert_eq!(world.night.works.moths.len(), n);
}

/// By their light a farm with a crew at work brings in a good deal more, seen or not.
#[test]
fn a_farm_with_moths_brings_in_more() {
    let brings = |moths: bool| {
        let mut world = at("metal_bell");
        let door = world.map().cave.unwrap();
        for i in 0..world.tuning.moths * u32::from(moths) {
            let at = door + vec2(i as f32 * 26.0, 20.0);
            world.night.works.moths.push(Moth {
                at,
                to: at,
                shines: false,
            });
        }
        let has = |w: &World| (w.cargo.iter().chain(&w.store)).sum::<u32>();
        let had = has(&world);
        hold(&mut world, Input::NONE, 60 * 180);
        has(&world) - had
    };
    let (with, without) = (brings(true), brings(false));
    assert!(
        with * 10 > without * 12,
        "{with} with them, {without} without"
    );
}

/// With nothing to light they go round a lamp, and leave it for the first crop.
#[test]
fn a_moth_goes_where_there_is_something_to_light() {
    let mut world = at("metal_farm");
    world.robots.clear();
    for tile in &mut world.tiles {
        tile.clear();
    }
    hold(&mut world, Input::NONE, 60 * 4);
    assert!(world.night.works.moths.iter().all(|m| !m.shines));
    let tile = PLOT * 2 + 20;
    world.tiles[tile].tilled = true;
    world.tiles[tile].plant(Crop::PAIRS[DARK as usize][0]);
    world.tiles[tile].wet = 60.0;
    assert!(world.sleeps(tile));
    hold(&mut world, Input::NONE, 60 * 20);
    assert!(!world.sleeps(tile), "{:?}", world.night.works.moths);
}

/// Every place the farmer needs to get on with the game does without metal, and there is always
/// more of it: enough for all there is to make of it, some day.
#[test]
fn nobody_is_ever_stuck_without_metal() {
    let world = at("metal_works");
    let all = ores(floor_plan(DARK, 0));
    let veins = all.iter().filter(|o| o.0 == Ore::Metal).count();
    assert!(veins >= 4);
    // one time round to empty the glasses makes a piece of a robot's, and two of the tractor's
    let round = veins as u32 * world.tuning.glass;
    assert!(round >= world.tuning.iron_prices[1] * 2, "{round}");
    // a farm with nobody made of metal and none of it, whose rocket is filled as ever
    let mut world = at("parts_page");
    assert!(!world.knows_metal());
    assert_eq!(world.metal_left(), 0);
    let places = world.forge_places();
    for i in 0..places {
        world.pick = i;
        hold(&mut world, Input::NONE, 1);
        let mut list = DrawList::default();
        world.draw(&mut list);
    }
    assert!((0..5).all(|ore| ore > 3 || world.tuning.boons.len() == 3));
}

/// Cuts and welds what is on the bench by a steady hand, or off the chalk by so many pixels.
fn make(world: &mut World, off: i32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..60 * 40 {
        if world.scene != Scene::Weld {
            return events;
        }
        let cutting = world.weld.as_ref().unwrap().cutting();
        let mut input = weld(world);
        if cutting && off != 0 {
            // so far off the chalk, a spot every four steps, whatever comes of it
            let k = world.weld.as_ref().unwrap();
            let spot = (k.steps as usize / 4).checked_sub(10);
            if let Some(q) = spot.and_then(|i| k.points.get(i)) {
                input.pointer = Some((q.x as i32 + off, q.y as i32 + off));
            }
        }
        events.extend(hold(world, input, 1));
    }
    panic!("never done: {:?}", world.scene);
}

/// From the bench to a robot that holds more: nothing is paid before the piece holds.
#[test]
fn a_belly_of_metal_is_cut_out_and_welded_on() {
    let mut world = at("metal_bench");
    let id = world.forge.smith.on.unwrap();
    let robot = |w: &World| w.robot(id).unwrap().clone();
    let (had, room) = (world.metal_left(), world.room_of(&robot(&world)));
    let hearts = world.tuning.hearts_of(&robot(&world).made.unwrap());
    hold(&mut world, Input::NONE, 10);
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Weld);
    // off in the middle of it: the sheet still lies there
    hold(&mut world, Input::NONE, 30);
    press(
        &mut world,
        Input {
            b: true,
            ..Input::NONE
        },
    );
    assert_eq!((world.scene, world.metal_left()), (Scene::Smith, had));
    hold(&mut world, Input::NONE, 10);
    press(&mut world, A);
    let events = make(&mut world, 0);
    assert_eq!(world.scene, Scene::Smith);
    assert_eq!(count(&events, |e| matches!(e, Event::CutOut { .. })), 1);
    let on = Event::IronOn { iron: Iron::Belly };
    assert_eq!(count(&events, |e| *e == on), 1);
    assert_eq!(world.metal_left(), had - world.tuning.iron_prices[0]);
    let fit = robot(&world).made.unwrap().irons[0];
    assert!(fit > 0.85, "{fit}");
    assert!(world.room_of(&robot(&world)) > room);
    assert!(world.tuning.hearts_of(&robot(&world).made.unwrap()) > hearts);
    // a crooked one fits worse, and the better of the two stays on
    let mut second = at("metal_bench");
    hold(&mut second, Input::NONE, 10);
    press(&mut second, A);
    make(&mut second, 24);
    let poor = second.robot(id).unwrap().made.unwrap().irons[0];
    assert!(poor > 0.0 && poor < fit - 0.2, "{poor} against {fit}");
    hold(&mut second, Input::NONE, 10);
    press(&mut second, A);
    make(&mut second, 0);
    let better = second.robot(id).unwrap().made.unwrap().irons[0];
    assert!(better > poor);
    // a save holds it, and the metal that went into it
    let again = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert_eq!(again.robot(id).unwrap().made, robot(&world).made);
    assert_eq!(again.metal_left(), world.metal_left());
}

/// What each piece does for a robot, a poor one half as much.
#[test]
fn metal_makes_a_robot_better() {
    let world = at("metal_bench");
    let plain = world.crew().nth(2).unwrap().made.unwrap();
    let with = |slot: usize, fit: f32| {
        let mut make = plain;
        make.irons[slot] = fit;
        make
    };
    let k = &world.tuning;
    let share = |of: f32, plain: f32| of / plain - 1.0;
    let pace = |make: Make| share(world.speed_on(&make, false), world.speed_on(&plain, false));
    let hands = |make: Make| share(world.hands_on(&make), world.hands_on(&plain));
    assert!((pace(with(1, 1.0)) - k.iron_pace).abs() < 0.001);
    assert!((hands(with(2, 1.0)) - k.iron_hands).abs() < 0.001);
    assert!((pace(with(1, 0.01)) - k.iron_pace * 0.505).abs() < 0.001);
    assert_eq!((pace(with(2, 1.0)), hands(with(0, 1.0))), (0.0, 0.0));
    for body in RobotBody::ALL {
        for kind in Kind::ALL {
            let of = |fit| {
                k.holds(
                    &Make {
                        body,
                        ..with(0, fit)
                    },
                    kind,
                )
            };
            assert!(of(1.0) >= of(0.2) && of(0.2) > of(0.0), "{body:?} {kind:?}");
        }
    }
}

/// Taken apart, a robot gives back the metal that is in it.
#[test]
fn a_robot_of_metal_gives_it_back() {
    let mut world = at("metal_work");
    world.farmer.driving = false;
    world.farmer.pos = world.forge_at() + vec2(-4.0, 42.0);
    let left = world.metal_left();
    // with a chip in it as well, that lands back in its box
    let id = world.crew().next().unwrap().id;
    let r = world.robots.iter_mut().find(|r| r.id == id).unwrap();
    r.order.rule = Some(space_farmer::Rule::default());
    let spare = world.forge.chips.spare;
    let r = world.crew().next().unwrap();
    let pieces = r
        .made
        .unwrap()
        .irons
        .iter()
        .filter(|&&fit| fit > 0.0)
        .count() as u32;
    assert!(pieces > 1);
    hold(&mut world, Input::NONE, 2);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 20);
    assert_eq!(world.scene, Scene::Forge);
    world.pick = CREW;
    press(&mut world, A);
    let events = press(&mut world, A);
    assert!(events.contains(&Event::TookApart));
    let price = world.tuning.iron_prices[0];
    assert_eq!(world.metal_left(), left + pieces * price);
    assert_eq!(world.forge.chips.spare, [spare[0] + 1, spare[1]]);
}

/// Metal wheels never crack, and are faster; a hopper sows what the plow goes over.
#[test]
fn the_tractor_plows_and_sows_at_once() {
    let drive = |irons: [f32; 2]| {
        let mut world = at("metal_work");
        world.robots.clear();
        world.forge.tractor = irons;
        world.tractor.strength = 5;
        let from = world.tractor.pos.x;
        let right = Input {
            right: true,
            ..Input::NONE
        };
        let events = hold(&mut world, right, 60 * 4);
        let sown = count(&events, |e| matches!(e, Event::Planted { .. }));
        let plowed = count(&events, |e| matches!(e, Event::Plowed { .. }));
        (
            world.tractor.pos.x - from,
            plowed,
            sown,
            world.tractor.strength,
        )
    };
    let plain = drive([0.0, 0.0]);
    assert_eq!((plain.1, plain.2, plain.3), (5, 0, 0), "it cracked as ever");
    let (far, plowed, sown, strength) = drive([1.0, 1.0]);
    assert!(
        plowed > 12 && strength == 5,
        "{plowed} plowed, {strength} left"
    );
    assert!(sown >= plowed, "{sown} of {plowed}");
    assert!(far > plain.0);
    // a poor hopper spills some of it
    let poor = drive([1.0, 0.2]);
    assert!(poor.2 < sown && poor.2 * 2 >= sown, "{} of {sown}", poor.2);
}

/// The page takes any buttons at all.
#[test]
fn the_metal_page_takes_any_buttons() {
    let mut world = at("metal_bench");
    let mut s = 11u32;
    let mut made = 0;
    for n in 0..6000 {
        s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let r = s >> 16;
        let mut input = Input::NONE;
        if world.scene == Scene::Farm {
            world.farmer.pos = world.forge_at() + vec2(-4.0, 42.0);
            input.a = n % 8 == 0;
        } else if n % 3 == 0 {
            match r % 9 {
                0 | 1 => input.up = true,
                2 | 3 => input.down = true,
                4 => input.right = true,
                5 => input.left = true,
                6 if r.is_multiple_of(5) => input.b = true,
                _ => input.a = true,
            }
        }
        if r.is_multiple_of(97) {
            input = Input {
                mouse_left: true,
                pointer: Some(((r % 1280) as i32, (r % 720) as i32)),
                ..Input::NONE
            };
        }
        let events = hold(&mut world, input, 1);
        made += count(&events, |e| matches!(e, Event::WeldBegan));
        if n % 40 == 0 {
            world.draw(&mut DrawList::default());
        }
    }
    assert!(made > 0);
}

/// Every save from before has no metal, no cave under Nightcap and robots with nothing on them.
/// They get the cave with its lamps cold, and lose nothing.
#[test]
fn old_saves_get_the_lamp_works() {
    for (name, text) in [
        ("three_farm", include_str!("saves/three_farm.json")),
        ("four_routes", include_str!("saves/four_routes.json")),
        ("moss_deep", include_str!("saves/moss_deep.json")),
    ] {
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        assert_eq!((world.metal_left(), world.forge.tractor), (0, [0.0; 2]));
        assert!(world.crew().all(|r| r.made.unwrap().irons == [0.0; 3]));
        world.farmer.pos = HOME;
        world.flown = 0b11111;
        fly(&mut world, DARK);
        assert_eq!(world.planet, DARK, "{name}");
        assert!(!world.mine.cleared && world.night.works.moths.is_empty());
        assert_eq!(world.mine.works.len(), ores(floor_plan(DARK, 0)).len());
        world.farmer.pos = world.mouth().unwrap();
        world.farmer.busy = 0.0;
        // whoever has no wrench yet stays out
        if world.wrench() {
            press(&mut world, A);
            hold(&mut world, Input::NONE, 90);
            assert_eq!(world.scene, Scene::Cave, "{name}");
            assert!(den(&mut world).wicks.iter().all(Wick::ready));
        }
    }
}

/// The way in, from the farm over it, and out again.
#[test]
fn one_walks_in_and_out() {
    let mut world = at("metal_mouth");
    world.farmer.pos = world.mouth().unwrap();
    press(&mut world, A);
    hold(&mut world, Input::NONE, 90);
    assert_eq!(world.scene, Scene::Cave);
    let door = floor_plan(DARK, 0).len() as f32 * T;
    den(&mut world).pos.y = door - 40.0;
    den(&mut world).safe = 9.0;
    let down = Input {
        down: true,
        ..Input::NONE
    };
    hold(&mut world, down, 120);
    assert_eq!(world.scene, Scene::Farm);
}
