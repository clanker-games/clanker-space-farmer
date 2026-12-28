//! Farms the farmer is not on: each brings in what it would with the farmer standing idle on it,
//! no crop and no robot is lost or doubled whenever a save is written, and who stays is the
//! farmer's to say.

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
const UP: Input = Input {
    up: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};
const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};
const RIGHT: Input = Input {
    right: true,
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

fn all_stay(w: &mut World) {
    for r in &mut w.robots {
        r.stays = true;
    }
}

/// Up to the page that asks who stays, from a farm that has flown before.
fn page_open(world: &mut World) {
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    world.farmer.driving = false;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    press(world, A);
    assert_eq!(world.scene, Scene::Stars);
    hold(world, Input::NONE, 14);
    press(world, A);
    assert_eq!(world.scene, Scene::Stay);
    hold(world, Input::NONE, 14);
}

/// All there is of a farm's crops from the plant to the rocket, by kind.
fn held(robots: &[Robot], crates: &[[u32; 2]; 2], cargo: &[u32; 2], walk: &[Stroller]) -> [u32; 2] {
    [0, 1].map(|i| {
        let arms: u32 = robots.iter().map(|r| r.load[i]).sum();
        let feet = walk.iter().filter(|s| s.crop.index() == i).map(|s| s.n);
        arms + crates[0][i] + crates[1][i] + cargo[i] + feet.sum::<u32>()
    })
}

/// The same of every farm there is, by planet.
fn every(w: &World) -> Vec<(u32, [u32; 2])> {
    let here = held(&w.robots, &w.crates, &w.cargo, &w.strollers);
    let mut out = vec![(w.planet, here)];
    for l in &w.away {
        out.push((l.planet, held(&l.robots, &l.crates, &l.cargo, &l.strollers)));
    }
    out.sort_unstable();
    out
}

/// What lies in the stores and flies about, less what came to the rockets: only flights move it.
fn ledger(w: &World) -> [i64; CROPS] {
    Crop::ALL.map(|c| {
        let stores: u32 = (0..PLANETS as u32).map(|p| w.stored_on(p, c)).sum();
        let pups: u32 = w.pups.iter().map(|p| p.load[c as usize]).sum();
        let planet = c.planet() as u32;
        let cargo = if planet == w.planet {
            w.cargo
        } else {
            w.left(planet).map_or([0; 2], |l| l.cargo)
        };
        i64::from(stores + pups) - i64::from(cargo[c.index()])
    })
}

/// Everybody there is, wherever they are.
fn roll(w: &World) -> Vec<String> {
    let mut all: Vec<String> = w
        .everybody()
        .map(|r| format!("{:?} {:?}", r.kind, r.made))
        .collect();
    all.sort_unstable();
    all
}

#[test]
fn every_start_of_the_farms_steps_and_draws() {
    for start in [
        "away",
        "away_main",
        "away_stars",
        "away_home",
        "away_stuck",
        "away_first",
        "stay",
        "stay_four",
    ] {
        let mut world = at(start);
        for _ in 0..6 {
            hold(&mut world, Input::NONE, 40);
            let mut list = DrawList::default();
            world.draw(&mut list);
            assert!(!list.is_empty(), "{start} draws nothing");
        }
    }
}

/// Six minutes with the farmer standing about, and six with the farmer on another planet. With
/// robots who look after all of it the farm is the same, tile for tile and crop for crop. Told
/// one field each, they see to the ones nobody was told to while the farmer is gone, and bring
/// in no less.
#[test]
fn a_farm_brings_in_the_same_with_nobody_there() {
    let starts = [
        "crew",
        "moss_crew",
        "main",
        "dry",
        "dark",
        "quirks",
        "robots",
    ];
    let all = starts.into_iter().flat_map(|s| [(s, true), (s, false)]);
    let all: Vec<_> = all
        .map(|(start, every)| {
            std::thread::spawn(move || {
                let mut here = at(start);
                all_stay(&mut here);
                for r in here.robots.iter_mut().filter(|_| every) {
                    r.order.field = 3;
                    r.order.crate_ = 0;
                    if r.kind == Kind::Hauler {
                        r.order.then = Some(Then::Go(1));
                    }
                }
                here.asked = 0b11111;
                here.flown = 0b11111;
                here.farmer.pos = DOOR + vec2(0.0, 20.0);
                hold(&mut here, Input::NONE, 2);
                let mut gone = here.clone();
                let home = here.planet;
                let brought = here.cargo;
                fly(&mut gone, (home + 1) % PLANETS as u32);
                assert!(gone.robots.is_empty());
                let end = here.steps + 60 * 60 * 6;
                while here.steps < end {
                    hold(&mut here, Input::NONE, 1);
                }
                while gone.left(home).unwrap().steps < end {
                    hold(&mut gone, Input::NONE, 1);
                }
                let left = gone.left(home).unwrap();
                let n: u32 = here.cargo.iter().sum::<u32>() - brought.iter().sum::<u32>();
                let m: u32 = left.came_in().iter().sum();
                println!("{start}, every field {every}: {n} crops there, {m} away");
                assert!(m > 60, "{start}: only {m}");
                if !every {
                    assert!(m * 20 >= n * 19, "{start}: {n} there, {m} away");
                    return;
                }
                assert_eq!(left.cargo, here.cargo, "{start}");
                assert_eq!(left.crates, here.crates, "{start}");
                assert_eq!(left.water, here.water.works, "{start}");
                assert_eq!(left.lights, here.night.works, "{start}");
                let look = |tiles: &[Tile]| -> Vec<_> {
                    tiles.iter().map(|t| (t.crop, t.stage, t.picks)).collect()
                };
                assert_eq!(look(&left.tiles), look(&here.tiles), "{start}");
            })
        })
        .collect();
    all.into_iter().for_each(|t| t.join().unwrap());
}

/// The farm underfoot goes on the same, whatever the others do.
#[test]
fn the_farm_underfoot_knows_nothing_of_the_others() {
    let mut with = at("away");
    with.pups.clear();
    let mut without = with.clone();
    for l in &mut without.away {
        l.robots.clear();
        l.tiles.iter_mut().for_each(Tile::clear);
    }
    hold(&mut with, Input::NONE, 60 * 120);
    hold(&mut without, Input::NONE, 60 * 120);
    assert_eq!(with.tiles, without.tiles);
    assert_eq!(
        (with.cargo, with.crates, with.rng),
        (without.cargo, without.crates, without.rng)
    );
    assert_eq!(with.robots, without.robots);
    assert_eq!(with.fx, without.fx);
}

/// Four farms at work, pups between them, the farmer now here and now there with some of the
/// robots, and every few seconds the game is saved and loaded.
#[test]
fn no_crop_and_no_robot_is_lost_or_doubled() {
    let runs = [0u64, 1, 2].map(|seed| {
        std::thread::spawn(move || {
            let mut world = at(["away", "away_main"][seed as usize % 2]);
            world.flown = 0b1111;
            let mut rng = Rng::new(seed);
            let (robots, books) = (roll(&world), ledger(&world));
            let (mut had, mut saves, mut flights) = (every(&world), 0, 0);
            for i in 1..60 * 60 * 5 {
                hold(&mut world, Input::NONE, 1);
                let has = every(&world);
                for (was, is) in had.iter().zip(&has) {
                    assert!(
                        was.0 == is.0 && was.1[0] <= is.1[0] && was.1[1] <= is.1[1],
                        "step {i}: {was:?}, then {is:?}"
                    );
                }
                had = has;
                if i % 7 == 0 {
                    assert_eq!(ledger(&world), books, "step {i}");
                }
                if i % 149 == 0 {
                    saves += 1;
                    let next = again(&world);
                    assert_eq!(next.save(), again(&next).save(), "step {i}");
                    world = next;
                    assert_eq!(every(&world), had, "loaded at step {i}");
                    assert_eq!(ledger(&world), books, "loaded at step {i}");
                    assert_eq!(roll(&world), robots, "loaded at step {i}");
                }
                if i % 2503 == 0 {
                    flights += 1;
                    for r in &mut world.robots {
                        r.stays = rng.chance(0.5);
                    }
                    let to = (world.planet + 1 + (rng.f32() * 2.9) as u32) % 4;
                    fly(&mut world, to);
                    assert_eq!(ledger(&world), books, "flown at step {i}");
                    assert_eq!(roll(&world), robots, "flown at step {i}");
                    had = every(&world);
                }
            }
            assert!(
                saves > 100 && flights > 5,
                "{saves} saves, {flights} flights"
            );
        })
    });
    runs.into_iter().for_each(|t| t.join().unwrap());
}

/// Saves from before farms went on: every farm loads as it was, nobody has stayed anywhere, and
/// all of it goes on from there.
#[test]
fn old_saves_load_and_their_farms_go_on() {
    for (name, text) in [
        ("three_farm", include_str!("saves/three_farm.json")),
        ("three_main", include_str!("saves/three_main.json")),
        ("three_pups", include_str!("saves/three_pups.json")),
        ("four_routes", include_str!("saves/four_routes.json")),
        ("four_dry", include_str!("saves/four_dry.json")),
        ("town", include_str!("saves/town.json")),
    ] {
        let raw: serde_json::Value = serde_json::from_str(text).unwrap();
        let mut world = load(text);
        let kept = raw.pointer("/away").and_then(|v| v.as_array());
        let farms = kept.map_or(0, Vec::len);
        assert_eq!(world.away.len(), farms, "{name}");
        assert!(world.away.iter().all(|l| l.robots.is_empty()), "{name}");
        assert!(world.away.iter().all(|l| l.came_in() == [0, 0]), "{name}");
        let robots = raw["robots"].as_array().unwrap().len();
        assert_eq!(world.robots.len(), robots, "{name}");
        for (l, k) in world.away.iter().zip(kept.into_iter().flatten()) {
            assert_eq!(l.planet, k["planet"].as_u64().unwrap() as u32);
            let stock: Vec<u32> = k["store"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(l.store[..stock.len()], stock[..], "{name}");
            assert_eq!(l.tiles.len(), space_farmer::map(l.planet).tiles(), "{name}");
        }
        let (books, who) = (ledger(&world), roll(&world));
        hold(&mut world, Input::NONE, 60 * 60);
        assert_eq!(
            (ledger(&world), roll(&world)),
            (books, who.clone()),
            "{name}"
        );
        if world.flown != 0 {
            all_stay(&mut world);
            let to = (world.planet + 1) % 3;
            fly(&mut world, to);
            assert_eq!(roll(&world), who, "{name}");
        }
    }
}

fn load(text: &str) -> World {
    let save: Save = serde_json::from_str(text).unwrap();
    World::load(1, Tuning::default(), &save).unwrap()
}

/// The page comes by itself once on each farm, everybody comes along unless told otherwise, and
/// up and down move whoever is chosen.
#[test]
fn the_farmer_says_who_stays() {
    let mut world = at("away_first");
    let n = world.robots.len();
    page_open(&mut world);
    assert_eq!(world.split_now(), Some(Split::AllCome));
    assert!(world.stay_says().starts_with("Nobody stays"));
    // back to the map, and nothing is changed
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Stars);
    hold(&mut world, Input::NONE, 14);
    // it was asked once: now the button leads there, the last row but the first from below
    press(&mut world, UP);
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Stay);
    hold(&mut world, Input::NONE, 14);
    // the second and the fourth stay, and the fourth thinks better of it
    press(&mut world, RIGHT);
    press(&mut world, DOWN);
    press(&mut world, RIGHT);
    press(&mut world, RIGHT);
    press(&mut world, DOWN);
    press(&mut world, UP);
    let stays =
        |w: &World| -> Vec<usize> { (0..w.robots.len()).filter(|&i| w.robots[i].stays).collect() };
    assert_eq!(stays(&world), [1]);
    assert_eq!(world.split_now(), None);
    // everybody at once, from the first place
    for _ in 0..4 {
        press(&mut world, LEFT);
    }
    assert_eq!(world.staying.as_ref().unwrap().at, 0);
    press(&mut world, DOWN);
    assert_eq!(world.split_now(), Some(Split::AllStay));
    assert!(world.stay_says().starts_with("Every job"));
    press(&mut world, UP);
    assert_eq!(world.split_now(), Some(Split::OneOfEach));
    assert_eq!(stays(&world), [0, 1, 2, 3]);
    // and by the pointer: the first comes along after all
    let at = stay_place(0, n).center();
    press(
        &mut world,
        Input {
            pointer: Some((at.x as i32, at.y as i32)),
            mouse_left: true,
            ..Input::NONE
        },
    );
    assert_eq!(stays(&world), [1, 2, 3]);
    let to = world.stars.as_ref().unwrap().to;
    let ids: Vec<u32> = world.robots.iter().map(|r| r.id).collect();
    press(&mut world, A);
    hold(&mut world, Input::NONE, CROSSING + LANDING + 4);
    assert_eq!((world.planet, world.landing), (to, 0));
    assert_eq!(world.left(0).unwrap().robots.len(), 3);
    assert_eq!(world.robots.len(), n - 3);
    let mut now: Vec<u32> = world.everybody().map(|r| r.id).collect();
    now.sort_unstable();
    assert_eq!(now, ids);
}

