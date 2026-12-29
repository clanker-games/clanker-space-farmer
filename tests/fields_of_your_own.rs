//! Fields the farmer plows: where they can lie, what robots, pipes and saves make of them, and
//! that a farm from before there were any is as it was.

mod common;
use common::*;
use engine::prelude::*;
use serde_json::Value;
use space_farmer::*;

fn at(start: &str) -> World {
    tuned(start, |_| {})
}

fn tuned(start: &str, change: impl Fn(&mut Tuning)) -> World {
    let mut tuning = Tuning {
        start: start.into(),
        ..Tuning::default()
    };
    change(&mut tuning);
    World::new(1, tuning)
}

fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step(&input, &mut events);
        world.check_invariants().unwrap();
    }
    events
}

const TURN: Act = Act::of(World::ACTIONS, "turn");
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};
const PLOW: Input = Input {
    right: true,
    a: true,
    ..Input::NONE
};

/// The tractor so that its plow is over a tile, on its way to the right.
fn over(world: &mut World, cell: (u8, u8)) {
    world.tractor.face = 1.0;
    let at = world.map().cell_at(cell) + vec2(86.0, 14.0);
    world.tractor.pos = world.globe().norm(at);
    world.farmer.driving = true;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.under_plow(), Some(cell));
}

/// Plows a row of so many tiles from a tile on, by the buttons.
fn plow(world: &mut World, from: (u8, u8), n: usize) -> Vec<Event> {
    over(world, from);
    let was = world.own_tiles().0;
    let mut events = Vec::new();
    for _ in 0..n * 40 {
        if world.own_tiles().0 >= was + n {
            break;
        }
        events.extend(hold(world, PLOW, 1));
    }
    events.extend(hold(world, Input::NONE, 1));
    assert_eq!(world.own_tiles().0, was + n, "from {from:?}");
    events
}

fn plowed(events: &[Event]) -> usize {
    let bites = events.iter().filter(|e| matches!(e, Event::Plowed { .. }));
    bites.count()
}

/// The net of a planet as letters:
/// `cargo test --test fields_of_your_own the_net -- --ignored --nocapture`.
#[test]
#[ignore = "prints"]
fn the_net() {
    for (planet, start) in [(MAIN, "main"), (DRY, "dry"), (DARK, "dark")] {
        let mut w = at(start);
        w.decor.placed.clear();
        w.night.works.lamps.clear();
        let wide = w.map().size.0 as u8;
        println!("{}", planet_name(planet));
        for r in 0..60u8 {
            let of = |c: u8| match w.may_plow((c, r)) {
                Ok(()) => '.',
                Err(Bar::Outside) => ' ',
                Err(Bar::Plowed) => 'o',
                Err(_) => '#',
            };
            let line: String = (0..wide).map(of).collect();
            if !line.trim().is_empty() {
                println!("{r:2} {line}");
            }
        }
    }
}

/// There is room for all a farm may hold, and half as much again to choose from. The two small
/// planets are as they were.
#[test]
fn there_is_more_open_ground_than_a_farm_holds() {
    let all = Tuning::default().own;
    let holds: Vec<usize> = (0..WILD as u32)
        .map(|p| space_farmer::map(p).tiles() + all[p as usize])
        .collect();
    assert_eq!(holds, [68, 84, 300, 200, 200]);
    for (planet, start) in [(MAIN, "main"), (DRY, "dry"), (DARK, "dark")] {
        let w = at(start);
        let open = w.map().open_cells();
        let n = open.iter().filter(|&&c| w.may_plow(c).is_ok()).count();
        let most = all[planet as usize];
        assert!(n * 2 > most * 3, "{n} open tiles on {planet}, for {most}");
    }
    for start in ["farm", "meadow"] {
        let w = at(start);
        assert!(!w.has_yard());
        for r in 0..30 {
            for c in 0..w.map().size.0 as u8 {
                assert_eq!(w.may_plow((c, r)), Err(Bar::Outside));
            }
        }
    }
}

