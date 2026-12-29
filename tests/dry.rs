//! The dry planet: no pond, one well, and water by pipe. Every tap can be reached with a hose,
//! a row on the pipes waters itself, and the robots leave it alone.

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

/// A farm on the dry planet with nobody about and nothing on it.
fn bare() -> World {
    let mut world = at("dry_first");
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

/// Walks there round whatever stands in the way.
fn walk(world: &mut World, to: Vec2, near: f32) {
    let mut steps = 0;
    while let Some(input) = Bot::toward(world, to, near) {
        hold(world, input, 1);
        steps += 1;
        assert!(
            steps < 60 * 40,
            "never at {to:?}, but at {:?}",
            world.farmer.pos
        );
    }
}

/// Takes a hose from the tower, or from a tap that has water, and walks it to another tap.
fn lay(world: &mut World, from: u8, tap: usize) -> Vec<Event> {
    let start = if from == TOWER {
        world.map().well.unwrap().tower + REEL + vec2(4.0, 16.0)
    } else {
        world.source(from) + vec2(0.0, 14.0)
    };
    put(world, start);
    assert_eq!(world.chore(), Ok(Chore::Hose(from)));
    press(world, A);
    assert!(world.water.hose.is_some());
    let to = world.taps()[tap].at + vec2(0.0, 14.0);
    walk(world, to, 12.0);
    world.farmer.busy = 0.0;
    assert_eq!(world.chore(), Ok(Chore::Lay(tap as u8)));
    press(world, A)
}

#[test]
fn every_start_of_the_dry_planet_steps_and_draws() {
    for start in [
        "dry",
        "dry_hose",
        "dry_lake",
        "dry_ring",
        "dry_first",
        "dry_land",
        "dry_stars",
        "dry_street",
        "dry_tunesday",
        "dry_thirstday",
        "home:3",
        "mark:7",
        "mark:8",
    ] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 60 * 4);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
        let back = again(&world);
        assert_eq!(back.water.works, world.water.works, "{start}");
        assert_eq!(back.save().unwrap(), world.save().unwrap(), "{start}");
    }
}

/// Only this planet has a well, and only this one has no pond.
#[test]
fn water_is_by_pipe_on_one_planet_only() {
    for planet in 0..PLANETS as u32 {
        let mut world = at("robots");
        if planet > 0 {
            fly(&mut world, planet);
        }
        let map = world.map();
        assert_eq!(map.well.is_some(), planet == DRY);
        assert_eq!(map.ponds.is_empty(), planet == DRY);
        assert_eq!(world.taps().is_empty(), planet != DRY);
        assert_eq!(world.next_wheel().is_some(), planet == DRY);
    }
}

/// One tap to a row, and every tile hangs on just one of them.
#[test]
fn every_tile_hangs_on_one_tap() {
    let world = bare();
    let mut on = vec![0; world.tiles.len()];
    for tap in world.taps() {
        tap.tiles.clone().into_iter().for_each(|t| on[t] += 1);
        let globe = world.globe();
        let near = tap.tiles.clone().into_iter();
        let near = near.map(|t| globe.distance(tap.at, world.map().tile_at(t)));
        assert!(near.fold(f32::MAX, f32::min) < 90.0, "{tap:?} is far off");
    }
    assert!(on.iter().all(|&n| n == 1), "{on:?}");
}

