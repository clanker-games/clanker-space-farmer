//! The planet that is all the farmer's own: how it opens, that everything can be done anywhere on
//! it, the patches and the machine that sews them, and that it goes on when nobody is there.

mod common;
use common::*;
use engine::prelude::*;
use serde_json::Value;
use space_farmer::*;
use std::collections::BTreeSet;

const HERS: u32 = 5;

const STARTS: [&str; 9] = [
    "quilt_land",
    "quilt_first",
    "quilt",
    "quilt_sew",
    "quilt_seeds",
    "quilt_large",
    "quilt_stars",
    "quilt_routes",
    "quilt_new",
];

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

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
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
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};
const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};
const UP: Input = Input {
    up: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};

fn again(w: &World) -> World {
    World::load(1, w.tuning.clone(), &w.save().unwrap()).unwrap()
}

/// The save of a world, with something changed in it by hand.
fn changed(w: &World, change: impl Fn(&mut Value)) -> World {
    let mut raw = serde_json::to_value(w.save().unwrap()).unwrap();
    change(&mut raw);
    let save: Save = serde_json::from_value(raw).unwrap();
    World::load(1, w.tuning.clone(), &save).unwrap()
}

/// So many tiles in a row from one on, plowed by the buttons.
fn plow(world: &mut World, cell: (u8, u8), n: usize) -> Vec<usize> {
    world.tractor.face = 1.0;
    let at = world.map().cell_at(cell) + vec2(86.0, 14.0);
    world.tractor.pos = world.globe().norm(at);
    (world.farmer.driving, world.farmer.busy) = (true, 0.0);
    hold(world, Input::NONE, 1);
    let was: BTreeSet<usize> = tilled(world);
    let input = Input { a: true, ..RIGHT };
    for _ in 0..n * 40 {
        hold(world, input, 1);
        if world.own_tiles().0 >= was.len() + n {
            break;
        }
    }
    world.farmer.driving = false;
    hold(world, Input::NONE, 1);
    let new: Vec<usize> = tilled(world).difference(&was).copied().collect();
    assert_eq!(new.len(), n, "from {cell:?}");
    new
}

fn tilled(world: &World) -> BTreeSet<usize> {
    let all = 0..world.tiles.len();
    all.filter(|&i| world.tiles[i].tilled).collect()
}

/// The farmer picks what is ripe on a tile, by hand.
fn pick(world: &mut World, tile: usize) -> Vec<Event> {
    world.tiles[tile].stage = RIPE;
    world.farmer.basket = Crops::NONE;
    world.farmer.pos = world.tile_at(tile) + vec2(0.0, 26.0);
    world.farmer.busy = 0.0;
    let mut events = press(world, A);
    events.extend(hold(world, Input::NONE, 60));
    let picks = events.iter().any(|e| matches!(e, Event::Picked { .. }));
    assert!(picks, "nothing was picked: {:?}", world.chore());
    events
}

#[test]
fn every_start_of_it_steps_draws_and_comes_back_from_a_save() {
    for start in STARTS {
        let mut world = at(start);
        for part in 0..4 {
            hold(&mut world, Input::NONE, 60 * 5);
            let mut d = DrawList::new();
            world.draw(&mut d);
            let save = world.save().unwrap();
            let back = again(&world);
            assert_eq!(back.save().unwrap(), save, "{start}, part {part}");
            assert_eq!(back.quilt, world.quilt, "{start}");
            assert_eq!(back.decor.placed.len(), world.decor.placed.len(), "{start}");
        }
    }
}