/// Hold the button and drive: a field, with a flag. Tiles beside it are part of it, and others
/// are another.
#[test]
fn a_field_is_plowed_by_driving_over_open_ground() {
    let mut world = at("yard");
    let events = plow(&mut world, (28, 15), 8);
    assert_eq!(plowed(&events), 8);
    let begun = |events: &[Event]| -> Vec<u8> {
        let fields = events.iter().filter_map(|e| match e {
            Event::NewField { field } => Some(*field),
            _ => None,
        });
        fields.collect()
    };
    assert_eq!(begun(&events), [OWN]);
    assert_eq!(world.tractor.strength, 400 - 8);
    assert!(begun(&plow(&mut world, (29, 14), 3)).is_empty());
    assert_eq!(begun(&plow(&mut world, (2, 16), 5)), [OWN + 1]);
    assert_eq!(world.own_fields(), [OWN, OWN + 1]);
    assert_eq!(world.tiles_of(OWN).count(), 11);
    // its flag is at the head of the row that was plowed first
    assert_eq!(world.head_of(OWN), Some(world.map().cell_at((28, 15))));
    // over ground that is plowed already nothing happens, nor with the button up
    over(&mut world, (28, 15));
    assert_eq!(plowed(&hold(&mut world, PLOW, 60)), 0);
    over(&mut world, (30, 17));
    assert_eq!(plowed(&hold(&mut world, RIGHT, 60)), 0);
    // B climbs off, and A does not
    hold(
        &mut world,
        Input {
            a: true,
            ..Input::NONE
        },
        2,
    );
    assert!(world.farmer.driving);
    hold(
        &mut world,
        Input {
            b: true,
            ..Input::NONE
        },
        1,
    );
    assert!(!world.farmer.driving);
}

#[test]
fn empty_soil_is_raked_to_grass_and_its_place_is_used_again() {
    let mut world = at("yard");
    plow(&mut world, (28, 15), 6);
    let first = world.first_own();
    let crop = world.pair()[0];
    world.tiles[first + 3].plant(crop);
    over(&mut world, (28, 15));
    let events = hold(&mut world, RIGHT.holding(TURN), 100);
    let raked = events.iter().filter(|e| matches!(e, Event::Raked { .. }));
    assert_eq!(raked.count(), 5, "all but the one where something grows");
    assert_eq!(world.own_tiles().0, 1);
    assert_eq!(world.tiles[first + 3].crop, Some(crop));
    let n = world.tiles.len();
    plow(&mut world, (28, 14), 4);
    assert_eq!(world.tiles.len(), n, "no tile more than there were");
    assert_eq!(world.tiles[first + 3].crop, Some(crop));
}

#[test]
fn a_farm_holds_so_much_and_no_more() {
    let mut world = tuned("yard", |t| t.own[2] = 9);
    plow(&mut world, (28, 15), 9);
    over(&mut world, (37, 15));
    assert_eq!(world.may_plow((37, 15)), Err(Bar::Enough));
    assert_eq!(plowed(&hold(&mut world, PLOW, 60)), 0);
    // nor more fields than there are flags
    let mut world = at("yard");
    for k in 0..world.flags() {
        plow(&mut world, (1 + k * 2, 14), 1);
    }
    assert_eq!(world.own_fields().len(), FLAGS / 2);
    assert_eq!(world.may_plow((44, 15)), Err(Bar::Flags));
    assert_eq!(world.may_plow((2, 14)), Ok(()));
}

/// The weld gives as it does on the long row, and the farmer climbs off to see to it.
#[test]
fn the_weld_cracks_on_open_ground_too() {
    let mut world = at("yard");
    world.tractor.strength = 5;
    over(&mut world, (28, 15));
    let events = hold(&mut world, PLOW, 300);
    assert_eq!(plowed(&events), 5);
    assert!(events.iter().any(|e| matches!(e, Event::Cracked { .. })));
    assert!(!world.farmer.driving && world.tractor.broken());
}

/// Nothing that stands on a farm is plowed under, and nothing is set down on what is plowed.
#[test]
fn what_stands_there_stays() {
    let mut world = at("dark_lamp");
    for lamp in world.night.works.lamps.clone() {
        let cell = world.map().cell_of(lamp.at).unwrap();
        let far = (world.map().cell_at(cell).y - lamp.at.y).abs();
        let under = world.may_plow(cell).is_ok() && far < 30.0;
        assert!(!under, "under the lamp at {:?}", lamp.at);
    }
    world.tractor.strength = 100;
    plow(&mut world, (26, 14), 6);
    let at = world.map().cell_at((28, 14));
    assert!(!world.lamp_fits(at));
    assert!(world.lamp_fits(at + vec2(0.0, 37.0)), "between two rows");
    let grid = cell_for(world.globe(), Piece::Bench, 0, at);
    assert_eq!(
        world.fits(Piece::Bench, 0, grid),
        Err(No::Soil),
        "no bench on the crops"
    );
}

