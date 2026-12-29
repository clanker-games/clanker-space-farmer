//! The old mine under Roundabout and the wet cave under Biscuit: the cart, the spouts, the mole
//! and the toad, and what each cave does for the farm over it once it is cleared.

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

/// In there, with the small ones gone already and whoever sleeps there fast asleep.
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

fn count(events: &[Event], pass: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| pass(e)).count()
}

fn den(world: &mut World) -> &mut Den {
    world.den.as_mut().unwrap()
}

/// Seconds the cart needs for the whole ring.
fn lap(world: &World, speed: f32) -> u32 {
    (rails(world.planet).unwrap().long / speed * 60.0) as u32
}

#[test]
fn every_start_steps_and_draws() {
    let starts = [
        "mine",
        "mine_boss",
        "mine_works",
        "mine_mouth",
        "mine_bell",
        "mine_raid",
        "spring",
        "spring_boss",
        "spring_works",
        "spring_mouth",
        "spring_bell",
        "spring_raid",
        "spring_lake",
    ];
    for start in starts {
        let mut world = at(start);
        for _ in 0..8 {
            hold(&mut world, Input::NONE, 40);
            let mut list = DrawList::default();
            world.draw(&mut list);
            assert!(!list.is_empty(), "{start} draws nothing");
        }
    }
}

/// Whoever stands on the rails is bowled over and loses a heart, and beside them nobody is.
#[test]
fn the_cart_bowls_over_whoever_is_on_the_rails() {
    let world = quiet("mine");
    let most = world.tuning.hearts;
    let round = lap(&world, world.tuning.cart_speed) + 120;
    let ring = rails(MAIN).unwrap();
    let (on, way) = ring.at(ring.gate);
    let stands = |at: Vec2| {
        let mut world = world.clone();
        den(&mut world).pos = at;
        let events = hold(&mut world, Input::NONE, round);
        let rammed = count(&events, |e| matches!(e, Event::Rammed { .. }));
        (rammed, den(&mut world).hearts)
    };
    let (rammed, hearts) = stands(on);
    assert_eq!((rammed, hearts), (1, most - 1));
    // the cart goes round with the clock, so this is out of the ring, down here and up there
    let out = |(at, way): (Vec2, Vec2)| at + vec2(way.y, -way.x) * 60.0;
    let above = ring.at(ring.near(vec2(27.0 * T, 6.0 * T)).0);
    for at in [out((on, way)), out(above)] {
        assert_eq!(stands(at), (0, most), "{at:?} is off the rails");
    }
}

/// The mole on the rails has the cart to deal with, and under the ground nothing reaches him.
#[test]
fn the_cart_does_to_the_mole_what_no_wrench_does() {
    let mut world = quiet("mine_boss");
    world.mine.cart.pace = world.tuning.cart_speed;
    let ring = rails(MAIN).unwrap();
    let on = ring.at(world.mine.cart.s + 260.0).0;
    let (full, ram) = (world.brute_hits(0), world.tuning.ram);
    let foe = den(&mut world).foe.as_mut().unwrap();
    foe.pos = on;
    foe.act = Brutal::Winded;
    foe.landed = true;
    foe.spent = 0.0;
    den(&mut world).pos = on + vec2(0.0, 240.0);
    let mut under = world.clone();
    let events = hold(&mut world, Input::NONE, 70);
    assert_eq!(count(&events, |e| matches!(e, Event::Rammed { .. })), 1);
    let foe = den(&mut world).foe.clone().unwrap();
    assert_eq!(foe.left, full - ram);
    assert!(foe.held > 0.0 && foe.open(), "{foe:?}");
    // and then the wrench counts for two
    den(&mut world).pos = foe.pos + vec2(0.0, 40.0);
    den(&mut world).safe = 9.0;
    world.farmer.busy = 0.0;
    world.farmer.facing = Facing::Up;
    hold(&mut world, A, 1);
    hold(&mut world, Input::NONE, 24);
    assert_eq!(den(&mut world).foe.as_ref().unwrap().left, full - ram - 2);
    // on his way under the floor he gets by
    let foe = den(&mut under).foe.as_mut().unwrap();
    (foe.act, foe.landed) = (Brutal::Stomp, false);
    assert!(foe.hidden());
    let events = hold(&mut under, Input::NONE, 50);
    assert_eq!(count(&events, |e| matches!(e, Event::Rammed { .. })), 0);
    assert_eq!(den(&mut under).foe.as_ref().unwrap().left, full);
}