/// Whoever stays belongs to the farm: they are there when the farmer is back, oiled and at work
/// by the same orders, and stay again without being asked, until they are taken along.
#[test]
fn who_stays_belongs_to_the_farm() {
    let mut world = at("robots");
    for (i, r) in world.robots.iter_mut().enumerate() {
        r.stays = i < 2;
        r.wear = 0.9;
    }
    world.robots[0].order.field = 3;
    let order = world.robots[0].order;
    fly(&mut world, 2);
    assert_eq!(
        (world.robots.len(), world.robots[0].kind),
        (2, Kind::Planter)
    );
    hold(&mut world, Input::NONE, 60 * 60);
    fly(&mut world, 0);
    assert!(matches!(
        world.news,
        Some((
            News::Back {
                planet: 0,
                robots: 2,
                ..
            },
            _
        ))
    ));
    assert_eq!(world.robots.len(), 4);
    assert!(world.robots.iter().all(|r| r.wear < 0.1 && r.ordered));
    let stayed: Vec<Kind> = world
        .robots
        .iter()
        .filter(|r| r.stays)
        .map(|r| r.kind)
        .collect();
    assert_eq!(stayed, [Kind::Waterer, Kind::Picker]);
    assert_eq!(world.robots[0].order, order);
    fly(&mut world, 1);
    assert_eq!(world.left(0).unwrap().robots.len(), 2);
    fly(&mut world, 0);
    for r in &mut world.robots {
        r.stays = false;
    }
    fly(&mut world, 1);
    assert!(world.left(0).unwrap().robots.is_empty());
    assert_eq!(world.robots.len(), 4);
}

