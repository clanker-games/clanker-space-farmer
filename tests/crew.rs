//! The crew: robots of parts in the cave, by themselves and with the farmer.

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

fn step(world: &mut World, input: Input, events: &mut Vec<Event>) {
    world.step(&input, events);
    world.check_invariants().unwrap();
}

/// A mix as its four letters say: body t, i, b; mover l, w, s, b; tool w, g, d, h, o, m; and where
/// it stands, f, m or b.
fn mix(words: &str) -> Vec<(RobotBody, Mover, Kind, Stand)> {
    words
        .split_whitespace()
        .map(|word| {
            let c: Vec<char> = word.chars().collect();
            let body = match c[0] {
                't' => RobotBody::Thimble,
                'i' => RobotBody::Tin,
                _ => RobotBody::Barrel,
            };
            let mover = match c[1] {
                'l' => Mover::Legs,
                'w' => Mover::Wheel,
                's' => Mover::Spring,
                _ => Mover::Balloon,
            };
            let kind = match c[2] {
                'w' => Kind::Waterer,
                'g' => Kind::Picker,
                'd' => Kind::Planter,
                'h' => Kind::Hauler,
                'm' => Kind::Mender,
                _ => Kind::Oiler,
            };
            let stand = match c[3] {
                'f' => Stand::Front,
                'm' => Stand::Among,
                _ => Stand::Back,
            };
            (body, mover, kind, stand)
        })
        .collect()
}

/// A farm whose crew is this mix, with the floors before `floor` cleared.
fn with(words: &str, floor: u32, seed: u64) -> World {
    let mut world = World::new(
        seed,
        Tuning {
            start: [
                "bell",
                "bell_deep",
                "bell_bed",
                "moss_bell",
                "moss_deep",
                "moss_bed",
                "mine_bell",
                "spring_bell",
                "metal_bell",
            ][floor as usize]
                .into(),
            ..Tuning::default()
        },
    );
    let mut who = [None; SEATS];
    let first = world.robots.iter().position(|r| r.made.is_some()).unwrap();
    for (i, (body, mover, kind, stand)) in mix(words).into_iter().enumerate() {
        let r = &mut world.robots[first + i];
        let make = r.made.as_mut().unwrap();
        (make.body, make.mover) = (body, mover);
        r.kind = kind;
        r.load = Crops::NONE;
        let ways = Ways::first(kind, make);
        r.wear = (seed - 1) as f32 * 0.06;
        r.ways = Some(Ways { stand, ..ways });
        who[i] = Some(r.id);
    }
    world.crew.who = who;
    world.crew.plan.until = Until::Done;
    world
}

/// Every floor there is, or those in `FLOORS`, as "6,7".
fn only() -> Vec<u32> {
    std::env::var("FLOORS").map_or((0..9).collect(), |of| {
        of.split(',').map(|f| f.trim().parse().unwrap()).collect()
    })
}

const HOUR: u32 = 60 * 60 * 5;

/// They go by themselves: whether they cleared it, seconds, and how many were down.
fn alone(words: &str, floor: u32, seed: u64) -> (bool, f32, u32, u32) {
    let mut world = with(words, floor, seed);
    assert!(world.rings(&mut Vec::new()));
    let mut dents = 0;
    for n in 0..HOUR {
        if let Some(trip) = &world.crew.out {
            dents = trip.dents;
        }
        world.step(&Input::NONE, &mut Vec::new());
        if world.crew.out.is_none() {
            let r = world.crew.last.unwrap();
            return (r.cleared, n as f32 / 60.0, r.downs, dents);
        }
    }
    (false, 9999.0, 99, 99)
}

#[test]
#[ignore = "a table to tune by"]
fn mixes() {
    let words = std::env::var("MIXES").unwrap();
    let all: Vec<String> = words.split(',').map(|s| s.trim().to_string()).collect();
    let rows: Vec<_> = all
        .into_iter()
        .map(|words| {
            std::thread::spawn(move || {
                let floors: Vec<String> = only()
                    .into_iter()
                    .map(|floor| {
                        let runs: Vec<_> = (1..=4).map(|s| alone(&words, floor, s)).collect();
                        let won = runs.iter().filter(|r| r.0).count();
                        let secs = runs.iter().map(|r| r.1).sum::<f32>() / 4.0;
                        let downs = runs.iter().map(|r| r.2).sum::<u32>();
                        let dents = runs.iter().map(|r| r.3).sum::<u32>();
                        format!("{won}/4 {secs:3.0}s {downs:2}d{dents:3}")
                    })
                    .collect();
                format!("{words:24} {}", floors.join(" | "))
            })
        })
        .collect();
    for row in rows {
        println!("{}", row.join().unwrap());
    }
}

