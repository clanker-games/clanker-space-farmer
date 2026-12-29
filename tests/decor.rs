//! Decorations: the hand that places them, where they may stand, and that they are never in
//! the way of the farm.

mod common;
use common::fly;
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
const START: Input = Input {
    start: true,
    ..Input::NONE
};

fn act(name: &str) -> Input {
    let i = World::ACTIONS.iter().position(|a| a.name == name).unwrap();
    let mut input = Input::NONE;
    input.actions |= 1 << i;
    input
}

/// Everything there is, a few of each.
fn rich(world: &mut World) {
    world.decor.begun = true;
    for piece in Piece::ALL {
        world.give_pieces(piece, 6, &mut Vec::new());
    }
}

/// Puts pieces down anywhere they fit, by a number of its own.
fn scatter(world: &mut World, seed: u64, tries: u32) {
    let mut rng = Rng::new(seed);
    let mut none = Vec::new();
    for _ in 0..tries {
        let piece = Piece::ALL[rng.index(Piece::ALL.len())];
        let turn = rng.range_i32(0, i32::from(piece.card().turns)) as u8;
        let cell = cell_at(world.globe(), rng.range_i32(0, 64), rng.range_i32(0, 56));
        if world.fits(piece, turn, cell).is_ok() {
            world.give_pieces(piece, 1, &mut none);
            world.put(piece, turn, 0, cell, &mut none).unwrap();
        }
    }
    world.check_invariants().unwrap();
}

/// What the farm did, without what is only of decorations.
fn farm_events(events: &[Event]) -> Vec<Event> {
    events
        .iter()
        .filter(|e| !matches!(e, Event::FirstBox | Event::Touched { .. }))
        .cloned()
        .collect()
}

#[test]
fn the_first_box_comes_and_the_hand_sets_a_piece_down() {
    let mut w = at("robots");
    let short = w.tuning.box_at - 1;
    w.cargo = Crops::pair(0, [short, 0]);
    [w.by_hand, w.by_robots] = [short, 0];
    assert!(!hold(&mut w, Input::NONE, 2).contains(&Event::FirstBox));
    w.cargo = Crops::pair(0, [short, 1]);
    w.by_hand += 1;
    let events = hold(&mut w, Input::NONE, 2);
    assert!(events.contains(&Event::FirstBox));
    press(&mut w, act("decorate"));
    assert_eq!(w.scene, Scene::Decorate);
    hold(&mut w, Input::NONE, 10);
    // the first card is the fence
    press(&mut w, A);
    let had = w.decor.stored(Piece::Picket);
    let mut set = None;
    for _ in 0..40 {
        press(&mut w, RIGHT);
        if let Some(e) = press(&mut w, A)
            .into_iter()
            .find(|e| matches!(e, Event::SetDown { .. }))
        {
            set = Some(e);
            break;
        }
    }
    assert!(set.is_some());
    assert_eq!(w.decor.stored(Piece::Picket), had - 1);
    assert_eq!(w.decor.placed.len(), 1);
    // away with what is in the hand, and up with what stands there
    press(&mut w, B);
    let events = press(&mut w, A);
    assert!(events.iter().any(|e| matches!(e, Event::TakenUp { .. })));
    assert_eq!(w.decor.stored(Piece::Picket), had);
    press(&mut w, B);
    press(&mut w, B);
    assert_eq!(w.scene, Scene::Farm);
}

#[test]
fn a_run_of_fence_is_laid_with_the_button_held() {
    let mut w = at("robots");
    rich(&mut w);
    // open sand east of the rocket, all the way over the edge
    w.farmer.pos = vec2(24.0 * T, 11.2 * T);
    w.begin_decorating(&mut Vec::new());
    hold(&mut w, Input::NONE, 10);
    press(&mut w, A);
    hold(&mut w, Input { ..A }, 1);
    hold(&mut w, Input { right: true, ..A }, 90);
    let laid: Vec<_> = w
        .pieces()
        .filter(|(p, _)| p.piece == Piece::Picket)
        .collect();
    assert!(laid.len() >= 4, "{} laid", laid.len());
    for pair in laid.windows(2) {
        let e = w.globe().delta(pair[0].1, pair[1].1);
        assert!((e.x.rem_euclid(T)).min(T - e.x.rem_euclid(T)) < 0.1 && e.y.abs() < 0.1);
    }
}

