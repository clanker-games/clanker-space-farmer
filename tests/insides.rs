//! Inside the houses, at the market stall and at the notice board.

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
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};

/// One press, and the button let go.
fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

fn house(world: &World, house: House) -> Vec2 {
    let (_, at) = world.map().houses.iter().find(|h| h.0 == house).unwrap();
    doorstep(house, *at)
}

/// A farm with four robots on the planet where a house is.
fn beside(what: House) -> World {
    let here = map(0).houses.iter().any(|h| h.0 == what);
    at(if here { "robots" } else { "main" })
}

/// Up to a house's door on foot, and in.
fn enter(world: &mut World, what: House) {
    world.farmer.pos = house(world, what) + vec2(0.0, 40.0);
    world.farmer.busy = 0.0;
    // nobody in the way
    for v in &mut world.town.folk {
        v.place = Where::Home;
    }
    hold(world, UP, 20);
    assert_eq!(world.chore(), Ok(Chore::GoIn(what)), "{what:?}");
    let events = press(world, A);
    assert!(events.contains(&Event::WentIn { house: what }));
    assert_eq!(world.scene, Scene::Inside);
}

/// Stands the farmer where the thing in the room is used, and uses it.
fn work(world: &mut World) -> Vec<Event> {
    hold(world, Input::NONE, 30);
    let inside = world.inside.as_mut().unwrap();
    inside.pos = inside.room().spot;
    let what = inside.room().house;
    assert_eq!(world.chore(), Ok(Chore::Use(what)), "{what:?}");
    press(world, A)
}

fn stuck(world: &mut World) -> Stuck {
    let inside = world.inside.as_mut().unwrap();
    inside.pos = inside.room().spot;
    world.chore().unwrap_err().expect("nothing is missing")
}

const HOUSES: [House; 5] = [
    House::Pies,
    House::Tools,
    House::Post,
    House::Boiler,
    House::Melon,
];

#[test]
fn every_new_start_steps_and_draws() {
    for start in [
        "pies", "tools", "post", "boiler", "melon", "stall", "board", "trunk", "pan",
    ] {
        let mut world = at(start);
        hold(&mut world, Input::NONE, 90);
        let mut list = DrawList::default();
        world.draw(&mut list);
        assert!(!list.is_empty(), "{start} draws nothing");
    }
}

/// Through every door on foot, about the room, and out over the mat to the same doorstep.
#[test]
fn every_house_can_be_gone_into_and_out_of() {
    for what in HOUSES {
        let mut world = beside(what);
        enter(&mut world, what);
        let stood = world.farmer.pos;
        hold(&mut world, UP, 60);
        let inside = world.inside.as_ref().unwrap();
        assert!(inside.pos.y < MAT.y - 30.0, "{what:?} {:?}", inside.pos);
        assert_eq!(world.farmer.pos, stood);
        world.inside.as_mut().unwrap().pos = MAT + vec2(0.0, -20.0);
        let events = hold(&mut world, DOWN, 40);
        assert!(events.contains(&Event::WentOut), "{what:?}");
        assert_eq!(world.scene, Scene::Farm);
        assert_eq!(world.farmer.pos.x, stood.x);
        // the other way out
        enter(&mut world, what);
        press(&mut world, B);
        assert_eq!(world.scene, Scene::Farm);
    }
}

/// The robots go on while nobody looks, and exactly as they would have.
#[test]
fn the_farm_goes_on_behind_a_shut_door() {
    let run = |inside: bool| {
        let mut world = beside(House::Pies);
        world.farmer.pos = house(&world, House::Pies) + vec2(0.0, 14.0);
        world.farmer.facing = Facing::Up;
        hold(&mut world, if inside { A } else { Input::NONE }, 1);
        assert_eq!(world.scene == Scene::Inside, inside);
        hold(&mut world, Input::NONE, 60 * 60);
        (world.cargo, world.tiles.clone(), world.crates, world.steps)
    };
    let (with, without) = (run(true), run(false));
    assert_eq!(with, without);
    assert!(with.0.sum() > 41 + 33, "nothing was brought");
}

