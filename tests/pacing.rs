//! The pace of the whole game: six players made of code (`tests/common/whole.rs`) go from the
//! first field on Pebble to the planet that is all theirs, by the buttons alone.
//!
//! `cargo test --test pacing the_whole_game -- --ignored --nocapture` prints how long each stage
//! takes each of them, when anything new comes, and what their time went into, and writes the
//! same to `out/pacing/NAME-SEED.json`. `WHO=straight,slow` picks some of them, `SEED=2` another
//! game, and `SEEDS=5` plays five with each and prints their middles. `ASK=both` or
//! `ASK=either` says how planets open, `PRICES=35,55,75,95` what they cost, `CROPS=10` how many crops
//! bring a cog, and `LUMP=30` has a filled rocket bring cogs at once.

mod common;
use common::whole::*;
use engine::prelude::*;
use space_farmer::*;
use std::collections::{BTreeMap, BTreeSet};

/// One player's game.
struct Told {
    name: &'static str,
    world: World,
    /// Minutes at which something came for the first time.
    firsts: Vec<(f32, String)>,
    /// The stages, each with the minute it began.
    stages: Vec<(f32, String)>,
    /// Steps each thing took, for each stage.
    spent: Vec<BTreeMap<Spent, u32>>,
    /// The longest time nothing moved toward the end, and when it began.
    stuck: (f32, f32),
    /// Minutes from the start to the planet of their own, if they got there.
    end: Option<f32>,
    /// How often they flew.
    flights: u32,
    /// The planets as they opened: the minute, which, and what was paid.
    opened: Vec<(f32, u32, u32)>,
    /// All cogs that ever came in, and those that crops in the rocket and the stall brought.
    earned: u32,
    crops: u32,
    sold: u32,
}

/// What is new to a player in an event, if anything is.
fn new_in(event: &Event) -> Option<String> {
    Some(match event {
        Event::Woke { kind } => format!("robot: {kind:?}"),
        Event::BigCan => "big can".into(),
        Event::BigBasket => "big basket".into(),
        Event::Learned => "the word then".into(),
        Event::LabOpened => "biology table".into(),
        Event::ForgeOpened => "robot bench".into(),
        Event::ChipsCame => "chips".into(),
        Event::FirstBox => "decorations".into(),
        Event::MailOut => "mail and town".into(),
        Event::Wrench => "wrench, cave".into(),
        Event::Round => "long row plowed".into(),
        Event::NewField { .. } => "first field of their own".into(),
        Event::PupCame { n } => format!("rocket pup {n}"),
        Event::BeanCame => "skybean".into(),
        Event::BeanGrew { n } => format!("skybean growth {n}"),
        Event::FlowerOpened => "flower".into(),
        Event::Cleared => "cave cleared".into(),
        Event::FirstMetal => "metal".into(),
        Event::MillUp => "windmill".into(),
        Event::Built { .. } => "robot of parts".into(),
        Event::Spliced { .. } => "first quirk".into(),
        Event::AllPiped => "all rows piped".into(),
        _ => return None,
    })
}

/// A game from the title on.
fn play(style: Style, seed: u64, minutes: u32) -> Told {
    let start = "title".into();
    let var = |name: &str| std::env::var(name).ok();
    let mut tuning = Tuning {
        start,
        ..Tuning::default()
    };
    if let Some(ask) = var("ASK") {
        tuning.planets_ask = if ask == "both" {
            PlanetsAsk::RocketAndCogs
        } else {
            PlanetsAsk::RocketOrCogs
        };
    }
    if let Some(crops) = var("CROPS") {
        tuning.crops_a_cog = crops.parse().unwrap();
    }
    if let Some(prices) = var("PRICES") {
        for (price, n) in tuning.planet_prices.iter_mut().zip(prices.split(',')) {
            *price = n.parse().unwrap();
        }
    }
    play_on(World::new(seed, tuning), style, minutes)
}

