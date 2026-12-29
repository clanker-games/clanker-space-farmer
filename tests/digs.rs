//! What extractors are told, and what comes of it.

mod common;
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
    }
    events
}

/// Every extractor of every floor of a planet's cave, set up and told the same, with nobody
/// down there.
fn all_told(start: &str, dig: Dig) -> World {
    let mut world = at(start);
    world.den = None;
    world.scene = Scene::Farm;
    world.mine = Mine::new(world.planet);
    world.mine.visits = 1;
    world.mine.cleared = true;
    for floor in &mut world.mine.deep {
        floor.cleared = true;
    }
    let deep = world.mine.deep.iter_mut().flat_map(|f| &mut f.works);
    for work in world.mine.works.iter_mut().chain(deep) {
        *work = Work {
            bolts: BOLTS,
            dig,
            ..Work::default()
        };
    }
    world
}

/// How a farmer, or nobody, comes for the ore.
#[derive(Clone, Copy, Debug)]
enum Comes {
    Never,
    /// Every so many seconds, for all there is in every glass.
    Every(u32),
}

/// Seconds until the three ores have done what enough of them does, and a great deal; and all
/// that came up in twenty minutes.
fn runs(mut world: World, comes: Comes) -> ([Option<u32>; 2], [u32; 4]) {
    let mut done = [None; 2];
    for s in 1..=20 * 60 {
        hold(&mut world, Input::NONE, 60);
        if let Comes::Every(n) = comes
            && s % n == 0
        {
            for floor in 0..world.mine.floors() {
                for i in 0..world.mine.rigs(floor).len() {
                    let (ore, n) = world.mine.empties(world.planet, floor, i);
                    world.mine.ore[ore as usize] += n;
                }
            }
        }
        for (step, done) in done.iter_mut().enumerate() {
            let all = Ore::BOONS
                .iter()
                .all(|&ore| world.boon_step(ore) > step as u32);
            if all && done.is_none() {
                *done = Some(s);
            }
        }
    }
    (done, world.mine.ore)
}

/// Prints what each order brings in, for whoever comes often, seldom or never.
#[test]
#[ignore = "a table, not a test"]
fn write_the_table() {
    let seams = |planet: u32| -> Vec<Seam> {
        let mut all = vec![Seam::Here, Seam::Short];
        if offers(planet).contains(&Ore::Metal) {
            all.push(Seam::Ore(Ore::Metal));
        }
        all
    };
    let one = std::env::var("START").unwrap_or("works".into());
    let planet = at(&one).planet;
    for comes in [Comes::Every(60), Comes::Every(300), Comes::Never] {
        for what in seams(planet) {
            for (slow, floats) in [(false, false), (true, false), (false, true), (true, true)] {
                let dig = Dig { what, slow, floats };
                let (done, ore) = runs(all_told(&one, dig), comes);
                println!(
                    "{one} {comes:?} {what:?} slow {slow} floats {floats}: {done:?} {ore:?} {}",
                    ore.iter().sum::<u32>()
                );
            }
        }
    }
}

const A: Input = Input {
    a: true,
    ..Input::NONE
};

const B: Input = Input {
    b: true,
    ..Input::NONE
};

fn told(what: Seam, slow: bool, floats: bool) -> Dig {
    Dig { what, slow, floats }
}

/// Seconds go by with nobody at it.
fn wait(world: &mut World, seconds: f32) -> Vec<Event> {
    hold(world, Input::NONE, (seconds * 60.0) as u32)
}

fn glasses(world: &World) -> Vec<f32> {
    world.mine.works.iter().map(|w| w.glass).collect()
}

/// One that was told nothing does what extractors always did: ten bits of its own heap, one in
/// so many seconds, and then it stops.
#[test]
fn told_nothing_it_does_as_it_always_did() {
    let mut world = all_told("works", Dig::default());
    let k = world.tuning.clone();
    wait(&mut world, k.pull * 4.0);
    assert!(glasses(&world).iter().all(|g| (g - 4.0).abs() < 0.01));
    wait(&mut world, k.pull * 20.0);
    assert!(glasses(&world).iter().all(|&g| g == k.glass as f32));
    let heaps = ores(plan(0));
    for (i, (own, _)) in heaps.into_iter().enumerate() {
        assert_eq!(world.mine.empties(0, 0, i), (own, k.glass));
    }
    assert_eq!(world.mine.balloon, Balloon::default());
}