#[test]
fn a_talk_and_the_shelf_lead_back_into_the_room() {
    let mut world = at("town");
    enter(&mut world, House::Tools);
    hold(&mut world, Input::NONE, 30);
    let host = world.inside.as_ref().unwrap().host.as_ref().unwrap().pos;
    world.inside.as_mut().unwrap().pos = host + vec2(-34.0, 12.0);
    assert_eq!(world.chore(), Ok(Chore::Talk(Who::Burr)));
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Talk);
    for _ in 0..300 {
        if world.scene != Scene::Talk {
            break;
        }
        hold(&mut world, Input::NONE, 5);
        press(&mut world, B);
    }
    assert_eq!(world.scene, Scene::Inside);
    hold(&mut world, Input::NONE, 30);
    world.inside.as_mut().unwrap().pos = vec2(488.0, 336.0);
    assert_eq!(world.chore(), Ok(Chore::Shop));
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Shop);
    hold(&mut world, Input::NONE, 10);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Inside);
}

/// Whoever lives there strolls, facing the way they go and stepping just as far, and keeps
/// clear of what stands in the room.
#[test]
fn at_home_they_walk_the_way_they_face() {
    for start in ["pies", "tools", "post", "boiler", "melon"] {
        let mut world = at(start);
        world.inside.as_mut().unwrap().pos = MAT;
        let host = |w: &World| {
            let v = w.inside.as_ref().unwrap().host.as_ref().unwrap();
            (v.pos, v.phase, v.face)
        };
        let mut far = 0.0;
        for _ in 0..60 * 60 {
            let was = host(&world);
            hold(&mut world, Input::NONE, 1);
            let now = host(&world);
            let step = now.0 - was.0;
            far += step.length();
            let turned = (now.1 - was.1) * STRIDE;
            assert!((turned - step.length()).abs() < 0.01, "{start} skids");
            assert!(
                step.x.abs() < 0.3 || step.x * now.2 > 0.0,
                "{start} walks backwards"
            );
        }
        assert!(far > 40.0, "{start}: {far}");
    }
}

#[test]
fn a_pie_takes_crops_and_makes_quick_gloves() {
    let mut world = beside(House::Pies);
    world.farmer.basket = Crops::pair(world.planet, [1, 5]);
    enter(&mut world, House::Pies);
    assert_eq!(stuck(&mut world), Stuck::NoFilling);
    world.farmer.basket = Crops::pair(world.planet, [3, 5]);
    let events = work(&mut world);
    assert!(events.contains(&Event::Baked));
    assert_eq!(world.farmer.basket.of(world.planet), [1, 3]);
    press(&mut world, B);
    // how many tiles a held button plants in five seconds
    let planted = |warm: f32| {
        let mut world = at("farm");
        world.town.warm = warm;
        world.farmer.pos = world.map().tile_at(0) + vec2(-20.0, 6.0);
        let run = Input {
            a: true,
            ..Input::NONE
        };
        let mut n = 0;
        for i in 0..6 {
            world.farmer.pos = world.map().tile_at(i) + vec2(0.0, 6.0);
            while world.tiles[i].crop.is_none() {
                hold(&mut world, run, 1);
                n += 1;
            }
        }
        n
    };
    let (cold, hot) = (planted(0.0), planted(60.0));
    assert!(hot * 4 < cold * 3, "{cold} steps, then {hot}");
    // and it wears off
    hold(&mut world, Input::NONE, 60 * 121);
    assert_eq!(world.town.warm, 0.0);
}