/// A game goes on until they stand on the planet that is all theirs, or that many minutes are up.
/// With `TRACE` set it says every minute how things stand.
fn play_on(mut w: World, style: Style, minutes: u32) -> Told {
    let mut who = Player::new(style.clone());
    let mut told = Told {
        name: style.name,
        world: w.clone(),
        firsts: Vec::new(),
        stages: vec![(0.0, "Pebble".into())],
        spent: vec![BTreeMap::new()],
        stuck: (0.0, 0.0),
        end: None,
        flights: 0,
        opened: Vec::new(),
        earned: 0,
        crops: 0,
        sold: 0,
    };
    let mut seen = BTreeSet::new();
    let mut lessons = BTreeSet::new();
    let mut events = Vec::new();
    let (mut mark, mut since) = (0, 0);
    let mut stage = "Pebble".to_string();
    let trace = std::env::var("TRACE").is_ok();
    for step in 1..=minutes * 3600 {
        let now = step as f32 / 3600.0;
        let (was, had) = (w.planet, w.town.cogs);
        let input = who.input(&w);
        events.clear();
        w.step(&input, &mut events);
        if let Ok(lump) = std::env::var("LUMP")
            && events.contains(&Event::Ended)
        {
            w.town.cogs += lump.parse::<u32>().unwrap();
        }
        for event in &events {
            if let Event::PlanetOpened { planet, cogs } = *event {
                told.opened.push((now, planet, cogs));
            }
        }
        let came = w.town.cogs.saturating_sub(had);
        told.earned += came;
        for event in &events {
            match event {
                Event::CropsPaid { cogs } => told.crops += cogs,
                Event::Traded { .. } => told.sold += came,
                _ => {}
            }
        }
        if step % 300 == 0 {
            w.check_invariants().unwrap();
        }
        *(told.spent.last_mut().unwrap().entry(who.spent)).or_default() += 1;
        for name in events.iter().filter_map(new_in) {
            if seen.insert(name.clone()) {
                told.firsts.push((now, name));
            }
        }
        if let Some(line) = w.lessons.now(LESSONS)
            && lessons.insert(line.lesson.name)
        {
            told.firsts
                .push((now, format!("lesson: {}", line.lesson.name)));
        }
        told.flights += u32::from(w.planet != was);
        // the stages: each planet until its rocket is full, then the bean growth by growth
        let at = if w.bean.planted && !w.in_flower() {
            format!("skybean {}", w.bean.grown + 1)
        } else if w.in_flower() {
            "flower".into()
        } else if w.has_flown() || !who.style.fills && w.flown != 0 {
            stage.clone()
        } else {
            planet_name(w.planet).into()
        };
        if at != stage {
            stage = at;
            told.stages.push((now, stage.clone()));
            told.spent.push(BTreeMap::new());
        }
        // anything toward the end: crops in a rocket that wants them, planets, the bean
        let filled: u32 = (0..WILD as u32)
            .map(|p| {
                let cargo = if p == w.planet {
                    w.cargo
                } else {
                    w.left(p).map_or(Crops::NONE, |l| l.cargo)
                };
                let goal = w.goal_of(p);
                cargo.of(p).iter().map(|&n| n.min(goal)).sum::<u32>()
            })
            .sum();
        let bean: u32 = w.bean.given.iter().sum::<u32>() + w.bean.grown * 1000;
        let far = filled + bean * 10 + w.away.len() as u32 * 1000 + w.flown.count_ones() * 1000;
        if far > mark {
            mark = far;
            since = step;
        }
        let stands = (step - since) as f32 / 3600.0;
        if stands > told.stuck.0 {
            told.stuck = (stands, since as f32 / 3600.0);
        }
        if trace && step % 3600 == 0 {
            println!(
                "{:8} {:3} min {} {:?} cargo {:?} store {:?} robots {} away {:?} cogs {} own {} {:?} {:?} goal at {:?} bean {:?} pups {:?}",
                style.name,
                step / 3600,
                planet_name(w.planet),
                w.scene,
                w.cargo.of(w.planet),
                w.store,
                w.robots.len(),
                w.away
                    .iter()
                    .map(|l| (l.planet, l.robots.len()))
                    .collect::<Vec<_>>(),
                w.town.cogs,
                w.own_tiles().0,
                who.spent,
                w.chore(),
                (w.farmer.pos.x / T, w.farmer.pos.y / T),
                (w.bean.grown, w.bean_lacks()),
                (0..w.pups.len()).map(|i| w.pup_does(i)).collect::<Vec<_>>(),
            );
            if let Some(den) = &w.den {
                println!(
                    "  in the cave, floor {} at {:?}, {} hearts, {} about, the foe {:?}, {:?}, clear {:?}",
                    den.floor,
                    (den.pos.x / T, den.pos.y / T),
                    den.hearts,
                    den.pests.len(),
                    den.foe
                        .as_ref()
                        .map(|f| (f.who, f.act, f.left, f.pos.x / T, f.pos.y / T)),
                    w.job(),
                    (0..floors(w.planet))
                        .map(|f| w.mine.clear(f))
                        .collect::<Vec<_>>(),
                );
            }
        }
        if stands > 25.0 {
            println!("{} is stuck since minute {:.1}", style.name, told.stuck.1);
            break;
        }
        if w.planet == YOURS && w.landing == 0 {
            told.end = Some(now);
            break;
        }
    }
    told.world = w;
    told
}

