//! The biology table: what is caught at it, what it does to a crop, and who asks for that.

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

/// The same ground, with nothing on it.
fn tilled(tile: &Tile) -> Tile {
    let mut tile = tile.clone();
    tile.clear();
    tile.tilled = true;
    tile.wet = 0.0;
    tile
}

/// A farm with nobody and nothing on it but the farmer, and all six quirks caught for all.
fn bare() -> World {
    let mut world = at("farm");
    world.robots.clear();
    for tile in &mut world.tiles {
        *tile = tilled(tile);
    }
    world.lab.open = true;
    world.lab.known = Quirks::of(&Quirk::ALL);
    world.lab.caught = [world.lab.known; CROPS];
    world
}

/// Something on a tile, as far along as asked, and wet.
fn grow(world: &mut World, i: usize, crop: Crop, quirks: &[Quirk], stage: u8) {
    let tile = &mut world.tiles[i];
    tile.plant(crop);
    tile.quirks = Quirks::of(quirks);
    tile.stage = stage;
    tile.wet = 1000.0;
}

fn to_the_table(world: &mut World) {
    world.farmer.pos = world.table().unwrap() + vec2(0.0, 30.0);
    world.farmer.facing = Facing::Up;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Lab));
    press(world, A);
    assert_eq!(world.scene, Scene::Lab);
    hold(world, Input::NONE, 10);
}

/// Uses one of the places on the page, as the arrows or the mouse would have chosen it.
fn choose(world: &mut World, place: u32) -> Vec<Event> {
    world.pick = place;
    press(world, A)
}

fn jar(quirk: Quirk) -> u32 {
    JARS + quirk as u32
}

/// Under the lens until the third is caught, through the buttons.
fn catch(world: &mut World) -> Vec<Event> {
    assert_eq!(world.scene, Scene::Lens);
    let mut events = Vec::new();
    for i in 0..60 * 60 {
        events.extend(hold(world, chase(world, i % 2 == 0), 1));
        if world.scene != Scene::Lens {
            hold(world, Input::NONE, 10);
            return events;
        }
    }
    panic!("a minute under the lens: {:?}", world.lens);
}

fn basket(world: &mut World, crop: usize, n: u32, quirks: &[Quirk]) {
    world.farmer.basket = Crops::pair(world.planet, [0, 0]);
    world.farmer.odds = Odds::default();
    let crop = world.pair()[crop];
    world.farmer.basket[crop] = n;
    world.farmer.odds.add(crop as usize, Quirks::of(quirks), n);
}

#[test]
fn the_new_starts_step_and_draw() {
    for start in [
        "lab",
        "bench",
        "lens",
        "quirks",
        "quirks_night",
        "moss_quirks",
    ] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 60 * 8);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
    }
}

/// The box says what opens it, and does nothing until then.
#[test]
fn the_box_opens_once_the_rocket_holds_enough() {
    let mut world = at("farm");
    world.robots.clear();
    world.lab = Lab::default();
    // back on Pebble from two others: the third planet of the farmer's opens it
    world.flown = 0b110;
    assert_eq!(world.farms(), world.tuning.lab_at[0]);
    world.cargo = Crops::pair(world.planet, [world.tuning.lab_at[1] - 1, 0]);
    world.by_robots = world.cargo.of(world.planet)[0];
    world.farmer.pos = world.table().unwrap() + vec2(0.0, 30.0);
    world.farmer.facing = Facing::Up;
    hold(&mut world, Input::NONE, 1);
    let shut = world.tuning.lab_at;
    assert_eq!(world.chore(), Err(Some(Stuck::Shut(shut))));
    assert_eq!(world.deals().len(), 6);
    world.farmer.basket = Crops::pair(world.planet, [1, 0]);
    world.farmer.pos = HOPPER + vec2(0.0, 30.0);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Tip));
    let events = hold(&mut world, A, 60);
    assert!(events.contains(&Event::LabOpened), "{events:?}");
    assert_eq!(world.lab.known, Quirks::of(&[Quirk::Big, Quirk::Hasty]));
    assert_eq!(world.deals().len(), 7);
}