#[test]
fn the_mouse_sets_down_takes_up_and_buys() {
    let mut w = at("robots");
    rich(&mut w);
    w.town.cogs = 20;
    w.farmer.pos = vec2(24.0 * T, 11.8 * T);
    w.cam = w.farmer.pos;
    w.begin_decorating(&mut Vec::new());
    let mouse = |x, y, left| Input {
        pointer: Some((x, y)),
        mouse_left: left,
        ..Input::NONE
    };
    hold(&mut w, mouse(600, 300, false), 12);
    // the fifth card is the bench
    let bench = (18 + 12 + 4 * 118 + 50, 640);
    press(&mut w, mouse(bench.0, bench.1, true));
    hold(&mut w, mouse(640, 330, false), 4);
    let events = hold(&mut w, mouse(640, 330, true), 1);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::SetDown {
                piece: Piece::Bench,
                ..
            }
        )),
        "{events:?}"
    );
    // the pointer is where it stands
    let at = w.pieces().next().unwrap().1;
    let there = w.globe().norm(w.cam + vec2(0.0, 330.0 - 360.0));
    assert!(w.globe().distance(at, there) < CELL * 1.5);
    // none left of a kind: a press on its card buys more
    w.decor.got[Piece::Gate as usize] -= w.decor.store[Piece::Gate as usize];
    w.decor.store[Piece::Gate as usize] = 0;
    let gate = (18 + 12 + 118 + 50, 640);
    hold(&mut w, mouse(gate.0, gate.1, false), 2);
    let events = hold(&mut w, mouse(gate.0, gate.1, true), 1);
    assert!(events.contains(&Event::BoughtPiece { piece: Piece::Gate }));
    assert!(w.town.cogs < 20);
}

/// The whole promise of the thing: whatever stands wherever, the farm does as it does without.
#[test]
fn no_layout_changes_what_the_farm_does() {
    let steps = 2400;
    for (start, seed) in [
        ("robots", 1),
        ("robots", 2),
        ("robots", 3),
        ("tractor", 4),
        ("town", 5),
        ("meadow", 6),
    ] {
        let mut plain = at(start);
        let mut full = at(start);
        plain.decor.begun = true;
        full.decor.begun = true;
        scatter(&mut full, seed, 900);
        // the same keepsakes in both, so neither has news the other lacks
        for piece in Set::Keepsakes.pieces() {
            plain.give_pieces(piece, 1, &mut Vec::new());
        }
        plain.news = None;
        assert!(full.decor.placed.len() > 60, "{start}");
        let mut rng = Rng::new(seed);
        let mut input = Input::NONE;
        for step in 0..steps {
            if step % 20 == 0 {
                input = Input {
                    left: rng.chance(0.3),
                    right: rng.chance(0.4),
                    up: rng.chance(0.3),
                    down: rng.chance(0.3),
                    ..Input::NONE
                };
            }
            let (mut a, mut b) = (Vec::new(), Vec::new());
            plain.step(&input, &mut a);
            full.step(&input, &mut b);
            assert_eq!(farm_events(&a), farm_events(&b), "{start} at {step}");
            assert_eq!(plain.farmer.pos, full.farmer.pos, "{start} at {step}");
        }
        for (a, b) in plain.robots.iter().zip(&full.robots) {
            assert_eq!(a.pos, b.pos);
        }
        assert_eq!(plain.tiles, full.tiles);
        assert_eq!(plain.tractor.pos, full.tractor.pos);
        assert_eq!(plain.cargo, full.cargo);
    }
}

