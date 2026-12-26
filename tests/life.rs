//! The days of the town: who goes where, what they say and remember, presents and letters, and
//! that none of it can be missed or lost.

mod common;
use common::*;
use engine::prelude::*;
use space_farmer::*;
use std::fmt::Write;

fn at(start: &str) -> World {
    World::new(
        1,
        Tuning {
            start: start.into(),
            ..Tuning::default()
        },
    )
}

/// Everything a player hears, reads and sees announced over some days, written down.
/// What a player with an eye for it does of a morning: buys a pack, and sets out what is in the
/// box, wherever it fits near the rocket.
fn put_out(world: &mut World, events: &mut Vec<Event>) {
    if !world.decor.begun {
        return;
    }
    let day = world.town.life.day as usize;
    for k in 0..12 {
        let piece = Piece::ALL[(day * 17 + k * 5) % Piece::ALL.len()];
        if world.town.cogs > 25 && world.can_buy(piece) && !piece.card().joins {
            world.buy_pack(piece, events);
            break;
        }
    }
    let wrap = world.tuning.wrap;
    for piece in Piece::ALL {
        for k in 0..400 {
            if world.decor.stored(piece) == 0 {
                break;
            }
            let (ring, turn) = ((k / 16) as f32, (k % 16) as f32);
            let way = turn * std::f32::consts::TAU / 16.0;
            let off = vec2(trig::cos(way), trig::sin(way)) * (ring * 40.0);
            let cell = cell_for(wrap, piece, 0, HOME + vec2(260.0, 220.0) + off);
            let _ = world.put(piece, 0, 0, cell, events);
        }
    }
}

fn diary(world: &mut World, bot: &mut Bot, days: u32) -> String {
    let mut out = String::new();
    let mut events = Vec::new();
    let (mut said, mut heard) = (String::new(), String::new());
    let until = world.town.life.day + days;
    let mut steps = 0u32;
    while world.town.life.day < until {
        let mut input = bot.input(world);
        // as far as the rocket goes: back to the farm
        input.b |= world.scene == Scene::End && world.planet > 0 && steps.is_multiple_of(4);
        world.step(&input, &mut events);
        steps += 1;
        assert!(
            steps < days * 60 * 500,
            "the days do not go by: {:?} at {:?}",
            world.scene,
            world.farmer.pos
        );
        let clock = format!("{:>5.1}m", steps as f32 / 3600.0);
        for event in events.drain(..) {
            match event {
                Event::NewDay { day } => {
                    let mut put = Vec::new();
                    put_out(world, &mut put);
                    world.notice(&put);
                    let day = Weekday::of(day).name();
                    writeln!(out, "\n===== {day} {clock} =====").unwrap();
                }
                Event::Evening { .. }
                | Event::Joined { .. }
                | Event::Kept { .. }
                | Event::Gave { .. }
                | Event::Closer { .. }
                | Event::Post { .. }
                | Event::LentAHand { .. }
                | Event::StarFell { .. }
                | Event::AskTaken { .. }
                | Event::AskDone { .. }
                | Event::Landed
                | Event::Full
                | Event::Unveiled => writeln!(out, "{clock} * {event:?}").unwrap(),
                Event::LetterRead { .. } => {
                    let name = &world.letter.as_ref().unwrap().name;
                    writeln!(out, "{clock} # letter {name}").unwrap();
                }
                _ => {}
            }
        }
        if let Some(talk) = &world.talk {
            let words = talk.words(world.planet);
            if words != said {
                writeln!(out, "{clock} {}: {words}", talk.who.name()).unwrap();
                said = words;
            }
        }
        if let Some(now) = &world.town.hearing {
            let (who, words) = now.now();
            if words != heard {
                writeln!(out, "{clock}     ({}) {words}", who.name()).unwrap();
                heard = words.to_string();
            }
        }
    }
    out
}

fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step(&input, &mut events);
        world.check_invariants().unwrap();
    }
    events
}