/// Soil comes as near to a decoration as a decoration may to soil and no nearer: a save sends
/// nothing back to its box, wherever about a tile it stands.
#[test]
fn a_decoration_beside_a_field_is_there_after_a_save() {
    let cell = (30, 15);
    let mut near = 0;
    for piece in [Piece::Bench, Piece::Lantern, Piece::Picket] {
        for (x, y) in (-6..=6).flat_map(|x| (-4..=4).map(move |y| (x, y))) {
            let mut world = at("yard");
            let at = world.map().cell_at(cell) + vec2(x as f32, y as f32) * CELL;
            let spot = cell_for(world.globe(), piece, 0, at);
            if world.fits(piece, 0, spot).is_err() {
                continue;
            }
            world.give_pieces(piece, 1, &mut Vec::new());
            world.decor.store[piece as usize] -= 1;
            world.decor.placed.push(Placed {
                piece,
                cell: spot,
                turn: 0,
                paint: 0,
                on: false,
                since: 0.0,
                touched: 0.0,
            });
            if world.may_plow(cell).is_err() {
                continue;
            }
            near += 1;
            let field = OWN;
            world.plots.push(Plot { cell, field });
            let mut tile = Tile::bare();
            tile.tilled = true;
            world.tiles.push(tile);
            let back = again(&world);
            let count = |w: &World| (w.decor.placed.len(), w.decor.store.clone());
            assert_eq!(count(&back), count(&world), "{piece:?} {x} {y}");
        }
    }
    assert!(near > 100, "{near} places");
}

/// Robots are told of a field by its flag, and do there all they do elsewhere.
#[test]
fn robots_work_a_field_by_its_flag() {
    let mut world = at("yard");
    world.farmer.seed = world.pair()[0];
    plow(&mut world, (28, 14), 8);
    hold(
        &mut world,
        Input {
            b: true,
            ..Input::NONE
        },
        1,
    );
    for r in &mut world.robots {
        (r.order.field, r.order.then, r.ordered) = (OWN, None, true);
        r.order.what = match r.kind {
            Kind::Planter => What::Melons,
            _ => What::Either,
        };
    }
    let events = hold(&mut world, Input::NONE, 60 * 180);
    let own = |x: f32, y: f32| {
        world
            .map()
            .cell_of(vec2(x, y))
            .is_some_and(|(_, r)| r == 14)
    };
    let planted = events
        .iter()
        .filter(|e| matches!(e, Event::Planted { x, y, .. } if own(*x, *y)));
    let picked = events
        .iter()
        .filter(|e| matches!(e, Event::Picked { x, y, .. } if own(*x, *y)));
    let (planted, picked) = (planted.count(), picked.count());
    assert!(
        planted >= 8 && picked >= 6,
        "{planted} planted, {picked} picked"
    );
}

/// Two fields that meet are one, the larger, and everybody who was told of the other knows.
#[test]
fn fields_that_meet_become_one() {
    let mut world = at("yard");
    world.tractor.strength = 100;
    plow(&mut world, (28, 15), 3);
    plow(&mut world, (33, 15), 6);
    assert_eq!(world.own_fields(), [OWN, OWN + 1]);
    let kinds: Vec<Kind> = world.robots.iter().map(|r| r.kind).collect();
    for (r, field) in world.robots.iter_mut().zip([OWN, OWN + 1, OWN, OWN]) {
        (r.order.field, r.order.then, r.ordered) = (field, Some(Then::Rest), true);
    }
    let picker = kinds.iter().position(|k| *k == Kind::Picker).unwrap();
    world.robots[picker].order.field = OWN + 1;
    world.robots[picker].order.then = Some(Then::Go(OWN));
    plow(&mut world, (31, 15), 2);
    assert_eq!(world.own_fields(), [OWN + 1], "the larger one stays");
    assert_eq!(world.tiles_of(OWN + 1).count(), 11);
    assert!(world.robots.iter().all(|r| r.order.field == OWN + 1));
    assert_eq!(world.robots[picker].order.then, Some(Then::Rest));
    assert_eq!(again(&world).plots, world.plots);

    // on the dry planet the pipe of the one that is gone waters both
    let mut world = at("yard_dry");
    let first = world.tap_ids().len() as u8;
    plow(&mut world, (26, 14), 2);
    plow(&mut world, (29, 14), 4);
    let pipe = |tap, from| Pipe { tap, from };
    world.water.works.laid.push(pipe(first, TOWER));
    let mut world = again(&world);
    plow(&mut world, (28, 14), 1);
    assert_eq!(world.own_fields(), [OWN + 1]);
    assert!(world.is_laid(usize::from(first) + 1) && !world.is_laid(first.into()));
    again(&world);
}