/// Slowly it takes twice as long for each, and has three times as many in the end.
#[test]
fn a_slow_one_goes_on_for_longer() {
    let mut world = all_told("works", told(Seam::Here, true, false));
    let k = world.tuning.clone();
    let each = k.pull * k.slow_pull;
    wait(&mut world, each * 5.0);
    assert!(glasses(&world).iter().all(|g| (g - 5.0).abs() < 0.01));
    // here the two are even: a quick one would have been full for as long as it took
    assert!(!world.brims());
    wait(&mut world, each * 40.0);
    let full = k.slow_glass as f32;
    assert!(glasses(&world).iter().all(|&g| g == full));
    assert!(world.brims());
    // told to hurry, it loses nothing of that, and adds nothing to it either
    for work in &mut world.mine.works {
        work.dig.slow = false;
    }
    wait(&mut world, 20.0);
    assert!(glasses(&world).iter().all(|&g| g == full));
}

/// What does not lie there comes half as fast. What is in the glass already stays what it is.
#[test]
fn it_digs_for_what_lies_elsewhere() {
    let mut world = at("digs");
    world.den = None;
    world.scene = Scene::Farm;
    let k = world.tuning.clone();
    let heaps = ores(plan(0));
    // the fourth stands on embers, and was told to dig for curls
    assert_eq!(heaps[3].0, Ore::Ember);
    wait(&mut world, k.pull * k.aside_pull * 3.0);
    let work = world.mine.works[3];
    assert_eq!(work.kind(Ore::Ember), Ore::Curl);
    assert!((work.glass - 3.0).abs() < 0.05, "{work:?}");
    assert_eq!(world.mine.empties(0, 0, 3), (Ore::Curl, 3));
    // the fifth had twelve embers in it as it was told to look for what is short
    let work = world.mine.works[4];
    assert_eq!((work.kind(Ore::Ember), work.aside), (Ore::Ember, false));
    assert!(work.glass >= 12.0);
}

/// Whoever digs for what is short sees what the others are at, so they don't all bring the same;
/// with enough of everything each is at its own heap again.
#[test]
fn it_finds_what_is_short() {
    let mut world = all_told("spring_works", told(Seam::Short, false, false));
    let k = world.tuning.clone();
    world.mine.ore = [k.deep_boons[0], k.deep_boons[1], 0, 0];
    wait(&mut world, 1.0);
    let kinds = |w: &World| -> Vec<Ore> {
        let heaps = ores(plan(w.planet));
        let works = w.mine.works.iter().zip(heaps);
        works.map(|(w, (own, _))| w.kind(own)).collect()
    };
    let curls = kinds(&world).iter().filter(|&&o| o == Ore::Curl).count() as u32;
    // as many as are wanted, by the glass, and the rest at what lies there
    assert_eq!(
        curls,
        k.deep_boons[2].div_ceil(k.glass),
        "{:?}",
        kinds(&world)
    );
    let mut world = all_told("spring_works", told(Seam::Short, false, false));
    world.mine.ore = [200, 200, 200, 0];
    wait(&mut world, 1.0);
    let own: Vec<Ore> = ores(plan(DRY)).into_iter().map(|o| o.0).collect();
    assert_eq!(kinds(&world), own);
    // nobody on any planet is offered what does not lie under it
    for planet in 0..5 {
        assert_eq!(offers(planet).contains(&Ore::Metal), planet == DARK);
    }
}

/// The balloon takes ten at a time from whoever was told so, one after the other, and brings
/// half of it up. Nobody else touches those.
#[test]
fn the_balloon_goes_round() {
    let mut world = all_told("works", told(Seam::Here, false, true));
    let k = world.tuning.clone();
    wait(&mut world, k.pull * k.glass as f32 + 1.0);
    let had: u32 = world.mine.ore.iter().sum();
    let mut from = Vec::new();
    let mut brought = 0;
    for _ in 0..8 * 60 * k.balloon_flight as u32 {
        let was = world.mine.balloon.up.map(|l| (l.floor, l.rig));
        for event in hold(&mut world, Input::NONE, 1) {
            if let Event::Floated { n, .. } = event {
                assert_eq!(n, k.balloon_load / 2);
                brought += n;
            }
        }
        let now = world.mine.balloon.up.map(|l| (l.floor, l.rig));
        if now != was && now.is_some() {
            from.extend(now);
        }
    }
    assert!((7..=8).contains(&from.len()), "{from:?}");
    // never the same twice before all the others had their turn
    let mut once = from.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), from.len());
    assert_eq!(world.mine.ore.iter().sum::<u32>() - had, brought);
    assert_eq!(world.mine.balloon.brought, brought);
    // a crew has nothing to fetch there, and no sign asks for the farmer
    assert_eq!((0..3).map(|f| world.waits(f)).sum::<u32>(), 0);
    assert!(!world.brims());
}