/// With every robot left behind and nothing planted yet, the farmer can still go and fetch them.
#[test]
fn nobody_is_stranded_without_robots() {
    let mut world = at("robots");
    all_stay(&mut world);
    world.asked = 1;
    fly(&mut world, 1);
    assert!(!world.has_flown() && world.robots.is_empty());
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    hold(&mut world, Input::NONE, 30);
    assert_eq!(world.chore(), Ok(Chore::Fly));
    press(&mut world, A);
    hold(&mut world, Input::NONE, 14);
    // nobody here to ask about
    press(&mut world, A);
    hold(&mut world, Input::NONE, CROSSING + LANDING + 4);
    assert_ne!(world.planet, 1);
    assert_eq!((world.flown, world.cargo), (1, [0, 0]));
}

/// Four robots come with the rocket and no more, and every light is taken once, wherever a robot
/// works.
#[test]
fn robots_elsewhere_count_too() {
    let mut world = at("robots");
    all_stay(&mut world);
    fly(&mut world, 1);
    assert!(world.robots.is_empty());
    let mut events = Vec::new();
    world.deliver([60, 60], true, HOPPER, &mut events);
    assert!(world.robots.is_empty(), "nobody wakes twice");
    assert_eq!(world.woken(), 4);

    let mut world = at("crew");
    let lights = world.power();
    assert_eq!(world.all_built() as u32, lights);
    all_stay(&mut world);
    fly(&mut world, 1);
    world.farmer.pos = world.forge_at() + vec2(0.0, 34.0);
    world.farmer.busy = 0.0;
    hold(&mut world, Input::NONE, 30);
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Forge);
    hold(&mut world, Input::NONE, 10);
    world.pick = WELD_IT;
    let events = press(&mut world, A);
    assert!(events.iter().any(|e| matches!(e, Event::Refused)));
    assert_eq!(world.scene, Scene::Forge);
}