/// What each part is worth: how often a crew of four with it does it, out of crews dealt at
/// random.
#[test]
#[ignore = "a table to tune by"]
fn odds() {
    // FLOORS="6,7,1" for the old mine, the wet cave and the cellar
    let floors: [u32; 3] = std::env::var("FLOORS").map_or([1, 2, 3], |of| {
        let mut of = of.split(',').map(|f| f.trim().parse().unwrap());
        [0; 3].map(|_| of.next().unwrap())
    });
    let threads: Vec<_> = (0..4u32)
        .map(|t| {
            std::thread::spawn(move || {
                let mut rows = Vec::new();
                for n in 0..45u32 {
                    let mut s = t * 7919 + n * 104_729 + 17;
                    let mut roll = |of: &str| {
                        s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                        let i = (s >> 16) as usize % of.len();
                        of.as_bytes()[i] as char
                    };
                    let words: Vec<String> = (0..4)
                        .map(|_| {
                            let (body, mover, tool) = (roll("tib"), roll("lwsb"), roll("wgdhom"));
                            let stand = match (body, tool) {
                                (_, 'w' | 'o') => 'b',
                                ('b', _) => 'f',
                                _ => 'm',
                            };
                            format!("{body}{mover}{tool}{stand}")
                        })
                        .collect();
                    let words = words.join(" ");
                    let won = floors.map(|f| alone(&words, f, 1 + u64::from(n % 3)).0);
                    rows.push((words, won));
                }
                rows
            })
        })
        .collect();
    let rows: Vec<_> = threads
        .into_iter()
        .flat_map(|t| t.join().unwrap())
        .collect();
    let share = |has: &dyn Fn(&str) -> bool| {
        let some: Vec<_> = rows.iter().filter(|r| has(&r.0)).collect();
        let n = some.len().max(1);
        let of = |f: usize| 100 * some.iter().filter(|r| r.1[f]).count() / n;
        format!(
            "{:3} crews  {:3}% {:3}% {:3}%",
            some.len(),
            of(0),
            of(1),
            of(2)
        )
    };
    println!("all       {}", share(&|_| true));
    for (place, letters) in [(0, "tib"), (1, "lwsb"), (2, "wgdhom")] {
        for c in letters.chars() {
            for many in 0..3 {
                let has = |words: &str| {
                    let n = words
                        .split(' ')
                        .filter(|w| w.as_bytes()[place] as char == c)
                        .count();
                    n.min(2) == many
                };
                println!(
                    "{c} x{many}{}     {}",
                    if many == 2 { "+" } else { " " },
                    share(&has)
                );
            }
        }
    }
    let kinds = |words: &str| {
        let mut all: Vec<u8> = words.split(' ').map(|w| w.as_bytes()[2]).collect();
        all.sort_unstable();
        all.dedup();
        all.len()
    };
    for n in 1..5 {
        println!("{n} tools   {}", share(&|w| kinds(w) == n));
    }
}

/// The farmer by the bot's hands on a floor, with this crew along or nobody: whether it was
/// cleared, seconds, hearts lost, and times thrown out.
fn delve(words: &str, floor: u32, seed: u64, brave: bool) -> (bool, f32, u32, u32) {
    let mut world = with(words, floor, seed);
    let mut events = Vec::new();
    if !words.is_empty() {
        assert!(world.rings(&mut events));
    }
    world.farmer.pos = world.mouth().unwrap() + vec2(0.0, 40.0);
    let mut bot = Bot::new();
    bot.deep = true;
    bot.brave = brave;
    let clear = if floor < 6 { floor % 3 } else { 0 };
    for n in 0..60 * 60 * 5 {
        if world.mine.clear(clear) {
            let of = |f: fn(&Event) -> bool| events.iter().filter(|e| f(e)).count() as u32;
            let hurt = of(|e| matches!(e, Event::Hurt { .. }));
            let fell = of(|e| matches!(e, Event::Fell { .. }));
            return (true, n as f32 / 60.0, hurt, fell);
        }
        let input = match world.scene {
            Scene::Cave => bot.input(&world),
            // in at the mouth
            Scene::Farm => Input {
                a: n % 8 == 0,
                up: true,
                ..Input::NONE
            },
            _ => Input {
                a: n % 8 == 0,
                ..Input::NONE
            },
        };
        world.step(&input, &mut events);
    }
    (false, 300.0, 0, 99)
}