/// The cart leaves those alone, and both work side by side.
#[test]
fn the_cart_and_the_balloon_share_a_cave() {
    let mut world = all_told("mine_works", Dig::default());
    let n = world.mine.works.len();
    for work in &mut world.mine.works[..2] {
        work.dig.floats = true;
    }
    let both = {
        let mut world = world.clone();
        wait(&mut world, 240.0);
        assert!(world.mine.cart.brought > 20 && world.mine.balloon.brought >= 15);
        assert_eq!(
            world.mine.ore.iter().sum::<u32>(),
            world.mine.cart.brought + world.mine.balloon.brought
        );
        world.mine.ore.iter().sum::<u32>()
    };
    for work in &mut world.mine.works[..n] {
        work.dig.floats = false;
    }
    wait(&mut world, 240.0);
    assert!(both > world.mine.ore.iter().sum::<u32>());
}

/// On a farm the farmer left it all goes on, up to so much, and is there on coming home. Put
/// away and taken up on the way, nothing is lost.
#[test]
fn it_goes_on_while_the_farmer_is_away() {
    let mut world = all_told("works", told(Seam::Short, true, true));
    world.flown = 0b11111;
    world.asked = 0b11111;
    let had = world.mine.ore;
    common::fly(&mut world, 1);
    assert_eq!(world.planet, 1);
    let left = |w: &World| {
        let farm = w.away.iter().find(|l| l.planet == 0).unwrap();
        farm.mine.clone()
    };
    wait(&mut world, 240.0);
    let soon = left(&world).balloon.pile.iter().sum::<u32>();
    assert!(soon >= 10, "{soon}");
    let save = world.save().unwrap();
    let mut world = World::load(1, Tuning::default(), &save).unwrap();
    assert_eq!(world.save().unwrap(), save);
    assert_eq!(left(&world).balloon.pile.iter().sum::<u32>(), soon);
    assert!(
        left(&world)
            .works
            .iter()
            .all(|w| w.dig == told(Seam::Short, true, true))
    );
    wait(&mut world, 60.0 * 13.0);
    let pile = left(&world).balloon.pile.iter().sum::<u32>();
    assert_eq!(pile, world.tuning.cart_pile);
    common::fly(&mut world, 0);
    let events = wait(&mut world, 15.0);
    assert!(events.contains(&Event::Hauled { n: pile }));
    assert_eq!(world.mine.balloon.pile, [0; ORES]);
    let gained = world.mine.ore.iter().sum::<u32>() - had.iter().sum::<u32>();
    assert!(gained >= pile);
}

/// A save from before has extractors that were told nothing, and they go on as they did.
#[test]
fn old_saves_open_with_nothing_told() {
    for text in [
        include_str!("saves/fetch.json"),
        include_str!("saves/moss_deep.json"),
        include_str!("saves/five_away.json"),
        include_str!("saves/five_dark.json"),
        include_str!("saves/four_routes.json"),
    ] {
        let save: Save = serde_json::from_str(text).unwrap();
        let mut world = World::load(1, Tuning::default(), &save).unwrap();
        let bare = |mine: &Mine| {
            for floor in 0..mine.floors() {
                assert!(mine.rigs(floor).iter().all(|w| w.dig == Dig::default()));
            }
            assert_eq!(mine.balloon, Balloon::default());
        };
        bare(&world.mine);
        world.away.iter().for_each(|l| bare(&l.mine));
        wait(&mut world, 5.0);
        let again = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
        assert_eq!(again.mine, world.mine);
    }
}

fn act(name: &str) -> Input {
    let mut input = Input::NONE;
    let i = World::ACTIONS.iter().position(|a| a.name == name).unwrap();
    input.actions |= 1 << i;
    input
}

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

/// By the machine itself in the cave: read its order, turn a blank, and be back beside it.
#[test]
fn an_order_is_read_beside_the_machine() {
    let mut world = at("digs");
    hold(&mut world, Input::NONE, 30);
    assert_eq!(world.rig_at_hand(), Some((0, 1)));
    assert!(press(&mut world, B).contains(&Event::PanelOpened));
    assert_eq!(
        (world.scene, world.rig_choice),
        (Scene::Orders, Some((1, 0)))
    );
    world.check_invariants().unwrap();
    let steps = world.steps;
    hold(&mut world, Input::NONE, 12);
    assert_eq!(world.steps, steps, "the farm waits");
    let right = Input {
        right: true,
        ..Input::NONE
    };
    press(&mut world, right);
    assert!(world.mine.works[1].dig.slow);
    assert!(press(&mut world, A).contains(&Event::Turned));
    assert!(!world.mine.works[1].dig.slow);
    assert!(press(&mut world, B).contains(&Event::PanelClosed { ordered: false }));
    assert_eq!((world.scene, world.rig_choice), (Scene::Cave, None));
    world.check_invariants().unwrap();
    // and the press that closed it did nothing else
    hold(&mut world, Input::NONE, 30);
    assert_eq!(world.scene, Scene::Cave);
}

