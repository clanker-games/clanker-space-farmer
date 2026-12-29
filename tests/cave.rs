//! The cave: in at the mouth, the fight, the extractors, and out again.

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

/// In his cave, with the small ones gone already.
fn lair(start: &str) -> World {
    let mut world = at(start);
    world.mine.pests = WAVES;
    world
}

const A: Input = Input {
    a: true,
    ..Input::NONE
};

fn step(world: &mut World, input: Input, events: &mut Vec<Event>) {
    world.step(&input, events);
    world.check_invariants().unwrap();
}

fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        step(world, input, &mut events);
    }
    events
}

/// The bot plays until it is done or the time is up: what happened, and how many steps it took.
fn plays(
    world: &mut World,
    bot: &mut Bot,
    steps: u32,
    done: impl Fn(&World) -> bool,
) -> (Vec<Event>, u32) {
    let mut events = Vec::new();
    for n in 0..steps {
        if done(world) {
            return (events, n);
        }
        let input = bot.input(world);
        step(world, input, &mut events);
    }
    (events, steps)
}

fn count(events: &[Event], pass: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| pass(e)).count()
}

fn hearts(world: &World) -> u32 {
    world.den.as_ref().map_or(0, |den| den.hearts)
}

#[test]
fn nobody_goes_in_without_the_wrench() {
    let mut world = at("farm");
    let mouth = world.mouth().unwrap();
    world.farmer.pos = mouth + vec2(0.0, 10.0);
    assert_eq!(world.chore(), Err(Some(Stuck::NoWrench)));
    hold(&mut world, A, 30);
    assert_eq!(world.scene, Scene::Farm);
    // the first weld leaves it in the farmer's hand
    world.tractor.welds = 1;
    hold(&mut world, Input::NONE, 2);
    assert_eq!(world.chore(), Ok(Chore::Enter));
    let events = hold(&mut world, A, 1);
    assert!(events.contains(&Event::Entered));
    assert_eq!(world.scene, Scene::Cave);
}

#[test]
fn the_first_weld_tells_of_the_wrench_once() {
    let mut world = at("weld");
    let mut events = Vec::new();
    for _ in 0..3 {
        let input = weld(&world);
        world.step(&input, &mut events);
    }
    for _ in 0..3600 {
        if world.scene != Scene::Weld {
            break;
        }
        let input = weld(&world);
        world.step(&input, &mut events);
    }
    assert_eq!(world.scene, Scene::Farm);
    assert_eq!(count(&events, |e| *e == Event::Wrench), 1);
    assert!(world.wrench());
}

/// In at the mouth and out by the passage, and the farmer stands before the rock again.
#[test]
fn the_way_in_is_the_way_out() {
    let mut world = at("mouth");
    world.farmer.pos = world.mouth().unwrap() + vec2(30.0, 16.0);
    hold(&mut world, A, 1);
    hold(&mut world, Input::NONE, 100);
    let den = world.den.as_ref().unwrap();
    assert_eq!(den.way, Way::Here);
    assert!(!den.outside());
    let down = Input {
        down: true,
        ..Input::NONE
    };
    let mut events = Vec::new();
    for _ in 0..240 {
        if world.scene == Scene::Farm {
            break;
        }
        step(&mut world, down, &mut events);
    }
    assert_eq!(world.scene, Scene::Farm);
    assert!(world.den.is_none());
    let far = world
        .globe()
        .distance(world.farmer.pos, world.mouth().unwrap());
    assert!(far < 160.0, "{far} from the mouth");
    // the brute never woke, and he is still there
    assert!(!world.mine.cleared);
    assert_eq!(world.mine.visits, 1);
}