#[test]
#[ignore = "a table to tune by"]
fn farmers() {
    let rows: Vec<_> = [
        ("", false),
        ("", true),
        ("isgm", false),
        ("blhf isgm isdm tbob", false),
        ("blhf isgm isdm tbob", true),
        ("tlwb tlgm tldm tlob", false),
    ]
    .into_iter()
    .map(|(words, brave)| {
        std::thread::spawn(move || {
            let floors: Vec<String> = only()
                .into_iter()
                .map(|f| {
                    let runs: Vec<_> = (1..=2).map(|s| delve(words, f, s, brave)).collect();
                    let r = runs
                        .iter()
                        .map(|r| format!("{}{:3.0}s h{}f{}", u8::from(r.0), r.1, r.2, r.3));
                    r.collect::<Vec<_>>().join(" ")
                })
                .collect();
            format!("{words:20} brave {brave:5} {}", floors.join(" | "))
        })
    })
    .collect();
    for row in rows {
        println!("{}", row.join().unwrap());
    }
}

/// The buttons of the bot from a start until its floor is cleared and set up, for a film.
#[test]
#[ignore = "prints a script"]
fn film() {
    let start = std::env::var("START").unwrap();
    let steps: u32 = std::env::var("STEPS").unwrap().parse().unwrap();
    let mut world = at(&start);
    let mut bot = Bot::new();
    bot.deep = true;
    let mut inputs = Vec::new();
    for n in 0..steps {
        let input = match world.scene {
            Scene::Cave => bot.input(&world),
            _ => Input {
                a: n % 8 == 0,
                up: true,
                ..Input::NONE
            },
        };
        step(&mut world, input, &mut Vec::new());
        inputs.push(input);
    }
    println!("SCRIPT {}", script(&inputs));
}

fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        step(world, input, &mut events);
    }
    events
}

/// The farm goes on by itself until the crew is home, or `steps` are over.
fn until_home(world: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        if world.crew.out.is_none() {
            return events;
        }
        step(world, Input::NONE, &mut events);
    }
    panic!("they are still out: {:?}", world.crew.out);
}

const GOOD: &str = "blhf isgm isdm tbob";
const MINUTE: u32 = 60 * 60;

#[test]
fn a_mixed_crew_clears_every_floor_by_itself_and_comes_home() {
    let floors: Vec<_> = (0..9)
        .map(|floor| {
            std::thread::spawn(move || {
                let mut world = with(GOOD, floor, 1);
                let (robots, steps) = (world.robots.len(), world.steps);
                let visits = world.mine.visits;
                assert!(world.rings(&mut Vec::new()));
                let events = until_home(&mut world, 5 * MINUTE);
                let report = world.crew.last.unwrap();
                let here = if floor < 6 { floor % 3 } else { 0 };
                assert!(
                    report.cleared && report.floor == here,
                    "{floor}: {report:?}"
                );
                assert!(world.mine.clear(here));
                // the extractors are up too, and they and the farm have been at it since
                assert!(world.mine.rigs(here).iter().all(Work::runs));
                assert_eq!(world.robots.len(), robots);
                assert!(world.robots.iter().all(|r| r.trip.is_none()));
                assert!(world.steps > steps);
                assert!(events.iter().any(|e| matches!(e, Event::Picked { .. })));
                // the farmer never went in
                assert_eq!((world.mine.visits, world.scene), (visits, Scene::Farm));
            })
        })
        .collect();
    for floor in floors {
        floor.join().unwrap();
    }
}