fn days(world: &mut World, n: f32) -> Vec<Event> {
    let steps = (world.tuning.day * 60.0 * n) as u32;
    hold(world, Input::NONE, steps)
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

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

/// On to a part of a day, a moment into it.
fn go_to(world: &mut World, day: u32, part: Part) {
    world.town.life.day = day;
    world.town.life.time = part.begins() * world.tuning.day + 0.1;
}

fn stand_before(world: &mut World, at: Vec2) {
    world.farmer.pos = world.tuning.wrap.norm(at);
    world.farmer.busy = 0.0;
    world.farmer.facing = Facing::Down;
}

/// Beside somebody, and the talk is open.
fn greet(world: &mut World, who: Who) -> Vec<Event> {
    let v = world.town.find_mut(who).unwrap();
    v.place = Where::Out;
    let at = v.pos + vec2(-30.0, 8.0);
    stand_before(world, at);
    world.farmer.facing = Facing::Right;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Talk(who)));
    let events = hold(world, A, 1);
    assert_eq!(world.scene, Scene::Talk);
    events
}

/// To the end of a talk with A, never giving anything.
fn hear_out(world: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..400 {
        if world.scene != Scene::Talk {
            return events;
        }
        events.extend(hold(world, Input::NONE, 9));
        events.extend(hold(world, A, 1));
    }
    panic!("the talk never ends");
}

/// Far from everybody, on a farm that needs nothing.
fn alone(start: &str) -> World {
    let mut world = at(start);
    world.town.told[Ask::MailRound as usize].stage = Stage::Done;
    world.farmer.pos = vec2(9.0 * T, 6.0 * T);
    world
}

#[test]
fn every_start_of_the_days_steps_and_draws() {
    for start in [
        "bunday",
        "tunesday",
        "weldsday",
        "thirstday",
        "fryday",
        "starday",
        "snoozeday",
        "moss_tunesday",
        "moss_fryday",
        "visit",
        "letter",
        "friends",
        "almanac",
        "giving",
        "closer",
        "secret",
    ] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 90);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
    }
}

/// Over a week each of them is in a good many places, comes together with the others of an
/// evening, and goes home at night.
#[test]
fn a_week_has_a_rhythm() {
    for start in ["robots", "meadow"] {
        let mut world = alone(start);
        let mut seen: Vec<Vec<Spot>> = vec![Vec::new(); 5];
        let day = world.tuning.day;
        for step in 0..(day * 60.0 * 7.0) as u32 {
            world.step(&Input::NONE, &mut Vec::new());
            if step % 30 != 0 {
                continue;
            }
            for v in world.about().filter(|v| v.is_still()) {
                if !seen[v.who as usize].contains(&v.spot) {
                    seen[v.who as usize].push(v.spot);
                }
            }
            let part = world.part();
            let into = world.town.life.time - part.begins() * day;
            let gathers = world.weekday().gathers(part);
            if gathers && part == Part::Evening && into > 34.0 {
                let here = world.about().filter(|v| v.is_at(Spot::Evening)).count();
                assert_eq!(here, 5, "{:?} on {start}", world.weekday());
                assert!(world.kept_seat().is_some());
            }
            if part == Part::Night && !gathers && into > 36.0 {
                let up: Vec<Who> = world.about().map(|v| v.who).collect();
                assert!(
                    up.is_empty(),
                    "{up:?} are up on {:?} on {start}",
                    world.weekday()
                );
            }
        }
        for who in Who::ALL {
            let seen = &seen[who as usize];
            let least = if start == "robots" { 6 } else { 3 };
            assert!(
                seen.len() >= least,
                "{who:?} was only at {seen:?} on {start}"
            );
        }
    }
}