/// From a jar on the shelf to seed in the hand, all by the buttons.
#[test]
fn a_quirk_is_caught_once_and_free_from_then_on() {
    let mut world = bare();
    world.lab.caught = [Quirks::NONE; CROPS];
    to_the_table(&mut world);
    assert!(choose(&mut world, jar(Quirk::Big)).contains(&Event::LensOpened));
    let crop = Crop::Melon;
    let events = catch(&mut world);
    let quirk = Quirk::Big;
    assert!(events.contains(&Event::Spliced { crop, quirk }));
    assert_eq!(world.scene, Scene::Lab);
    assert_eq!(world.lab.mix(crop), Quirks::of(&[quirk]));
    // out of the mix and in again, with no lens
    choose(&mut world, jar(quirk));
    assert!(world.lab.mix(crop).is_none());
    choose(&mut world, jar(quirk));
    assert!(world.lab.mix(crop).has(quirk));
    assert_eq!(world.scene, Scene::Lab);
    // the berries have not got it
    choose(&mut world, 1);
    assert!(world.lab.mix(Crop::Berry).is_none());
    assert_eq!(world.on_bench(), Crop::Berry);
    choose(&mut world, 0);
    // a second one, and no third
    choose(&mut world, jar(Quirk::Singing));
    catch(&mut world);
    let two = Quirks::of(&[Quirk::Big, Quirk::Singing]);
    assert_eq!(world.lab.mix(crop), two);
    assert!(choose(&mut world, jar(Quirk::Hasty)).contains(&Event::Refused));
    assert_eq!(world.bench.said, Some(Said::Full));
    assert_eq!(world.lab.mix(crop), two);
    // and that is what goes into the ground
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
    assert_eq!(world.in_hand(), two);
    let tile = 7;
    world.farmer.pos = world.map().tile_at(tile) + vec2(0.0, 14.0);
    world.farmer.busy = 0.0;
    hold(&mut world, Input::NONE, 1);
    let events = hold(&mut world, A, 40);
    assert!(events.iter().any(|e| matches!(e, Event::Planted { .. })));
    assert!(world.tiles.iter().any(|t| t.quirks == two));
}

/// Leaving a drop costs nothing, and the wrong germs only slow the hand.
#[test]
fn a_drop_can_be_left_and_nothing_is_lost() {
    let mut world = at("bench");
    let before = world.lab.clone();
    hold(&mut world, Input::NONE, 10);
    choose(&mut world, jar(Quirk::Hasty));
    assert_eq!(world.scene, Scene::Lens);
    hold(&mut world, Input::NONE, 60);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Lab);
    assert_eq!(
        (world.lab.known, world.lab.caught, world.lab.mix),
        (before.known, before.caught, before.mix)
    );
}

#[test]
fn odd_things_from_the_pocket_fill_the_jars() {
    for find in Find::ALL {
        let mut world = bare();
        world.lab.known = Quirks::of(&[Quirk::Big, Quirk::Hasty]);
        world.lab.caught = [Quirks::NONE; CROPS];
        world.town.life.pocket = [0; 8];
        to_the_table(&mut world);
        let place = FINDS + find as u32;
        assert!(choose(&mut world, place).contains(&Event::Refused));
        assert_eq!(world.bench.said, Some(Said::NoFind));
        world.town.life.pocket[find as usize] = 2;
        let quirk = germ_in(find);
        assert!(choose(&mut world, place).contains(&Event::FoundOut { quirk }));
        assert!(world.lab.known.has(quirk));
        assert_eq!(world.town.life.pocket[find as usize], 1);
        // the other goes back in the pocket
        choose(&mut world, place);
        assert_eq!(world.bench.said, Some(Said::Known(find)));
        assert_eq!(world.town.life.pocket[find as usize], 1);
    }
    // every quirk that is not there from the start is in two of them
    for quirk in [
        Quirk::Thrifty,
        Quirk::Glowing,
        Quirk::Singing,
        Quirk::Strolling,
    ] {
        let of = Find::ALL.into_iter().filter(|&f| germ_in(f) == quirk);
        assert_eq!(of.count(), 2, "{quirk:?}");
    }
}