/// Once its field is grass again, a robot says so, and works again as soon as it is back.
#[test]
fn a_robot_whose_field_is_gone_says_so() {
    let mut world = at("yard");
    plow(&mut world, (28, 15), 3);
    for r in &mut world.robots {
        (r.order.field, r.order.then, r.ordered) = (OWN, None, true);
    }
    over(&mut world, (28, 15));
    hold(&mut world, RIGHT.holding(TURN), 70);
    assert_eq!(world.own_tiles().0, 0);
    hold(&mut world, Input::NONE, 60 * 40);
    let planter = |w: &World| {
        w.robots
            .iter()
            .find(|r| r.kind == Kind::Planter)
            .unwrap()
            .clone()
    };
    assert_eq!(planter(&world).nap, Some(Nap::FieldGone(OWN)));
    assert_eq!(planter(&world).order.field, OWN);
    plow(&mut world, (28, 15), 3);
    hold(&mut world, Input::NONE, 60 * 30);
    assert!(world.tiles_of(OWN).any(|t| world.tiles[t].crop.is_some()));
}

/// On the dry planet a field has a tap at the head of its first row, and one hose waters it all.
#[test]
fn one_tap_waters_a_whole_field() {
    let mut world = at("yard_dry");
    let before = world.tap_ids().len();
    plow(&mut world, (26, 14), 10);
    plow(&mut world, (2, 11), 4);
    assert_eq!(world.tap_ids().len(), before + 2);
    let tap = before as u8;
    let crop = world.pair()[0];
    for tile in world.tiles_of(OWN).collect::<Vec<_>>() {
        world.tiles[tile].plant(crop);
        world.tiles[tile].wet = 0.0;
    }
    world.water.works.level = 60.0;
    world.farmer.driving = false;
    // the farmer walks the hose there from the tap that is nearest
    let near = |w: &World, a: u8, b: u8| w.globe().distance(w.source(a), w.source(b));
    let from = (0..before as u8)
        .min_by(|&a, &b| near(&world, a, tap).total_cmp(&near(&world, b, tap)))
        .unwrap();
    world.water.works.laid.push(Pipe {
        tap: from,
        from: TOWER,
    });
    world = again(&world);
    world.farmer.pos = world.source(from) + vec2(0.0, 14.0);
    let a = Input {
        a: true,
        ..Input::NONE
    };
    hold(&mut world, a, 1);
    hold(&mut world, Input::NONE, 30);
    assert!(world.water.hose.is_some());
    world.farmer.pos = world.source(tap) + vec2(0.0, 14.0);
    let events = hold(&mut world, a, 1);
    assert!(events.iter().any(|e| matches!(e, Event::PipeLaid { .. })));
    hold(&mut world, Input::NONE, 60 * 12);
    let dry = world.tiles_of(OWN).filter(|&t| world.tiles[t].wet <= 0.0);
    assert_eq!(dry.count(), 0);
    let back = again(&world);
    assert_eq!(back.water.works, world.water.works);
    // a longer row takes its tap along, and a field that is gone takes it away
    let was = world.source(tap);
    world.tractor.strength = 100;
    plow(&mut world, (25, 14), 1);
    assert_eq!(world.source(tap), world.globe().norm(was - vec2(T, 0.0)));
    for tile in world.tiles_of(OWN).collect::<Vec<_>>() {
        world.tiles[tile].clear();
    }
    over(&mut world, (25, 14));
    hold(&mut world, RIGHT.holding(TURN), 60 * 4);
    assert_eq!(world.own_fields(), [OWN + 1]);
    assert!(!world.is_laid(tap.into()));
}

/// A planet without stakes is all the farmer's: there they plow wherever nothing stands.
#[test]
fn without_stakes_the_whole_planet_can_be_plowed() {
    let mut world = tuned("farm", |t| t.own[0] = 200);
    assert!(world.map().yard.is_none() && world.has_yard());
    (world.tractor.welds, world.tractor.strength) = (1, 400);
    let open = world.map().open_cells();
    let rows: Vec<u8> = open.iter().map(|c| c.1).collect();
    assert!(open.len() > 80, "{} tiles", open.len());
    assert!(rows.contains(&0) && *rows.iter().max().unwrap() > 15);
    // over the edge of the map, which is nowhere on the ground
    let wide = world.map().size.0 as u8;
    let row = (0..18u8)
        .find(|&r| {
            [wide - 2, wide - 1, 0, 1]
                .iter()
                .all(|&c| open.contains(&(c, r)))
        })
        .expect("a row that goes over the edge");
    plow(&mut world, (wide - 2, row), 4);
    assert_eq!(world.own_fields(), [OWN]);
    assert_eq!(
        world.head_of(OWN),
        Some(world.map().cell_at((wide - 2, row)))
    );
    let back = World::load(1, world.tuning.clone(), &world.save().unwrap()).unwrap();
    assert_eq!(back.plots, world.plots);
}