/// The hose reaches some taps from the tower, and every other from one that has water already.
/// Each pipe finds a way that goes over no bed and through nothing that stands about.
#[test]
fn every_tap_can_be_reached_and_pipes_keep_clear() {
    let mut world = bare();
    world.town.cogs = 500;
    let n = world.taps().len();
    let globe = world.globe();
    let reach = world.hose_reach() - 40.0;
    let mut first = 0;
    while world.water.works.laid.len() < n {
        let from = std::iter::once(TOWER).chain((0..n as u8).filter(|&i| world.is_laid(i.into())));
        let next = from.clone().find_map(|from| {
            let there = |i: &usize| {
                !world.is_laid(*i)
                    && globe.distance(world.source(from), world.taps()[*i].at) < reach
            };
            (0..n).find(there).map(|tap| (from, tap))
        });
        let (from, tap) = next.expect("a tap that no hose reaches");
        first += u32::from(from == TOWER);
        let events = lay(&mut world, from, tap);
        let laid = |e: &Event| matches!(e, Event::PipeLaid { tap: t, .. } if *t == tap as u32);
        assert!(events.iter().any(laid));
        let all = world.water.works.laid.len() == n;
        assert_eq!(events.contains(&Event::AllPiped), all);
    }
    assert!((3..=10).contains(&first), "{first} from the tower");
    for (run, pipe) in world.water.runs.iter().zip(&world.water.works.laid) {
        let base = world.source(pipe.from);
        let end = globe.norm(base + *run.way.last().unwrap());
        assert!(globe.distance(end, world.source(pipe.tap)) < 1.0);
        for pair in run.way.windows(2) {
            let e = pair[1] - pair[0];
            assert!(e.x == 0.0 || e.y == 0.0, "{pipe:?} runs aslant: {pair:?}");
            let steps = (e.length() / 8.0).ceil();
            for k in 0..=steps as u32 {
                let at = globe.norm(base + pair[0] + e * (k as f32 / steps));
                for t in 0..world.tiles.len() {
                    let d = globe.delta(world.map().tile_at(t), at);
                    assert!(
                        d.x.abs() > 20.0 || d.y.abs() > 18.0,
                        "{pipe:?} lies on a bed at {at:?}"
                    );
                }
                let near = |to: Vec2| globe.distance(at, to) < 74.0;
                if near(base) || near(world.source(pipe.tap)) {
                    continue;
                }
                for &(middle, r) in world.map().blocks() {
                    let d = globe.delta(middle, at);
                    let in_it = vec2(d.x / r.x, d.y / r.y).length() < 1.0;
                    assert!(!in_it, "{pipe:?} goes through {middle:?}");
                }
            }
        }
    }
    // nothing is left to take a hose for
    let reel = world.map().well.unwrap().tower + REEL + vec2(4.0, 16.0);
    put(&mut world, reel);
    assert!(!matches!(world.chore(), Ok(Chore::Hose(_))));
}

/// The hose holds the farmer back at its whole length, and either button lets go of it.
#[test]
fn a_hose_is_only_so_long() {
    let mut world = bare();
    let reel = world.map().well.unwrap().tower + REEL + vec2(4.0, 16.0);
    put(&mut world, reel);
    press(&mut world, A);
    assert_eq!(world.water.hose.as_ref().unwrap().from, TOWER);
    let right = Input {
        right: true,
        ..Input::NONE
    };
    hold(&mut world, right, 60 * 12);
    let far = |w: &World| w.globe().distance(w.source(TOWER), w.farmer.pos);
    assert!(far(&world) <= world.hose_reach() + 1.0);
    assert!(far(&world) > world.hose_reach() * 0.8);
    assert!(world.water.hose.as_ref().unwrap().taut > 0.2);
    assert_eq!(world.chore(), Err(Some(Stuck::Hosing)));
    // nothing else is done with a hose in hand, and nobody leaves with it
    let events = press(&mut world, B);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::HoseDropped { .. }))
    );
    assert!(world.water.hose.is_none());
    // and back at the reel it is hung up again
    put(&mut world, reel);
    press(&mut world, A);
    world.farmer.busy = 0.0;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Coil));
    press(&mut world, A);
    assert!(world.water.hose.is_none() && world.water.works.laid.is_empty());
}

/// A row on the pipes never dries out, and one beside it does.
#[test]
fn a_piped_row_waters_itself() {
    let mut world = bare();
    let near = (0..6)
        .min_by(|&a, &b| {
            let far = |i: usize| {
                world
                    .globe()
                    .distance(world.source(TOWER), world.taps()[i].at)
            };
            far(a).total_cmp(&far(b))
        })
        .unwrap();
    lay(&mut world, TOWER, near);
    let on = world.taps()[near].tiles.clone().into_iter();
    let off = world.taps()[(near + 1) % 6].tiles.clone().into_iter();
    for t in on.clone().chain(off.clone()) {
        world.tiles[t].plant(Crop::Bulb);
        world.tiles[t].wet = 0.0;
    }
    assert!(on.clone().all(|t| world.is_piped(t)) && !off.clone().any(|t| world.is_piped(t)));
    hold(&mut world, Input::NONE, 60 * 5);
    assert!(on.clone().all(|t| world.tiles[t].wet > 0.0));
    let mut dry = 0;
    for _ in 0..60 * 60 {
        hold(&mut world, Input::NONE, 1);
        dry += on.clone().filter(|&t| world.tiles[t].wet <= 0.0).count();
    }
    assert_eq!(dry, 0, "tiles ran dry");
    assert!(on.clone().all(|t| world.tiles[t].stage > 0));
    assert!(off.clone().all(|t| world.tiles[t].stage == 0));
}