#[test]
fn a_pinkroot_has_no_use_for_a_drink() {
    let mut world = at("moss_quirks");
    world.lab.mix = [Quirks::NONE; CROPS];
    to_the_table(&mut world);
    choose(&mut world, 1);
    assert!(choose(&mut world, jar(Quirk::Thrifty)).contains(&Event::Refused));
    assert_eq!(world.bench.said, Some(Said::NeverDrinks));
}

/// Steps until a tile is ripe.
fn ripens(quirks: &[Quirk], night: bool, wet: bool) -> Option<u32> {
    let mut world = bare();
    if night {
        world.town.life.time = (Part::Night.begins() + 0.02) * world.tuning.day;
    }
    grow(&mut world, 0, Crop::Melon, quirks, 0);
    if !wet {
        world.tiles[0].wet = 0.0;
    }
    world.tuning.stroll_after = 1e9;
    let most = if night { 60 * 25 } else { 60 * 400 };
    (0..most).find(|_| {
        world.step(&Input::NONE, &mut Vec::new());
        world.tiles[0].ripe().is_some()
    })
}

#[test]
fn big_is_slow_and_hasty_is_quick() {
    let plain = ripens(&[], false, true).unwrap() as f32;
    let k = Tuning::default();
    let near = |quirks: &[Quirk], times: f32| {
        let took = ripens(quirks, false, true).unwrap() as f32;
        assert!(
            (took / plain - times).abs() < 0.02,
            "{quirks:?} {took} {plain}"
        );
    };
    near(&[Quirk::Big], k.big_slow);
    near(&[Quirk::Hasty], 1.0 / k.hasty);
    near(&[Quirk::Big, Quirk::Hasty], k.big_slow / k.hasty);
    near(&[Quirk::Singing], 1.0);
    near(&[Quirk::Strolling], 1.0);
}

#[test]
fn a_thrifty_one_stays_wet_and_a_glowing_one_grows_dry_at_night() {
    let dry_after = |quirks: &[Quirk]| {
        let mut world = bare();
        grow(&mut world, 0, Crop::Melon, quirks, 1);
        world.tiles[0].wet = 5.0;
        (0..60 * 60)
            .find(|_| {
                world.step(&Input::NONE, &mut Vec::new());
                world.tiles[0].wet <= 0.0
            })
            .unwrap() as f32
    };
    let times = dry_after(&[Quirk::Thrifty]) / dry_after(&[]);
    assert!((times - Tuning::default().thrifty).abs() < 0.05, "{times}");
    let grown = |quirks: &[Quirk], part: Part| {
        let mut world = bare();
        world.town.life.time = (part.begins() + 0.02) * world.tuning.day;
        grow(&mut world, 0, Crop::Melon, quirks, 1);
        world.tiles[0].wet = 0.0;
        hold(&mut world, Input::NONE, 120);
        world.tiles[0].grown > 1.0
    };
    assert!(grown(&[Quirk::Glowing], Part::Night));
    assert!(!grown(&[Quirk::Glowing], Part::Noon));
    assert!(!grown(&[], Part::Night));
}

#[test]
fn a_big_one_counts_for_two_wherever_it_goes() {
    let mut world = bare();
    grow(&mut world, 0, Crop::Melon, &[Quirk::Big], RIPE);
    world.farmer.pos = world.map().tile_at(0) + vec2(0.0, 14.0);
    hold(&mut world, Input::NONE, 1);
    hold(&mut world, A, 30);
    assert_eq!(world.farmer.basket.of(world.planet), [2, 0]);
    assert_eq!(world.farmer.odds.count(Some(Quirk::Big), Some(0)), 2);
    world.farmer.pos = HOPPER + vec2(0.0, 30.0);
    world.farmer.busy = 0.0;
    hold(&mut world, Input::NONE, 1);
    let had = world.cargo.of(world.planet)[0];
    hold(&mut world, A, 40);
    assert_eq!(world.cargo.of(world.planet)[0], had + 2);
    assert_eq!(world.farmer.odds.all(), 0);
}