/// The skybean's lights shine on every farm, on top of all that its windmills give, and the
/// bench and a flight know of them.
#[test]
fn the_skybean_has_lights_for_every_farm() {
    let most = |w: &mut World| {
        w.forge.mills = MILLS as u32;
        w.power()
    };
    let starts = ["farm", "moss", "main", "dry", "dark"];
    for (start, lights) in starts.into_iter().zip([8, 8, 20, 14, 14]) {
        let mut world = at(start);
        assert_eq!(most(&mut world), lights, "{start}");
        world.bean.came = true;
        world.bean.planted = true;
        for (grown, more) in [(1, 0), (2, 2), (3, 2), (4, 4), (5, 4)] {
            world.bean.grown = grown;
            assert_eq!(most(&mut world), lights + more, "{start}, grown {grown}");
        }
    }
    // four more fly to a small farm than did, and all of it is a farm that can be saved
    let mut world = at("large");
    let without = world.too_many_for(0);
    assert!(without > 4);
    (world.bean.came, world.bean.planted, world.bean.grown) = (true, true, GROWTHS as u32);
    (world.bean.seen, world.bean.hoops) = (true, [0.9; GROWTHS]);
    assert_eq!(world.too_many_for(0), without - 4);
    again(&world);
}

/// Nobody plows the skybean's plot, not before the bean has come either, nor right behind it.
#[test]
fn the_skybeans_plot_stays() {
    let world = at("yard");
    let plot = world.bean_at().unwrap();
    let there = world.map().cell_of(plot);
    assert!(there.is_none_or(|cell| world.may_plow(cell).is_err()));
    for cell in world.map().open_cells() {
        let e = world.globe().delta(plot, world.map().cell_at(cell));
        assert!(e.x.abs() > 48.0 || e.y.abs() > 40.0, "{cell:?}");
    }
}

fn again(w: &World) -> World {
    World::load(1, w.tuning.clone(), &w.save().unwrap()).unwrap()
}

#[test]
fn a_save_keeps_every_field() {
    for start in ["large", "large_dry", "large_dark"] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 60 * 20);
        let save = world.save().unwrap();
        let back = again(&world);
        assert_eq!(back.save().unwrap(), save, "{start}");
        assert_eq!(back.plots, world.plots);
        assert_eq!(back.robots.len(), world.robots.len());
        // and as it stays behind, with who works there
        for r in &mut world.robots {
            r.stays = true;
        }
        let plots = world.plots.clone();
        fly(&mut world, 1);
        let mut world = again(&world);
        assert_eq!(world.away[0].plots, plots);
        assert!(world.plots.is_empty());
        let came = world.away[0].came_in();
        hold(&mut world, Input::NONE, 60 * 60);
        let more = world.away[0].came_in();
        assert!(more.sum() > came.sum() + 10, "{start}: {came:?} {more:?}");
        fly(&mut world, at(start).planet);
        assert_eq!(world.plots, plots);
    }
}

#[test]
fn a_save_with_a_field_that_cannot_be_is_refused() {
    let world = at("large");
    let load = |change: &dyn Fn(&mut Value)| {
        let mut raw = serde_json::to_value(world.save().unwrap()).unwrap();
        change(&mut raw);
        let save: Save = serde_json::from_value(raw).unwrap();
        World::load(1, Tuning::default(), &save)
    };
    assert!(load(&|_| {}).is_ok());
    assert!(load(&|k| k["plots"][0]["field"] = 3.into()).is_err());
    assert!(load(&|k| k["plots"][0]["cell"][0] = 200.into()).is_err());
    assert!(load(&|k| k["plots"][0]["cell"] = k["plots"][1]["cell"].clone()).is_err());
    assert!(
        load(&|k| {
            k["plots"].as_array_mut().unwrap().pop();
        })
        .is_err()
    );
}