fn write(told: &Told) -> String {
    let list = |all: &[(f32, String)]| {
        let each: Vec<String> = (all.iter())
            .map(|(at, what)| format!("[{at:.2},\"{what}\"]"))
            .collect();
        format!("[{}]", each.join(","))
    };
    let spent: Vec<String> = (told.spent.iter())
        .map(|of| {
            let each: Vec<String> = (of.iter())
                .map(|(k, n)| format!("\"{k:?}\":{:.2}", *n as f32 / 3600.0))
                .collect();
            format!("{{{}}}", each.join(","))
        })
        .collect();
    format!(
        "{{\"name\":\"{}\",\"end\":{},\"stuck\":[{:.2},{:.2}],\"flights\":{},\"stages\":{},\"firsts\":{},\"spent\":[{}]}}\n",
        told.name,
        told.end.map_or("null".into(), |n| format!("{n:.2}")),
        told.stuck.0,
        told.stuck.1,
        told.flights,
        list(&told.stages),
        list(&told.firsts),
        spent.join(",")
    )
}

fn print(told: &Told) {
    println!(
        "\n== {}: {} min, {} flights, nothing moved for {:.1} min from {:.1}",
        told.name,
        told.end
            .map_or("never there in".into(), |n| format!("{n:.1}")),
        told.flights,
        told.stuck.0,
        told.stuck.1
    );
    let w = &told.world;
    println!(
        "   {} favors, {} robots built, {} mills, flown {:b}, {} cogs earned, {} left",
        Ask::ALL
            .iter()
            .filter(|&&a| w.town.told(a).stage == Stage::Done)
            .count(),
        w.forge.built,
        w.forge.mills,
        w.flown,
        told.earned,
        w.town.cogs
    );
    for (i, (at, name)) in told.stages.iter().enumerate() {
        let until = (told.stages.get(i + 1).map(|s| s.0))
            .or(told.end)
            .unwrap_or(*at);
        let spent: Vec<String> = (told.spent[i].iter())
            .filter(|(_, n)| **n > 360)
            .map(|(k, n)| format!("{k:?} {:.1}", *n as f32 / 3600.0))
            .collect();
        println!(
            "   {at:6.1} {name:12} {:5.1} min  {}",
            until - at,
            spent.join(", ")
        );
    }
    println!("   opened: {}", opened(told));
    let mut last = 0.0;
    let firsts: Vec<String> = (told.firsts.iter())
        .map(|(at, what)| {
            let gap = at - last;
            last = *at;
            format!(
                "{at:.1}{} {what}",
                if gap > 4.0 {
                    format!(" (+{gap:.1})")
                } else {
                    String::new()
                }
            )
        })
        .collect();
    println!("   new: {}", firsts.join(" | "));
}

/// The planets in the order they opened, each with its minute and what it cost.
fn opened(told: &Told) -> String {
    let each: Vec<String> = (told.opened.iter())
        .map(|(at, planet, cogs)| {
            let paid = if *cogs > 0 {
                format!(" for {cogs}")
            } else {
                String::new()
            };
            format!("{} {at:.1}{paid}", planet_name(*planet))
        })
        .collect();
    each.join(", ")
}