/// The tower gives no more than it has: then the taps run dry, and the can is filled at the
/// well instead.
#[test]
fn an_empty_tower_waters_nothing() {
    let mut world = bare();
    world.tuning.pump = [0.0; 4];
    world.water.works.level = 5.0;
    lay(&mut world, TOWER, 0);
    let row = world.taps()[0].tiles.clone().into_iter();
    for t in row.clone() {
        world.tiles[t].plant(Crop::Tip);
        world.tiles[t].wet = 0.0;
    }
    hold(&mut world, Input::NONE, 60 * 4);
    let wet = row.clone().filter(|&t| world.tiles[t].wet > 0.0).count();
    assert_eq!(wet, 5.min(row.len()));
    assert!(world.water.works.level < 1.0 && !world.is_piped(0));
    // under the tower there is nothing for the can
    let well = world.map().well.unwrap();
    world.farmer.can = 0;
    put(&mut world, well.tower + vec2(-60.0, 10.0));
    assert_eq!(world.chore(), Err(Some(Stuck::TowerDry)));
    put(&mut world, well.pump + vec2(-54.0, 24.0));
    assert_eq!(world.chore(), Ok(Chore::Fill(0)));
    hold(&mut world, A, 1);
    assert_eq!(world.farmer.can, world.can_room());
}

/// The pump fills the tower by itself, and faster with each larger wheel, for more cogs each.
#[test]
fn a_larger_wheel_pumps_faster() {
    let mut world = bare();
    let mut rates = Vec::new();
    let mut paid = Vec::new();
    world.town.cogs = 1000;
    let wheel = world.map().well.unwrap().pump + WHEEL + vec2(0.0, 26.0);
    for n in 0..4 {
        world.water.works.level = 0.0;
        put(&mut world, HOPPER + vec2(0.0, 60.0));
        world.water.works.level = 0.0;
        hold(&mut world, Input::NONE, 60 * 5);
        rates.push(world.water.works.level / 5.0);
        put(&mut world, wheel);
        if n == 3 {
            assert_eq!(world.chore(), Err(Some(Stuck::BestWheel)));
            break;
        }
        let cogs = world.town.cogs;
        assert!(matches!(world.chore(), Ok(Chore::Wheel(_))));
        assert!(press(&mut world, A).contains(&Event::Wheeled { n: n + 1 }));
        paid.push(cogs - world.town.cogs);
    }
    assert_eq!(paid, world.tuning.wheels);
    assert!(rates.windows(2).all(|r| r[1] > r[0] * 1.3), "{rates:?}");
    assert!(paid.windows(2).all(|p| p[1] > p[0]));
    // it stops when the tower is full
    hold(&mut world, Input::NONE, 60 * 60);
    assert_eq!(world.water.works.level, world.tuning.tower_holds);
    // nobody gets one for nothing
    let mut world = bare();
    world.town.cogs = 1;
    put(&mut world, wheel);
    assert!(matches!(world.chore(), Err(Some(Stuck::Cogs(_)))));
}

