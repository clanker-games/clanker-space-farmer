//! The repair robot: it does only what it was shown, as well as that, wherever it is, and a save
//! written at any step loses no weld, no part, no metal, no pan and no crop.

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

fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

fn again(w: &World) -> World {
    World::load(1, Tuning::default(), &w.save().unwrap()).unwrap()
}

/// One with a torch by the bench, told to weld whatever needs it.
fn torch(world: &mut World, body: RobotBody, mover: Mover) -> u32 {
    let id = world.ids.next_id();
    let make = Make {
        body,
        mover,
        coat: 1,
        name: 20,
        clean: 0.9,
        irons: [0.0; 3],
    };
    let at = world.forge_at() + vec2(-40.0, 44.0);
    let mut r = Robot::built(id, Kind::Mender, make, at);
    (r.ordered, r.age, r.nap) = (true, 1000, None);
    world.robots.push(r);
    id
}

fn mender(world: &World) -> &Robot {
    world.mender().unwrap()
}

/// The metal in all there is, and laid out for what there will be.
fn metal(world: &World) -> u32 {
    let k = &world.tuning;
    let robots = world.everybody().filter_map(|r| Some((r.made?, r.wanted)));
    let of = |has: bool, iron: Iron| if has { k.iron_costs(iron) } else { 0 };
    let on_robots: u32 = robots
        .flat_map(|(make, wanted)| {
            Iron::ROBOT.map(|iron| of(make.irons[iron.slot()] > 0.0 || wanted[iron.slot()], iron))
        })
        .sum();
    let on_tractor = Iron::TRACTOR.map(|iron| {
        let slot = iron.slot();
        of(
            world.forge.tractor[slot] > 0.0 || world.forge.wanted[slot],
            iron,
        )
    });
    on_robots + on_tractor.iter().sum::<u32>()
}

/// Every part there is, in a drawer, in a robot or laid out for one.
fn parts(world: &World) -> Vec<u32> {
    let mut all = world.forge.drawers.to_vec();
    for r in world.everybody() {
        if let Some(make) = r.made {
            for part in [
                RobotPart::Body(make.body),
                RobotPart::Mover(make.mover),
                RobotPart::Tool(r.kind),
            ] {
                all[part.index()] += 1;
            }
        }
    }
    for tray in &world.forge.trays {
        for part in tray.parts() {
            all[part.index()] += 1;
        }
    }
    all
}

#[test]
fn it_does_only_what_it_was_shown() {
    let mut world = at("mend");
    world.forge.best = [0.0; 3];
    let was = world.clone();
    hold(&mut world, Input::NONE, 60 * 30);
    assert_eq!(world.tractor.strength, 0);
    assert_eq!(mender(&world).nap, Some(Nap::NotShown(Knack::Crack)));
    let clean = |w: &World| -> Vec<f32> { w.crew().map(|r| r.made.unwrap().clean).collect() };
    assert_eq!(clean(&world), clean(&was));
    // a poor weld of the farmer's is nothing to go by, and a good one is
    for (hand, does) in [(0.5, false), (0.88, true)] {
        world.forge.best = [hand, 0.0, 0.0];
        assert_eq!(world.is_shown(Knack::Crack), does);
        hold(&mut world, Input::NONE, 60 * 60);
        assert_eq!(world.tractor.strength > 0, does, "{hand}");
    }
    let tiles = world.tuning.weld_tiles;
    assert_eq!(world.tractor.strength, (0.88 * tiles).round() as u32);
}

/// The farmer's own hands teach it: a pan or a tractor, a robot, and a piece of metal.
#[test]
fn a_good_weld_is_remembered_and_a_poor_one_forgets_nothing() {
    let sweep = |world: &mut World, steps: u32| {
        let mut events = Vec::new();
        for i in 0..4000u32 {
            let Some(weld) = &world.weld else { break };
            let spot = ((i.saturating_sub(40) / steps) as usize).min(weld.points.len() - 1);
            let q = weld.points[spot];
            let input = Input {
                mouse_left: i > 40 && weld.done == 0,
                pointer: Some((q.x as i32, q.y as i32)),
                ..Input::NONE
            };
            world.step(&input, &mut events);
        }
        world.check_invariants().unwrap();
        events
    };
    let mut world = at("weld");
    assert_eq!(world.forge.best, [0.0; 3]);
    let id = torch(&mut world, RobotBody::Tin, Mover::Legs);
    let events = sweep(&mut world, 5);
    let best = world.best(Knack::Crack);
    assert!(best > 0.7, "{best}");
    let shown = |e: &Event| matches!(e, Event::Shown { knack } if *knack == Knack::Crack);
    assert_eq!(events.iter().filter(|e| shown(e)).count(), 1);
    // a hand that burns through it
    world.tractor.strength = 0;
    world.scene = Scene::Weld;
    world.weld = Some(Weld::new(&mut world.rng));
    let events = sweep(&mut world, 24);
    assert_eq!(world.best(Knack::Crack), best);
    assert!(!events.iter().any(shown));
    assert!(world.robots.iter().any(|r| r.id == id));
    let mut world = at("parts_weld");
    sweep(&mut world, 5);
    let made = world.crew().next().unwrap().made.unwrap();
    assert_eq!(world.best(Knack::Joint), made.clean);
}