/// A rocket fills with nobody there, and says so once. It is still the farmer who flies it.
#[test]
fn a_rocket_fills_by_itself_and_waits() {
    let mut world = at("crew");
    all_stay(&mut world);
    world.flown = 0b10;
    let goal = world.goal();
    world.cargo = [goal - 12, goal - 12];
    world.by_hand = world.cargo.iter().sum::<u32>() - world.by_robots;
    world.asked = 0b1111;
    // off without the launch that a full one would have
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    world.stars = Some(Stars {
        to: 1,
        row: 0,
        load: [0; CROPS],
        up: false,
        flies: 1,
    });
    world.scene = Scene::Stars;
    hold(&mut world, Input::NONE, CROSSING + LANDING + 4);
    assert_eq!(world.fares(world.left(0).unwrap()), Fares::Works);
    let events = hold(&mut world, Input::NONE, 60 * 60 * 5);
    let told = |e: &&Event| matches!(e, Event::FullAfar { planet: 0 });
    assert_eq!(events.iter().filter(told).count(), 1);
    assert_eq!(world.fares(world.left(0).unwrap()), Fares::Full);
    assert_eq!(world.flown, 0b10);
    fly_back(&mut world);
    assert!(world.full());
    hold(&mut world, Input::NONE, 40);
    world.farmer.pos = DOOR + vec2(0.0, 20.0);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Launch));
}