/// Who steps back and hits while his claws stick wins, and hardly gets a scratch. Who only
/// swings wins too, or nearly: it is a small fight, not a wall.
#[test]
fn the_brute_can_be_beaten() {
    for start in ["cave", "hall"] {
        for brave in [false, true] {
            let mut world = lair(start);
            let mut bot = Bot::new();
            bot.brave = brave;
            let (events, steps) = plays(&mut world, &mut bot, 180 * 60, |w| {
                w.mine.cleared || w.den.is_none()
            });
            let hits = count(&events, |e| matches!(e, Event::Bonked { .. }));
            let hard = count(&events, |e| matches!(e, Event::Bonked { hard: true, .. }));
            println!(
                "{start} brave {brave}: cleared {} after {} s, {} hearts left, {hits} hits, {hard} of them hard, {} swipes",
                world.mine.cleared,
                steps / 60,
                hearts(&world),
                count(&events, |e| matches!(e, Event::Swiped { .. })),
            );
            if !brave {
                assert!(world.mine.cleared, "{start}: careful, and still beaten");
                assert!(hearts(&world) >= 3, "{start}: {} hearts", hearts(&world));
                assert!(
                    (12 * 60..90 * 60).contains(&steps),
                    "{start}: {steps} steps"
                );
            }
        }
    }
}

/// Who steps aside and hits them on their backs is through with the small ones in half a minute
/// and hardly hurt. Who only swings gets by as well, or nearly.
#[test]
fn the_small_ones_come_first() {
    for start in ["cave", "hall"] {
        for brave in [false, true] {
            let mut world = at(start);
            let mut bot = Bot::new();
            bot.brave = brave;
            let mut least = hearts(&world);
            let mut events = Vec::new();
            let mut n = 0;
            while !world.quiet() && world.scene == Scene::Cave && n < 120 * 60 {
                let input = bot.input(&world);
                step(&mut world, input, &mut events);
                least = least.min(hearts(&world));
                // through all of it he sleeps
                if let Some(den) = &world.den {
                    assert!(!den.foe.as_ref().unwrap().awake());
                }
                n += 1;
            }
            let gone = count(&events, |e| matches!(e, Event::Swatted { .. }));
            println!(
                "{start} brave {brave}: {gone} gone after {} s, {least} hearts left, {} dashes, {} missed",
                n / 60,
                count(&events, |e| matches!(e, Event::Dashed { .. })),
                count(&events, |e| matches!(e, Event::Tumbled { .. })),
            );
            if !brave {
                assert!(world.quiet(), "{start}: careful, and still beaten");
                assert!(least >= 3, "{start}: {least} hearts");
                assert!((12 * 60..70 * 60).contains(&n), "{start}: {n} steps");
                assert_eq!(gone, if start == "cave" { 7 } else { 9 });
                // breath for the big one, and then he is up
                let events = hold(&mut world, Input::NONE, 180);
                assert_eq!(hearts(&world), world.tuning.hearts);
                assert_eq!(count(&events, |e| matches!(e, Event::Roared { .. })), 1);
            }
        }
    }
}

/// The whole visit: in, the fight, all five extractors, a full glass of each, and out. With
/// RECORD=file it writes the buttons as a script for `cargo sim run --set start=mouth --input`.
#[test]
fn a_visit_from_the_farm_and_back() {
    for start in ["mouth", "meadow"] {
        let mut world = at(start);
        let mut bot = Bot::new();
        bot.caves = true;
        bot.leaves = true;
        bot.waits = start == "mouth";
        let mut taken = Vec::new();
        let mut events = Vec::new();
        for _ in 0..240 * 60 {
            if world.scene == Scene::Farm && world.mine.ore[..3].iter().all(|&n| n > 0) {
                break;
            }
            let input = bot.input(&world);
            taken.push(input);
            step(&mut world, input, &mut events);
        }
        println!(
            "{start}: back after {} s with {:?}",
            taken.len() / 60,
            world.mine.ore
        );
        assert_eq!(world.scene, Scene::Farm, "{start}");
        assert!(world.mine.cleared && world.mine.works.iter().all(Work::runs));
        assert!(
            world.mine.ore[..3].iter().all(|&n| n > 0),
            "{:?}",
            world.mine.ore
        );
        assert_eq!(count(&events, |e| *e == Event::Cleared), 1);
        assert_eq!(
            count(&events, |e| matches!(e, Event::SetUp { .. })),
            world.mine.works.len()
        );
        if start == "mouth"
            && let Ok(file) = std::env::var("RECORD")
        {
            std::fs::write(file, script(&taken)).unwrap();
        }
    }
}