#[test]
fn doors_the_rocket_the_cave_and_the_crops_stay_clear() {
    for start in ["town", "meadow"] {
        for seed in 0..6 {
            let mut w = at(start);
            scatter(&mut w, seed, 1500);
            let wrap = w.globe();
            let clear = |at: Vec2, what: &str| {
                for (p, middle) in w.pieces().filter(|(p, _)| !p.piece.flat()) {
                    let (e, r) = (wrap.delta(middle, at), p.half());
                    assert!(
                        e.x.abs() > r.x || e.y.abs() > r.y,
                        "{:?} stands on {what}",
                        p.piece
                    );
                }
            };
            for tile in 0..w.map().tiles() {
                clear(w.map().tile_at(tile), "a tile");
            }
            clear(DOOR + vec2(0.0, 24.0), "the rocket's door");
            clear(HOPPER + vec2(6.0, 20.0), "the hopper");
            clear(w.mouth().unwrap(), "the cave's mouth");
            for &(house, at) in w.map().houses {
                clear(doorstep(house, at) + vec2(0.0, 12.0), "a doorstep");
            }
            // no two stand in each other, over the edges too
            let all: Vec<_> = w.pieces().collect();
            for (i, (a, at)) in all.iter().enumerate() {
                for (b, there) in &all[..i] {
                    if a.piece.flat() != b.piece.flat() {
                        continue;
                    }
                    let (e, r) = (wrap.delta(*at, *there), a.half() + b.half());
                    assert!(e.x.abs() > r.x - 1.5 || e.y.abs() > r.y - 1.5);
                }
            }
        }
    }
}

#[test]
fn a_decorated_farm_is_kept_and_an_old_save_has_none() {
    let mut w = at("robots");
    rich(&mut w);
    scatter(&mut w, 3, 400);
    for (i, p) in w.decor.placed.iter_mut().enumerate() {
        p.paint = i as u8 % PAINTS;
        p.on = i % 2 == 0;
    }
    let save = w.save().unwrap();
    let back = World::load(1, Tuning::default(), &save).unwrap();
    assert_eq!(back.decor.store, w.decor.store);
    assert_eq!(back.decor.got, w.decor.got);
    let look = |w: &World| -> Vec<_> {
        w.decor
            .placed
            .iter()
            .map(|p| (p.piece, p.cell, p.turn, p.paint, p.on))
            .collect()
    };
    assert_eq!(look(&back), look(&w));
}

#[test]
fn what_stands_on_a_farm_stays_and_the_box_comes_along() {
    let mut w = at("end");
    rich(&mut w);
    scatter(&mut w, 8, 300);
    let got = w.decor.got.clone();
    let stood = w.decor.placed.clone();
    let there = w.decor.store.clone();
    fly(&mut w, 1);
    assert!(w.decor.placed.is_empty());
    // what stands on the farm stays there, and the box comes along
    assert_eq!(w.decor.store, there);
    assert_eq!(w.decor.got, got);
    fly(&mut w, 0);
    let look = |all: &[Placed]| -> Vec<_> {
        all.iter()
            .map(|p| (p.piece, p.cell, p.turn, p.paint, p.on))
            .collect()
    };
    assert_eq!(look(&w.decor.placed), look(&stood));
    assert_eq!(w.decor.store, there);
}

/// Buttons and the mouse at random, on a farm full of things: nothing is lost, and no step
/// breaks a rule.
#[test]
fn any_hand_leaves_everything_whole() {
    for seed in 0..10 {
        let mut w = at("robots");
        rich(&mut w);
        w.town.cogs = 60;
        scatter(&mut w, seed, 200);
        w.begin_decorating(&mut Vec::new());
        let mut rng = Rng::new(seed);
        let mut input = Input::NONE;
        for step in 0..1500 {
            if step % 5 == 0 {
                input = Input {
                    left: rng.chance(0.2),
                    right: rng.chance(0.25),
                    up: rng.chance(0.2),
                    down: rng.chance(0.2),
                    a: rng.chance(0.3),
                    b: rng.chance(0.08),
                    start: rng.chance(0.05),
                    mouse_left: rng.chance(0.2),
                    mouse_right: rng.chance(0.05),
                    pointer: rng
                        .chance(0.5)
                        .then(|| (rng.range_i32(0, 1280), rng.range_i32(0, 720))),
                    ..Input::NONE
                };
                if rng.chance(0.2) {
                    input.actions = act(["turn", "paint"][rng.index(2)]).actions;
                }
            }
            w.step(&input, &mut Vec::new());
            w.check_invariants().unwrap();
            if w.scene == Scene::Farm {
                w.begin_decorating(&mut Vec::new());
            }
        }
        let mut list = DrawList::default();
        w.draw(&mut list);
    }
}