/// He comes up where somebody stood as the ground cracked: who steps aside loses nothing.
#[test]
fn the_mole_comes_up_where_you_stood() {
    let run = |aside: bool| {
        let mut world = quiet("mine_boss");
        let mut events = Vec::new();
        let hearts = den(&mut world).hearts;
        // well off the rails
        den(&mut world).pos = vec2(18.0 * T, 19.0 * T);
        den(&mut world).rouse = 0.0;
        den(&mut world).foe.as_mut().unwrap().act = Brutal::Stomp;
        for _ in 0..900 {
            let foe = den(&mut world).foe.clone().unwrap();
            let digs = foe.act == Brutal::Swipe && !foe.landed;
            let input = Input {
                left: digs && aside,
                ..Input::NONE
            };
            events.extend(hold(&mut world, input, 1));
            if events.iter().any(|e| matches!(e, Event::Burst { .. })) {
                break;
            }
        }
        assert!(events.iter().any(|e| matches!(e, Event::Burst { .. })));
        let foe = den(&mut world).foe.clone().unwrap();
        assert!(foe.open() && !foe.hidden(), "{foe:?}");
        hearts - den(&mut world).hearts
    };
    assert_eq!((run(true), run(false)), (0, 1));
}

/// A digger on its way under the floor is hit by nothing, and once it is up it can be.
#[test]
fn a_digger_has_to_come_up_first() {
    let mut world = at("mine");
    // where the first lot comes for whoever is there
    den(&mut world).pos = vec2(27.0 * T, 18.0 * T);
    let mut under = 0;
    let mut hits = 0;
    let mut seen = Vec::new();
    for _ in 0..60 * 40 {
        den(&mut world).safe = 9.0;
        for p in &mut den(&mut world).pests {
            if p.kind == Vermin::Digger && p.act == Antic::Roam {
                under += 1;
                assert_eq!(p.stung.min(1.0), 1.0, "{p:?}");
            }
            if p.kind != Vermin::Digger && p.act == Antic::Roam {
                // nobody else is in the way
                p.pos = lairs(plan(MAIN))[1];
            }
        }
        for e in hold(&mut world, A, 1) {
            hits += usize::from(matches!(e, Event::Bonked { .. }));
            seen.push(e);
        }
        hold(&mut world, Input::NONE, 1);
    }
    assert!(under > 60, "no digger ever went under the floor");
    assert!(
        hits > 0 || count(&seen, |e| matches!(e, Event::Swatted { .. })) > 0,
        "and nobody ever hit one"
    );
}

/// A spout tosses whoever is on it, and does no harm to them; a robot's can is full after it.
#[test]
fn a_spout_tosses_and_does_no_harm() {
    let mut world = quiet("spring");
    let on = spouts(DRY)[4];
    den(&mut world).pos = on;
    let events = hold(&mut world, Input::NONE, 60 * 7);
    assert_eq!(count(&events, |e| matches!(e, Event::Tossed { .. })), 1);
    assert!(den(&mut world).pos.distance(on) > 40.0);
    let most = world.tuning.hearts;
    assert_eq!(den(&mut world).hearts, most);
    // each bubbles before it blows, long enough to step off
    let (mut bubbles, mut last) = (0, spout(2, 0.0));
    for n in 0..60 * 20 {
        let now = spout(2, n as f32 / 60.0);
        match (last, now) {
            (_, Spout::Bubbles(_)) => bubbles += 1,
            (Spout::Bubbles(_), Spout::Blows(_)) => {
                assert!(n < 80 || bubbles > 60, "only {bubbles} steps");
                bubbles = 0;
            }
            (Spout::Still(_), Spout::Blows(_)) => panic!("it blew without a word"),
            _ => {}
        }
        last = now;
    }
}

/// The toad on a spout is on her back, and the small ones too.
#[test]
fn a_spout_lays_the_toad_on_her_back() {
    let mut world = quiet("spring_boss");
    let on = spouts(DRY)[1];
    let (full, ram) = (world.brute_hits(0), world.tuning.ram);
    // away from her, and from what she does
    den(&mut world).pos = vec2(16.0 * T, 19.0 * T);
    let mut battered = 0;
    for _ in 0..60 * 7 {
        den(&mut world).safe = 9.0;
        let foe = den(&mut world).foe.as_mut().unwrap();
        (foe.pos, foe.high) = (on, 0.0);
        if battered == 0 {
            (foe.act, foe.spent) = (Brutal::Idle, 0.0);
        }
        hold(&mut world, Input::NONE, 1);
        let foe = den(&mut world).foe.as_ref().unwrap();
        if foe.left < full && battered == 0 {
            battered = full - foe.left;
            assert!(foe.open() && foe.held > 0.0, "{foe:?}");
        }
    }
    assert_eq!(battered, ram);
}