/// Who stands there and does nothing is thrown out, and has lost nothing by it.
#[test]
fn thrown_out_the_farmer_loses_nothing() {
    let mut world = lair("cave");
    world.farmer.basket = Crops::pair(world.planet, [3, 2]);
    let mouth = world.mouth().unwrap();
    // before his feet
    let foe = world.den.as_ref().unwrap().foe.as_ref().unwrap().pos;
    world.den.as_mut().unwrap().pos = foe + vec2(20.0, 60.0);
    let mut events = Vec::new();
    let mut sum = 0;
    while world.scene == Scene::Cave && sum < 60 * 60 {
        step(&mut world, Input::NONE, &mut events);
        sum += 1;
    }
    assert_eq!(world.scene, Scene::Farm);
    assert_eq!(count(&events, |e| matches!(e, Event::Hurt { .. })), 5);
    assert_eq!(count(&events, |e| *e == Event::ThrownOut), 1);
    assert_eq!(world.farmer.basket.of(world.planet), [3, 2]);
    assert!(world.globe().distance(world.farmer.pos, mouth) < 80.0);
    assert!(!world.mine.cleared);
    // he has all his breath back, and so has the farmer
    world.farmer.pos = mouth;
    hold(&mut world, Input::NONE, 30);
    hold(&mut world, A, 2);
    let den = world.den.as_ref().unwrap();
    assert_eq!(den.hearts, world.tuning.hearts);
    assert_eq!(den.foe.as_ref().unwrap().left, world.tuning.brute_hits[0]);
}

#[test]
fn a_hit_counts_for_two_while_his_claws_stick() {
    let mut world = lair("cave");
    let left = |w: &World| w.den.as_ref().unwrap().foe.as_ref().unwrap().left;
    for (act, landed, takes) in [
        (Brutal::Stomp, false, 1),
        (Brutal::Swipe, false, 1),
        (Brutal::Swipe, true, 2),
        (Brutal::Winded, true, 2),
    ] {
        let den = world.den.as_mut().unwrap();
        den.safe = 9.0;
        den.push = Vec2::ZERO;
        let foe = den.foe.as_mut().unwrap();
        den.pos = foe.pos + vec2(0.0, 40.0);
        foe.act = act;
        foe.landed = landed;
        foe.spent = if landed && act == Brutal::Swipe {
            0.75
        } else {
            0.0
        };
        foe.took = 0;
        world.farmer.busy = 0.0;
        let was = left(&world);
        hold(&mut world, A, 1);
        hold(&mut world, Input::NONE, 20);
        assert_eq!(was - left(&world), takes, "{act:?} landed {landed}");
        hold(&mut world, Input::NONE, 10);
    }
}

/// An extractor wants three turns of the wrench, then fills its glass whether or not anybody is
/// there, and stops when it is full.
#[test]
fn extractors_work_while_you_are_away() {
    let mut world = at("works2");
    let spots = ores(plan(world.planet));
    world.mine.works = vec![Work::default(); spots.len()];
    world.mine.ore = [0; ORES];
    world.den.as_mut().unwrap().pos = spots[0].1 + vec2(0.0, 30.0);
    assert_eq!(world.job(), Job::Bolt(0));
    for turn in 1..=BOLTS {
        hold(&mut world, A, 1);
        hold(&mut world, Input::NONE, 30);
        assert_eq!(world.mine.works[0].bolts, turn);
    }
    assert!(world.mine.works[0].runs());
    assert_eq!(world.job(), Job::Wait(0));
    // out of the cave, and as long again as a glass needs
    world.den = None;
    world.scene = Scene::Farm;
    let fills = (world.tuning.glass as f32 * world.tuning.pull * 60.0) as u32;
    hold(&mut world, Input::NONE, fills / 2);
    let half = world.mine.works[0].glass;
    assert!((4.0..6.5).contains(&half), "{half}");
    assert!(!world.brims());
    hold(&mut world, Input::NONE, fills);
    assert_eq!(world.mine.works[0].glass, world.tuning.glass as f32);
    assert!(world.brims());
    // the ones nobody set up have nothing
    assert_eq!(world.mine.works[1].glass, 0.0);
}