/// They climb out, walk to the nearest crate and jump in; with no room there they wait.
#[test]
fn a_strolling_one_brings_itself_in() {
    let mut world = bare();
    world.crates = [Crops::NONE; 2];
    let tiles = [0, 5, 30, 34, 50, 67];
    for i in tiles {
        grow(&mut world, i, Crop::Berry, &[Quirk::Strolling], RIPE);
    }
    let before = hold(&mut world, Input::NONE, 60);
    assert!(before.iter().all(|e| !matches!(e, Event::SetOff { .. })));
    hold(&mut world, Input::NONE, 60 * 60);
    let there: u32 = world.crates.iter().map(|c| c.of(world.planet)[1]).sum();
    assert_eq!(there, tiles.len() as u32, "{:?}", world.strollers);
    assert_eq!(world.lab.strolled, there);
    let odd: u32 = world.crate_odds.iter().map(|o| o.all()).sum();
    assert_eq!(odd, there);
    // full crates: nobody sets off, and nothing spoils
    let room = world.crate_room();
    world.crates = [Crops::pair(world.planet, [0, room]); 2];
    grow(&mut world, 3, Crop::Melon, &[Quirk::Strolling], RIPE);
    hold(&mut world, Input::NONE, 60 * 30);
    assert_eq!(world.tiles[3].ripe(), Some(Crop::Melon));
    world.crates[0] = Crops::pair(world.planet, [0, 0]);
    assert!(
        hold(&mut world, Input::NONE, 60 * 5)
            .iter()
            .any(|e| matches!(e, Event::SetOff { .. }))
    );
}

/// The foot in the air goes the way the crop goes, and the one on the ground stays put.
#[test]
fn a_strolling_one_faces_the_way_it_goes() {
    let mut world = bare();
    world.crates = [Crops::NONE; 2];
    for i in [0, 21, 45, 66] {
        grow(&mut world, i, Crop::Melon, &[Quirk::Strolling], RIPE);
    }
    let mut walked = 0;
    for _ in 0..60 * 40 {
        let was: Vec<(Vec2, f32, f32)> = world
            .strollers
            .iter()
            .map(|s| (s.pos, s.phase, s.age))
            .collect();
        hold(&mut world, Input::NONE, 1);
        for s in &world.strollers {
            // the ones that were there a step ago are known by their age
            let Some(before) = was.iter().find(|w| {
                (w.2 + 1.0 / 60.0 - s.age).abs() < 1e-3 && world.globe().distance(w.0, s.pos) < 3.0
            }) else {
                continue;
            };
            let moved = world.globe().delta(before.0, s.pos);
            if moved.length() < 0.2 {
                continue;
            }
            walked += 1;
            // blocked ones slide along what is in the way: they still go forward
            assert!(moved.dot(s.stride) > 0.0, "{moved:?} {s:?}");
            if moved.x.abs() > 0.8 {
                assert_eq!(s.face, moved.x.signum(), "{moved:?} {s:?}");
            }
        }
    }
    assert!(walked > 300, "{walked}");
}

#[test]
fn singing_hurries_the_robots_and_makes_a_tune() {
    let watered = |quirks: &[Quirk]| {
        let mut world = at("robots");
        world.robots.truncate(1);
        world.robots[0].wear = 0.0;
        for i in 0..world.tiles.len() {
            world.tiles[i] = tilled(&world.tiles[i]);
            grow(&mut world, i, Crop::Melon, quirks, 3);
            world.tiles[i].wet = 0.0;
        }
        world.tuning.stage = 1e6;
        let events = hold(&mut world, Input::NONE, 60 * 40);
        let n = events
            .iter()
            .filter(|e| matches!(e, Event::Watered { .. }))
            .count();
        n as f32
    };
    let (plain, sung) = (watered(&[]), watered(&[Quirk::Singing]));
    assert!(sung > plain * 1.15, "{plain} then {sung}");
    let mut world = bare();
    for i in 0..COLS {
        grow(&mut world, i, Crop::Melon, &[Quirk::Singing], RIPE);
    }
    world.farmer.pos = world.map().tile_at(3) + vec2(0.0, 40.0);
    let events = hold(&mut world, Input::NONE, 60 * 6);
    let sang: Vec<f32> = events
        .iter()
        .filter_map(|e| match e {
            Event::Sang { x, .. } => Some(*x),
            _ => None,
        })
        .collect();
    assert!(sang.len() >= 10, "{sang:?}");
    // one after the other along the row
    let steps = sang.windows(2).filter(|w| w[1] > w[0]).count();
    assert!(steps * 5 >= (sang.len() - 1) * 4 - 5, "{sang:?}");
}