/// What a neighbor asks: what stands near a place, and a piece for the farmer.
#[test]
fn a_neighbor_can_look_about_and_give_a_piece() {
    let mut w = at("decorated");
    let bench = w
        .pieces()
        .find(|(p, _)| p.piece.card().touch == Some(Use::Seat))
        .map(|(_, at)| at)
        .unwrap();
    let near = w.pieces_near(bench, 100.0);
    assert_eq!(near[0].0.piece, Piece::Bench);
    let had = w.decor.stored(Piece::Barrow);
    let mut events = Vec::new();
    w.give_pieces(Piece::Barrow, 1, &mut events);
    assert_eq!(w.decor.stored(Piece::Barrow), had + 1);
    assert_eq!(
        events,
        [Event::GotPiece {
            piece: Piece::Barrow,
            n: 1
        }]
    );
    let _ = START;
}

#[test]
fn the_farmer_sits_down_and_gets_up_where_they_stood() {
    let mut w = at("robots");
    w.decor.begun = true;
    w.news = None;
    let mut none = Vec::new();
    // each seat in open ground, and the farmer beside it
    for (piece, turn) in [
        (Piece::Bench, 0),
        (Piece::Bench, 1),
        (Piece::Bench, 2),
        (Piece::Bench, 3),
        (Piece::MoonSeat, 1),
        (Piece::Stool, 0),
        (Piece::GeodeSeat, 0),
    ] {
        let spot = vec2(26.0 * 48.0, 16.5 * 48.0);
        let cell = cell_for(w.globe(), piece, turn, spot);
        w.give_pieces(piece, 1, &mut none);
        w.put(piece, turn, 0, cell, &mut none).unwrap();
        w.farmer.pos = spot + vec2(0.0, 30.0);
        let stood = w.farmer.pos;
        hold(&mut w, Input::NONE, 40);
        let events = press(
            &mut w,
            Input {
                a: true,
                ..Input::NONE
            },
        );
        assert!(
            events.iter().any(|e| matches!(e, Event::Touched { .. })),
            "{piece:?} {turn}: {events:?}"
        );
        hold(&mut w, Input::NONE, 60);
        assert!(w.sits());
        assert_eq!(w.farmer.pos, stood);
        // up again by a press, which does nothing else, or by walking off
        if turn % 2 == 0 {
            let events = press(
                &mut w,
                Input {
                    a: true,
                    ..Input::NONE
                },
            );
            assert!(!events.iter().any(|e| matches!(e, Event::Touched { .. })));
        } else {
            hold(
                &mut w,
                Input {
                    down: true,
                    ..Input::NONE
                },
                4,
            );
            assert_ne!(w.farmer.pos, stood);
        }
        assert!(!w.sits());
        hold(&mut w, Input::NONE, 40);
        assert!(w.rest.is_none());
        w.take_up(0, &mut none);
        w.check_invariants().unwrap();
    }
}

#[test]
fn no_screen_holds_more_than_can_be_drawn() {
    let mut w = at("robots");
    scatter(&mut w, 11, 9000);
    let wrap = w.globe();
    for (_, at) in w.pieces() {
        let mut shapes = 0;
        for (it, there) in w.pieces() {
            let e = wrap.delta(at, there);
            if e.x.abs() < 640.0 && e.y.abs() < 360.0 {
                shapes += u32::from(HEFT[it.piece as usize]);
            }
        }
        // one set down later at the side of this screen had a middle of its own
        assert!(shapes < CROWD * 2, "{shapes} about {at:?}");
    }
}

#[test]
fn the_cavern_set_is_paid_in_ore_and_the_cave_gives_what_it_gave() {
    let mut w = at("robots");
    let mut events = Vec::new();
    assert!(!w.buy_pack(Piece::ShardLamp, &mut events));
    w.mine.ore = [9, 9, 9, 9];
    let quick = w.mine.ore;
    assert!(w.buy_pack(Piece::ShardLamp, &mut events));
    // what is spent here is counted apart: the robots stay as quick as the ore made them
    assert_eq!(w.mine.ore, quick);
    assert_eq!(w.ore_left(Ore::Shard), 4);
    assert!(!w.buy_pack(Piece::ShardLamp, &mut events));
    assert_eq!(w.town.cogs, at("robots").town.cogs);
    w.check_invariants().unwrap();
}