/// Whoever knows the farmer drops by the farm, and whoever does not stays away.
#[test]
fn neighbors_drop_by_the_farm() {
    let visits = |level: u32| {
        let mut world = alone("robots");
        for bond in &mut world.town.life.bonds {
            bond.level = level;
        }
        let mut came = vec![0; 5];
        for step in 0..(world.tuning.day * 60.0 * 5.0) as u32 {
            world.step(&Input::NONE, &mut Vec::new());
            if step % 60 == 0 {
                for v in world
                    .about()
                    .filter(|v| v.is_still() && v.spot.on_farm() && v.spot != Spot::Mailbox)
                {
                    came[v.who as usize] += 1;
                }
            }
        }
        came
    };
    assert_eq!(visits(0), [0; 5]);
    let came = visits(1);
    assert!(came.iter().all(|&n| n > 10), "{came:?}");
}

/// The first talk of each day brings you closer, a step at a time, and staying away takes
/// nothing back.
#[test]
fn friendship_grows_and_never_falls() {
    let mut world = alone("robots");
    let mut levels = vec![0];
    for day in 1..30 {
        go_to(&mut world, day, Part::Noon);
        for _ in 0..3 {
            let events = greet(&mut world, Who::Gasket);
            for event in &events {
                if let Event::Closer { who, level } = event {
                    assert_eq!(*who, Who::Gasket);
                    levels.push(*level);
                }
            }
            hear_out(&mut world);
        }
    }
    assert_eq!(
        levels,
        [0, 1, 2, 3, 4],
        "{:?}",
        world.town.life.bond(Who::Gasket)
    );
    let before = world.town.life.bonds.clone();
    days(&mut world, 4.0);
    for (a, b) in before.iter().zip(&world.town.life.bonds) {
        assert!(b.points >= a.points && b.level >= a.level);
    }
}

/// Three talks in one day are worth one.
#[test]
fn a_day_counts_once() {
    let mut world = alone("robots");
    greet(&mut world, Who::Blip);
    hear_out(&mut world);
    let once = world.town.life.bond(Who::Blip).points;
    greet(&mut world, Who::Blip);
    hear_out(&mut world);
    assert_eq!(world.town.life.bond(Who::Blip).points, once);
}

#[test]
fn a_present_is_given_at_the_end_of_a_talk() {
    let mut world = alone("robots");
    world.town.life.pocket[Find::Button as usize] = 2;
    world.town.life.pocket[Find::Sock as usize] = 1;
    world.farmer.basket = [0, 0];
    greet(&mut world, Who::Gasket);
    for _ in 0..400 {
        if world.could_give() {
            break;
        }
        hold(&mut world, Input::NONE, 9);
        hold(&mut world, A, 1);
    }
    let points = world.town.life.bond(Who::Gasket).points;
    press(&mut world, B);
    hold(&mut world, Input::NONE, 10);
    press(&mut world, RIGHT);
    let events = press(&mut world, A);
    let (who, taste) = (Who::Gasket, Taste::Loves);
    assert!(events.contains(&Event::Gave { who, taste }), "{events:?}");
    hear_out(&mut world);
    let bond = world.town.life.bond(who);
    assert!(bond.points > points);
    assert_eq!(bond.last, Some(Thing::Find(Find::Sock)));
    assert_eq!(world.town.life.pocket[Find::Sock as usize], 0);
    assert_eq!(world.town.life.pocket[Find::Button as usize], 2);
    // one a day is enough, and tomorrow there is another
    assert!(!world.may_give(who));
    world.town.life.day += 1;
    assert!(world.may_give(who));
}