/// What the game wrote the day before there were fields to plow.
const BEFORE: [(&str, &str); 6] = [
    ("away", include_str!("saves/unplowed_away.json")),
    ("crowded", include_str!("saves/unplowed_crowded.json")),
    ("dry", include_str!("saves/unplowed_dry.json")),
    ("dark", include_str!("saves/unplowed_dark.json")),
    ("crew", include_str!("saves/unplowed_crew.json")),
    // with the skybean in flower, and all the robots there was light for on the smallest farm
    ("bean", include_str!("saves/unplowed_bean.json")),
];

/// All that is in the old save is in the new one, word for word.
fn holds(name: &str, old: &Value, new: &Value) {
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, old) in old {
                let new = new
                    .get(key)
                    .unwrap_or_else(|| panic!("{name}.{key} is gone"));
                holds(&format!("{name}.{key}"), old, new);
            }
        }
        // it kept two numbers where there is one for every crop by now
        (Value::Array(old), Value::Array(new)) if old.len() == 2 && new.len() == CROPS => {
            let sum = |all: &[Value]| all.iter().map(|n| n.as_u64().unwrap()).sum::<u64>();
            assert_eq!(sum(old), sum(new), "{name}");
        }
        (Value::Array(old), Value::Array(new)) => {
            // a list with a place for each planet has one more since there is a sixth
            assert!(
                old.len() == new.len() || (old.len(), new.len()) == (WILD, PLANETS),
                "{name}"
            );
            for (i, (old, new)) in old.iter().zip(new).enumerate() {
                holds(&format!("{name}[{i}]"), old, new);
            }
        }
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!(
                (a - b).abs() < 1e-3 * a.abs().max(1.0),
                "{name}: {a} is {b}"
            );
        }
        _ => assert_eq!(old, new, "{name}"),
    }
}

#[test]
fn every_crop_robot_pipe_lamp_and_piece_of_an_old_save_is_where_it_was() {
    for (name, text) in BEFORE {
        let old: Value = serde_json::from_str(text).unwrap();
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        world.check_invariants().unwrap();
        holds(
            name,
            &old,
            &serde_json::to_value(world.save().unwrap()).unwrap(),
        );
        assert!(world.plots.is_empty() && world.away.iter().all(|l| l.plots.is_empty()));
        // and it goes on, with a field of its own on a planet that has the ground for it
        hold(&mut world, Input::NONE, 60 * 20);
        if world.has_yard() {
            (world.tractor.welds, world.tractor.strength) = (1, 40);
            let open = world.map().open_cells();
            let cell = *open.iter().find(|&&c| world.may_plow(c).is_ok()).unwrap();
            plow(&mut world, cell, 1);
            assert_eq!(again(&world).plots, world.plots);
        }
    }
}

/// Each farm has lights of its own: robots elsewhere take none of them, and no more fly to a
/// farm than it has light for.
#[test]
fn each_farm_has_its_own_robots() {
    let lights = |start: &str, mills: u32| {
        let mut w = at(start);
        w.forge.mills = mills;
        w.power()
    };
    let all: Vec<[u32; 2]> = ["farm", "meadow", "main", "dry", "dark"]
        .iter()
        .map(|start| [lights(start, 0), lights(start, 5)])
        .collect();
    assert_eq!(all, [[3, 8], [3, 8], [5, 20], [4, 14], [4, 14]]);

    let mut world = at("large");
    (world.flown, world.opened) = (0b1_1111, 0b1_1110);
    assert_eq!(world.lights_taken(), 20);
    assert_eq!(world.too_many_for(1), 12);
    // the page that asks who stays keeps the rocket until enough of them do
    world.asked = 0b1_1111;
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    for i in 0..60 * 20 {
        let there = world.stars.as_ref().is_some_and(|s| s.to == 1);
        let input = Input {
            a: i % 20 == 0 && (world.scene != Scene::Stars || there),
            right: i % 20 == 0 && world.scene == Scene::Stars && !there,
            ..Input::NONE
        };
        hold(&mut world, input, 1);
    }
    assert_eq!((world.planet, world.scene), (2, Scene::Stay));
    let built = world.robots.iter_mut().filter(|r| r.made.is_some());
    built.skip(8).for_each(|r| r.stays = true);
    assert_eq!(world.too_many_for(1), 0);
    fly(&mut world, 1);
    assert_eq!(world.crew().count(), 8);
    assert_eq!(world.away[0].robots.len(), 12);
    world.check_invariants().unwrap();
    assert_eq!(world.lights_taken(), 8);
}