fn fly_back(world: &mut World) {
    world.flown |= 1 << world.planet;
    fly(world, 0);
}

/// What a farm lacks is what its sign says.
#[test]
fn a_farm_that_stops_says_why() {
    let all = [
        (Kind::Hauler, Lacks::CratesFull),
        (Kind::Picker, Lacks::NobodyPicks),
    ]
    .map(|(lacks, why)| {
        std::thread::spawn(move || {
            let mut world = at("robots");
            for r in &mut world.robots {
                r.stays = r.kind != lacks;
                r.order.field = 3;
                r.order.own = false;
            }
            fly(&mut world, 1);
            hold(&mut world, Input::NONE, 60 * 60 * 9);
            assert_eq!(world.fares(world.left(0).unwrap()), Fares::Stopped(why));
        })
    });
    all.into_iter().for_each(|t| t.join().unwrap());
    // also where those who are there never run out of work, as fields nobody picks sow themselves
    let world = at("away_stuck");
    let said = world.away.iter().map(|l| world.fares(l));
    let want = [
        Fares::Stopped(Lacks::CratesFull),
        Fares::Stopped(Lacks::NobodyPicks),
        Fares::Works,
        Fares::Alone,
    ];
    assert_eq!(said.collect::<Vec<_>>(), want);
    // and nobody at all is no fault
    let mut world = at("robots");
    fly(&mut world, 1);
    hold(&mut world, Input::NONE, 60 * 60 * 2);
    let left = world.left(0).unwrap();
    assert_eq!(world.fares(left), Fares::Alone);
    assert!(left.tiles.iter().filter(|t| t.ripe().is_some()).count() > 10);
}

/// A pup is never done with a farm where robots stayed: they fill its store as it empties.
#[test]
fn a_route_from_a_farm_at_work_goes_on() {
    let mut world = at("away");
    world.pups.truncate(1);
    world.pups[0] = Pup {
        route: Route {
            what: Freight::Both,
            from: 0,
            to: 1,
            full: true,
            until: 9,
        },
        on: true,
        at: At::Down { planet: 0 },
        load: [0; CROPS],
        sat: 0,
        brought: 0,
    };
    let was: u32 = [Crop::Melon, Crop::Berry]
        .iter()
        .map(|&c| world.stored_on(0, c))
        .sum();
    hold(&mut world, Input::NONE, 60 * 60 * 14);
    let brought = world.pups[0].brought;
    assert!(brought > was + 60, "{brought} brought, {was} at first");
}

/// Robots who fetch ore and stay farm while the farmer is away, their glasses fill, and they go
/// on fetching when the farmer is back.
#[test]
fn a_crew_that_stays_farms_and_goes_on_later() {
    let mut world = at("fetch");
    world.crew.plan.errand = Errand::Fetch;
    world.crew.plan.again = true;
    let who = world.crew.who;
    assert!(world.rings(&mut Vec::new()));
    hold(&mut world, Input::NONE, 60 * 14);
    all_stay(&mut world);
    fly(&mut world, 1);
    let left = world.left(0).unwrap();
    assert!(left.robots.iter().all(|r| r.trip.is_none()));
    hold(&mut world, Input::NONE, 60 * 60 * 3);
    let left = world.left(0).unwrap();
    assert!(left.came_in().iter().sum::<u32>() > 40);
    let full = left.mine.rigs(0).iter().all(|w| w.glass >= 9.9);
    assert!(full, "{:?}", left.mine.rigs(0));
    fly(&mut world, 0);
    assert_eq!(world.crew.who, who);
    assert!(world.crew.out.is_some(), "they stay at home");
}