#[test]
fn a_pan_is_mended_for_cogs_and_the_next_takes_a_while() {
    let mut world = at("robots");
    enter(&mut world, House::Tools);
    let (strength, welds) = (world.tractor.strength, world.tractor.welds);
    work(&mut world);
    assert_eq!(world.scene, Scene::Weld);
    let mut pay = None;
    for _ in 0..4000 {
        if world.scene != Scene::Weld {
            break;
        }
        let input = weld(&world);
        for event in hold(&mut world, input, 1) {
            if let Event::PanMended { pay: n } = event {
                pay = Some(n);
            }
        }
    }
    assert_eq!(world.scene, Scene::Inside);
    assert!(pay.is_some_and(|n| n >= 4), "{pay:?}");
    assert_eq!(Some(world.town.cogs), pay);
    // the tractor has nothing to do with it
    assert_eq!(
        (world.tractor.strength, world.tractor.welds),
        (strength, welds)
    );
    assert_eq!(stuck(&mut world), Stuck::NoPan);
    world.town.pan_wait = 0.0;
    work(&mut world);
    // laid down again, it pays nothing and waits
    let cogs = world.town.cogs;
    hold(&mut world, Input::NONE, 10);
    press(&mut world, B);
    assert_eq!((world.scene, world.town.cogs), (Scene::Inside, cogs));
    assert_eq!(world.town.pan_wait, 0.0);
}

#[test]
fn the_mail_takes_every_crop_to_the_rocket() {
    let mut world = beside(House::Post);
    // cogs for crops are told apart in opens.rs
    world.tuning.crops_a_cog = 0;
    world.farmer.basket = Crops::pair(world.planet, [2, 3]);
    enter(&mut world, House::Post);
    assert_eq!(stuck(&mut world), Stuck::Cogs(1));
    world.town.cogs = 1;
    let (cargo, crates) = (world.cargo, world.crates);
    let events = work(&mut world);
    let sent = 5 + crates.iter().map(Crops::sum).sum::<u32>();
    assert!(events.contains(&Event::Sent { n: sent }), "{events:?}");
    assert_eq!(world.cargo.sum(), cargo.sum() + sent);
    assert_eq!(
        (world.farmer.basket, world.crates),
        (Crops::NONE, [Crops::NONE; 2])
    );
    assert_eq!(world.town.cogs, 0);
    assert_eq!(stuck(&mut world), Stuck::NothingToSend);
}

#[test]
fn whoever_brings_the_first_letters_sits_in_no_house() {
    let world = at("mail");
    assert!(world.mail_is_out());
    // the post is a planet away, and Dash is out at the rocket
    assert!(world.map().houses.iter().all(|h| h.0 != House::Post));
    assert_eq!(world.town.find(Who::Dash).unwrap().place, Where::Out);
    let mut world = beside(House::Post);
    enter(&mut world, House::Post);
    let host = world.inside.as_ref().unwrap().host.as_ref();
    assert_eq!(host.map(|v| v.who), Some(Who::Dash));
}

#[test]
fn the_switchboard_oils_every_robot() {
    let mut world = at("farm");
    enter(&mut world, House::Boiler);
    assert_eq!(stuck(&mut world), Stuck::NoRobots);
    let mut world = at("robots");
    enter(&mut world, House::Boiler);
    for r in &mut world.robots {
        r.wear = 0.0;
    }
    assert_eq!(stuck(&mut world), Stuck::NoneWorn);
    for (r, wear) in world.robots.iter_mut().zip([0.9, 0.1, 0.6, 0.0]) {
        r.wear = wear;
    }
    world.town.cogs = 6;
    let events = work(&mut world);
    assert!(events.contains(&Event::OiledAll));
    assert!(world.robots.iter().all(|r| r.wear < 0.05));
    // the two that puffed count for Gasket's favor
    assert_eq!((world.town.cogs, world.town.oiled), (2, 2));
}