#[test]
fn robots_know_quirky_seed_and_leave_the_quirky_ones_be() {
    let quirks = Quirks::of(&[Quirk::Big]);
    let mut world = at("robots");
    world.lab.known = Quirks::of(&Quirk::ALL);
    world.lab.caught[Crop::Melon as usize] = quirks;
    world.lab.mix[Crop::Melon as usize] = quirks;
    for tile in &mut world.tiles {
        *tile = tilled(tile);
    }
    for r in &mut world.robots {
        r.order.what = What::Either;
    }
    let planter = world
        .robots
        .iter()
        .position(|r| r.kind == Kind::Planter)
        .unwrap();
    world.robots[planter].order.what = What::QuirkyMelons;
    world.robots[planter].order.own = false;
    hold(&mut world, Input::NONE, 60 * 30);
    let grows: Vec<_> = world.tiles.iter().filter(|t| t.crop.is_some()).collect();
    assert!(grows.len() > 4);
    assert!(
        grows
            .iter()
            .all(|t| t.crop == Some(Crop::Melon) && t.quirks == quirks)
    );
    // the picker, told to take only what is plain
    let mut world = at("robots");
    for (i, tile) in world.tiles.iter_mut().enumerate() {
        tile.tilled = true;
        tile.plant(Crop::Berry);
        tile.stage = RIPE;
        if i % 2 == 0 {
            tile.quirks = quirks;
        }
    }
    for r in &mut world.robots {
        if r.kind == Kind::Picker {
            r.order.what = What::Plain;
        }
    }
    world.robots.retain(|r| r.kind == Kind::Picker);
    hold(&mut world, Input::NONE, 60 * 60);
    let left = |odd: usize| {
        let ripe = world.tiles.iter().skip(odd).step_by(2);
        ripe.filter(|t| t.ripe().is_some()).count()
    };
    assert_eq!(left(0), world.tiles.len() / 2);
    assert!(left(1) < world.tiles.len() / 2 - 4, "{}", left(1));
    assert_eq!(world.crate_odds.iter().map(|o| o.all()).sum::<u32>(), 0);
}

#[test]
fn the_stall_pays_for_the_quirk_of_the_day() {
    let mut world = at("robots");
    let quirk = world.talked_of();
    let other = world.lab.known.iter().find(|&q| q != quirk).unwrap();
    let [n, cogs] = world.tuning.stall_quirky;
    basket(&mut world, 0, n, &[other]);
    assert!(!world.can_trade(Deal::Quirky));
    basket(&mut world, 1, n + 1, &[quirk]);
    world.town.cogs = 0;
    world.farmer.pos = STALL + vec2(0.0, 10.0);
    world.farmer.facing = Facing::Up;
    hold(&mut world, Input::NONE, 1);
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Stall);
    hold(&mut world, Input::NONE, 10);
    let deal = Deal::Quirky;
    let row = world.deals().iter().position(|&d| d == deal).unwrap();
    let events = choose(&mut world, row as u32);
    assert!(events.contains(&Event::Traded { deal }), "{events:?}");
    assert_eq!(
        (world.town.cogs, world.farmer.basket),
        (cogs, Crops::pair(world.planet, [0, 1]))
    );
    assert_eq!(world.farmer.odds.all(), 1);
}

/// An ordinary trade takes the plain ones first.
#[test]
fn a_pie_takes_after_its_filling() {
    let mut world = at("robots");
    let n = world.tuning.pie_crops;
    basket(&mut world, 0, n, &[Quirk::Singing]);
    assert_eq!(world.filling(), Some(Quirk::Singing));
    basket(&mut world, 0, n, &[]);
    assert_eq!(world.filling(), None);
    world.town.flavor = Some(Quirk::Strolling);
    assert_eq!(world.taste(), None, "it has gone cold");
    world.town.warm = 10.0;
    assert_eq!(world.taste(), Some(Quirk::Strolling));
}