/// Every mix gets to a cracked tractor on every planet, wherever it stands, and closes it.
#[test]
fn every_mix_mends_the_tractor_everywhere() {
    let starts = ["crew", "moss_crew", "main", "dry", "dark"];
    std::thread::scope(|s| {
        for start in starts {
            s.spawn(move || {
                for body in RobotBody::ALL {
                    for mover in Mover::ALL {
                        let mut world = at(start);
                        world.robots.clear();
                        torch(&mut world, body, mover);
                        world.forge.best = [0.9, 0.9, 0.9];
                        (world.tractor.strength, world.tractor.welds) = (0, 1);
                        let mut took = 0;
                        while world.tractor.strength == 0 {
                            hold(&mut world, Input::NONE, 1);
                            took += 1;
                            assert!(took < 60 * 90, "{start} {body:?} {mover:?}");
                        }
                        assert_eq!(world.tractor.strength, 36);
                    }
                }
            });
        }
    });
}

/// Everything that could be better is, no better than the farmer's best, and it costs nothing.
#[test]
fn poor_welds_come_up_to_the_farmers_best() {
    let mut world = at("mend");
    let (cogs, spent) = (world.town.cogs, world.forge.metal);
    assert_eq!(metal(&world), spent);
    let events = hold(&mut world, Input::NONE, 60 * 200);
    for r in world.crew() {
        let make = r.made.unwrap();
        assert!(make.clean >= 0.9, "{:?} {}", r.kind, make.clean);
        for fit in make.irons {
            assert!(fit == 0.0 || fit == 0.9, "{fit}");
        }
    }
    assert_eq!(world.forge.metal, spent);
    let paid: u32 = (events.iter())
        .map(|e| match e {
            Event::PanDone { pay, .. } => *pay,
            _ => 0,
        })
        .sum();
    let odd: u32 = (events.iter())
        .map(|e| match e {
            Event::JobDone { job } => job.notice().pay,
            Event::CropsPaid { cogs } => *cogs,
            _ => 0,
        })
        .sum();
    assert!(paid > 0);
    assert_eq!(world.town.cogs, cogs + paid + odd);
}

/// It welds before the crack opens, if that is what it was told, and not while the farmer drives.
#[test]
fn it_can_be_told_to_be_early() {
    for early in [false, true] {
        let mut world = at("mend");
        let i = world.robots.len() - 1;
        world.robots[i].order.own = early;
        world.tractor.strength = 9;
        hold(&mut world, Input::NONE, 60 * 40);
        assert_eq!(world.tractor.strength, if early { 37 } else { 9 });
        let mut world = at("mend");
        world.robots[i].order.own = early;
        world.tractor.strength = 9;
        world.farmer.driving = true;
        hold(&mut world, Input::NONE, 60 * 40);
        assert_eq!(world.tractor.strength, 9);
    }
}

fn tells(world: &World, blank: Blank) -> bool {
    mender(world).order.blanks(Kind::Mender).contains(&blank)
}

#[test]
fn its_order_says_what_it_leaves_alone() {
    for (mend, tractor, robots, pans) in [
        (Mend::Whatever, true, true, true),
        (Mend::Tractor, true, false, false),
        (Mend::Robots, false, true, false),
        (Mend::Pans, false, false, true),
    ] {
        let mut world = at("mend");
        let i = world.robots.len() - 1;
        world.robots[i].order.mend = mend;
        assert_eq!(tells(&world, Blank::Own), tractor);
        let events = hold(&mut world, Input::NONE, 60 * 150);
        assert_eq!(world.tractor.strength > 0, tractor, "{mend:?}");
        let poor = world.crew().any(|r| r.made.unwrap().clean < 0.6);
        assert_eq!(!poor, robots, "{mend:?}");
        let done = events.iter().any(|e| matches!(e, Event::PanDone { .. }));
        assert_eq!(done, pans, "{mend:?}");
    }
}