/// Enough of an ore does what it says, for good, and on the next planet too.
#[test]
fn ore_makes_the_robots_better() {
    let mut world = at("works");
    let spots = ores(plan(0));
    assert_eq!((spots[0].0, world.mine.ore[0]), (Ore::Shard, 7));
    assert!(!world.boon(Ore::Shard) && world.boon(Ore::Ember));
    world.den.as_mut().unwrap().pos = spots[0].1 + vec2(0.0, 30.0);
    let wet = world.stays_wet();
    let events = hold(&mut world, A, 2);
    assert_eq!(world.mine.ore[0], 15);
    assert!(events.contains(&Event::Boon { ore: Ore::Shard }));
    assert!(world.stays_wet() > wet);
    // robots with embers in them get more done
    let brought = |ore: [u32; ORES]| {
        let mut world = at("robots");
        world.mine.ore = ore;
        for (robot, order) in world.robots.iter_mut().zip(Bot::new().orders) {
            robot.order = order;
        }
        let was = world.by_robots;
        let mut events = Vec::new();
        for _ in 0..5 * 3600 {
            world.step(&Input::NONE, &mut events);
            events.clear();
        }
        world.by_robots - was
    };
    let (plain, better) = (brought([0; ORES]), brought([12, 12, 8, 0]));
    println!("in five minutes: {plain} crops without ore, {better} with");
    assert!(better > plain + plain / 10, "{better} against {plain}");
}

/// A lot of the small ones that is gone stays gone, thrown out or not. While any are about he
/// sleeps through whatever is done to him.
#[test]
fn small_ones_beaten_stay_beaten() {
    let mut world = at("cave");
    let mut bot = Bot::new();
    let (_, _) = plays(&mut world, &mut bot, 60 * 60, |w| w.mine.pests == 1);
    assert_eq!(world.mine.pests, 1);
    // a swing at him, asleep
    let foe = world.den.as_ref().unwrap().foe.clone().unwrap();
    let den = world.den.as_mut().unwrap();
    den.pos = foe.pos + vec2(0.0, 40.0);
    den.safe = 99.0;
    world.farmer.busy = 0.0;
    hold(&mut world, A, 1);
    hold(&mut world, Input::NONE, 30);
    let now = world.den.as_ref().unwrap().foe.clone().unwrap();
    assert!(!now.awake() && now.left == foe.left);
    // and then who stands there is thrown out by the second lot
    world.den.as_mut().unwrap().safe = 0.0;
    let mut events = Vec::new();
    for _ in 0..90 * 60 {
        if world.scene == Scene::Farm {
            break;
        }
        step(&mut world, Input::NONE, &mut events);
    }
    assert_eq!(count(&events, |e| *e == Event::ThrownOut), 1);
    assert_eq!(world.mine.pests, 1);
    let save = world.save().unwrap();
    let next = World::load(1, Tuning::default(), &save).unwrap();
    assert_eq!(next.mine.pests, 1);
}

#[test]
fn a_save_keeps_the_cave_and_an_old_one_still_loads() {
    // put away in the cave, it is taken up at its mouth
    let world = at("works");
    let save = world.save().unwrap();
    let next = World::load(1, Tuning::default(), &save).unwrap();
    next.check_invariants().unwrap();
    assert_eq!(next.scene, Scene::Farm);
    assert_eq!(next.mine, world.mine);
    assert_eq!(next.farmer.pos, world.farmer.pos);
    // a save from before there was a cave says nothing of it
    let save = at("robots").save().unwrap();
    let mut old: std::collections::BTreeMap<String, Save> = save.read().unwrap();
    // one from before the small ones were in it
    let mut mine: std::collections::BTreeMap<String, Save> = old["mine"].read().unwrap();
    assert!(mine.remove("pests").is_some());
    let mut before = old.clone();
    before.insert("mine".into(), Save::of(&mine));
    let loaded = World::load(1, Tuning::default(), &Save::of(&before)).unwrap();
    assert_eq!(loaded.mine.pests, 0);
    assert!(old.remove("mine").is_some());
    let loaded = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
    assert!(!loaded.mine.cleared);
    assert_eq!(loaded.mine.works.len(), 5);
    assert!(loaded.wrench(), "the tractor of that farm was welded");
}