/// The tables. `SEEDS=5` plays so many games with each, and the last lines are their middles.
#[test]
#[ignore = "prints"]
fn the_whole_game() {
    let var = |name: &str| std::env::var(name).ok();
    let who = var("WHO").unwrap_or_default();
    let first: u64 = var("SEED").map_or(1, |s| s.parse().unwrap());
    let seeds: u64 = var("SEEDS").map_or(1, |s| s.parse().unwrap());
    let dir = var("OUT").unwrap_or("out/pacing".into());
    std::fs::create_dir_all(&dir).unwrap();
    let games: Vec<(Style, u64)> = (Style::all().into_iter())
        .filter(|s| who.is_empty() || who.split(',').any(|n| n == s.name))
        .flat_map(|s| (first..first + seeds).map(move |seed| (s.clone(), seed)))
        .collect();
    // as many at once as there are cores
    let next = std::sync::atomic::AtomicUsize::new(0);
    let told = std::sync::Mutex::new(Vec::new());
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((style, seed)) = games.get(i) else {
                        return;
                    };
                    let one = play(style.clone(), *seed, 360);
                    told.lock().unwrap().push((i, *seed, one));
                }
            });
        }
    });
    let mut told = told.into_inner().unwrap();
    told.sort_by_key(|t| t.0);
    for (_, seed, one) in &told {
        if seeds == 1 {
            print(one);
        }
        std::fs::write(format!("{dir}/{}-{seed}.json", one.name), write(one)).unwrap();
    }
    for style in Style::all() {
        let of: Vec<&Told> = told
            .iter()
            .map(|t| &t.2)
            .filter(|t| t.name == style.name)
            .collect();
        if !of.is_empty() {
            println!("{}", middles(&of));
            let mid = |n: fn(&Told) -> u32| middle(of.iter().map(|t| n(t) as f32).collect());
            println!(
                "          opened: {} | {} cogs earned, {} by crops, {} at the stall, {} robots, {} mills",
                opened(of[0]),
                mid(|t| t.earned),
                mid(|t| t.crops),
                mid(|t| t.sold),
                mid(|t| t.world.forge.built),
                mid(|t| t.world.forge.mills)
            );
        }
    }
}