/// On the page of the bench: who welds is one press, and then a robot is left to it. It is paid
/// for at once, takes its light at once, and stands there once it is welded.
#[test]
fn a_robot_can_be_left_to_it() {
    let mut world = at("mend");
    world
        .robots
        .retain(|r| r.kind != Kind::Picker || r.made.is_none());
    let (all, had) = (world.all_built(), world.robots.len());
    let mut open = world.clone();
    open.scene = Scene::Forge;
    open.pick = WHO_WELDS;
    hold(&mut open, Input::NONE, 10);
    press(&mut open, A);
    assert!(open.leaves_it());
    open.pick = WELD_IT;
    open.forge.draft.tool = Kind::Hauler;
    let (cogs, costs) = (open.town.cogs, open.draft_costs());
    assert!(costs > 0);
    let before = parts(&open);
    press(&mut open, A);
    assert_eq!(open.scene, Scene::Forge);
    assert_eq!(open.town.cogs, cogs - costs);
    assert_eq!(open.forge.trays.len(), 1);
    assert_eq!(open.lights_taken(), all + 1);
    // the hooks were bought, and nothing else is new
    let bought: u32 = parts(&open).iter().sum::<u32>() - before.iter().sum::<u32>();
    assert_eq!(bought, 1);
    let world = &mut again(&open);
    assert_eq!(world.forge.trays, open.forge.trays);
    assert!(world.leaves_it());
    let there = parts(world);
    let events = hold(world, Input::NONE, 60 * 60);
    assert_eq!(world.robots.len(), had + 1);
    assert_eq!(parts(world), there);
    let new = world.robots.last().unwrap();
    assert_eq!(new.kind, Kind::Hauler);
    assert_eq!(new.made.unwrap().clean, world.best(Knack::Joint));
    assert!(events.iter().any(|e| matches!(e, Event::Built { .. })));
}

/// What was left for one that is no longer there is given back.
#[test]
fn nothing_is_lost_with_the_one_who_was_to_weld_it() {
    let mut world = at("mend");
    // nobody can get anything done here
    world.tuning.mend_takes = [1000.0; 4];
    world
        .robots
        .retain(|r| r.kind != Kind::Picker || r.made.is_none());
    world.forge.leaves = true;
    world.scene = Scene::Forge;
    world.pick = WELD_IT;
    hold(&mut world, Input::NONE, 10);
    press(&mut world, A);
    world.scene = Scene::Smith;
    let ids: Vec<u32> = world.crew().map(|r| r.id).collect();
    let left = world.metal_left();
    for (on, pick) in [(None, 0), (None, 1), (Some(ids[0]), 0)] {
        world.forge.smith.on = on;
        world.pick = pick;
        hold(&mut world, Input::NONE, 10);
        press(&mut world, A);
        // twice makes no difference
        press(&mut world, A);
    }
    assert_eq!(world.metal_left(), left - 16 - 16 - 8);
    assert_eq!(
        (world.forge.trays.len(), metal(&world)),
        (1, world.forge.metal)
    );
    world.scene = Scene::Farm;
    let all = parts(&world);
    let torch = mender(&world).id;
    hold(&mut world, Input::NONE, 60 * 5);
    let mut gone = again(&world);
    gone.robots.retain(|r| r.kind != Kind::Mender);
    let mut parts_left = all.clone();
    for part in [
        RobotPart::Body(RobotBody::Tin),
        RobotPart::Mover(Mover::Legs),
        RobotPart::Tool(Kind::Mender),
    ] {
        parts_left[part.index()] -= 1;
    }
    hold(&mut gone, Input::NONE, 2);
    assert!(gone.forge.trays.is_empty());
    assert_eq!(gone.metal_left(), left);
    assert_eq!(metal(&gone), gone.forge.metal);
    assert_eq!(parts(&gone), parts_left);
    // and the same where it stays behind as the farmer flies
    for r in &mut world.robots {
        r.stays = r.id == torch;
    }
    fly(&mut world, 0);
    hold(&mut world, Input::NONE, 60 * 10);
    assert!(world.forge.trays.is_empty());
    assert_eq!(world.metal_left(), left);
    assert_eq!(parts(&world), all);
}