/// Up in the air nobody gets at her, and she comes down where somebody stood.
#[test]
fn the_toad_leaps_and_lashes_by_turns() {
    let mut world = quiet("spring_boss");
    world.tuning.hearts = 99;
    den(&mut world).hearts = 99;
    let mut events = Vec::new();
    let mut high = 0.0f32;
    den(&mut world).rouse = 9.0;
    for _ in 0..60 * 40 {
        events.extend(hold(&mut world, Input::NONE, 1));
        if let Some(foe) = den(&mut world).foe.as_ref() {
            high = high.max(foe.high);
            assert_eq!(foe.hidden(), foe.high > 30.0);
        }
    }
    let (lashed, flopped) = (
        count(&events, |e| matches!(e, Event::Lashed { .. })),
        count(&events, |e| matches!(e, Event::Flopped { .. })),
    );
    assert!(lashed > 1 && flopped > 1 && high > 100.0);
    assert!(lashed.abs_diff(flopped) < 2, "{lashed} and {flopped}");
}

/// Once the mine is cleared the cart brings the ore up by itself: no glass is full for long, and
/// nobody has to go down for it.
#[test]
fn the_cart_carries_the_ore_out_by_itself() {
    let mut world = at("mine_works");
    world.den = None;
    world.scene = Scene::Farm;
    world.farmer.pos = HOME + vec2(0.0, 60.0);
    let ore = world.mine.ore;
    let events = hold(&mut world, Input::NONE, 60 * 120);
    let loads: Vec<u32> = events
        .iter()
        .filter_map(|e| match e {
            Event::Carted { n } => Some(*n),
            _ => None,
        })
        .collect();
    let brought: u32 = loads.iter().sum();
    let gained: u32 = world.mine.ore.iter().sum::<u32>() - ore.iter().sum::<u32>();
    assert_eq!((brought, brought), (gained, world.mine.cart.brought));
    assert!(loads.len() >= 4, "{loads:?}");
    assert!(
        loads
            .iter()
            .all(|&n| (1..=world.tuning.cart_room).contains(&n))
    );
    // a farmer who stands on the rails is in no danger now, and only holds it up
    let mut world = at("mine_works");
    let ring = rails(MAIN).unwrap();
    den(&mut world).pos = ring.at(ring.gate).0;
    let round = lap(&world, world.tuning.cart_calm);
    hold(&mut world, Input::NONE, round * 2);
    let most = world.tuning.hearts;
    assert_eq!(den(&mut world).hearts, most);
    assert!(world.mine.cart.halts && world.mine.cart.pace < 1.0);
}

/// On another planet the farmer finds it piled up by the rock on coming home, up to so much.
#[test]
fn the_cart_goes_on_while_the_farmer_is_away() {
    let mut world = at("mine_works");
    world.den = None;
    world.scene = Scene::Farm;
    world.flown = 0b1111;
    let ore = world.mine.ore;
    fly(&mut world, 0);
    assert_eq!(world.planet, 0);
    let mut events = hold(&mut world, Input::NONE, 60 * 90);
    assert_eq!(count(&events, |e| matches!(e, Event::Carted { .. })), 0);
    let left = |w: &World| {
        let farm = w.away.iter().find(|l| l.planet == MAIN).unwrap();
        farm.mine.cart.pile.iter().sum::<u32>()
    };
    let soon = left(&world);
    assert!(soon > 10, "only {soon} in a minute and a half");
    // saved and loaded on the way
    world = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert_eq!(left(&world), soon);
    hold(&mut world, Input::NONE, 60 * 60 * 6);
    let pile = left(&world);
    assert!(pile > soon && pile <= world.tuning.cart_pile, "{pile}");
    fly(&mut world, MAIN);
    assert_eq!(world.planet, MAIN);
    events.clear();
    events.extend(hold(&mut world, Input::NONE, 60 * 20));
    let told = events.iter().find_map(|e| match e {
        Event::Hauled { n } => Some(*n),
        _ => None,
    });
    assert_eq!(told, Some(pile));
    assert_eq!(world.mine.cart.pile, [0; 3]);
    assert!(world.mine.ore.iter().sum::<u32>() >= ore.iter().sum::<u32>() + pile);
}