/// Speaks with somebody until they are done.
fn talk(world: &mut World, who: Who) -> Vec<Event> {
    let at = world.town.find(who).expect("not in town").pos;
    world.farmer.pos = world.globe().norm(at + vec2(-34.0, 12.0));
    world.farmer.facing = Facing::Right;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Talk(who)));
    let mut events = Vec::new();
    for i in 0..60 * 40 {
        let input = if i % 12 == 0 { A } else { Input::NONE };
        events.extend(hold(world, input, 1));
        if i > 12 && world.scene == Scene::Farm {
            return events;
        }
    }
    panic!("{who:?} never stops");
}

/// Every ask with another way through: with the quirky crops it is done on the spot, and with
/// fewer of them it is not.
#[test]
fn quirky_crops_are_another_way_through() {
    let mut ways = 0;
    for ask in Ask::ALL {
        let Some(i) = ask.instead().filter(|i| i.n > 0) else {
            continue;
        };
        ways += 1;
        let card = ask.card();
        let ready = |n: u32| {
            let mut world = at(["town", "moss_quirks", "main_town"][card.planet as usize]);
            world.robots.clear();
            world.town.met = [0b11111; space_farmer::PLANETS];
            for a in Ask::ALL {
                world.town.told[a as usize].stage = Stage::Done;
            }
            world.town.told[ask as usize] = Told {
                stage: Stage::Taken,
                ..Told::default()
            };
            world.town.cogs = 0;
            basket(&mut world, i.crop.unwrap_or(0), n, &[i.quirk]);
            world
        };
        let mut world = ready(i.n - 1);
        assert!(!world.has_instead(ask), "{ask:?}");
        // plain ones would not do as so few
        world = ready(i.n);
        world.farmer.odds = Odds::default();
        assert!(!world.has_instead(ask), "{ask:?}");
        world = ready(i.n);
        assert!(world.has_instead(ask), "{ask:?}");
        let events = talk(&mut world, card.who);
        assert_eq!(
            world.town.told(ask).stage,
            Stage::Done,
            "{ask:?} {events:?}"
        );
        assert!(world.town.cogs >= card.pay + i.more, "{ask:?}");
        assert_eq!(world.farmer.carries(), 0, "{ask:?}");
    }
    assert_eq!(ways, 5);
}

/// The ones that hand nothing over: what the quirk does counts by itself.
#[test]
fn a_lamp_that_grows_and_crops_that_walk_count_too() {
    let mut world = bare();
    let taken = |world: &mut World, ask: Ask, from: u32| {
        world.town.told[ask as usize] = Told {
            stage: Stage::Taken,
            from,
            ..Told::default()
        };
    };
    taken(&mut world, Ask::Light, 0);
    assert!(!world.ready(Ask::Light));
    grow(&mut world, 9, Crop::Berry, &[Quirk::Glowing], 0);
    assert!(!world.ready(Ask::Light), "a seed is no lamp yet");
    grow(&mut world, 9, Crop::Berry, &[Quirk::Glowing], RIPE);
    assert!(world.ready(Ask::Light));
    let so_far = world.by_robots;
    taken(&mut world, Ask::FeetUp, so_far);
    world.lab.strolled += 4;
    assert_eq!(world.progress(Ask::FeetUp).0, 12);
}

#[test]
fn blip_wants_something_weird() {
    let mut world = at("main_town");
    world.robots.clear();
    for v in &mut world.town.folk {
        if v.who != Who::Blip {
            v.place = Where::Home;
        }
    }
    for a in Ask::ALL {
        world.town.told[a as usize].stage = Stage::Done;
    }
    world.town.told[Ask::Weird as usize] = Told::default();
    world.town.cogs = 0;
    world.farmer.basket = Crops::pair(world.planet, [2, 0]);
    world.farmer.odds = Odds::default();
    // he asks only somebody with a table
    let shut = {
        let mut world = world.clone();
        world.lab = Lab::default();
        world.next_ask(Who::Blip)
    };
    assert_eq!(shut, None);
    let events = talk(&mut world, Who::Blip);
    let ask = Ask::Weird;
    assert!(events.contains(&Event::AskTaken { ask }), "{events:?}");
    talk(&mut world, Who::Blip);
    assert_eq!(
        world.town.told(ask).stage,
        Stage::Taken,
        "plain ones are not"
    );
    assert_eq!(world.farmer.basket.of(world.planet), [2, 0]);
    let first = world.pair()[0] as usize;
    world
        .farmer
        .odds
        .add(first, Quirks::of(&[Quirk::Thrifty]), 1);
    talk(&mut world, Who::Blip);
    assert_eq!(world.town.told(ask).stage, Stage::Done);
    assert_eq!(
        (world.town.cogs, world.farmer.basket),
        (15, Crops::pair(world.planet, [1, 0]))
    );
}