/// A save written at any step, and taken up again: every weld is done, once.
#[test]
fn a_save_loses_no_weld() {
    let mut world = at("mend");
    world
        .robots
        .retain(|r| r.kind != Kind::Picker || r.made.is_none());
    world.forge.trays.push(Tray {
        body: RobotBody::Thimble,
        mover: Mover::Wheel,
        tool: Kind::Picker,
        coat: 2,
    });
    let first = world.crew().next().unwrap().id;
    let i = world.robots.iter().position(|r| r.id == first).unwrap();
    world.robots[i].wanted[0] = true;
    world.forge.metal += 8;
    let (all, spent) = (parts(&world), world.forge.metal);
    let mut saved = 0;
    for step in 0..60 * 150 {
        hold(&mut world, Input::NONE, 1);
        if step % 1009 == 0 {
            // it may be half way through anything
            saved += u32::from(mender(&world).work > 0.0);
            let next = again(&world);
            assert_eq!(next.save(), again(&next).save());
            assert_eq!(next.pans, world.pans);
            world = next;
        }
        assert_eq!(parts(&world), all, "step {step}");
        assert_eq!((metal(&world), world.forge.metal), (spent, spent));
    }
    assert!(saved > 2, "{saved}");
    assert!(world.forge.trays.is_empty() && world.tractor.strength > 0);
    assert!(world.everybody().all(|r| r.wanted == [false; 3]));
    let poor = |r: &Robot| r.made.is_some_and(|make| make.clean < 0.8);
    assert!(!world.everybody().any(poor));
}

/// It works on where the farmer is not: the tractor there, the robots who stayed, and pans,
/// whose cogs wait.
#[test]
fn it_works_on_a_farm_that_was_left() {
    let mut world = at("mend");
    let home = world.planet;
    for r in &mut world.robots {
        r.stays = true;
    }
    world.asked = 0b11111;
    fly(&mut world, 0);
    let cogs = world.town.cogs;
    let own = world.tractor.clone();
    hold(&mut world, Input::NONE, 60 * 60 * 6);
    assert_eq!(world.town.cogs, cogs);
    assert_eq!(world.tractor.strength, own.strength);
    let left = world.away.iter().find(|l| l.planet == home).unwrap();
    let jar = left.pans.jar;
    assert!(jar >= 4, "{jar}");
    assert!(
        left.robots
            .iter()
            .all(|r| r.made.is_none_or(|m| m.clean > 0.8))
    );
    let kept = again(&world);
    let there = kept.away.iter().find(|l| l.planet == home).unwrap();
    assert_eq!(there.pans.jar, jar);
    fly(&mut world, home);
    assert!(world.tractor.strength > 0);
    assert_eq!((world.town.cogs, world.pans.jar), (cogs + jar, 0));
    // and there is an end to what waits there
    fly(&mut world, 0);
    let i = world.away.iter().position(|l| l.planet == home).unwrap();
    world.away[i].pans.jar = world.tuning.pan_jar - 1;
    hold(&mut world, Input::NONE, 60 * 60 * 5);
    let i = world.away.iter().position(|l| l.planet == home).unwrap();
    assert_eq!(world.away[i].pans.jar, world.tuning.pan_jar);
}

/// Three with torches and one with oil among a crew: nobody waits for anybody for good.
#[test]
fn several_get_in_nobodys_way() {
    let mut world = at("mend");
    world
        .robots
        .retain(|r| r.made.is_none() || matches!(r.kind, Kind::Oiler | Kind::Mender));
    for (body, mover) in [
        (RobotBody::Thimble, Mover::Wheel),
        (RobotBody::Barrel, Mover::Balloon),
    ] {
        torch(&mut world, body, mover);
    }
    for r in &mut world.robots {
        r.wear = 0.7;
        if let Some(make) = &mut r.made {
            make.clean = 0.2;
        }
    }
    let events = hold(&mut world, Input::NONE, 60 * 120);
    for r in world.crew() {
        assert!(r.made.unwrap().clean > 0.9, "{:?}", r.made);
    }
    let pans = events.iter().filter(|e| matches!(e, Event::PanDone { .. }));
    assert!(pans.count() >= 2);
    assert!(
        world
            .robots
            .iter()
            .all(|r| r.kind == Kind::Oiler || r.wear < 0.7)
    );
}

/// What a farm saved before anybody counted shows of the farmer's hand.
#[test]
fn an_older_save_tells_how_well_the_farmer_welds() {
    let world = at("metal_work");
    let text = serde_json::to_string(&world.save().unwrap()).unwrap();
    assert!(text.contains("\"best\""));
    let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
    fn strip(v: &mut serde_json::Value) {
        if let Some(map) = v.as_object_mut() {
            for gone in ["best", "leaves", "trays", "wanted", "pans", "mend"] {
                map.remove(gone);
            }
            map.values_mut().for_each(strip);
        } else if let Some(list) = v.as_array_mut() {
            list.iter_mut().for_each(strip);
        }
    }
    strip(&mut old);
    let old: Save = serde_json::from_value(old).unwrap();
    let loaded = World::load(1, Tuning::default(), &old).unwrap();
    let most = world
        .crew()
        .map(|r| r.made.unwrap().clean)
        .fold(0.0, f32::max);
    assert_eq!(loaded.best(Knack::Joint), most);
    assert_eq!(loaded.best(Knack::Metal), 0.95);
    assert_eq!(loaded.pans, Pans::default());
    // the tractor's weld is half spent, so that is all there is to see of it
    let holds = 20.0 / world.tuning.weld_tiles;
    assert_eq!(loaded.best(Knack::Crack), holds);
}