/// The farm grows and the robots work while the farmer is below, just as they would above.
#[test]
fn the_farm_goes_on_above() {
    let mut above = at("robots");
    let mut below = at("robots");
    // nobody comes for who stands there
    below.mine.pests = WAVES;
    below.farmer.pos = below.mouth().unwrap();
    above.farmer.pos = below.farmer.pos;
    hold(&mut below, A, 1);
    hold(&mut above, Input::NONE, 1);
    assert_eq!(below.scene, Scene::Cave);
    hold(&mut below, Input::NONE, 1800);
    hold(&mut above, Input::NONE, 1800);
    assert_eq!(below.scene, Scene::Cave);
    assert_eq!(below.tiles, above.tiles);
    assert_eq!(below.cargo, above.cargo);
    assert_eq!(below.rng, above.rng);
}

/// The whole game with a visit to each planet's cave in it.
#[test]
fn a_whole_game_with_the_caves_in_it() {
    let mut world = at("title");
    let mut bot = Bot::new();
    bot.caves = true;
    bot.leaves = true;
    bot.flies_on = true;
    let mut events = Vec::new();
    let mut full = [0; 2];
    for n in 0..45 * 3600 {
        let planet = world.planet as usize;
        let input = bot.input(&world);
        events.clear();
        world.step(&input, &mut events);
        if n % 30 == 0 {
            world.check_invariants().unwrap();
        }
        if events.contains(&Event::Full) {
            full[planet] = world.steps / 60;
            assert!(world.mine.cleared, "planet {planet}");
        }
        if events.contains(&Event::Landed) {
            assert!(!world.mine.cleared);
            assert_eq!(world.mine.works.len(), 3);
            // what the ore did came along
            assert!(world.mine.ore.iter().any(|&n| n > 0));
            bot.orders = [
                order(What::Either, 0, 0, 0, false, false),
                order(What::Either, 3, 0, 0, false, false),
                order(What::Berries, 1, 0, 0, false, false),
                order(What::Either, 0, 0, 0, false, false),
            ];
        }
        if world.planet == 1 && world.scene == Scene::End {
            break;
        }
    }
    println!("full after {full:?} seconds, ore {:?}", world.mine.ore);
    assert_eq!((world.planet, world.scene), (1, Scene::End));
}

/// Buttons at random, down there: nobody ends up in the rock, and nothing breaks.
#[test]
fn random_buttons_keep_to_the_floor() {
    let mut rng = Rng::new(7);
    for start in ["cave", "hall", "works", "works2"] {
        let mut world = at(start);
        let mut events = Vec::new();
        for _ in 0..400 {
            let input = Input {
                left: rng.chance(0.3),
                right: rng.chance(0.3),
                up: rng.chance(0.4),
                down: rng.chance(0.25),
                a: rng.chance(0.4),
                ..Input::NONE
            };
            for _ in 0..rng.range_i32(5, 40) {
                step(&mut world, input, &mut events);
            }
            events.clear();
        }
    }
}

/// Whoever walks at a wall on the slant goes along it, all round the cave and its pillar.
#[test]
fn walls_let_you_slide() {
    let mut world = at("works");
    for (from, way) in [
        // under the pillar, up and to either side
        (vec2(700.0, 580.0), vec2(1.0, -1.0)),
        (vec2(840.0, 580.0), vec2(-1.0, -1.0)),
        // under the wall at the top
        (vec2(700.0, 330.0), vec2(-1.0, -1.0)),
        // along the foot of the cave, clear of its stone teeth
        (vec2(780.0, 690.0), vec2(-1.0, 1.0)),
    ] {
        world.den.as_mut().unwrap().pos = from;
        let input = Input {
            left: way.x < 0.0,
            right: way.x > 0.0,
            up: way.y < 0.0,
            down: way.y > 0.0,
            ..Input::NONE
        };
        hold(&mut world, input, 60);
        let went = world.den.as_ref().unwrap().pos - from;
        assert!(went.x * way.x > 90.0, "from {from:?} it went {went:?}");
    }
}