/// The middle one of some numbers.
fn middle(mut all: Vec<f32>) -> f32 {
    all.sort_by(f32::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(f32::NAN)
}

/// How long each stage takes in the middle one of several games, and the shortest and longest.
fn middles(of: &[&Told]) -> String {
    let mut names: Vec<&str> = Vec::new();
    for (_, name) in of.iter().flat_map(|t| &t.stages) {
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }
    let ends: Vec<f32> = of.iter().map(|t| t.end.unwrap_or(f32::INFINITY)).collect();
    let mut out = format!(
        "{:9} {:6.1} min ({:.1} to {:.1})",
        of[0].name,
        middle(ends.clone()),
        ends.iter().copied().fold(f32::INFINITY, f32::min),
        ends.iter().copied().fold(0.0, f32::max),
    );
    for name in names {
        let long: Vec<f32> = (of.iter())
            .map(|t| {
                let i = t.stages.iter().position(|s| s.1 == name);
                i.map_or(0.0, |i| {
                    let until = t.stages.get(i + 1).map(|s| s.0).or(t.end);
                    until.unwrap_or(t.stages[i].0) - t.stages[i].0
                })
            })
            .collect();
        out += &format!("  {name} {:.1}", middle(long));
    }
    out + &format!(
        "  | stands {:.1}",
        middle(of.iter().map(|t| t.stuck.0).collect())
    )
}

/// New things that turn up within a few minutes of each other, at the most, before a minute.
fn most_at_once(told: &Told, minutes: f32, until: f32) -> usize {
    let new: Vec<f32> = (told.firsts.iter())
        .filter(|(at, what)| *at < until && !what.starts_with("lesson"))
        .map(|f| f.0)
        .collect();
    (new.iter())
        .map(|&a| new.iter().filter(|&&b| b >= a && b < a + minutes).count())
        .max()
        .unwrap_or(0)
}

/// Who does what the game asks gets from the first field to the last planet, at a pace.
#[test]
fn the_whole_game_keeps_its_pace() {
    let told = play(Style::straight(), 1, 240);
    let end = told.end.expect("they get there");
    assert!((55.0..100.0).contains(&end), "{end} minutes");
    assert!(told.stuck.0 < 8.0, "nothing moved for {:?}", told.stuck);
    // each planet is a chapter, and no longer than the others by much
    let long = |i: usize| told.stages[i + 1].0 - told.stages[i].0;
    let names: Vec<&str> = told.stages.iter().map(|s| s.1.as_str()).collect();
    let planets = ["Pebble", "Cushion", "Roundabout", "Biscuit", "Nightcap"];
    assert_eq!(names[..5], planets);
    for (i, name) in planets.iter().enumerate() {
        assert!((5.0..16.0).contains(&long(i)), "{name}: {}", long(i));
    }
    // the first does not teach it all, and each of the next has something to give
    assert!(most_at_once(&told, 3.0, told.stages[1].0) <= 6);
    let at = |what: &str| told.firsts.iter().find(|f| f.1 == what).map(|f| f.0);
    let on = |what: &str| told.stages.iter().rposition(|s| Some(s.0) <= at(what));
    assert_eq!(on("big can"), Some(0));
    assert_eq!(on("robot bench"), Some(1));
    assert_eq!(on("the word then"), Some(1));
    assert_eq!(on("biology table"), Some(2));
    assert_eq!(on("chips"), Some(3));
    assert_eq!(on("big basket"), Some(4));
    // the skybean is the one long job, and its last growth the longest
    let bean = told.stages.iter().position(|s| s.1 == "skybean 1").unwrap();
    let flower = told.stages.iter().position(|s| s.1 == "flower").unwrap();
    let took = told.stages[flower].0 - told.stages[bean].0;
    assert!((15.0..35.0).contains(&took), "{took}");
}

/// Whoever saves up and goes out of turn gets there too, and neither much sooner nor much later.
#[test]
fn whoever_skips_ahead_gets_there_too() {
    let told = play(Style::skipper(), 1, 240);
    let end = told.end.expect("they get there");
    assert!((65.0..105.0).contains(&end), "{end} minutes");
    // the farthest planet before the one that was next, and paid for
    let paid = |p: u32| told.opened.iter().position(|o| o.1 == p && o.2 > 0);
    let at = |p: u32| told.opened.iter().position(|o| o.1 == p);
    assert!(
        paid(DARK).is_some() && paid(DARK) < at(DRY),
        "{}",
        opened(&told)
    );
    assert_eq!(told.opened.len(), WILD - 1);
}

/// Saves of the game as it was before the pace was tuned, by the same player: in the middle of
/// Pebble, with its rocket full, in the middle of Roundabout, with the fourth growth half fed,
/// and with the fifth full and waiting for its hoop.
const PACED: [(&str, &str); 5] = [
    ("pebble", include_str!("saves/paced_pebble.json")),
    ("full", include_str!("saves/paced_full.json")),
    ("main", include_str!("saves/paced_main.json")),
    ("bean", include_str!("saves/paced_bean.json")),
    ("hoop", include_str!("saves/paced_hoop.json")),
];

/// Nothing in them is lost, no box shuts again, a growth under way wants what it wanted, and each
/// of them goes on to the last planet.
#[test]
fn saves_from_before_the_tuning_open_and_go_on() {
    for (name, text) in PACED {
        let save: Save = serde_json::from_str(text).unwrap();
        let old: serde_json::Value = serde_json::from_str(text).unwrap();
        let world = World::load(1, Tuning::default(), &save).unwrap();
        world.check_invariants().unwrap();
        let there = |what: &str| old[what].as_bool().unwrap();
        assert_eq!(serde_json::json!(world.cargo.0), old["cargo"], "{name}");
        assert_eq!(serde_json::json!(world.store), old["store"], "{name}");
        assert_eq!(world.robots.len(), old["robots"].as_array().unwrap().len());
        assert_eq!(world.knows_then, there("knows_then"), "{name}");
        assert_eq!(serde_json::json!(world.lab.open), old["lab"]["open"]);
        assert_eq!(serde_json::json!(world.forge.open), old["forge"]["open"]);
        let farmer = &old["farmer"];
        assert_eq!(serde_json::json!(world.farmer.big_can), farmer["big_can"]);
        let basket = world.farmer.big_basket;
        assert_eq!(serde_json::json!(basket), farmer["big_basket"]);
        assert_eq!(world.full(), name == "full", "{name}");
        assert_eq!(world.wants_a_hoop(), name == "hoop", "{name}");
        if name == "bean" {
            // the fourth growth as it was then, though it asks for more in a new game
            assert_eq!(world.bean.grown, 3);
            let wants = [40, 40, 40, 40, 40, 40, 40, 40, 60, 60];
            assert_eq!(world.bean_wants(), wants);
            assert_eq!(serde_json::json!(world.bean.given), old["bean"]["given"]);
        }
        // and a save made now says the same again
        let back = World::load(1, Tuning::default(), &world.save().unwrap()).unwrap();
        assert_eq!(back.bean, world.bean, "{name}");
        assert_eq!(back.save().unwrap(), world.save().unwrap(), "{name}");
        let told = play_on(world, Style::straight(), 150);
        assert!(told.end.is_some(), "{name} never gets there");
    }
}
