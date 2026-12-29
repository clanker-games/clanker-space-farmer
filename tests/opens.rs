//! How the planets open: a filled rocket opens the next one for nothing, cogs open any of them
//! out of turn, what is open stays open, and a save from before all of this keeps every planet.

use engine::prelude::*;
use space_farmer::*;

fn at(start: &str) -> World {
    let start = start.into();
    World::new(
        1,
        Tuning {
            start,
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

fn click(world: &mut World, at: Vec2) -> Vec<Event> {
    let pointer = Some((at.x as i32, at.y as i32));
    press(
        world,
        Input {
            pointer,
            mouse_left: true,
            ..Input::NONE
        },
    )
}

fn open(world: &World) -> Vec<u32> {
    (0..PLANETS as u32).filter(|&p| world.is_open(p)).collect()
}

fn opened(events: &[Event]) -> Vec<(u32, u32)> {
    let of = |e: &Event| match *e {
        Event::PlanetOpened { planet, cogs } => Some((planet, cogs)),
        _ => None,
    };
    events.iter().filter_map(of).collect()
}

/// The rocket here is filled and sent off with the buttons, as far as the star map.
fn launch(world: &mut World) -> Vec<Event> {
    world.cargo = Crops::pair(world.planet, [world.goal(); 2]);
    world.by_hand = world.goal() * 2 - world.by_robots;
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    world.farmer.driving = false;
    world.farmer.busy = 0.0;
    let mut events = Vec::new();
    for i in 0..60 * 60 {
        if world.scene == Scene::Stars {
            events.extend(hold(world, Input::NONE, 70));
            return events;
        }
        let a = i % 20 == 0;
        events.extend(hold(world, Input { a, ..Input::NONE }, 1));
    }
    panic!("no launch: {:?}", world.scene);
}

/// On the star map: the arrows to a planet.
fn choose(world: &mut World, to: u32) {
    for _ in 0..PLANETS {
        if world.stars.as_ref().unwrap().to == to {
            return;
        }
        press(world, RIGHT);
    }
    panic!("{to} is not on the map");
}

/// And up and away, until the farmer stands there.
fn go(world: &mut World, to: u32) {
    choose(world, to);
    for i in 0..60 * 60 {
        if world.planet == to && world.landing == 0 && world.scene == Scene::Farm {
            return;
        }
        let a = i % 20 == 0;
        hold(world, Input { a, ..Input::NONE }, 1);
    }
    panic!("never got to {to}");
}

fn map_open(world: &mut World) {
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    world.farmer.driving = false;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Fly));
    press(world, A);
    assert_eq!(world.scene, Scene::Stars);
    hold(world, Input::NONE, 14);
}

#[test]
fn each_filled_rocket_opens_the_next_planet() {
    let mut world = at("robots");
    assert_eq!(open(&world), [0]);
    for next in 1..WILD as u32 {
        assert_eq!(world.next_to_open(), Some(next));
        assert_eq!(world.rockets_to(next), Some(1));
        let cogs = world.town.cogs;
        let events = launch(&mut world);
        assert_eq!(opened(&events), [(next, 0)]);
        assert_eq!(open(&world), (0..=next).collect::<Vec<_>>());
        assert_eq!(world.town.cogs, cogs);
        // the map points at it
        assert_eq!(world.stars.as_ref().unwrap().to, next);
        go(&mut world, next);
    }
    // the last rocket has none left to open, and the skybean may come
    assert_eq!((world.next_to_open(), world.closed().next()), (None, None));
    assert_eq!(opened(&launch(&mut world)), []);
    assert!((0..WILD as u32).all(|p| world.been(p)));
}

#[test]
fn cogs_open_a_planet_out_of_turn() {
    let mut world = at("closed_ready");
    assert_eq!(open(&world), [0, 1]);
    let [next, one_on, two_on, _] = world.tuning.planet_prices;
    let prices = |w: &World| [2, 3, 4].map(|p| w.planet_price(p));
    assert_eq!(prices(&world), [Some(next), Some(one_on), Some(two_on)]);
    assert!(next < one_on && one_on < two_on);
    assert_eq!(world.stars.as_ref().unwrap().to, DARK);
    // there is nothing to load for a closed planet
    assert_eq!(world.stars.as_ref().unwrap().load, [0; CROPS]);
    let had = world.town.cogs;
    hold(&mut world, Input::NONE, 14);
    let events = press(&mut world, A);
    assert_eq!(opened(&events), [(DARK, two_on)]);
    assert_eq!(world.town.cogs, had - two_on);
    assert_eq!(open(&world), [0, 1, DARK]);
    // it is open and not yet on its way, and now there is a load
    let stars = world.stars.as_ref().unwrap();
    assert_eq!((stars.to, stars.flies), (DARK, 0));
    assert!(stars.load.iter().sum::<u32>() > 0);
    // whoever paid for one pays more for the rest
    assert_eq!(prices(&world), [Some(one_on), Some(two_on), None]);
    go(&mut world, DARK);
    // back and forth costs nothing
    let left = world.town.cogs;
    for to in [1, DARK, 0, DARK] {
        map_open(&mut world);
        go(&mut world, to);
    }
    assert_eq!(world.town.cogs, left);
    // and the next filled rocket opens the first that is closed yet
    assert_eq!(opened(&launch(&mut world)), [(2, 0)]);
    assert_eq!(open(&world), [0, 1, 2, DARK]);
    assert_eq!(prices(&world), [None, Some(one_on), None]);
}

#[test]
fn too_few_cogs_open_nothing() {
    let mut world = at("closed");
    let price = world.planet_price(DARK).unwrap();
    hold(&mut world, Input::NONE, 14);
    let had = world.town.cogs;
    assert_eq!(world.may_open(DARK), Err(Shut::Cogs(price - had)));
    let go = stars_go().center();
    for events in [press(&mut world, A), click(&mut world, go)] {
        assert!(events.contains(&Event::Refused));
    }
    assert_eq!((world.town.cogs, world.scene), (had, Scene::Stars));
    assert_eq!(open(&world), [0, 1]);
    press(&mut world, B);
    assert_eq!((world.scene, world.planet), (Scene::Farm, 1));
}

#[test]
fn the_mouse_opens_one_too() {
    let mut world = at("closed_ready");
    hold(&mut world, Input::NONE, 14);
    let price = world.planet_price(3).unwrap();
    let had = world.town.cogs;
    click(&mut world, star_ball(3).0);
    assert_eq!(world.stars.as_ref().unwrap().to, 3);
    // twice in a row opens it, and does not fly by mistake
    let mut events = click(&mut world, stars_go().center());
    events.extend(click(&mut world, stars_go().center()));
    assert_eq!(opened(&events), [(3, price)]);
    assert_eq!(world.town.cogs, had - price);
    assert_eq!(world.stars.as_ref().unwrap().flies, 0);
}

const OLD: [(&str, &str); 10] = [
    ("town", include_str!("saves/town.json")),
    ("moss_quirks", include_str!("saves/moss_quirks.json")),
    ("three_farm", include_str!("saves/three_farm.json")),
    ("three_main", include_str!("saves/three_main.json")),
    ("four_dry", include_str!("saves/four_dry.json")),
    ("five_away", include_str!("saves/five_away.json")),
    ("five_dark", include_str!("saves/five_dark.json")),
    ("paced_pebble", include_str!("saves/paced_pebble.json")),
    ("paced_full", include_str!("saves/paced_full.json")),
    ("paced_main", include_str!("saves/paced_main.json")),
];

/// Every planet a save could already fly to is open in it, and it costs nothing to go there.
#[test]
fn an_old_save_keeps_every_planet() {
    let mut flew = 0;
    for (name, text) in OLD {
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        world.check_invariants().unwrap();
        if world.flown == 0 {
            // nothing flew there yet, so nothing is lost
            assert_eq!(open(&world), [0], "{name}");
            continue;
        }
        flew += 1;
        assert_eq!(open(&world), [0, 1, 2, 3, 4], "{name}");
        let cogs = world.town.cogs;
        let new = (0..WILD as u32).find(|&p| !world.been(p));
        let to = new.unwrap_or((world.planet + 1) % WILD as u32);
        if world.scene == Scene::Farm && !world.full() {
            map_open(&mut world);
            choose(&mut world, to);
            press(&mut world, A);
            assert!(world.town.cogs >= cogs, "{name}");
            assert!(world.scene != Scene::Stars || world.stars.as_ref().unwrap().flies > 0);
        }
    }
    assert!(flew >= 6, "{flew}");
}

/// And a save from now on keeps just what was open, with what was paid for.
#[test]
fn a_save_keeps_what_is_open() {
    let mut world = at("closed_ready");
    hold(&mut world, Input::NONE, 14);
    press(&mut world, A);
    let back = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
    assert_eq!(open(&back), [0, 1, DARK]);
    assert_eq!(back.town.cogs, world.town.cogs);
    assert_eq!(back.planet_price(2), world.planet_price(2));
    assert_eq!(back.save().unwrap(), world.save().unwrap());
}

/// The other way it can be set: each planet takes a filled rocket and cogs, whichever it is.
#[test]
fn it_can_ask_for_both() {
    let mut world = at("robots");
    world.tuning.planets_ask = PlanetsAsk::RocketAndCogs;
    world.town.cogs = 0;
    assert_eq!(opened(&launch(&mut world)), []);
    assert_eq!(open(&world), [0]);
    // nothing to fly to yet, and the farm is still there to earn some
    let [next, _, two_on, three_on] = world.tuning.planet_prices;
    choose(&mut world, DARK);
    assert_eq!(world.may_open(DARK), Err(Shut::Cogs(three_on)));
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
    world.town.cogs = 1000;
    map_open(&mut world);
    choose(&mut world, 3);
    assert_eq!(opened(&press(&mut world, A)), [(3, two_on)]);
    assert_eq!(world.town.cogs, 1000 - two_on);
    // that rocket is used up
    assert_eq!(world.may_open(1), Err(Shut::Rocket));
    choose(&mut world, 1);
    assert!(press(&mut world, A).contains(&Event::Refused));
    go(&mut world, 3);
    launch(&mut world);
    assert_eq!(world.may_open(1), Ok(next));
}

#[test]
fn every_way_a_closed_planet_looks_draws() {
    for start in ["closed", "closed_ready", "closed_opens", "closed_farm"] {
        for ask in [PlanetsAsk::RocketOrCogs, PlanetsAsk::RocketAndCogs] {
            let mut world = at(start);
            world.tuning.planets_ask = ask;
            for _ in 0..PLANETS {
                hold(&mut world, Input::NONE, 20);
                let mut list = DrawList::default();
                world.draw(&mut list);
                assert!(!list.is_empty(), "{start} draws nothing");
                press(&mut world, RIGHT);
            }
        }
    }
}