/// Letters wait in the box for as long as it takes, and what is in them is given once.
#[test]
fn letters_wait_and_can_be_read_again() {
    let mut world = alone("robots");
    // two mornings: written on one, brought on the next
    let events = days(&mut world, 3.0);
    assert!(events.iter().any(|e| matches!(e, Event::Post { .. })));
    let waiting = world.town.life.post.waiting.clone();
    assert!(!waiting.is_empty());
    days(&mut world, 1.0);
    assert!(world.town.life.post.waiting.starts_with(&waiting));
    for v in &mut world.town.folk {
        v.place = Where::Home;
    }
    stand_before(&mut world, MAILBOX + vec2(0.0, 20.0));
    assert_eq!(world.chore(), Ok(Chore::Mail));
    let cogs = world.town.cogs;
    for (i, name) in waiting.iter().enumerate() {
        press(&mut world, A);
        assert_eq!(world.scene, Scene::Letter, "letter {i}");
        assert_eq!(&world.letter.as_ref().unwrap().name, name);
        hold(&mut world, Input::NONE, 20);
    }
    let paid = world.town.cogs - cogs;
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
    world.town.life.post.waiting.clear();
    world.farmer.busy = 0.0;
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Letter);
    assert!(!world.letter.as_ref().unwrap().new);
    assert_eq!(world.town.cogs, cogs + paid);
}

/// There is a place kept for the farmer every evening, and joining in counts once.
#[test]
fn an_evening_is_joined_once() {
    for start in [
        "bunday",
        "tunesday",
        "weldsday",
        "thirstday",
        "fryday",
        "starday",
    ] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 30);
        let at = world.kept_seat().expect(start);
        stand_before(&mut world, at);
        assert_eq!(world.chore(), Ok(Chore::Join), "{start}");
        let points: Vec<u32> = world.town.life.bonds.iter().map(|b| b.points).collect();
        let events = press(&mut world, A);
        assert!(
            events.iter().any(|e| matches!(e, Event::Joined { .. })),
            "{start}"
        );
        for (bond, was) in world.town.life.bonds.iter().zip(points) {
            assert!(bond.points > was, "{start}");
        }
        assert_ne!(world.chore(), Ok(Chore::Join));
    }
}

/// What is found of a morning waits too, and does not pile up.
#[test]
fn finds_wait_and_do_not_pile_up() {
    let mut world = alone("robots");
    days(&mut world, 6.5);
    let lying = world.lying().to_vec();
    assert!((2..=7).contains(&lying.len()), "{lying:?}");
    let (find, at) = lying[0];
    stand_before(&mut world, at);
    let events = hold(&mut world, Input::NONE, 1);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Kept { find: f, .. } if *f == find))
    );
    assert_eq!(world.town.life.pocket[find as usize], 1);
}

#[test]
fn a_save_keeps_the_days_and_an_older_one_gets_them() {
    for start in ["visit", "tunesday", "moss_fryday"] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 500);
        let save = world.save().unwrap();
        let back = World::load(1, Tuning::default(), &save).unwrap();
        assert_eq!(back.town.life, world.town.life, "{start}");
        assert_eq!(back.save().unwrap(), save, "{start}");
    }
    // as it was written when the town had no days yet
    let world = at("visit");
    let mut old: std::collections::BTreeMap<String, Save> = world.save().unwrap().read().unwrap();
    let mut town: std::collections::BTreeMap<String, Save> = old["town"].read().unwrap();
    assert!(town.remove("life").is_some());
    old.insert("town".into(), Save::of(&town));
    let back = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
    assert_eq!(back.town.life.day, 0);
    assert_eq!(back.town.cogs, world.town.cogs);
    back.check_invariants().unwrap();
}

/// Somebody who talks to everybody every day for two weeks hears almost nothing twice.
#[test]
fn two_weeks_of_talk_do_not_repeat() {
    let mut world = at("farm");
    let mut bot = Bot::new();
    (bot.neighbor, bot.friendly, bot.flies_on) = (true, true, true);
    let out = diary(&mut world, &mut bot, 14);
    let asks: Vec<&str> = Ask::ALL.iter().map(|a| a.card().remind).collect();
    let lines: Vec<&str> = out
        .lines()
        .filter(|l| l.contains(": ") && !l.contains('*') && !l.contains("     ("))
        .map(|l| l.split_once(": ").unwrap().1)
        .filter(|l| !asks.contains(l))
        .collect();
    let mut all = lines.clone();
    all.sort_unstable();
    all.dedup();
    let again = lines.len() - all.len();
    assert!(lines.len() > 200, "only {} lines", lines.len());
    assert!(
        again * 100 < lines.len() * 12,
        "{again} of {} are repeats",
        lines.len()
    );
    // and they are fond of each other by then
    assert!(world.town.life.bonds.iter().all(|b| b.level >= 3));
    assert_eq!(world.town.life.secret, UNVEILED);
}

