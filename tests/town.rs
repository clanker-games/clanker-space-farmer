//! The town: its people, their favors, the shop and the notebook, and that none of it is in the
//! way of the farm.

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

/// Puts the farmer beside somebody and presses A: the talk is open.
fn greet(world: &mut World, who: Who) -> Vec<Event> {
    let v = world.town.find_mut(who).unwrap();
    v.place = Where::Out;
    let pos = v.pos;
    world.farmer.pos = world.globe().norm(pos + vec2(-30.0, 8.0));
    world.farmer.facing = Facing::Right;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Talk(who)));
    let events = hold(world, A, 1);
    assert_eq!(world.scene, Scene::Talk);
    events
}

/// Presses on through a talk with one button until it is over.
fn hear_out(world: &mut World, press: Input) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..400 {
        if world.scene != Scene::Talk {
            return events;
        }
        events.extend(hold(world, Input::NONE, 6));
        events.extend(hold(world, press, 1));
    }
    panic!("the talk never ends");
}

fn stage(world: &World, ask: Ask) -> Stage {
    world.town.told(ask).stage
}

#[test]
fn every_start_in_town_steps_and_draws() {
    for start in ["town", "talk", "shop", "notes", "mail", "flags", "moss"] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 90);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
    }
}

/// Come to the main planet for the first time, with nothing asked yet.
fn new_in_town() -> World {
    let mut world = at("main");
    world.town.told = at("farm").town.told;
    world
}

/// The first of Crumb's: melons that grow only on the first planet, out of the store by the
/// rocket. What does not grow here goes nowhere else.
#[test]
fn a_favor_is_asked_done_and_paid() {
    let mut world = new_in_town();
    let melons = Crop::Melon as usize;
    world.store[melons] = 0;
    greet(&mut world, Who::Crumb);
    let events = hear_out(&mut world, A);
    assert!(events.contains(&Event::AskTaken { ask: Ask::FirstPie }));
    assert_eq!(stage(&world, Ask::FirstPie), Stage::Taken);
    // half of it, and what is in the basket is not what was asked for
    world.store[melons] = 2;
    world.farmer.basket = Crops::pair(world.planet, [2, 3]);
    greet(&mut world, Who::Crumb);
    assert_eq!(
        (world.farmer.basket.of(world.planet), world.store[melons]),
        ([2, 3], 0)
    );
    assert_eq!(world.progress(Ask::FirstPie), (2, 4));
    hear_out(&mut world, A);
    assert_eq!(world.town.cogs, 0);
    // the rest, and one more that stays where it is
    world.store[melons] = 3;
    let events = greet(&mut world, Who::Crumb);
    assert!(events.contains(&Event::AskDone { ask: Ask::FirstPie }));
    assert_eq!(world.store[melons], 1);
    hear_out(&mut world, A);
    assert_eq!(world.town.cogs, Ask::FirstPie.card().pay);
    // then the next, which is not given away with the first
    assert_eq!(stage(&world, Ask::Jam), Stage::Waiting);
    assert_eq!(world.next_ask(Who::Crumb), Some(Ask::Jam));
}

#[test]
fn a_favor_can_be_put_off() {
    let mut world = new_in_town();
    greet(&mut world, Who::Blip);
    // on to the question, which wants an answer
    for _ in 0..200 {
        let asked = world.talk.as_ref().unwrap().asks(world.planet);
        if asked.is_some() {
            break;
        }
        hold(&mut world, Input::NONE, 6);
        hold(&mut world, A, 1);
    }
    let events = hear_out(&mut world, B);
    assert!(!events.iter().any(|e| matches!(e, Event::AskTaken { .. })));
    assert_eq!(stage(&world, Ask::Marbles), Stage::Waiting);
    assert_eq!(world.next_ask(Who::Blip), Some(Ask::Marbles));
}

#[test]
fn what_is_done_already_is_thanked_for_at_once() {
    let mut world = at("robots");
    assert!(world.tractor.welds > 0 && world.round > 0);
    for ask in [Ask::Seam, Ask::Furrow] {
        greet(&mut world, Who::Burr);
        let events = hear_out(&mut world, A);
        assert!(events.contains(&Event::AskDone { ask }), "{ask:?}");
    }
    assert_eq!(world.town.cogs, 22);
}