#[test]
fn overalls_are_paid_for_once() {
    let mut world = beside(House::Melon);
    world.town.cogs = 10;
    enter(&mut world, House::Melon);
    work(&mut world);
    assert_eq!(world.scene, Scene::Trunk);
    hold(&mut world, Input::NONE, 10);
    press(&mut world, RIGHT);
    let kind = Overalls::Barn;
    assert!(press(&mut world, A).contains(&Event::Dressed { kind }));
    assert_eq!((world.town.wears, world.town.cogs), (kind, 2));
    press(&mut world, RIGHT);
    assert!(press(&mut world, A).contains(&Event::Refused));
    // back into the old ones, and the red ones again, for nothing
    for (n, kind) in [(4, Overalls::Denim), (1, Overalls::Barn)] {
        for _ in 0..n {
            press(&mut world, RIGHT);
        }
        assert!(press(&mut world, A).contains(&Event::Dressed { kind }));
    }
    assert_eq!(world.town.cogs, 2);
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Inside);
}

#[test]
fn the_stall_trades_what_its_rows_say() {
    let mut world = at("robots");
    world.farmer.pos = STALL + vec2(0.0, 10.0);
    world.farmer.facing = Facing::Up;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Stall));
    press(&mut world, A);
    assert_eq!(world.scene, Scene::Stall);
    hold(&mut world, Input::NONE, 10);
    for (i, deal) in world.deals().into_iter().enumerate() {
        assert_eq!(world.pick, i as u32);
        if deal == Deal::Quirky {
            // quirky crops have a test of their own, in tests/lab.rs
            press(&mut world, DOWN);
            continue;
        }
        // too little of anything
        world.farmer.basket = Crops::pair(world.planet, [0, 0]);
        world.town.cogs = 0;
        assert!(press(&mut world, A).contains(&Event::Refused), "{deal:?}");
        let (give, get) = world.terms(deal);
        world.farmer.basket = Crops::pair(world.planet, give.crops);
        world.town.cogs = give.cogs;
        assert!(press(&mut world, A).contains(&Event::Traded { deal }));
        assert_eq!(
            (world.farmer.basket.of(world.planet), world.town.cogs),
            (get.crops, get.cogs)
        );
        press(&mut world, DOWN);
    }
    // a full basket has no room for a crate of them
    world.farmer.basket = Crops::pair(world.planet, [4, 4]);
    world.town.cogs = 50;
    assert!(!world.can_trade(Deal::Crate));
    press(&mut world, B);
    assert_eq!(world.scene, Scene::Farm);
}

#[test]
fn what_the_stall_wants_changes_by_turns() {
    let mut world = at("robots");
    let (first, left) = world.wanted();
    world.steps += left * 60 + 60;
    assert_ne!(world.wanted().0, first);
    let pays = |w: &World, deal| w.terms(deal).1.cogs;
    let deals = [Deal::SellFirst, Deal::SellSecond];
    assert!(pays(&world, deals[1 - first]) > pays(&world, deals[first]));
}

fn read(world: &mut World) {
    world.farmer.pos = world.board().unwrap() + vec2(0.0, 10.0);
    world.farmer.facing = Facing::Up;
    world.farmer.busy = 0.0;
    hold(world, Input::NONE, 1);
    assert_eq!(world.chore(), Ok(Chore::Board));
    press(world, A);
    assert_eq!(world.scene, Scene::Board);
    hold(world, Input::NONE, 10);
}

/// Takes a job on, whatever hangs on the board.
fn take(world: &mut World, job: OddJob) {
    world.town.board.posts[0] = Some(job);
    for i in 1..3 {
        if world.town.board.posts[i] == Some(job) {
            world.town.board.posts[i] = None;
        }
    }
    read(world);
    while world.pick != 0 {
        press(world, RIGHT);
    }
    let events = press(world, A);
    assert!(events.contains(&Event::JobTaken { job }), "{job:?}");
    press(world, B);
    assert_eq!(world.scene, Scene::Farm);
}