/// The flower of the skybean opens it, and the seed's planet is that one.
#[test]
fn the_flower_opens_it() {
    let mut world = at("bean_last");
    assert!(!world.quilt.open);
    assert_eq!(world.there_are().count(), 5);
    world.farmer.pos = world.bean_at().unwrap() + vec2(-46.0, 34.0);
    let mut tap = 0;
    for _ in 0..60 * 60 {
        for (n, lacks) in world.bean_lacks().into_iter().enumerate() {
            world.store[n] = world.store[n].max(lacks + 90);
        }
        tap += 1;
        let input = match world.scene {
            Scene::Weld => weld(&world),
            Scene::Farm if world.quilt.open => break,
            _ => Input {
                a: tap % 20 == 0,
                ..Input::NONE
            },
        };
        hold(&mut world, input, 1);
    }
    assert!(world.quilt.open);
    assert_eq!(world.there_are().last(), Some(HERS));
    // and there is a way there
    fly(&mut world, HERS);
    assert!(world.on_own() && world.plots.is_empty());
    assert!(world.robots.iter().all(|r| r.kind != Kind::Hauler) || !world.robots.is_empty());
}

/// Whoever had the skybean in flower before there was such a planet gets it all the same.
#[test]
fn a_save_from_before_it_where_the_bean_has_flowered() {
    let world = at("bean_open");
    let mut world = changed(&world, |save| {
        let keep = save.as_object_mut().unwrap();
        assert!(keep.remove("quilt").is_some());
    });
    assert!(!world.quilt.open, "it has not been seen yet");
    let grown = world.bean.grown;
    hold(&mut world, Input::NONE, 60 * 20);
    assert!(world.quilt.open);
    assert!(world.bean.grown == grown && grown == GROWTHS as u32);
    fly(&mut world, HERS);
    assert!(world.on_own());
}

/// One where it has not is as it was.
#[test]
fn a_save_from_before_it_where_the_bean_still_grows() {
    let world = at("bean");
    let mut world = changed(&world, |save| {
        save.as_object_mut().unwrap().remove("quilt");
    });
    hold(&mut world, Input::NONE, 60 * 20);
    assert!(!world.quilt.open);
    assert_eq!(world.quilt, Quilt::default());
}

/// Open ground nearly everywhere, on every patch, for far more than the farm may hold.
#[test]
fn the_plow_goes_anywhere() {
    let world = at("quilt_first");
    let map = world.map();
    assert!(!map.has_beds() && map.yard.is_none());
    let open: Vec<(u8, u8)> = (map.open_cells().into_iter())
        .filter(|&c| world.may_plow(c).is_ok())
        .collect();
    let most = world.tuning.own[HERS as usize] as usize;
    assert!(open.len() > most * 3, "{} for {most}", open.len());
    let mut on = [0; PATCHES];
    for &c in &open {
        on[patch_at(map.cell_at(c))] += 1;
    }
    assert!(on.iter().all(|&n| n >= 12), "{on:?}");
    // at four ends of it
    let mut world = world;
    (world.tractor.welds, world.tractor.strength) = (1, 4000);
    let far = |a: (u8, u8), b: (u8, u8)| a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
    let mut been: Vec<(u8, u8)> = Vec::new();
    for &c in open.iter().step_by(37) {
        let row = (0..5).all(|k| open.contains(&(c.0 + k, c.1)));
        if row && been.iter().all(|&b| far(b, c) > 18) {
            plow(&mut world, c, 4);
            been.push(c);
        }
    }
    assert!(been.len() >= 6, "{been:?}");
    assert_eq!(world.own_tiles().0, been.len() * 4);
    assert_eq!(world.own_fields().len(), been.len());
}