#[test]
fn dash_brings_the_mail_and_the_letters_go_round() {
    let mut world = at("farm");
    assert!(!world.mail_is_out());
    world.deliver(Crops::pair(0, [8, 0]), true, HOPPER, &mut Vec::new());
    assert!(world.mail_is_out());
    // well clear of the way
    world.farmer.pos = vec2(9.0 * T, 6.0 * T);
    let events = hold(&mut world, Input::NONE, 60 * 25);
    let came = events.iter().filter(|e| **e == Event::MailOut).count();
    assert_eq!(came, 1, "the mail came {came} times");
    let dash = world.town.find(Who::Dash).unwrap().pos;
    assert!(world.globe().distance(dash, DOORSTEP) < 8.0);
    greet(&mut world, Who::Dash);
    hear_out(&mut world, A);
    for who in [Who::Burr, Who::Gasket] {
        assert!(world.letter_for(who));
        let events = greet(&mut world, who);
        assert!(events.contains(&Event::LetterGiven { who }));
        hear_out(&mut world, B);
        assert!(!world.letter_for(who));
    }
    assert!(world.ready(Ask::MailRound));
    greet(&mut world, Who::Dash);
    hear_out(&mut world, A);
    assert_eq!(stage(&world, Ask::MailRound), Stage::Done);
}

#[test]
fn lost_things_lie_about_only_once_asked_for() {
    let mut world = new_in_town();
    let places = world_finds(&world, Ask::Marbles);
    world.farmer.pos = places[0];
    hold(&mut world, Input::NONE, 2);
    assert_eq!(world.town.told(Ask::Marbles).got, 0);
    greet(&mut world, Who::Blip);
    hear_out(&mut world, A);
    for (i, &at) in places.iter().enumerate() {
        world.farmer.pos = at;
        let events = hold(&mut world, Input::NONE, 1);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::Found { n, .. } if *n as usize == i + 1)),
            "{i} is not found"
        );
        assert!(
            hold(&mut world, Input::NONE, 2)
                .iter()
                .all(|e| !matches!(e, Event::Found { .. }))
        );
    }
    assert!(world.ready(Ask::Marbles));
}

fn world_finds(world: &World, ask: Ask) -> &'static [Vec2] {
    let mut world = world.clone();
    world.town.told[ask as usize].stage = Stage::Taken;
    world.finds().unwrap().1
}

#[test]
fn what_burr_sells_does_what_it_says() {
    let buy = |good: Good| {
        let mut world = at("robots");
        world.town.cogs = world.price(good);
        world.farmer.pos = map(0).hatch.unwrap() + vec2(0.0, 6.0);
        world.farmer.facing = Facing::Up;
        hold(&mut world, Input::NONE, 1);
        assert_eq!(world.chore(), Ok(Chore::Shop));
        hold(&mut world, A, 1);
        assert_eq!(world.scene, Scene::Shop);
        hold(&mut world, Input::NONE, 10);
        for _ in 0..good as u32 {
            hold(
                &mut world,
                Input {
                    down: true,
                    ..Input::NONE
                },
                1,
            );
            hold(&mut world, Input::NONE, 1);
        }
        let events = hold(&mut world, A, 1);
        assert_eq!(events, [Event::Bought { good }]);
        assert_eq!(world.town.cogs, 0);
        hold(&mut world, Input::NONE, 1);
        // a thing is bought once
        assert_eq!(hold(&mut world, A, 1), [Event::Refused]);
        hold(&mut world, Input::NONE, 1);
        hold(&mut world, B, 1);
        assert_eq!(world.scene, Scene::Farm);
        world
    };
    let walked = |world: &mut World| {
        world.farmer.pos = vec2(20.0 * T, 27.4 * T);
        world.farmer.busy = 0.0;
        let from = world.farmer.pos;
        hold(
            world,
            Input {
                left: true,
                ..Input::NONE
            },
            60,
        );
        world.globe().distance(from, world.farmer.pos)
    };
    let plain = walked(&mut at("robots"));
    let quick = walked(&mut buy(Good::Boots));
    assert!((quick / plain - 1.2).abs() < 0.02, "{plain} then {quick}");
    let worn = |mut world: World| {
        world.robots[0].wear = 0.0;
        hold(&mut world, Input::NONE, 60 * 20);
        world.robots[0].wear
    };
    let (dry, greased) = (worn(at("robots")), worn(buy(Good::Grease)));
    assert!(
        greased < dry * 0.65 && greased > 0.0,
        "{dry} then {greased}"
    );
    let world = buy(Good::Boards);
    assert_eq!(world.crate_room(), world.tuning.crate_room + 20);
    let holds = |world: &mut World| {
        world.tractor.strength = 0;
        world.scene = Scene::Weld;
        world.weld = Some(Weld::new(&mut world.rng.clone()));
        while world.scene == Scene::Weld {
            let input = weld(world);
            hold(world, input, 1);
        }
        world.tractor.strength
    };
    let (thin, strong) = (holds(&mut at("robots")), holds(&mut buy(Good::Rods)));
    assert!(strong > thin + thin / 3, "{thin} then {strong}");
    buy(Good::Ribbon);
}