#[test]
fn the_board_has_three_jobs_and_pins_up_another_for_each_done() {
    let mut world = at("farm");
    read(&mut world);
    let first = world.town.board.posts;
    assert!(first.iter().all(Option::is_some));
    // nothing for robots is asked of a farm without any
    for post in first.into_iter().flatten() {
        assert!(!matches!(post, OddJob::Oil | OddJob::Order));
    }
    press(&mut world, B);
    take(&mut world, OddJob::Plant);
    let mut done = false;
    for i in 0..10 {
        world.farmer.pos = world.map().tile_at(i) + vec2(0.0, 6.0);
        world.farmer.busy = 0.0;
        let events = press(&mut world, A);
        done |= events.contains(&Event::JobDone { job: OddJob::Plant });
        assert_eq!(done, i == 9, "after {} seeds", i + 1);
    }
    assert_eq!(world.town.cogs, OddJob::Plant.notice().pay);
    assert_eq!((world.town.board.taken, world.town.board.done), (None, 1));
    read(&mut world);
    let posts = world.town.board.posts;
    assert!(posts.iter().all(Option::is_some));
    assert!(!posts.contains(&Some(OddJob::Plant)), "{posts:?}");
}

/// What each job counts is what its notice says.
#[test]
fn every_job_can_be_done() {
    for job in OddJob::ALL {
        let mut world = at("robots");
        take(&mut world, job);
        let mut events = Vec::new();
        for _ in 0..80 {
            if world.town.board.taken.is_none() {
                break;
            }
            world.farmer.busy = 0.0;
            match job {
                OddJob::Water => {
                    world.farmer.can = 6;
                    world.tiles[0].wet = 0.0;
                    world.tiles[0].plant(Crop::Melon);
                    world.farmer.pos = world.map().tile_at(0) + vec2(0.0, 6.0);
                    events.extend(press(&mut world, A));
                }
                OddJob::Stretch => {
                    world.farmer.pos = vec2(9.0 * T, 26.9 * T);
                    events.extend(hold(&mut world, RIGHT, 20));
                }
                OddJob::Visit => {
                    let i = (events.len() / 2) % 5;
                    world.town.folk[i].place = Where::Out;
                    let to = world.town.folk[i].pos;
                    world.farmer.pos = world.globe().norm(to + vec2(-30.0, 8.0));
                    world.farmer.facing = Facing::Right;
                    events.extend(press(&mut world, A));
                    while world.scene == Scene::Talk {
                        hold(&mut world, Input::NONE, 6);
                        press(&mut world, B);
                    }
                    events.push(Event::Stepped);
                }
                OddJob::Plant => {
                    world.tiles[0].clear();
                    world.farmer.pos = world.map().tile_at(0) + vec2(0.0, 6.0);
                    events.extend(press(&mut world, A));
                }
                OddJob::Trade => {
                    world.farmer.basket = Crops::pair(world.planet, [4, 0]);
                    world.farmer.pos = STALL + vec2(0.0, 10.0);
                    press(&mut world, A);
                    hold(&mut world, Input::NONE, 10);
                    events.extend(press(&mut world, A));
                    press(&mut world, B);
                }
                OddJob::Pan => {
                    enter(&mut world, House::Tools);
                    work(&mut world);
                    while world.scene == Scene::Weld {
                        let input = weld(&world);
                        events.extend(hold(&mut world, input, 1));
                    }
                    press(&mut world, B);
                }
                OddJob::Pick => {
                    world.tiles[0].plant(Crop::Melon);
                    world.tiles[0].stage = RIPE;
                    world.farmer.basket = Crops::pair(world.planet, [0, 0]);
                    world.farmer.pos = world.map().tile_at(0) + vec2(0.0, 6.0);
                    events.extend(press(&mut world, A));
                }
                OddJob::Load => {
                    world.farmer.basket = Crops::pair(world.planet, [4, 4]);
                    world.farmer.pos = HOPPER + vec2(20.0, 24.0);
                    events.extend(press(&mut world, A));
                }
                OddJob::Oil => {
                    world.town.cogs = 4;
                    world.robots[0].wear = 0.9;
                    enter(&mut world, House::Boiler);
                    events.extend(work(&mut world));
                    press(&mut world, B);
                }
                OddJob::Order => {
                    world.farmer.pos = vec2(9.0 * T, 26.9 * T);
                    press(
                        &mut world,
                        Input {
                            start: true,
                            ..Input::NONE
                        },
                    );
                    events.extend(press(&mut world, A));
                    hold(&mut world, Input::NONE, 10);
                    press(&mut world, B);
                }
            }
        }
        assert!(world.town.board.taken.is_none(), "{job:?} is never done");
        assert_eq!(world.town.board.done, 1, "{job:?}");
    }
}