/// The farmer is as quick as it is: it leaves off, and starts nothing twice.
#[test]
fn the_farmer_may_be_quicker() {
    let mut world = at("mend");
    while mender(&world).work < 0.3 {
        hold(&mut world, Input::NONE, 1);
    }
    assert_eq!(mender(&world).fix, Some(Fix::Crack));
    let welds = world.tractor.welds;
    world.tractor.strength = 31;
    world.tractor.welds += 1;
    hold(&mut world, Input::NONE, 60 * 20);
    assert_eq!(
        (world.tractor.strength, world.tractor.welds),
        (31, welds + 1)
    );
    // and off it drives, half welded
    let mut world = at("mend");
    world.tractor.strength = 5;
    let i = world.robots.len() - 1;
    world.robots[i].order.own = true;
    while mender(&world).work < 0.3 {
        hold(&mut world, Input::NONE, 1);
    }
    world.farmer.driving = true;
    hold(&mut world, Input::NONE, 2);
    assert_ne!(mender(&world).fix, Some(Fix::Crack));
}

/// How long a farm of robots with poor seams runs with and without one, and what it earns.
#[test]
#[ignore = "prints a table"]
fn what_it_is_worth() {
    let minutes = std::env::var("MINUTES").map_or(15, |m| m.parse().unwrap());
    let rows: Vec<_> = ["crew", "moss_crew", "dry", "dark"]
        .into_iter()
        .flat_map(|start| [0.35, 0.7, 0.95].map(|clean| (start, clean)))
        .flat_map(|(start, clean)| [false, true].map(|oil| (start, clean, oil)))
        .map(|(start, clean, oil)| {
            std::thread::spawn(move || {
                let mut out = Vec::new();
                for with in [0, 1, 2] {
                    let mut world = at(start);
                    world.lab = Lab::default();
                    if start != "crew" && start != "moss_crew" {
                        // the same eight on each
                        let crew: Vec<Robot> = at("crew").robots.split_off(4);
                        world.robots.retain(|r| r.made.is_none());
                        for mut r in crew {
                            r.id = world.ids.next_id();
                            world.robots.push(r);
                        }
                    }
                    if !oil {
                        world.robots.retain(|r| r.kind != Kind::Oiler);
                    }
                    for r in world.robots.iter_mut() {
                        if let Some(make) = &mut r.made {
                            make.clean = clean;
                        }
                        r.wear = 0.0;
                    }
                    world.forge.best = [0.95; 3];
                    world.tractor.strength = 30;
                    match with {
                        // a torch, or the same light spent on one more picker
                        1 => {
                            torch(&mut world, RobotBody::Tin, Mover::Legs);
                        }
                        2 => {
                            let id = torch(&mut world, RobotBody::Tin, Mover::Legs);
                            let i = world.robots.iter().position(|r| r.id == id).unwrap();
                            world.robots[i].kind = Kind::Picker;
                            world.robots[i].order.field = 3;
                        }
                        _ => {}
                    }
                    let (was, cogs) = (world.by_robots, world.town.cogs);
                    let mut events = Vec::new();
                    for _ in 0..minutes * 3600 {
                        world.step(&Input::NONE, &mut events);
                        events.clear();
                    }
                    out.push((world.by_robots - was, world.town.cogs - cogs));
                }
                (start, clean, oil, out)
            })
        })
        .collect();
    println!("{minutes} minutes: crops and cogs without one, with one, and with a picker more");
    for row in rows {
        println!("{:?}", row.join().unwrap());
    }
}

/// The pans lie where nothing else is, on every planet, and it walks to them and mends them.
#[test]
fn each_planet_has_room_for_the_pans() {
    for planet in 0..5 {
        let mut world = at(&format!("mend_on:{planet}"));
        world.forge.best[Knack::Joint as usize] = 0.0;
        world.pans.n = 1;
        let sees = |events: &[Event]| events.iter().any(|e| matches!(e, Event::PanDone { .. }));
        let mut done = false;
        for _ in 0..60 {
            done |= sees(&hold(&mut world, Input::NONE, 60));
        }
        assert!(done, "planet {planet}: {:?}", world.mender().map(|r| r.nap));
    }
}