/// With the toad off the spring the tower fills faster and the lake comes back, here or not.
#[test]
fn the_spring_fills_the_tower_and_the_lake() {
    let mut world = at("spring_mouth");
    let dry = world.pump_lifts();
    assert_eq!(world.lake(), 0.0);
    hold(&mut world, Input::NONE, 60);
    assert_eq!(world.lake(), 0.0);
    // she is beaten
    let mut world = quiet("spring_boss");
    world.tuning.hearts = 99;
    den(&mut world).hearts = 99;
    let mut bot = Bot::new();
    for _ in 0..60 * 90 {
        if world.mine.cleared {
            break;
        }
        let input = bot.input(&world);
        hold(&mut world, input, 1);
    }
    assert!(world.mine.cleared && world.water.works.spring);
    assert_eq!(world.pump_lifts(), dry + world.tuning.spring);
    world.den = None;
    world.scene = Scene::Farm;
    let fills = (world.tuning.lake_fills * 60.0) as u32;
    hold(&mut world, Input::NONE, fills / 2);
    assert!((0.3..0.7).contains(&world.lake()), "{}", world.lake());
    let mut world = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert!((0.3..0.7).contains(&world.lake()));
    let events = hold(&mut world, Input::NONE, fills);
    assert_eq!(count(&events, |e| *e == Event::LakeFull), 1);
    assert_eq!(world.lake(), 1.0);
    // a can dipped in it is full, and the tower no emptier
    let lake = world.map().well.unwrap().lake;
    world.farmer.pos = lake.0 + vec2(-(lake.1.x + 20.0), 0.0);
    world.farmer.can = 0;
    world.farmer.busy = 0.0;
    let level = world.water.works.level;
    hold(&mut world, A, 2);
    assert_eq!(world.farmer.can, world.can_room());
    assert!(world.water.works.level > level - 1.0);
}

/// Every save from before has farms on those planets with no cave to them. They get one, with
/// nobody in it yet, and lose nothing.
#[test]
fn old_saves_get_the_new_caves() {
    for (name, text) in [
        ("three_farm", include_str!("saves/three_farm.json")),
        ("three_main", include_str!("saves/three_main.json")),
        ("four_dry", include_str!("saves/four_dry.json")),
        ("four_routes", include_str!("saves/four_routes.json")),
        ("moss_deep", include_str!("saves/moss_deep.json")),
    ] {
        let raw: serde_json::Value = serde_json::from_str(text).unwrap();
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        let ore: Vec<u64> = raw["mine"]["ore"]
            .as_array()
            .map(|all| all.iter().filter_map(serde_json::Value::as_u64).collect())
            .unwrap_or(vec![0; 3]);
        // and none of the metal, which nobody had
        assert_eq!(world.mine.ore.map(u64::from), [ore[0], ore[1], ore[2], 0]);
        let fits = |planet: u32, mine: &Mine| {
            assert_eq!(mine.works.len(), ores(plan(planet)).len(), "{name}");
            assert_eq!(mine.floors(), floors(planet), "{name}");
            if floors(planet) == 1 {
                assert!(!mine.cleared && mine.pests == 0, "{name}");
            }
        };
        fits(world.planet, &world.mine);
        for left in &world.away {
            fits(left.planet, &left.mine);
        }
        hold(&mut world, Input::NONE, 60);
        let again = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
        assert_eq!(again.mine, world.mine, "{name}");
    }
}

/// The way in, from the farm over it, and out again.
#[test]
fn one_walks_in_and_out() {
    for start in ["mine_mouth", "spring_mouth"] {
        let mut world = at(start);
        world.farmer.pos = world.mouth().unwrap();
        hold(&mut world, A, 1);
        hold(&mut world, Input::NONE, 90);
        assert_eq!(world.scene, Scene::Cave, "{start}");
        let door = plan(world.planet).len() as f32 * T;
        den(&mut world).pos.y = door - 40.0;
        den(&mut world).safe = 9.0;
        let down = Input {
            down: true,
            ..Input::NONE
        };
        hold(&mut world, down, 120);
        assert_eq!(world.scene, Scene::Farm, "{start}");
    }
}