#[test]
fn a_crew_that_has_had_enough_comes_home_and_nothing_is_lost() {
    let mut world = with("isgm", 5, 1);
    let before = world.robots.len();
    assert!(world.rings(&mut Vec::new()));
    let events = until_home(&mut world, 5 * MINUTE);
    let report = world.crew.last.unwrap();
    assert!(!report.cleared && report.downs > 0, "{report:?}");
    assert!(events.contains(&Event::CrewTurns));
    // it walked home by itself, wants oil and knows its work
    assert_eq!(world.robots.len(), before);
    let r = world.robot(world.crew.who[0].unwrap()).unwrap();
    assert!(r.wear > 0.9 && r.ordered && r.trip.is_none(), "{}", r.wear);
    // the lots it beat stay beaten, and the next crew has less to do
    let gone = world.mine.gone(2);
    assert!(gone > 0 && !world.mine.clear(2));
    let mut world = with(GOOD, 5, 1);
    world.mine.deep[1].pests = gone;
    world.rings(&mut Vec::new());
    until_home(&mut world, 5 * MINUTE);
    assert!(world.mine.clear(2));
}

#[test]
fn who_can_do_nothing_does_not_stay_for_ever() {
    // water is no use on a shell, and no shell gets at a balloon
    let mut world = with("tbwb tbwb", 1, 1);
    assert!(world.rings(&mut Vec::new()));
    until_home(&mut world, 5 * MINUTE);
    let report = world.crew.last.unwrap();
    assert!(report.vain && !report.cleared, "{report:?}");
}

#[test]
fn a_crew_comes_when_it_is_called() {
    // on the way there, on a floor, and among the small ones of it
    for after in [120, 700, 1300, 1900] {
        let mut world = with(GOOD, 1, 1);
        world.rings(&mut Vec::new());
        hold(&mut world, Input::NONE, after);
        assert!(world.crew.out.is_some());
        world.calls(&mut Vec::new());
        until_home(&mut world, MINUTE);
        assert!(world.robots.iter().all(|r| r.trip.is_none()));
        assert_eq!(world.hands().count(), 0);
    }
}

#[test]
fn a_crew_fetches_the_ore_and_goes_again_by_itself() {
    let mut world = with("bwhf twhm isgm iwdm", 3, 1);
    for floor in 0..3 {
        world.mine.cleared = true;
        world.mine.deep.iter_mut().for_each(|f| f.cleared = true);
        let rigs = if floor == 0 {
            &mut world.mine.works
        } else {
            &mut world.mine.deep[floor - 1].works
        };
        for work in rigs {
            (work.bolts, work.glass) = (BOLTS, 6.0);
        }
    }
    let had: u32 = world.mine.ore.iter().sum();
    assert!(world.rings(&mut Vec::new()));
    assert_eq!(world.crew.plan.errand, Errand::Fetch);
    let events = hold(&mut world, Input::NONE, 4 * MINUTE);
    let homes: Vec<u32> = events
        .iter()
        .filter_map(|e| match e {
            Event::CrewHome { ore, .. } => Some(*ore),
            _ => None,
        })
        .collect();
    assert!(homes.len() >= 2, "{homes:?}");
    // hooks carry the most: a barrel and a thimble of them, and two with pockets
    let room = |body: RobotBody| world.tuning.body_carries[body as usize];
    let most = room(RobotBody::Barrel) + room(RobotBody::Thimble) + 2 * world.tuning.pockets;
    assert!(
        homes[0] > 2 * world.tuning.pockets && homes[0] <= most,
        "{homes:?}"
    );
    let has: u32 = world.mine.ore.iter().sum();
    assert_eq!(has - had, homes.iter().sum::<u32>());
    world.calls(&mut Vec::new());
    until_home(&mut world, MINUTE);
}

#[test]
fn a_great_deal_of_ore_does_more_and_then_makes_cogs() {
    let mut world = at("fetch");
    // cogs for crops are told apart in opens.rs
    world.tuning.crops_a_cog = 0;
    let k = world.tuning.clone();
    world.mine.ore = [k.boons[0], 0, 0, 0];
    let once = world.stays_wet();
    world.mine.ore[0] = k.deep_boons[0];
    assert!(world.stays_wet() > once);
    let cogs = world.town.cogs;
    world.crew.plan.again = false;
    world.mine.ore[..3].copy_from_slice(&k.deep_boons);
    assert!(world.rings(&mut Vec::new()));
    until_home(&mut world, 5 * MINUTE);
    let ore = world.crew.last.unwrap().ore;
    assert!(ore >= k.ore_a_cog, "{ore}");
    let over: u32 = (0..3)
        .map(|i| (world.mine.ore[i] - k.deep_boons[i]) / k.ore_a_cog)
        .sum();
    assert_eq!(world.town.cogs, cogs + over);
}