/// With the best wheel the pump keeps up with a whole farm on the pipes.
#[test]
fn the_best_pump_waters_the_whole_farm() {
    let dry = |wheel: u32| {
        let mut world = at("dry");
        world.robots.clear();
        world.water.works.wheel = wheel;
        while let Some((from, tap)) = {
            let n = world.taps().len();
            let globe = world.globe();
            let reach = world.hose_reach() - 40.0;
            let mut from = (0..n as u8).filter(|&i| world.is_laid(i.into()));
            from.find_map(|from| {
                let there = |i: &usize| {
                    !world.is_laid(*i)
                        && globe.distance(world.source(from), world.taps()[*i].at) < reach
                };
                (0..n).find(there).map(|tap| (from, tap))
            })
        } {
            lay(&mut world, from, tap);
        }
        for (i, tile) in world.tiles.iter_mut().enumerate() {
            tile.clear();
            tile.tilled = true;
            tile.plant([Crop::Bulb, Crop::Tip][i % 2]);
        }
        world.farmer.pos = HOPPER + vec2(0.0, 60.0);
        let mut dry = 0;
        for i in 0..60 * 120 {
            hold(&mut world, Input::NONE, 1);
            if i > 60 * 60 {
                dry += (world.tiles.iter())
                    .filter(|t| t.thirsty() && t.wet <= 0.0)
                    .count();
            }
        }
        dry as f32 / (60.0 * 60.0 * world.tiles.len() as f32)
    };
    let (first, best) = (dry(0), dry(3));
    println!("dry for {first} of the time, then {best}");
    assert!(best < 0.02 && first > best, "{first} and {best}");
}

/// Robots fetch their water at the pump or the tower, see to the rows without a pipe, and
/// leave the others to the taps.
#[test]
fn waterers_leave_piped_rows_alone() {
    let mut world = at("dry_first");
    world.robots.retain(|r| r.kind == Kind::Waterer);
    world.robots.truncate(1);
    world.robots[0].order.field = 3;
    world.robots[0].ordered = true;
    world.robots[0].can = 0;
    for tile in &mut world.tiles[..PLOT * 2] {
        tile.clear();
        tile.plant(Crop::Bulb);
    }
    lay(&mut world, TOWER, 3);
    world.farmer.pos = HOPPER + vec2(0.0, 60.0);
    let row = world.taps()[3].tiles.clone().into_iter();
    let mut filled = false;
    let mut events = Vec::new();
    for _ in 0..60 * 90 {
        events.clear();
        let before: Vec<f32> = world.tiles.iter().map(|t| t.wet).collect();
        world.step(&Input::NONE, &mut events);
        for e in &events {
            filled |= matches!(e, Event::Filled { by_hand: false, .. });
            if let Event::Watered {
                by_hand: false,
                x,
                y,
            } = *e
            {
                let near = |&t: &usize| world.map().tile_at(t).distance(vec2(x, y)) < 30.0;
                assert!(!row.clone().any(|t| near(&t)), "{x} {y} is on a pipe");
            }
        }
        for t in row.clone() {
            let t = (&world.tiles[t], before[t]);
            assert!(t.0.wet > 0.0 || t.1 <= 0.0 || !t.0.thirsty());
        }
    }
    assert!(filled, "it never got any water");
    let wet = world.tiles[..PLOT * 2].iter().filter(|t| t.wet > 0.0);
    assert!(wet.count() > PLOT, "it left the rest dry");
}

/// The pipes, the wheel and the tower are there after a flight and in a save, and the pipes
/// lie just as they did.
#[test]
fn pipes_stay_through_flights_and_saves() {
    let mut world = at("dry");
    hold(&mut world, Input::NONE, 60);
    let ways = |w: &World| -> Vec<_> { w.water.runs.iter().map(|r| r.way.clone()).collect() };
    let (laid, wheel, lie) = (
        world.water.works.laid.clone(),
        world.water.works.wheel,
        ways(&world),
    );
    assert!(laid.len() > 6 && wheel > 0);
    let back = again(&world);
    assert_eq!(
        (back.water.works.laid.clone(), ways(&back)),
        (laid.clone(), lie.clone())
    );
    for to in [MAIN, 0, 1] {
        fly(&mut world, to);
        assert!(world.water.works.laid.is_empty() && world.water.runs.is_empty());
        hold(&mut world, Input::NONE, 60 * 10);
        world = again(&world);
        let left = world.left(DRY).unwrap();
        assert_eq!(
            (left.water.laid.clone(), left.water.wheel),
            (laid.clone(), wheel)
        );
    }
    fly(&mut world, DRY);
    assert_eq!(
        (world.water.works.laid.clone(), world.water.works.wheel),
        (laid, wheel)
    );
    assert_eq!(ways(&world), lie);
}