/// All ten crops can be chosen, planted, picked and stored here.
#[test]
fn all_ten_crops_grow_here() {
    let mut world = at("quilt_first");
    world.robots.clear();
    (world.tractor.welds, world.tractor.strength) = (1, 4000);
    let row = plow(&mut world, (24, 13), 6);
    let tile = row[2];
    let mut had = BTreeSet::new();
    for n in 0..Crop::ALL.len() {
        // the tray: one press opens it, the arrows choose, and the next one takes it
        world.farmer.busy = 0.0;
        press(&mut world, B);
        assert_eq!(world.scene, Scene::Seeds);
        hold(&mut world, Input::NONE, 8);
        for _ in 0..n % 5 {
            press(&mut world, RIGHT);
        }
        if n >= 5 {
            press(&mut world, DOWN);
        }
        let was = world.farmer.seed;
        press(&mut world, A);
        assert_eq!(world.scene, Scene::Farm, "from {was:?}");
        let crop = world.farmer.seed;
        // back to the first drawer for the next
        had.insert(crop as usize);
        world.tiles[tile].clear();
        world.farmer.pos = world.tile_at(tile) + vec2(0.0, 26.0);
        world.farmer.busy = 0.0;
        press(&mut world, A);
        hold(&mut world, Input::NONE, 60);
        assert_eq!(world.tiles[tile].crop, Some(crop), "{crop:?}");
        pick(&mut world, tile);
        // some give two at once
        let n = world.farmer.basket[crop];
        assert!(n >= 1, "{crop:?}");
        // in the hopper
        let was = world.store[crop as usize];
        world.farmer.pos = HOPPER + vec2(0.0, 24.0);
        world.farmer.busy = 0.0;
        press(&mut world, A);
        hold(&mut world, Input::NONE, 60);
        assert_eq!(world.store[crop as usize], was + n, "{crop:?}");
        world.farmer.seed = Crop::Melon;
        world.farmer.quirky = false;
    }
    assert_eq!(had.len(), Crop::ALL.len(), "{had:?}");
}

/// A patch takes on the ground of the crops that are picked there, if the farmer lets it.
#[test]
fn a_patch_goes_by_its_crops() {
    let mut world = at("quilt_first");
    world.robots.clear();
    (world.tractor.welds, world.tractor.strength) = (1, 4000);
    let tile = plow(&mut world, (24, 13), 6)[2];
    let k = world.patch_of(tile).unwrap();
    let picks = world.tuning.patch_picks;
    let grow = |world: &mut World, crop: Crop, n: u32| -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..n {
            world.tiles[tile].clear();
            world.tiles[tile].plant(crop);
            events.extend(pick(world, tile));
        }
        events
    };
    let sewn = |events: &[Event]| -> Vec<(u32, bool)> {
        let all = events.iter().filter_map(|e| match e {
            Event::Sewn { ground, new, .. } => Some((*ground, *new)),
            _ => None,
        });
        all.collect()
    };
    assert_eq!(world.at_home_on(tile, Crop::Bulb), 1.0);
    let events = grow(&mut world, Crop::Bulb, picks - 1);
    assert!(sewn(&events).is_empty() && world.quilt.land(k).is_none());
    let its = Crop::Bulb.planet() as u32;
    let events = grow(&mut world, Crop::Bulb, 1);
    assert_eq!(sewn(&events), [(its, true)]);
    assert!(world.quilt.land(k) == Some(its) && world.quilt.has(its));
    // it is at home there now, by a little, and nothing grows any slower for it
    let more = world.at_home_on(tile, Crop::Bulb);
    assert!(more > 1.0 && more <= 1.2, "{more}");
    assert_eq!(world.at_home_on(tile, Crop::Melon), 1.0);
    // another planet's crops turn it in time, and a mixed bed leaves it as it is
    for _ in 0..picks {
        grow(&mut world, Crop::Melon, 1);
        grow(&mut world, Crop::Bulb, 1);
    }
    assert_eq!(world.quilt.land(k), Some(its));
    grow(&mut world, Crop::Melon, picks);
    assert_eq!(world.quilt.land(k), Some(Crop::Melon.planet() as u32));
    // told to stay, it does
    world.quilt.patches[k].pinned = true;
    grow(&mut world, Crop::Bulb, picks * 2);
    assert_eq!(world.quilt.land(k), Some(Crop::Melon.planet() as u32));
}