#[test]
fn a_careful_farmer_still_clears_every_floor_alone() {
    let floors: Vec<_> = (0..9)
        .map(|f| std::thread::spawn(move || (f, delve("", f, 1, false))))
        .collect();
    for floor in floors {
        let (f, (cleared, secs, _, fell)) = floor.join().unwrap();
        assert!(
            cleared && fell == 0,
            "floor {f} after {secs} seconds, out {fell} times"
        );
    }
}

#[test]
fn with_a_crew_along_even_a_careless_farmer_gets_there() {
    let alone = std::thread::spawn(|| delve("", 2, 1, true));
    let along = delve(GOOD, 2, 1, true);
    assert!(along.0 && along.3 == 0, "{along:?}");
    assert!(!alone.join().unwrap().0);
}

/// Any mix at all, on any floor: it ends, and nothing is ever wrong on the way.
#[test]
fn whatever_goes_in_comes_out() {
    let threads: Vec<_> = (0..4u32)
        .map(|t| {
            std::thread::spawn(move || {
                for n in 0..4u32 {
                    let mut s = t * 131 + n * 977 + 5;
                    let mut roll = |of: &str| {
                        s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                        of.as_bytes()[(s >> 16) as usize % of.len()] as char
                    };
                    let size = 1 + (t + n) % 4;
                    let words: Vec<String> = (0..size)
                        .map(|_| {
                            ["tib", "lwsb", "wgdho", "fmb"]
                                .map(&mut roll)
                                .iter()
                                .collect()
                        })
                        .collect();
                    let words = words.join(" ");
                    let mut world = with(&words, (t * 4 + n) % 6, 1);
                    let who = world.robots.len();
                    assert!(world.rings(&mut Vec::new()));
                    until_home(&mut world, 5 * MINUTE);
                    assert_eq!(world.robots.len(), who, "{words}");
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
}

/// Put away at any moment of a trip, a farm is taken up as it was, and the crew sets off again.
#[test]
fn a_save_at_any_moment_of_a_trip_is_whole() {
    for (start, steps) in [("bell_deep", 5000), ("fetch", 5200)] {
        let mut world = at(start);
        assert!(world.rings(&mut Vec::new()));
        let mut went = 0;
        for n in 0..steps {
            step(&mut world, Input::NONE, &mut Vec::new());
            if n % 71 != 0 {
                continue;
            }
            let save = world.save().unwrap();
            let next = World::load(1, Tuning::default(), &save).unwrap();
            next.check_invariants().unwrap();
            assert_eq!(next.save().unwrap(), save, "{start} at {n}");
            assert_eq!(next.robots.len(), world.robots.len());
            // ore in their arms counts as brought home
            let below: u32 = world.ore_below().iter().sum();
            let of = |w: &World| w.mine.ore.iter().sum::<u32>();
            assert_eq!(of(&next), of(&world) + below);
            went += u32::from(next.robots.iter().any(|r| r.trip.is_some()));
        }
        assert!(went > 3, "{start}: {went}");
    }
}

type Fields = std::collections::BTreeMap<String, Save>;

#[test]
fn a_save_from_before_the_crew_still_loads() {
    for start in ["mouth", "works", "works2", "crew", "moss_crew"] {
        let world = at(start);
        let mut old: Fields = world.save().unwrap().read().unwrap();
        assert!(old.remove("crew").is_some());
        let mut mine: Fields = old["mine"].read().unwrap();
        assert!(mine.remove("deep").is_some());
        old.insert("mine".into(), Save::of(&mine));
        let mut robots: Vec<Fields> = old["robots"].read().unwrap();
        for r in &mut robots {
            assert!(r.remove("ways").is_some());
        }
        old.insert("robots".into(), Save::of(&robots));
        let mut next = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
        next.check_invariants().unwrap();
        assert_eq!(next.mine, world.mine, "{start}");
        assert_eq!(next.crew.trips, 0);
        // and a crew can be sent from there
        if next.crew().next().is_some() {
            assert!(next.rings(&mut Vec::new()), "{start}");
            hold(&mut next, Input::NONE, 600);
        }
    }
}

#[test]
fn the_rocket_leaves_nobody_behind() {
    for after in [100, 900, 1700] {
        let mut world = with(GOOD, 1, 1);
        let n = world.crew().count();
        world.rings(&mut Vec::new());
        hold(&mut world, Input::NONE, after);
        let full = [world.goal(); 2];
        world.by_hand += full.iter().sum::<u32>() - world.cargo.sum();
        world.cargo = Crops::pair(world.planet, full);
        world.farmer.pos = DOOR + vec2(0.0, 20.0);
        let mut events = Vec::new();
        for k in 0..MINUTE {
            let input = Input {
                a: k % 8 == 0,
                ..Input::NONE
            };
            step(&mut world, input, &mut events);
            if world.planet != 0 && world.scene == Scene::Farm {
                break;
            }
        }
        assert_eq!(world.planet, 1, "it never left: {:?}", world.scene);
        assert_eq!((world.crew().count(), world.hands().count()), (n, 0));
        assert!(world.crew.out.is_none());
    }
}

/// The page takes any buttons at all, and what it shows is always whole.
#[test]
fn the_page_takes_any_buttons() {
    for start in ["bell_page", "fetch", "bell_deep"] {
        let mut world = at(start);
        let mut s = 7u32;
        let mut sent = 0;
        for n in 0..4000 {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let r = s >> 16;
            let mut input = Input::NONE;
            if world.scene == Scene::Farm {
                // back to the bell
                world.farmer.pos = world.bell_front().unwrap();
                input.a = n % 8 == 0;
            } else if n % 3 == 0 {
                match r % 9 {
                    0 | 1 => input.up = true,
                    2 | 3 => input.down = true,
                    4 | 5 => input.right = true,
                    6 => input.left = true,
                    _ => input.a = true,
                }
            }
            if r.is_multiple_of(97) {
                input = Input {
                    mouse_left: true,
                    pointer: Some(((r % 1280) as i32, (r % 720) as i32)),
                    ..Input::NONE
                };
            }
            let mut events = Vec::new();
            step(&mut world, input, &mut events);
            sent += events
                .iter()
                .filter(|e| matches!(e, Event::CrewSent { .. }))
                .count();
            let mut who: Vec<u32> = world.crew.who.iter().flatten().copied().collect();
            who.sort_unstable();
            who.dedup();
            assert_eq!(
                who.len(),
                world.crew.who.iter().flatten().count(),
                "twice on it"
            );
            if n % 40 == 0 {
                world.draw(&mut DrawList::default());
            }
        }
        assert!(sent > 0, "{start}: nobody was ever sent");
    }
}

/// What goes on in a floor by the bot's hands, a line for every half second.
#[test]
#[ignore = "prints a log"]
fn trace() {
    let start = std::env::var("START").unwrap();
    let mut world = at(&start);
    let mut bot = Bot::new();
    bot.leaves = false;
    let mut events = Vec::new();
    for n in 0..60 * 90 {
        let input = bot.input(&world);
        step(&mut world, input, &mut events);
        let Some(den) = &world.den else { break };
        if n % 30 == 0 {
            let foe = den
                .foe
                .as_ref()
                .map(|f| (f.act, f.left, f.pos.x as i32, f.pos.y as i32, f.held));
            let pests: Vec<_> = den
                .pests
                .iter()
                .map(|p| {
                    format!(
                        "{:?} {:?} {},{} h{:.0}",
                        p.kind, p.act, p.pos.x as i32, p.pos.y as i32, p.high
                    )
                })
                .collect();
            let told: Vec<_> = events
                .drain(..)
                .filter(|e| {
                    matches!(
                        e,
                        Event::Hurt { .. }
                            | Event::Rammed { .. }
                            | Event::Burst { .. }
                            | Event::Tossed { .. }
                            | Event::Swatted { .. }
                            | Event::Lashed { .. }
                            | Event::Flopped { .. }
                            | Event::Cleared
                    )
                })
                .map(|e| format!("{e:?}").split(' ').next().unwrap().to_string())
                .collect();
            println!(
                "{:5.1} at {},{} h{} job {:?} cart {:?} foe {foe:?} {pests:?} {told:?}",
                n as f32 / 60.0,
                den.pos.x as i32,
                den.pos.y as i32,
                den.hearts,
                world.job(),
                world.cart().map(|c| (c.0.x as i32, c.0.y as i32))
            );
        }
    }
}