#[test]
fn nothing_is_bought_without_cogs() {
    let mut world = at("shop");
    world.town.cogs = 5;
    hold(&mut world, Input::NONE, 10);
    assert_eq!(hold(&mut world, A, 1), [Event::Refused]);
    assert_eq!((world.town.cogs, world.town.owns.len()), (5, 0));
}

#[test]
fn the_notebook_opens_and_shuts_with_its_button() {
    let mut world = at("town");
    let notes = Input::NONE.holding(Act::of(World::ACTIONS, "notes"));
    let steps = world.steps;
    hold(&mut world, notes, 1);
    assert_eq!(world.scene, Scene::Notes);
    hold(&mut world, Input::NONE, 30);
    // the farm waits
    assert_eq!(world.steps, steps + 1);
    hold(&mut world, notes, 1);
    assert_eq!(world.scene, Scene::Farm);
}

/// The mouse says yes and no, and picks from the shelf.
#[test]
fn a_talk_can_be_clicked_through() {
    let mut world = new_in_town();
    greet(&mut world, Who::Crumb);
    let click = |at| Input {
        pointer: Some(at),
        mouse_left: true,
        ..Input::NONE
    };
    for _ in 0..60 {
        if world.scene != Scene::Talk {
            break;
        }
        hold(&mut world, Input::NONE, 10);
        // where the yes is, once it is asked
        hold(&mut world, click((900, 655)), 1);
    }
    assert_eq!(stage(&world, Ask::FirstPie), Stage::Taken);
}

#[test]
fn a_save_keeps_the_town_and_an_old_save_gets_one() {
    let mut world = at("town");
    hold(&mut world, Input::NONE, 300);
    world.town.owns.push(Good::Boots);
    let save = world.save().unwrap();
    let back = World::load(1, Tuning::default(), &save).unwrap();
    assert_eq!(back.save().unwrap(), save);
    let (a, b) = (&back.town, &world.town);
    assert_eq!(
        (&a.told, a.cogs, &a.owns, a.met),
        (&b.told, b.cogs, &b.owns, b.met)
    );
    // as it was written before there was a town
    let mut old: std::collections::BTreeMap<String, Save> = save.read().unwrap();
    assert!(old.remove("town").is_some());
    let back = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
    assert_eq!(back.cargo, world.cargo);
    assert_eq!((back.town.cogs, back.town.folk.len()), (0, 5));
}

/// Nobody walks through a house or a pond, wherever a whole day takes them.
#[test]
fn nobody_walks_through_a_house() {
    for start in ["robots", "meadow"] {
        let mut world = at(start);
        world.town.told[Ask::MailRound as usize].stage = Stage::Done;
        world.farmer.pos = vec2(9.0 * T, 6.0 * T);
        let blocks = world.map().blocks();
        let mut events = Vec::new();
        for step in 0..60 * 200 {
            world.step(&Input::NONE, &mut events);
            events.clear();
            if step % 10 != 0 {
                continue;
            }
            for v in world.about() {
                for &(middle, r) in blocks {
                    let e = world.globe().delta(middle, v.pos);
                    let q = vec2(e.x / r.x, e.y / r.y).length();
                    assert!(q > 0.98, "{:?} stands in {middle:?}", v.who);
                }
            }
        }
    }
}

/// The snap of a walk: the foot on the ground stays there as the villager goes on.
#[test]
fn a_stroll_steps_as_far_as_it_goes() {
    let mut world = at("robots");
    world.farmer.pos = vec2(9.0 * T, 6.0 * T);
    let mut far = 0.0;
    let first = world.town.folk.clone();
    // somebody who lives here
    let who = Who::Burr as usize;
    for _ in 0..60 * 40 {
        let was: Vec<Vec2> = world.town.folk.iter().map(|v| v.pos).collect();
        hold(&mut world, Input::NONE, 1);
        far += world.globe().distance(was[who], world.town.folk[who].pos);
    }
    let turned = (world.town.folk[who].phase - first[who].phase) * STRIDE;
    assert!(
        far > 60.0 && (turned - far).abs() < 1.0,
        "{far} px in {turned} px of steps"
    );
}