/// The sewing machine, by the buttons: any ground the farmer has on any patch, or none, and what
/// is laid by hand stays.
#[test]
fn the_machine_lays_any_ground_anywhere() {
    let mut world = at("quilt_first");
    world.quilt.grounds = 0b10010;
    world.robots.clear();
    let machine = world.machine().unwrap();
    world.farmer.pos = machine + vec2(0.0, 34.0);
    world.farmer.busy = 0.0;
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Sew);
    hold(&mut world, Input::NONE, 10);
    // to the right edge, then over to the grounds, which begin with going by the crops
    for _ in 0..ACROSS {
        if world.sewing.row.is_none() {
            press(&mut world, RIGHT);
        }
    }
    let row = |w: &World| w.sewing.row;
    assert_eq!(row(&world), Some(1));
    // Pebble's is not there yet
    for _ in 0..3 {
        press(&mut world, DOWN);
    }
    let events = press(&mut world, A);
    assert!(events.iter().any(|e| matches!(e, Event::Refused)));
    // Cushion's is
    press(&mut world, DOWN);
    press(&mut world, A);
    assert_eq!(row(&world), None);
    // held, it lays one after another
    let k = usize::from(world.sewing.patch);
    hold(&mut world, A, 1);
    hold(&mut world, Input { a: true, ..LEFT }, 1);
    hold(&mut world, A, 1);
    hold(&mut world, Input { a: true, ..UP }, 1);
    hold(&mut world, Input::NONE, 1);
    let laid: Vec<usize> = (0..PATCHES)
        .filter(|&k| world.quilt.land(k) == Some(1))
        .collect();
    assert!(laid.len() == 3 && laid.contains(&k), "{laid:?}");
    assert!(laid.iter().all(|&k| world.quilt.patches[k].pinned));
    // the name, by the mouse
    let was = world.name_of(HERS);
    let click = |x: i32, y: i32| Input {
        pointer: Some((x, y)),
        mouse_left: true,
        ..Input::NONE
    };
    press(&mut world, click(900, 76));
    assert_ne!(world.name_of(HERS), was);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
    assert_eq!(again(&world).quilt, world.quilt);
}

/// Whoever flies off and comes back finds it as it was, and its farm has worked meanwhile, on
/// ground that goes on turning.
#[test]
fn it_goes_on_with_nobody_there() {
    let mut world = at("quilt");
    for patch in &mut world.quilt.patches {
        *patch = Patch::default();
    }
    world.quilt.grounds = 0;
    for r in &mut world.robots {
        r.stays = true;
    }
    let (plots, decor) = (world.plots.clone(), world.decor.placed.len());
    fly(&mut world, 2);
    let here = |w: &World| w.away.iter().position(|l| l.planet == HERS).unwrap();
    assert_eq!(world.away[here(&world)].plots, plots);
    let was = world.away[here(&world)].came_in();
    hold(&mut world, Input::NONE, 60 * 60 * 3);
    let mut world = again(&world);
    let now = world.away[here(&world)].came_in();
    assert!(now.sum() > was.sum() + 30, "{was:?} {now:?}");
    assert!(
        Crop::ALL.iter().filter(|&&c| now[c] > was[c]).count() >= 5,
        "{now:?}"
    );
    assert!(world.quilt.laid() > 0 && world.quilt.grounds != 0);
    fly(&mut world, HERS);
    assert_eq!(world.plots, plots);
    assert_eq!(world.decor.placed.len(), decor);
}

/// Pups fly there, and from there with whichever crop they were told.
#[test]
fn pups_go_to_it_and_from_it() {
    let mut world = at("quilt_routes");
    press(&mut world, B);
    world.robots.clear();
    for tile in &mut world.tiles {
        tile.clear();
    }
    world.store = [90; CROPS];
    for left in &mut world.away {
        (left.store, left.robots) = ([0; CROPS], Vec::new());
    }
    world.pups.truncate(1);
    world.pups[0] = Pup {
        route: Route {
            what: Freight::Of(Crop::Leek),
            from: HERS,
            to: 2,
            full: false,
            until: 99,
        },
        on: true,
        at: At::Down { planet: HERS },
        load: [0; CROPS],
        sat: 0,
        brought: 0,
    };
    hold(&mut world, Input::NONE, 60 * 60 * 5);
    assert!(world.stored_on(2, Crop::Leek) > 20);
    assert_eq!(world.stored_on(2, Crop::Melon), 0);
    // and back, with what grows there
    for left in &mut world.away {
        left.store = [90; CROPS];
    }
    let was = world.store;
    world.pups[0].route = Route {
        what: Freight::Both,
        from: 2,
        to: HERS,
        full: false,
        until: 99,
    };
    hold(&mut world, Input::NONE, 60 * 60 * 5);
    for crop in Crop::pair(2) {
        let c = crop as usize;
        assert!(world.store[c] > was[c] + 5, "{crop:?}");
    }
}