/// The same by the mouse, on the page the robots have: over by the tab, all told the same.
#[test]
fn the_page_has_two_tabs() {
    let click = |world: &mut World, x: i32, y: i32| {
        let at = Input {
            pointer: Some((x, y)),
            ..Input::NONE
        };
        let mut events = hold(
            world,
            Input {
                mouse_left: true,
                ..at
            },
            1,
        );
        events.extend(hold(world, at, 1));
        events
    };
    let mut world = at("digs_farm");
    hold(&mut world, Input::NONE, 60);
    let start = Input {
        start: true,
        ..Input::NONE
    };
    press(&mut world, start);
    assert_eq!((world.scene, world.rig_choice), (Scene::Orders, None));
    hold(&mut world, Input::NONE, 12);
    let to = |i: usize| {
        let at = rig_tab(i).center();
        (at.x as i32, at.y as i32 - 8)
    };
    click(&mut world, to(1).0, to(1).1);
    assert_eq!(world.rig_choice, Some((0, 0)));
    // the second row's what: from its own heap on to embers
    assert!(click(&mut world, 430, 264).contains(&Event::Turned));
    assert_eq!(world.mine.works[1].dig.what, Seam::Ore(Ore::Ember));
    let same = click(&mut world, 820, 641);
    assert!(same.contains(&Event::Turned));
    let heaps = ores(plan(0));
    for (work, (own, _)) in world.mine.works.iter().zip(&heaps) {
        let want = if *own == Ore::Ember {
            Seam::Here
        } else {
            Seam::Ore(Ore::Ember)
        };
        assert_eq!(work.dig, told(want, true, false));
    }
    click(&mut world, to(0).0, to(0).1);
    assert_eq!((world.scene, world.rig_choice), (Scene::Orders, None));
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
    // with no robot about there is only the one tab, and the same button opens it
    world.robots.clear();
    hold(&mut world, Input::NONE, 30);
    press(&mut world, start);
    assert!(world.rig_choice.is_some());
    let mut list = DrawList::default();
    world.draw(&mut list);
    hold(&mut world, Input::NONE, 12);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
}

/// Before the first extractor runs there is nothing about them on the page.
#[test]
fn nothing_is_said_of_them_before_there_are_any() {
    let mut world = at("orders");
    hold(&mut world, Input::NONE, 12);
    assert!(world.told_rigs().is_empty());
    press(&mut world, act("decorate"));
    assert_eq!((world.scene, world.rig_choice), (Scene::Orders, None));
}

/// Prints what a crew that goes again and again brings home in ten minutes, and what the farm
/// brings in meanwhile, by what the extractors are told.
#[test]
#[ignore = "a table, not a test"]
fn crews() {
    let all = [
        ("as they were", told(Seam::Here, false, false)),
        ("slowly", told(Seam::Here, true, false)),
        ("short", told(Seam::Short, false, false)),
        ("by balloon", told(Seam::Here, false, true)),
        ("slowly, by balloon", told(Seam::Here, true, true)),
    ];
    let each = all.map(|(name, dig)| {
        std::thread::spawn(move || {
            let mut world = at("fetch");
            world.mine.ore = [0; ORES];
            for floor in 0..3 {
                for i in 0..world.mine.rigs(floor).len() {
                    let works = if floor == 0 {
                        &mut world.mine.works
                    } else {
                        &mut world.mine.deep[floor as usize - 1].works
                    };
                    works[i].glass = 0.0;
                    works[i].dig = dig;
                }
            }
            let cargo = world.by_robots;
            world.rings(&mut Vec::new());
            let events = wait(&mut world, 600.0);
            let trips = events
                .iter()
                .filter(|e| matches!(e, Event::CrewHome { .. }))
                .count();
            let crops = world.by_robots - cargo;
            println!(
                "{name}: ore {:?}, {trips} trips, {crops} crops",
                world.mine.ore
            );
        })
    });
    for one in each {
        one.join().unwrap();
    }
}