#[test]
fn a_save_keeps_what_was_won_in_town_and_an_older_one_loads() {
    let mut world = beside(House::Post);
    world.town.trunk = vec![Overalls::Plum];
    world.town.wears = Overalls::Plum;
    world.town.warm = 40.0;
    world.town.pan_wait = 12.0;
    take(&mut world, OddJob::Water);
    world.town.board.n = 7;
    enter(&mut world, House::Post);
    let save = world.save().unwrap();
    let back = World::load(1, Tuning::default(), &save).unwrap();
    // taken up again on the doorstep
    assert_eq!(
        (back.scene, back.farmer.pos),
        (Scene::Farm, world.farmer.pos)
    );
    let (a, b) = (&back.town, &world.town);
    assert_eq!(
        (&a.trunk, a.wears, a.warm, a.pan_wait, &a.board),
        (&b.trunk, b.wears, b.warm, b.pan_wait, &b.board)
    );
}

/// A save as the game wrote it when nobody could go in anywhere.
#[test]
fn a_save_from_before_the_insides_loads() {
    let world = at("town");
    let save = world.save().unwrap();
    let mut old: std::collections::BTreeMap<String, Save> = save.read().unwrap();
    let mut town: std::collections::BTreeMap<String, Save> = old["town"].read().unwrap();
    for new in ["warm", "pan_wait", "trunk", "wears", "board"] {
        assert!(town.remove(new).is_some(), "{new}");
    }
    old.insert("town".into(), Save::of(&town));
    let back = World::load(1, Tuning::default(), &Save::of(&old)).unwrap();
    assert_eq!(back.town.told, world.town.told);
    assert_eq!(back.town.cogs, world.town.cogs);
    assert_eq!(back.town.wears, Overalls::Denim);
    assert_eq!(back.town.board, Board::default());
}

/// The cave and the town on one farm: a job taken in the street is counted down there, the
/// overalls are worn there, and a save keeps what was won in both.
#[test]
fn the_town_goes_into_the_cave_and_back() {
    let mut world = at("mouth");
    world.town.wears = Overalls::Barn;
    world.town.trunk.push(Overalls::Barn);
    world.town.board.posts[0] = Some(OddJob::Stretch);
    world.town.board.taken = Some(OddJob::Stretch);
    world.town.warm = world.tuning.pie_lasts;
    let mut bot = Bot::new();
    bot.caves = true;
    bot.leaves = true;
    bot.waits = true;
    let (mut events, mut there) = (Vec::new(), Vec::new());
    for _ in 0..240 * 60 {
        if world.scene == Scene::Farm && world.mine.ore[..3].iter().all(|&n| n > 0) {
            break;
        }
        let input = bot.input(&world);
        let from = events.len();
        world.step(&input, &mut events);
        world.check_invariants().unwrap();
        if world.scene == Scene::Cave {
            assert!(world.inside.is_none());
            there.extend_from_slice(&events[from..]);
        }
    }
    assert!(world.mine.cleared);
    let done = Event::JobDone {
        job: OddJob::Stretch,
    };
    assert!(there.contains(&done), "steps in the cave count");
    assert!(
        world.town.warm < world.tuning.pie_lasts - 30.0,
        "a pie cools down there too"
    );
    // straight from the cave to a house, and the save holds both
    enter(&mut world, House::Boiler);
    let save = world.save().unwrap();
    let again = World::load(1, world.tuning.clone(), &save).unwrap();
    assert_eq!(again.mine, world.mine);
    assert_eq!(again.town.wears, Overalls::Barn);
    assert_eq!(again.town.board, world.town.board);
    assert_eq!(again.town.cogs, world.town.cogs);
    // and the way in is still there after the way out
    hold(&mut world, B, 1);
    world.farmer.pos = world.mouth().unwrap();
    hold(&mut world, Input::NONE, 30);
    assert_eq!(world.chore(), Ok(Chore::Enter));
}