#[test]
fn each_keepsake_comes_once_when_what_it_is_for_is_done() {
    let mut w = at("robots");
    w.decor.begun = true;
    w.decor.got = vec![0; Piece::ALL.len()];
    w.decor.store = vec![0; Piece::ALL.len()];
    w.mine.cleared = true;
    let events = hold(&mut w, Input::NONE, 1200);
    for piece in Set::Keepsakes.pieces() {
        let came = events
            .iter()
            .filter(|e| matches!(e, Event::GotPiece { piece: p, .. } if *p == piece))
            .count();
        assert_eq!(came, usize::from(w.earned(piece)), "{piece:?}");
    }
    assert!(w.earned(Piece::StoneGrump) && !w.earned(Piece::LittleRocket));
}

#[test]
fn a_gate_fits_in_a_fence_either_way_round() {
    let mut w = at("robots");
    let mut none = Vec::new();
    let at = vec2(26.0, 16.0) * 48.0;
    w.give_pieces(Piece::Picket, 4, &mut none);
    w.give_pieces(Piece::Gate, 2, &mut none);
    let mut put = |piece, turn, off: Vec2| {
        let cell = cell_for(w.globe(), piece, turn, at + off);
        w.put(piece, turn, 0, cell, &mut none).unwrap();
        w.pieces().last().unwrap().1
    };
    // across, and then towards you: every middle is a tile from the next
    let across = [
        put(Piece::Picket, 0, vec2(0.0, 0.0)),
        put(Piece::Gate, 0, vec2(48.0, 0.0)),
        put(Piece::Picket, 0, vec2(96.0, 0.0)),
    ];
    let down = [
        put(Piece::Gate, 1, vec2(0.0, 48.0)),
        put(Piece::Picket, 0, vec2(0.0, 96.0)),
    ];
    assert_eq!(across[1] - across[0], vec2(48.0, 0.0));
    assert_eq!(across[2] - across[1], vec2(48.0, 0.0));
    assert_eq!(down[0] - across[0], vec2(0.0, 48.0));
    assert_eq!(down[1] - down[0], vec2(0.0, 48.0));
}

#[test]
fn only_a_lit_lamp_lights_the_ground_under_it() {
    let mut world = at("garden");
    let wrap = world.globe();
    let mut lamps = 0;
    for i in 0..world.decor.placed.len() {
        let it = world.decor.placed[i];
        if it.piece.card().touch != Some(Use::Light) {
            assert_eq!(it.light(wrap), None, "{:?} is no lamp", it.piece);
            continue;
        }
        lamps += 1;
        let (at, _) = it.light(wrap).expect("a lamp is lit when it is set down");
        assert!(wrap.distance(at, it.at(wrap)) < 24.0);
        world.decor.placed[i].on = false;
        assert_eq!(world.decor.placed[i].light(wrap), None);
    }
    assert_eq!(lamps, 3);
}

#[test]
fn letters_and_evenings_have_room() {
    for planet in ["town", "moss"] {
        let mut world = at(planet);
        rich(&mut world);
        for day in 0..7 {
            world.town.life.day = 7 + day;
            let middle = world.evening_middle();
            // half tiles all about the middle, across the seam too
            for (x, y) in [(0.0, 0.0), (-100.0, 0.0), (100.0, 0.0), (0.0, 30.0)] {
                let at = world.globe().norm(middle + vec2(x, y));
                let cell = ((at.x / 24.0) as u8 % 64, (at.y / 24.0) as u8 % 56);
                assert!(
                    world.fits(Piece::Stool, 0, cell).is_err(),
                    "{planet}, day {day}: a stool stands in the evening at {x} {y}"
                );
            }
        }
        let front = world.globe().norm(MAILBOX + vec2(0.0, 14.0));
        let cell = ((front.x / 24.0) as u8, (front.y / 24.0) as u8);
        assert!(world.fits(Piece::Stool, 0, cell).is_err());
    }
}