/// A player who does everything: run it to read what a week is like.
/// `cargo test --test life write_a_diary -- --ignored`, and it is in out/diary.txt.
#[test]
#[ignore]
fn write_a_diary() {
    let mut world = at("farm");
    let mut bot = Bot::new();
    (bot.neighbor, bot.friendly, bot.flies_on) = (true, true, true);
    let days = std::env::var("DAYS").map_or(14, |d| d.parse().unwrap());
    let mut out = diary(&mut world, &mut bot, days);
    let life = &world.town.life;
    for who in Who::ALL {
        let bond = life.bond(who);
        writeln!(
            out,
            "{}: {} points, level {}, {} presents",
            who.name(),
            bond.points,
            bond.level,
            bond.gifts
        )
        .unwrap();
    }
    writeln!(
        out,
        "heard {}, letters {}, evenings {}, secret {}, pieces {}",
        life.heard.len(),
        life.post.kept.len(),
        life.evenings,
        life.secret,
        world.decor.placed.len()
    )
    .unwrap();
    std::fs::create_dir_all("out").unwrap();
    std::fs::write("out/diary.txt", out).unwrap();
}

/// The buttons of a friendly player from START for STEPS, as a script for `cargo sim run`, in
/// out/day.txt: for clips.
#[test]
#[ignore]
fn write_a_script() {
    let var = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    let mut world = at(&var("START", "visit"));
    let mut bot = Bot::new();
    (bot.neighbor, bot.friendly) = (true, true);
    let mut inputs = Vec::new();
    for _ in 0..var("STEPS", "3000").parse().unwrap() {
        let input = bot.input(&world);
        world.step(&input, &mut Vec::new());
        inputs.push(input);
    }
    std::fs::create_dir_all("out").unwrap();
    std::fs::write("out/day.txt", script(&inputs)).unwrap();
}

/// Once there is a place for it they come over on a Snoozeday evening, each somewhere of their
/// own, and leave something for it.
#[test]
fn they_come_over_to_a_place_of_your_own() {
    let mut world = at("garden");
    for bond in &mut world.town.life.bonds {
        (bond.points, bond.level) = (12, 2);
    }
    world.town.met = [31, 31];
    world.town.life.day = 6;
    world.town.life.time = 0.49 * world.tuning.day;
    assert_eq!(world.weekday(), Weekday::Snoozeday);
    let mut events = Vec::new();
    while world.part() < Part::Evening {
        world.step(&Input::NONE, &mut events);
    }
    assert!(world.comes_over());
    assert_eq!(world.gathering(), Some(Weekday::Snoozeday));
    for _ in 0..60 * 26 {
        world.step(&Input::NONE, &mut events);
    }
    let there: Vec<Vec2> = world
        .about()
        .filter(|v| v.is_at(Spot::Evening))
        .map(|v| v.pos)
        .collect();
    assert_eq!(there.len(), 5, "not all of them came");
    let wrap = world.tuning.wrap;
    for (i, &a) in there.iter().enumerate() {
        for &b in &there[i + 1..] {
            assert!(wrap.distance(a, b) > 28.0, "{a:?} and {b:?}");
        }
    }
    assert!(world.about().any(|v| v.seat > 0.0), "nobody sits on a seat");
    let all: u32 = world.decor.got.iter().sum();
    world.farmer.pos = world.kept_seat().expect("a place for the farmer");
    let events = hold(&mut world, A, 1);
    assert!(events.contains(&Event::Joined {
        day: Weekday::Snoozeday
    }));
    assert!(world.decor.got.iter().sum::<u32>() > all);
}