/// Whoever walks with a hose lets go of it by saving, and nothing else is lost.
#[test]
fn a_save_with_a_hose_in_hand_loads() {
    let mut world = at("dry_hose");
    hold(&mut world, Input::NONE, 30);
    assert!(world.water.hose.is_some());
    let back = again(&world);
    back.check_invariants().unwrap();
    assert!(back.water.hose.is_none());
    assert_eq!(back.water.works.laid, world.water.works.laid);
}

/// A save whose pipes begin nowhere, or lie twice, is refused.
#[test]
fn a_save_with_impossible_pipes_is_refused() {
    let good = at("dry");
    let bad = [
        |w: &mut Works| w.laid.push(w.laid[0]),
        |w: &mut Works| w.laid[0].from = 5,
        |w: &mut Works| w.laid[0].tap = 90,
        |w: &mut Works| w.wheel = 9,
        |w: &mut Works| w.level = -4.0,
    ];
    for change in bad {
        let mut world = good.clone();
        change(&mut world.water.works);
        let save = world.save().unwrap();
        assert!(World::load(1, Tuning::default(), &save).is_err());
    }
}

/// A tealbulb keeps its water, and a rusttip drinks for two and creeps along its row.
#[test]
fn the_crops_of_the_dry_planet_have_ways_of_their_own() {
    let dries = |crop: Crop| {
        let mut world = bare();
        world.tiles[7].plant(crop);
        world.tiles[7].wet = 30.0;
        hold(&mut world, Input::NONE, 60 * 5);
        30.0 - world.tiles[7].wet
    };
    let (bulb, tip) = (dries(Crop::Bulb), dries(Crop::Tip));
    let k = Tuning::default().bulb_keeps;
    assert!((bulb * k - 5.0).abs() < 0.1, "{bulb}");
    assert!((tip - 10.0).abs() < 0.1, "{tip}");
    let mut world = bare();
    world.tiles[7].plant(Crop::Tip);
    world.tiles[7].stage = RIPE;
    hold(&mut world, Input::NONE, 60 * 30);
    let tips = |w: &World| {
        (w.tiles.iter())
            .filter(|t| t.crop == Some(Crop::Tip))
            .count()
    };
    assert!(tips(&world) >= 2, "it never crept");
    let row = 6..12;
    let out = (world.tiles.iter().enumerate()).filter(|(_, t)| t.crop.is_some());
    assert!(
        out.map(|(i, _)| i).all(|i| row.contains(&i)),
        "it left its row"
    );
}

/// They grow nowhere else, and nothing else grows here.
#[test]
fn each_crop_has_its_own_planet() {
    for planet in 0..PLANETS {
        for crop in Crop::PAIRS[planet] {
            assert_eq!(crop.planet(), planet, "{crop:?}");
        }
    }
    assert_eq!(Crop::PAIRS[DRY as usize], [Crop::Bulb, Crop::Tip]);
    assert_eq!(Crop::ALL.len(), PLANETS * 2);
}

/// The first steps on the planet: each is shown, and each is done by doing it.
#[test]
fn the_first_steps_teach_the_pipes() {
    let mut world = at("dry_first");
    world.robots.clear();
    hold(&mut world, Input::NONE, 60 * 2);
    let on = |w: &World| w.lessons.now(LESSONS).map(|now| now.step.text.to_string());
    assert!(
        on(&world).unwrap().contains("Take the hose"),
        "{:?}",
        on(&world)
    );
    let reel = world.map().well.unwrap().tower + REEL + vec2(4.0, 16.0);
    put(&mut world, reel);
    press(&mut world, A);
    hold(&mut world, Input::NONE, 60);
    assert!(
        on(&world).unwrap().contains("Walk it to the tap"),
        "{:?}",
        on(&world)
    );
    let to = world.next_tap().unwrap();
    walk(&mut world, to + vec2(0.0, 14.0), 12.0);
    world.farmer.busy = 0.0;
    press(&mut world, A);
    hold(&mut world, Input::NONE, 60);
    assert!(
        on(&world).unwrap().contains("waters itself"),
        "{:?}",
        on(&world)
    );
}