/// A player who does everything there is to do in town with the buttons alone.
struct Visitor {
    world: World,
    taken: Vec<Input>,
    events: Vec<Event>,
}

impl Visitor {
    fn hold(&mut self, input: Input, steps: u32) {
        for _ in 0..steps {
            self.world.step(&input, &mut self.events);
            self.world.check_invariants().unwrap();
            self.taken.push(input);
        }
    }

    fn press(&mut self, input: Input) {
        self.hold(input, 2);
        self.hold(Input::NONE, 10);
    }

    /// Walks the street to a place, a way round whatever stands there.
    fn walk(&mut self, to: Vec2, near: f32) {
        for _ in 0..3000 {
            let Some(input) = Bot::toward(&self.world, to, near) else {
                return;
            };
            self.hold(input, 1);
        }
        panic!("{to:?} is never reached from {:?}", self.world.farmer.pos);
    }

    /// Walks a room to a place.
    fn cross(&mut self, to: Vec2, near: f32) {
        for _ in 0..900 {
            let Some(inside) = &self.world.inside else {
                return;
            };
            let e = to - inside.pos;
            if e.length() < near {
                return;
            }
            let (x, y) = (e.x.abs() > 4.0, e.y.abs() > 4.0);
            let input = Input {
                right: x && e.x > 0.0,
                left: x && e.x < 0.0,
                down: y && e.y > 0.0,
                up: y && e.y < 0.0,
                ..Input::NONE
            };
            self.hold(input, 1);
        }
        panic!("{to:?} is never reached in the room");
    }

    /// Down the street to a door, and up to it.
    fn go_in(&mut self, what: House) {
        let door = house(&self.world, what);
        self.walk(door + vec2(0.0, 44.0), 8.0);
        for _ in 0..60 {
            if self.world.chore() == Ok(Chore::GoIn(what)) {
                break;
            }
            self.hold(UP, 1);
        }
        assert_eq!(self.world.chore(), Ok(Chore::GoIn(what)));
        self.hold(Input::NONE, 6);
        self.press(A);
        assert_eq!(self.world.scene, Scene::Inside);
        self.hold(Input::NONE, 26);
    }

    /// To the thing in the room, and a press on it.
    fn work(&mut self) {
        let spot = self.world.inside.as_ref().unwrap().room().spot;
        self.cross(spot, 6.0);
        self.hold(UP, 3);
        self.hold(Input::NONE, 14);
        self.press(A);
    }

    /// Out over the mat.
    fn go_out(&mut self) {
        self.cross(MAT + vec2(0.0, -8.0), 8.0);
        for _ in 0..60 {
            if self.world.inside.is_none() {
                self.hold(Input::NONE, 26);
                return;
            }
            self.hold(DOWN, 1);
        }
        panic!("the mat leads nowhere");
    }

    fn saw(&self, test: impl Fn(&Event) -> bool) -> bool {
        self.events.iter().any(test)
    }
}