/// A visitor goes to see what stands about, tries it, and has something to say of it.
#[test]
fn visitors_look_at_what_you_put_out() {
    let mut world = at("garden");
    for bond in &mut world.town.life.bonds {
        (bond.points, bond.level) = (4, 1);
    }
    let mut seen = Vec::new();
    let mut tried = 0;
    for day in 0..5 {
        world.town.life.day = day;
        world.town.life.time = 1.0;
        for _ in 0..(0.5 * world.tuning.day * 60.0) as u32 {
            let mut events = Vec::new();
            world.step(&Input::NONE, &mut events);
            tried += events
                .iter()
                .filter(|e| matches!(e, Event::Touched { .. }))
                .count();
            for v in world.about().filter(|v| v.is_at(Spot::Yard)) {
                if !seen.contains(&v.who) {
                    seen.push(v.who);
                }
            }
        }
    }
    assert!(seen.len() >= 4, "only {seen:?} came to look");
    assert!(tried > 3, "{tried}");
}

/// Each of them has a birthday, with a cake, a hat for everybody and a letter after it.
#[test]
fn everybody_has_a_birthday() {
    let mut world = at("birthday");
    let mut whose = Vec::new();
    for week in 0..6 {
        world.town.life.day = 3 + 7 * week;
        let Some(who) = world.birthday() else {
            continue;
        };
        whose.push(who);
        assert!(world.wears_a_hat(who));
        for day in [2, 4] {
            world.town.life.day = day + 7 * week;
            assert_eq!(world.birthday(), None);
        }
    }
    whose.sort();
    assert_eq!(whose, Who::ALL);
    let mut world = at("birthday");
    let who = world.birthday().unwrap();
    hold(&mut world, Input::NONE, 60);
    assert!(Who::ALL.into_iter().all(|w| world.wears_a_hat(w)));
    world.farmer.pos = world.kept_seat().unwrap();
    hold(&mut world, A, 1);
    assert!(
        world
            .town
            .life
            .memos
            .iter()
            .any(|m| m.deed == Deed::Party(who))
    );
}

/// Nothing by the farmer's own things keeps them from the place kept for them.
#[test]
fn a_friendly_player_joins_in_at_home() {
    let mut world = at("yours");
    let mut bot = Bot::new();
    (bot.neighbor, bot.friendly) = (true, true);
    for _ in 0..60 * 12 {
        let input = bot.input(&world);
        world.step(&input, &mut Vec::new());
    }
    assert!(world.has_joined());
}

/// Whoever never takes the first letters round has evenings all the same, from the second day.
#[test]
fn evenings_do_not_wait_for_the_mail() {
    let mut world = at("robots");
    assert!(world.mail_is_out());
    world.town.life.day = 1;
    world.town.life.time = 0.51 * world.tuning.day;
    hold(&mut world, Input::NONE, 60 * 40);
    let there = world.about().filter(|v| v.is_at(Spot::Evening)).count();
    assert_eq!(there, 4, "all but Dash, who has letters");
    assert!(world.kept_seat().is_some());
}

/// Off to the second planet, by way of the launch.
fn flown(prepare: impl Fn(&mut World)) -> World {
    let mut world = at("launch");
    prepare(&mut world);
    for step in 0..60 * 120 {
        if world.planet == 1 && world.scene == Scene::Farm {
            return world;
        }
        let a = step % 20 == 0;
        world.step(&Input { a, ..Input::NONE }, &mut Vec::new());
    }
    panic!("{:?} on planet {}", world.scene, world.planet);
}