/// Twelve fields of one's own have a flag each, and a robot can be sent to any of them, and
/// gets its water at whichever pond is nearest.
#[test]
fn a_flag_for_each_of_twelve_fields() {
    let mut world = at("quilt_first");
    (world.tractor.welds, world.tractor.strength) = (1, 4000);
    world.robots.clear();
    let open = world.map().open_cells();
    let row = |w: &World, c: (u8, u8)| {
        (0..5).all(|k| open.contains(&(c.0 + k, c.1)) && w.may_plow((c.0 + k, c.1)).is_ok())
    };
    let mut been: Vec<(u8, u8)> = Vec::new();
    let far = |a: (u8, u8), b: (u8, u8)| a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
    for &c in &open {
        if been.iter().all(|&b| far(b, c) > 9) && row(&world, c) {
            plow(&mut world, c, 3);
            been.push(c);
        }
    }
    // the thirteenth has to touch one that is there
    assert_eq!(been.len(), 12);
    let cell = |c| world.map().cell_at(c);
    let alone = |c: &&(u8, u8)| {
        been.iter()
            .all(|&b| world.globe().distance(cell(b), cell(**c)) > 500.0)
    };
    let c = *open.iter().find(alone).unwrap();
    assert_eq!(world.may_plow(c), Err(Bar::Flags));
    let beside = (been[0].0 + 3, been[0].1);
    assert_eq!(world.may_plow(beside), Ok(()));
    assert_eq!(world.flags(), 12);
    let flags: BTreeSet<u8> = world.own_fields().into_iter().collect();
    assert_eq!(flags.len(), 12, "{flags:?}");
    // and water for the farthest
    let mut world = at("quilt");
    let mut wet = BTreeSet::new();
    for _ in 0..60 * 120 {
        let filled = hold(&mut world, Input::NONE, 1);
        for e in filled {
            if let Event::Filled {
                by_hand: false,
                x,
                y,
            } = e
            {
                let far = |p: Vec2| world.globe().distance(p, vec2(x, y));
                let ponds = world.map().ponds;
                let near =
                    (0..ponds.len()).min_by(|&a, &b| far(ponds[a].0).total_cmp(&far(ponds[b].0)));
                wet.insert(near);
            }
        }
    }
    assert!(wet.len() >= 2, "{wet:?}");
}

/// Nothing that stands there is in the way of another.
#[test]
fn everything_has_its_place() {
    let world = at("quilt_first");
    let (map, wrap) = (world.map(), world.globe());
    let things: Vec<(String, Vec2, Vec2)> = (map.props.iter())
        .map(|&(prop, at)| (format!("{prop:?}"), at, vec2(34.0, 16.0)))
        .chain(map.trees().map(|at| ("a pin".into(), at, vec2(16.0, 10.0))))
        .chain((map.rocks.iter()).map(|&(at, s, _)| ("a button".into(), at, vec2(42.0, 20.0) * s)))
        .chain((map.ponds.iter()).map(|&(at, r)| ("a pond".into(), at, r)))
        .chain((map.crates.iter()).map(|&at| ("a crate".into(), at, vec2(26.0, 14.0))))
        .collect();
    for (i, a) in things.iter().enumerate() {
        for b in &things[i + 1..] {
            let e = wrap.delta(a.1, b.1);
            let r = a.2 + b.2;
            let near = vec2(e.x / r.x, e.y / r.y).length();
            assert!(near > 0.95, "{} at {:?} and {} at {:?}", a.0, a.1, b.0, b.1);
        }
    }
}