#[test]
fn a_day_in_town_on_foot() {
    let visitor = |start: &str| Visitor {
        world: at(start),
        taken: Vec::new(),
        events: Vec::new(),
    };
    let mark = |v: &Visitor, what: &str| println!("{:5} {what}", v.taken.len());
    // the two houses on the first planet
    let mut v = visitor("town");
    v.hold(Input::NONE, 20);
    mark(&v, "pan");
    v.go_in(House::Tools);
    v.work();
    while v.world.scene == Scene::Weld {
        let input = weld(&v.world);
        v.hold(input, 1);
    }
    v.hold(Input::NONE, 60);
    v.go_out();
    assert!(v.saw(|e| matches!(e, Event::PanMended { .. })));
    mark(&v, "boiler");
    v.go_in(House::Boiler);
    v.work();
    v.hold(Input::NONE, 130);
    v.go_out();
    assert!(v.saw(|e| *e == Event::OiledAll));
    // and the rest of the town
    let mut v = visitor("main_town");
    v.hold(Input::NONE, 20);
    mark(&v, "pies");
    v.go_in(House::Pies);
    v.work();
    v.hold(Input::NONE, 170);
    v.go_out();
    assert!(v.saw(|e| *e == Event::Baked));
    mark(&v, "board");
    v.walk(v.world.board().unwrap() + vec2(0.0, 14.0), 10.0);
    v.press(UP);
    v.hold(Input::NONE, 20);
    v.press(A);
    assert_eq!(v.world.scene, Scene::Board);
    v.hold(Input::NONE, 50);
    v.press(RIGHT);
    v.hold(Input::NONE, 20);
    v.press(RIGHT);
    v.hold(Input::NONE, 30);
    let job = v.world.town.board.posts[2].unwrap();
    v.press(A);
    v.hold(Input::NONE, 60);
    v.press(B);
    assert!(v.saw(|e| *e == Event::JobTaken { job }));
    mark(&v, "stall");
    v.walk(v.world.stall().unwrap() + vec2(0.0, 12.0), 10.0);
    // nobody to talk to in between
    for v in &mut v.world.town.folk {
        v.place = Where::Home;
    }
    v.press(UP);
    v.hold(Input::NONE, 10);
    v.press(A);
    assert_eq!(v.world.scene, Scene::Stall);
    v.hold(Input::NONE, 40);
    for _ in 0..4 {
        v.press(DOWN);
        v.hold(Input::NONE, 6);
    }
    v.hold(Input::NONE, 20);
    v.press(A);
    v.hold(Input::NONE, 60);
    for _ in 0..3 {
        v.press(UP);
        v.hold(Input::NONE, 6);
    }
    v.hold(Input::NONE, 16);
    v.press(A);
    v.hold(Input::NONE, 70);
    v.press(B);
    assert!(v.saw(|e| matches!(e, Event::Traded { .. })));
    mark(&v, "post");
    v.go_in(House::Post);
    v.work();
    v.hold(Input::NONE, 130);
    v.go_out();
    assert!(v.saw(|e| matches!(e, Event::Sent { .. })));
    mark(&v, "melon");
    v.go_in(House::Melon);
    v.work();
    v.hold(Input::NONE, 30);
    for _ in 0..4 {
        v.press(RIGHT);
        v.hold(Input::NONE, 6);
    }
    v.hold(Input::NONE, 20);
    v.press(A);
    v.hold(Input::NONE, 40);
    v.press(B);
    v.hold(Input::NONE, 40);
    v.go_out();
    v.hold(DOWN, 30);
    v.hold(RIGHT, 60);
    mark(&v, "end");
    assert_eq!(v.world.town.wears, Overalls::Sunny);
    // RECORD=file writes the buttons as a script, for `sim run --input` to draw
    if let Ok(file) = std::env::var("RECORD") {
        std::fs::write(file, script(&v.taken)).unwrap();
    }
}