/// Dash brings letters on the second planet whatever was left undone on the first, and nobody
/// there speaks of the first one's rocket or goes to its yard.
#[test]
fn the_street_starts_afresh_after_the_flight() {
    let full = Memo {
        deed: Deed::Full,
        day: 0,
        told: 0,
    };
    let mut world = flown(|w| {
        w.town.told[Ask::MailRound as usize].stage = Stage::Waiting;
        w.town.life.memos.push(full);
    });
    assert!(!world.comes_over());
    let memos = &world.town.life.memos;
    assert!(memos.iter().all(|m| m.deed != Deed::Full), "{memos:?}");
    let brought = days(&mut world, 6.0)
        .iter()
        .filter(|e| matches!(e, Event::Post { .. }))
        .count();
    assert!(brought >= 2, "{brought} times");
}

/// What stands on a farm stands there after loading, wherever the tractor is and whatever has
/// come to lie about since.
#[test]
fn a_decorated_farm_is_loaded_as_it_was() {
    for start in ["garden", "crowded", "yours"] {
        let mut world = at(start);
        for _ in 0..7 {
            days(&mut world, 1.0);
            let lantern = world.decor.placed[world.town.life.day as usize % 9];
            world.tractor.pos = lantern.at(world.tuning.wrap);
            let save = world.save().unwrap();
            let back = World::load(1, Tuning::default(), &save).unwrap();
            assert_eq!(back.decor.placed.len(), world.decor.placed.len(), "{start}");
            assert_eq!(back.save().unwrap(), save, "{start}");
        }
    }
}

/// Good friends say that they helped once they have, and only if there was something to do.
#[test]
fn nobody_claims_to_have_helped_before() {
    let mut world = alone("robots");
    world.robots.clear();
    for bond in &mut world.town.life.bonds {
        bond.level = 3;
    }
    for who in Who::ALL {
        let claims = |w: &World| w.apt(who, On::Helped) > 0;
        assert!(!claims(&world));
        let v = world.town.find_mut(who).unwrap();
        (v.place, v.spot) = (Where::Out, Spot::Rocket);
        assert!(!claims(&world), "{who:?} is only there");
        world.town.life.bonds[who as usize].helped = world.town.life.day + 1;
        assert!(claims(&world));
    }
    // nothing in the crates, no robots, a tractor that was never welded
    let mut world = alone("farm");
    world.town.met = [31; 2];
    for bond in &mut world.town.life.bonds {
        bond.level = 3;
    }
    for event in days(&mut world, 6.0) {
        if let Event::LentAHand { who } = event {
            assert!(matches!(who, Who::Crumb | Who::Blip), "{who:?}");
        }
    }
}

/// An evening is spoken of from the next day on.
#[test]
fn last_night_is_not_tonight() {
    let mut world = at("tunesday");
    let deed = Deed::Joined(Weekday::Tunesday);
    let day = world.town.life.day;
    world.town.life.memos.push(Memo { deed, day, told: 0 });
    assert_eq!(world.apt(Who::Burr, On::Did(deed)), 0);
    world.town.life.day += 1;
    assert!(world.apt(Who::Burr, On::Did(deed)) > 0);
}

/// The bench has two ends, and two who sit there have one each.
#[test]
fn nobody_sits_on_anybody() {
    let mut world = alone("robots");
    let mut together = 0;
    for _ in 0..(world.tuning.day * 60.0 * 20.0) as u32 {
        world.step(&Input::NONE, &mut Vec::new());
        let on: Vec<Vec2> = world
            .about()
            .filter(|v| v.spot == Spot::Bench && v.is_still())
            .map(|v| v.pos)
            .collect();
        if let [a, b] = on[..] {
            together += 1;
            assert!(world.tuning.wrap.distance(a, b) > 25.0, "{a:?} {b:?}");
        }
    }
    assert!(together > 60, "{together}");
}

/// A save that cannot be is refused, and takes nothing down with it.
#[test]
fn a_damaged_save_is_refused() {
    let mut world = at("visit");
    world.town.life.day = u32::MAX;
    let save = world.save().unwrap();
    assert!(World::load(1, Tuning::default(), &save).is_err());
    let mut world = at("visit");
    world.town.life.bonds.clear();
    let save = world.save().unwrap();
    assert!(World::load(1, Tuning::default(), &save).is_err());
}