/// Everybody comes together of an evening here too, all week, and the picnic is by the lake.
#[test]
fn a_week_of_evenings_on_the_dry_planet() {
    let mut world = at("dry");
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
            if day == Weekday::Thirstday {
                let lake = world.map().well.unwrap().lake.0;
                assert!(world.globe().distance(world.evening_middle(), lake) < 200.0);
            }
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

/// Any buttons at all, with a hose in hand as often as not.
#[test]
fn a_hand_that_presses_anything_breaks_nothing() {
    let runs = ["dry", "dry_hose", "dry_first", "dry_land"]
        .into_iter()
        .enumerate()
        .map(|(seed, start)| {
            std::thread::spawn(move || {
                let mut world = at(start);
                let mut rng = Rng::new(seed as u64 + 23);
                let mut input = Input::NONE;
                let mut laid = 0;
                for i in 0..60 * 60 {
                    if rng.chance(0.15) {
                        input = Input {
                            a: rng.chance(0.4),
                            b: rng.chance(0.05),
                            up: rng.chance(0.35),
                            down: rng.chance(0.35),
                            left: rng.chance(0.35),
                            right: rng.chance(0.35),
                            start: rng.chance(0.01),
                            ..Input::NONE
                        };
                    }
                    if i % 500 == 0 && world.scene == Scene::Farm && !world.farmer.driving {
                        let well = world.map().well.unwrap();
                        world.farmer.pos = well.tower + REEL + vec2(4.0, 16.0);
                    }
                    if world.planet != DRY {
                        break;
                    }
                    let mut events = Vec::new();
                    world.step(&input, &mut events);
                    let new = |e: &&Event| matches!(e, Event::PipeLaid { .. });
                    laid += events.iter().filter(new).count();
                    world.check_invariants().unwrap();
                    if i % 30 == 0 {
                        world.draw(&mut DrawList::default());
                    }
                    if i % 600 == 0 {
                        again(&world).check_invariants().unwrap();
                    }
                }
                println!("{start}: {laid} pipes laid");
            })
        });
    let runs: Vec<_> = runs.collect();
    runs.into_iter().for_each(|t| t.join().unwrap());
}

/// Down on the planet, a hose to one row and on to the next, and seeds in the first of them,
/// with the buttons alone. RECORD=file writes them as a script, for `sim run --script`.
#[test]
fn a_first_row_by_the_buttons_alone() {
    let mut world = at("dry_land");
    let mut taken = Vec::new();
    let mut go = |world: &mut World, input: Input| {
        world.step(&input, &mut Vec::new());
        world.check_invariants().unwrap();
        taken.push(input);
    };
    for _ in 0..240 {
        go(&mut world, Input::NONE);
    }
    let reel = world.map().well.unwrap().tower + REEL + vec2(4.0, 16.0);
    let row = |i: usize| world.taps()[i].at + vec2(-20.0, 10.0);
    let stops = [reel, row(3), row(3), row(4), row(4), row(5)];
    for (n, &to) in stops.iter().enumerate() {
        let mut steps = 0;
        while let Some(input) = Bot::toward(&world, to, 8.0) {
            go(&mut world, input);
            steps += 1;
            assert!(steps < 60 * 30, "never at {to:?}");
        }
        for _ in 0..14 {
            go(&mut world, Input::NONE);
        }
        go(&mut world, A);
        for _ in 0..24 {
            go(&mut world, Input::NONE);
        }
        assert_eq!(world.water.hose.is_some(), n % 2 == 0);
    }
    assert_eq!(world.water.works.laid.len(), 3);
    // along the row, planting
    let tiles = world.taps()[5].tiles.clone().into_iter();
    for t in tiles.clone() {
        let to = world.map().tile_at(t) + vec2(0.0, 6.0);
        while let Some(input) = Bot::toward(&world, to, 10.0) {
            go(&mut world, input);
        }
        for _ in 0..60 {
            if world.tiles[t].crop.is_none() {
                go(&mut world, A);
            }
        }
    }
    for _ in 0..200 {
        go(&mut world, Input::NONE);
    }
    assert!(tiles.clone().all(|t| world.tiles[t].wet > 0.0));
    if let Ok(file) = std::env::var("RECORD") {
        std::fs::write(file, script(&taken)).unwrap();
    }
}