#[test]
fn the_pump_fills_a_can() {
    let mut world = at("robots");
    let pump = vec2(23.3 * T, 25.6 * T);
    for v in &mut world.town.folk {
        v.place = Where::Home;
    }
    world.farmer.pos = pump + vec2(-40.0, 16.0);
    world.farmer.facing = Facing::Right;
    world.farmer.can = 0;
    world.farmer.busy = 0.0;
    let events = hold(&mut world, A, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Filled { .. })));
    assert_eq!(world.farmer.can, world.can_room());
}

/// What is lost can be walked to, and lies on no field.
#[test]
fn what_is_lost_lies_in_the_open() {
    for planet in 0..PLANETS as u32 {
        let blocks = map(planet).blocks();
        let wrap = map(planet).globe(Wrap::Hexagon);
        for &at in lost(planet) {
            for &(middle, r) in blocks {
                let e = wrap.delta(middle, at);
                assert!(
                    vec2(e.x / (r.x + 12.0), e.y / (r.y + 12.0)).length() > 1.0,
                    "{at:?} is in {middle:?}"
                );
            }
            for tile in 0..map(planet).tiles() {
                assert!(
                    wrap.distance(at, map(planet).tile_at(tile)) > 60.0,
                    "{at:?} is on tile {tile}"
                );
            }
        }
    }
}

/// With a town or without, the farm grows the same: nobody there draws from its luck.
#[test]
fn the_town_leaves_the_farm_as_it_was() {
    let run = |folk: bool| {
        let mut world = at("robots");
        if !folk {
            world.town.told[Ask::MailRound as usize].stage = Stage::Done;
            for v in &mut world.town.folk {
                v.pos = vec2(1.0, 1.0);
            }
        }
        let mut events = Vec::new();
        for _ in 0..60 * 60 {
            world.step(&Input::NONE, &mut events);
        }
        (
            world.rng.clone(),
            world.cargo,
            world.tiles.clone(),
            world.crates,
        )
    };
    assert_eq!(run(true), run(false));
}

/// Every favor can be done, on all the planets and with crops from the others, by the bot that
/// says yes to all of them.
#[test]
fn a_good_neighbor_does_every_favor() {
    let mut bot = Bot::new();
    bot.neighbor = true;
    bot.flies_on = true;
    let mut world = at("title");
    let mut events = Vec::new();
    let mut done = Vec::new();
    let mut clock = 0;
    let mut flights = Vec::new();
    for step in 0..60 * 60 * 90 {
        let was = world.planet;
        let input = bot.input(&world);
        events.clear();
        world.step(&input, &mut events);
        clock += 1;
        if step % 30 == 0 {
            world.check_invariants().unwrap();
        }
        for event in &events {
            if let Event::AskDone { ask } = event {
                done.push((*ask, world.planet, clock / 60));
            }
        }
        // the bot has no eye for it: a seat and a lamp are set out for it
        for (ask, piece) in [(Ask::Seat, Piece::Bench), (Ask::Light, Piece::Lantern)] {
            let new = events.contains(&Event::AskTaken { ask });
            if new && world.decor.stored(piece) > 0 {
                let wrap = world.globe();
                let spots = (0..40).map(|i| vec2(22.0 + (i % 8) as f32, 15.25 + (i / 8) as f32));
                let put = spots
                    .map(|at| cell_for(wrap, piece, 0, at * T))
                    .any(|cell| world.put(piece, 0, 0, cell, &mut Vec::new()).is_ok());
                assert!(put, "{piece:?} stands nowhere");
            }
        }
        if world.planet != was {
            flights.push((world.planet, clock / 60));
            bot.orders = match world.planet {
                0 => Bot::new().orders,
                _ => [
                    order(What::Either, 0, 0, 0, false, false),
                    order(What::Either, 3, 0, 0, false, false),
                    order(What::Berries, 1, 0, 0, false, false),
                    order(What::Either, 0, 0, 0, false, false),
                ],
            };
        }
        if done.len() == Ask::ALL.len() {
            break;
        }
        if std::env::var("TRACE").is_ok() && step % 1800 == 0 {
            println!(
                "{:4}s on {} {:?} at {:?} chore {:?} cargo {:?} store {:?} open {:?}",
                clock / 60,
                world.planet,
                world.scene,
                (world.farmer.pos.x / T, world.farmer.pos.y / T),
                world.chore(),
                world.cargo,
                world.store,
                world
                    .open_asks()
                    .map(|a| (a, world.progress(a)))
                    .collect::<Vec<_>>(),
            );
        }
    }
    println!("{done:?}\nflights {flights:?}, {} s", clock / 60);
    assert_eq!(done.len(), Ask::ALL.len(), "{done:?}");
    assert_eq!(world.town.owns.len(), 5);
    assert!(flights.len() >= 4, "{flights:?}");
}