type Fields = BTreeMap<String, Save>;

#[test]
fn a_save_keeps_every_quirk() {
    for start in ["lab", "quirks", "moss_quirks", "bench", "lens"] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 60 * 7);
        if start == "quirks" {
            assert!(!world.strollers.is_empty(), "nobody is under way");
        }
        let save = world.save().unwrap();
        let back = World::load(1, Tuning::default(), &save).unwrap();
        assert_eq!(back.lab, world.lab, "{start}");
        assert_eq!(back.farmer.odds, world.farmer.odds, "{start}");
        assert_eq!(back.crate_odds, world.crate_odds, "{start}");
        assert_eq!(back.strollers.len(), world.strollers.len(), "{start}");
        assert_eq!(back.town.flavor, world.town.flavor, "{start}");
        for (a, b) in back.tiles.iter().zip(&world.tiles) {
            assert_eq!((a.crop, a.stage, a.quirks), (b.crop, b.stage, b.quirks));
        }
        assert_eq!(back.save().unwrap(), save, "{start}");
        back.check_invariants().unwrap();
    }
}

/// A save as the game wrote it before there was a table: nothing it knew is lost, and the box
/// opens with the next crops once it is due.
#[test]
fn a_save_from_before_the_table_loads() {
    for start in ["robots", "farm", "meadow"] {
        let world = at(start);
        let mut old: Fields = world.save().unwrap().read().unwrap();
        for new in ["lab", "crate_odds", "strollers"] {
            assert!(old.remove(new).is_some(), "{new}");
        }
        let mut town: Fields = old["town"].read().unwrap();
        assert!(town.remove("flavor").is_some());
        let mut told: Vec<Save> = town["told"].read().unwrap();
        told.truncate(16);
        town.insert("told".into(), Save::of(&told));
        old.insert("town".into(), Save::of(&town));
        let mut farmer: Fields = old["farmer"].read().unwrap();
        for new in ["quirky", "odds"] {
            assert!(farmer.remove(new).is_some(), "{new}");
        }
        old.insert("farmer".into(), Save::of(&farmer));
        let mut back = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
        assert!(!back.lab.open, "{start}");
        assert_eq!(back.cargo, world.cargo);
        assert_eq!(back.farmer.basket, world.farmer.basket);
        assert_eq!(back.town.told[..16], world.town.told[..16]);
        assert_eq!(back.town.told(Ask::Weird).stage, Stage::Waiting);
        for (a, b) in back.tiles.iter().zip(&world.tiles) {
            assert_eq!((a.crop, a.stage, a.picks), (b.crop, b.stage, b.picks));
            assert!(a.quirks.is_none());
        }
        hold(&mut back, Input::NONE, 60 * 5);
    }
}

/// The jars and the seed come along to the next planet, and its own crops start plain.
#[test]
fn the_table_flies_along() {
    let mut world = at("quirks");
    let known = world.lab.known;
    fly(&mut world, 1);
    hold(&mut world, Input::NONE, 30);
    assert_eq!(world.lab.known, known);
    assert!(world.lab.open && world.table().is_some());
    assert!(
        world
            .pair()
            .iter()
            .all(|&c| !world.quirky_seeds()[c as usize])
    );
    assert!(world.tiles.iter().all(|t| t.quirks.is_none()));
    assert_eq!(world.farmer.odds.all(), 0);
}

/// Any buttons at all, anywhere near the table: nothing breaks.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    for (seed, start) in ["lab", "bench", "lens", "quirks", "moss_quirks"]
        .into_iter()
        .enumerate()
    {
        let mut world = at(start);
        let mut rng = Rng::new(seed as u64 + 5);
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
                    ..Input::NONE
                };
            }
            world.step(&input, &mut Vec::new());
            world.check_invariants().unwrap();
            if i % 30 == 0 {
                world.draw(&mut DrawList::default());
            }
        }
    }
}
