//! Farms on Roundabout saved before its windmill was moved, with things where it stands now.

mod common;
use common::fly;
use engine::prelude::*;
use space_farmer::*;

/// On Roundabout, with ninety-two pieces set out on and about the spot.
const THERE: &str = include_str!("saves/main_mill.json");
/// The same farm, with the farmer gone to Pebble.
const AWAY: &str = include_str!("saves/main_mill_away.json");
/// The farmer, the tractor and four robots on the spot, and no piece.
const PARKED: &str = include_str!("saves/main_mill_parked.json");

fn open(text: &str) -> World {
    let save: Save = serde_json::from_str(text).unwrap();
    World::load(1, Tuning::default(), &save).unwrap()
}

fn run(w: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        w.step(&input, &mut events);
        w.check_invariants().unwrap();
    }
    events
}

/// The windmill's foot: its middle, and how far it reaches.
fn mill(w: &World) -> (Vec2, Vec2) {
    let map = w.map();
    let mut mills = map
        .props
        .iter()
        .filter(|(prop, _)| format!("{prop:?}") == "Windmill");
    let &(prop, at) = mills.next().unwrap();
    (at + vec2(0.0, -3.0), prop.foot())
}

/// How near a box comes to the middle of the foot: below 1 they touch.
fn near(w: &World, at: Vec2, half: Vec2) -> f32 {
    let (middle, foot) = mill(w);
    let e = w.globe().delta(middle, at);
    vec2(
        (e.x.abs() - half.x).max(0.0) / foot.x,
        (e.y.abs() - half.y).max(0.0) / foot.y,
    )
    .length()
}

/// What was set out in a save, as it was written: the kind and the cell.
fn stood(text: &str) -> Vec<(String, (u8, u8))> {
    let save: serde_json::Value = serde_json::from_str(text).unwrap();
    let list = save["decor"]["placed"].as_array().unwrap();
    list.iter()
        .map(|p| {
            let cell = serde_json::from_value(p["cell"].clone()).unwrap();
            (p["piece"].as_str().unwrap().to_string(), cell)
        })
        .collect()
}

fn name(piece: Piece) -> String {
    let name = serde_json::to_value(piece).unwrap();
    name.as_str().unwrap().to_string()
}

/// How many of a piece were in the box when the farm was saved.
fn in_the_box(piece: Piece) -> u32 {
    let save: serde_json::Value = serde_json::from_str(THERE).unwrap();
    let store: Vec<(Piece, u32)> = serde_json::from_value(save["decor"]["store"].clone()).unwrap();
    (store.iter().filter(|(kind, _)| *kind == piece))
        .map(|(_, n)| n)
        .sum()
}

/// What is out on the farm is what was, but for what the windmill stands on, and that is in
/// the box.
fn check(w: &World) {
    let before = stood(THERE);
    assert_eq!(before.len(), 92);
    let after: Vec<_> = (w.decor.placed.iter())
        .map(|p| (name(p.piece), p.cell))
        .collect();
    let boxed: Vec<_> = before.iter().filter(|p| !after.contains(p)).collect();
    assert_eq!(after.len() + boxed.len(), before.len());
    assert!(!boxed.is_empty(), "nothing stood on the spot");
    for (p, at) in w.pieces() {
        assert!(near(w, at, p.half()) >= 1.0, "{p:?} stands in the windmill");
    }
    for piece in Piece::ALL {
        let back = boxed.iter().filter(|(kind, _)| *kind == name(piece));
        let all = in_the_box(piece) + back.count() as u32;
        assert_eq!(w.decor.stored(piece), all, "{piece:?}");
        // and only what touches the windmill went back
        for (_, cell) in boxed.iter().filter(|(kind, _)| *kind == name(piece)) {
            let it = Placed {
                piece,
                cell: *cell,
                turn: 0,
                paint: 0,
                on: false,
                since: 0.0,
                touched: 0.0,
            };
            assert!(near(w, it.at(w.globe()), it.half()) < 1.0, "{it:?} went");
        }
    }
}

#[test]
fn what_stood_where_the_windmill_stands_now_is_back_in_the_box() {
    let mut w = open(THERE);
    check(&w);
    run(&mut w, Input::NONE, 60 * 60);
    check(&w);
    // and kept once more it stays so
    let save = w.save().unwrap();
    check(&World::load(1, Tuning::default(), &save).unwrap());
}

#[test]
fn a_farm_that_was_left_has_it_in_the_box_when_the_farmer_is_back() {
    let mut w = open(AWAY);
    assert_eq!(w.planet, 0);
    run(&mut w, Input::NONE, 60 * 10);
    fly(&mut w, 2);
    check(&w);
    run(&mut w, Input::NONE, 60 * 10);
}

#[test]
fn whoever_was_on_the_spot_gets_out() {
    let sides = [
        Input {
            left: true,
            ..Input::NONE
        },
        Input {
            right: true,
            ..Input::NONE
        },
        Input {
            up: true,
            ..Input::NONE
        },
        Input {
            down: true,
            ..Input::NONE
        },
    ];
    for driving in [false, true] {
        for side in sides {
            let mut w = open(PARKED);
            assert!(near(&w, w.farmer.pos, Vec2::ZERO) < 1.0);
            w.farmer.driving = driving;
            run(&mut w, side, 60);
            let at = if driving { w.tractor.pos } else { w.farmer.pos };
            assert!(
                near(&w, at, Vec2::ZERO) >= 0.99,
                "{driving} {side:?} {at:?}"
            );
        }
    }
    // the robots walk off to their work and do it
    let mut w = open(PARKED);
    assert_eq!(w.robots.len(), 4);
    let before = w.by_robots;
    let mut out = [false; 4];
    for _ in 0..60 * 3 {
        run(&mut w, Input::NONE, 60);
        for (out, r) in out.iter_mut().zip(&w.robots) {
            *out |= near(&w, r.pos, Vec2::ZERO) >= 1.0;
        }
    }
    assert_eq!(out, [true; 4]);
    assert!(w.by_robots > before, "they bring nothing");
}
