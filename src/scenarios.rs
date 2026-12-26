//! Moments of the game to start from, for tests, pictures and tuning: `start` in tuning.toml.

use crate::den::{BOLTS, Mine, Way, Work};
use crate::farm;
use crate::folk_art::Who;
use crate::life::{Find, Part, Thing, Weekday};
use crate::looks::LONG;
use crate::orders::What;
use crate::planet::*;
use crate::robot_art::Kind;
use crate::town::{DOORSTEP, Good, Stage, Told, Town};
use crate::weld::Weld;
use crate::{Ask, Scene, World};
use engine::prelude::*;

/// Panics on a name it does not know.
pub fn build(world: &mut World, name: &str) {
    match name {
        "title" => return,
        "farm" => {}
        "growing" => {
            growing(world);
            world.tractor.strength = 0;
        }
        "robots" => robots(world),
        "landing" => {
            robots(world);
            world.farmer.big_can = true;
            world.learn_then();
            world.fly_on();
        }
        "meadow" => {
            world.planet = 1;
            world.town = Town::new(1);
            world.mine = Mine::new(1);
            world.farmer.seed = world.crops()[0];
            robots(world);
            world.give_big_can();
            world.learn_then();
        }
        "orders" => {
            robots(world);
            world.scene = Scene::Orders;
            return;
        }
        "tractor" => {
            growing(world);
            world.tractor.strength = 40;
            world.tractor.welds = 1;
            world.tractor.pos = vec2(9.0 * T, RING_Y + 14.0);
            world.farmer.driving = true;
            world.farmer.pos = world.tractor.pos;
        }
        "weld" => {
            world.weld = Some(Weld::new(&mut world.rng));
            world.scene = Scene::Weld;
            return;
        }
        "town" => town(world),
        "talk" => {
            town(world);
            world.farmer.basket = [0, 0];
            speak(world, Who::Burr);
            return;
        }
        "shop" => {
            town(world);
            world.farmer.pos = crate::town::hatch(0);
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            world.scene = Scene::Shop;
            return;
        }
        "notes" => {
            town(world);
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            world.scene = Scene::Notes;
            return;
        }
        "mail" => {
            robots(world);
            world.robots.truncate(1);
            world.cargo = [6, 4];
            (world.by_hand, world.by_robots) = (10, 0);
            world.town.find_mut(Who::Dash).expect("Dash").pos = DOORSTEP + vec2(60.0, 120.0);
            world.farmer.pos = DOORSTEP + vec2(-110.0, 10.0);
        }
        "moss" => {
            build(world, "meadow");
            world.town.told[Ask::Postcards as usize].stage = Stage::Taken;
            world.town.told[Ask::Soup as usize].stage = Stage::Done;
            world.town.met = [0b11111, 0b100];
            world.town.cogs = 41;
            world.farmer.pos = vec2(14.2 * T, 27.2 * T);
        }
        // the insides, each as it is after a few favors, with the farmer at what is used there
        "pies" | "tools" | "post" | "boiler" | "melon" => {
            town(world);
            friends(world);
            world.town.told[Ask::Marbles as usize].stage = Stage::Done;
            let i = ["pies", "tools", "post", "boiler", "melon"]
                .iter()
                .position(|n| *n == name)
                .unwrap_or(0);
            let room = &crate::ROOMS[i];
            world.go_into(room.house, &mut Vec::new());
            world.iris = 1000;
            if let Some(inside) = &mut world.inside {
                inside.pos = room.spot;
            }
            return;
        }
        "pan" => {
            town(world);
            world.go_into(crate::House::Tools, &mut Vec::new());
            let mut weld = Weld::new(&mut world.rng);
            weld.pan = true;
            world.weld = Some(weld);
            world.scene = Scene::Weld;
            return;
        }
        "stall" => {
            town(world);
            world.farmer.pos = crate::STALL;
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            world.open_stall(&mut Vec::new());
            return;
        }
        "board" => {
            town(world);
            world.farmer.pos = crate::BOARD;
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            world.town.board.taken = Some(crate::OddJob::Stretch);
            world.town.board.n = 24;
            world.open_board(&mut Vec::new());
            return;
        }
        "trunk" => {
            town(world);
            world.go_into(crate::House::Melon, &mut Vec::new());
            world.town.trunk = vec![crate::Overalls::Barn];
            world.open_trunk(&mut Vec::new());
            return;
        }
        "flags" => {
            town(world);
            world.town.told[Ask::StreetPie as usize].stage = Stage::Done;
            world.town.told[Ask::Friend as usize].stage = Stage::Done;
            world.town.owns.push(Good::Ribbon);
        }
        // an evening of each day of the week, with everybody there
        "bunday" | "tunesday" | "weldsday" | "thirstday" | "fryday" | "starday" | "snoozeday"
        | "moss_tunesday" | "moss_fryday" => {
            let (on, name) = match name.strip_prefix("moss_") {
                Some(name) => ("moss", name),
                None => ("town", name),
            };
            build(world, on);
            friends(world);
            let day = Weekday::ALL
                .iter()
                .position(|d| d.name().to_lowercase() == name)
                .unwrap_or(0);
            world.town.life.day = 7 + day as u32;
            let part = if name == "starday" {
                Part::Night
            } else {
                Part::Evening
            };
            world.town.life.time = (part.begins() + 0.05) * world.tuning.day;
            world.settle_there();
            let at = world.evening_middle() + vec2(150.0, 70.0);
            world.farmer.pos = world.tuning.wrap.norm(at);
        }
        // a morning, with a visit at the rocket and letters in the box
        "visit" | "letter" | "letterbox" => {
            town(world);
            friends(world);
            world.town.life.time = 0.15 * world.tuning.day;
            for v in &mut world.town.folk {
                v.leg = 1;
            }
            world.settle_there();
            world.farmer.pos = crate::MAILBOX + vec2(-10.0, 34.0);
            world.write_letters();
            world.bring_letters(&mut Vec::new());
            world.scatter();
            if name == "letter" {
                world.cam = world.farmer.pos + vec2(0.0, -30.0);
                world.open_letter(&mut Vec::new());
                return;
            }
        }
        "friends" | "almanac" => {
            town(world);
            friends(world);
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            world.scene = Scene::Notes;
            world.pick = u32::from(name == "almanac");
            return;
        }
        "giving" | "closer" => {
            town(world);
            friends(world);
            if name == "closer" {
                world.town.life.bonds[Who::Gasket as usize].points = crate::LEVELS[2];
            }
            speak(world, Who::Gasket);
            if name == "giving"
                && let Some(talk) = &mut world.talk
            {
                talk.giving = Some(3);
            }
            return;
        }
        // what Burr has built by now
        "secret" => {
            town(world);
            friends(world);
            world.town.life.secret = crate::UNVEILED;
            world.farmer.pos = world.tuning.wrap.norm(crate::SECRET[0] + vec2(60.0, 40.0));
        }
        "mouth" => {
            robots(world);
            world.farmer.pos = world.mouth().expect("a cave") + vec2(-130.0, 60.0);
        }
        "cave" | "hall" | "works" | "works2" => {
            build(
                world,
                if name.ends_with('l') || name.ends_with('2') {
                    "meadow"
                } else {
                    "robots"
                },
            );
            // the farmer went in by the mouth, and is through
            world.farmer.pos = world.mouth().expect("a cave");
            if name.starts_with("works") {
                world.mine.cleared = true;
                for (i, work) in world.mine.works.iter_mut().enumerate() {
                    *work = Work {
                        bolts: if i == 1 { 0 } else { BOLTS },
                        glass: [8.4, 0.0, 5.2, 10.0, 3.1][i],
                        since: LONG,
                    };
                }
                world.mine.ore = [7, 12, 4];
            }
            world.go_in();
            if let Some(den) = &mut world.den {
                den.way = Way::Here;
                den.pos.y -= 160.0;
                den.cam.y -= 60.0;
            }
            world.farmer.facing = crate::Facing::Up;
            return;
        }
        "full" => {
            robots(world);
            fill(world);
        }
        "launch" => {
            robots(world);
            fill(world);
            world.scene = Scene::Launch;
            return;
        }
        "end" => {
            robots(world);
            fill(world);
            world.scene = Scene::End;
            world.steps = 14 * 3600 + 1200;
            return;
        }
        _ if name.starts_with("sheet:") => {
            let Some(i) = crate::sheet::SHEETS.iter().position(|s| *s == &name[6..]) else {
                panic!("no sheet is named {name}: see src/sheet.rs");
            };
            world.scene = Scene::Sheet;
            world.choice.0 = i as u32;
            return;
        }
        _ => panic!("no start is named {name}: see src/scenarios.rs"),
    }
    world.scene = Scene::Farm;
    world.cam = world.farmer.pos + vec2(0.0, -30.0);
}

/// Two fields with something at every stage.
fn growing(world: &mut World) {
    let [one, two] = world.crops();
    for i in 0..PLOT * 2 {
        let stage = [2, 4, 3, 5, 1, 4, 0, 3][(i * 3 + i / COLS * 5) % 8];
        if stage == 5 {
            continue;
        }
        let tile = &mut world.tiles[i];
        tile.plant(if i < PLOT { one } else { two });
        tile.stage = stage;
        tile.since = LONG;
        tile.grown = world.rng.range_f32(0.0, 6.0);
        tile.wet = if stage < 4 && world.rng.chance(0.7) {
            world.rng.range_f32(4.0, 18.0)
        } else {
            0.0
        };
    }
}

/// All four robots at work, and the long row plowed.
pub fn robots(world: &mut World) {
    world.tiles = farm::field(true);
    growing(world);
    let [one, two] = world.crops();
    for i in PLOT * 2..TILES {
        world.tiles[i].plant(if i % 4 < 2 { one } else { two });
        world.tiles[i].stage = (i % 5) as u8;
        world.tiles[i].since = LONG;
        world.tiles[i].wet = (i * 7 % 18) as f32;
    }
    let north = world.map().fields[0];
    for (i, kind) in Kind::ALL.into_iter().enumerate() {
        world.wake(kind);
        let r = &mut world.robots[i];
        r.ordered = true;
        r.nap = None;
        r.age = 1000;
        r.pos = [
            north + vec2(2.5 * T, T),
            vec2(10.0 * T, 15.2 * T),
            vec2(7.0 * T, 12.0 * T),
            vec2(12.0 * T, 11.0 * T),
        ][i];
        r.order.field = [0, 1, 3, 0][i];
        r.order.own = i == 2;
    }
    // they came long ago
    world.fx.clear();
    world.robots[3].order.what = What::Either;
    world.crates = [[9, 6], [4, 0]];
    world.cargo = [41, 33];
    world.by_hand = 30;
    world.by_robots = 44;
    world.round = 1000;
    world.tractor.strength = 9;
    world.tractor.welds = 1;
}

/// The street, with asks at every stage.
fn town(world: &mut World) {
    robots(world);
    let told = |stage| Told {
        stage,
        ..Told::default()
    };
    for ask in [
        Ask::MailRound,
        Ask::FirstPie,
        Ask::Jam,
        Ask::Seam,
        Ask::EveryField,
    ] {
        world.town.told[ask as usize] = told(Stage::Done);
    }
    world.town.told[Ask::StreetPie as usize] = Told {
        given: [5, 3],
        ..told(Stage::Taken)
    };
    world.town.told[Ask::Oil as usize] = told(Stage::Taken);
    world.town.oiled = 1;
    for (r, wear) in world.robots.iter_mut().zip([0.2, 0.6, 0.35, 0.7]) {
        r.wear = wear;
    }
    world.town.told[Ask::Marbles as usize] = Told {
        got: 0b10110,
        ..told(Stage::Taken)
    };
    world.town.met = [0b11111, 0];
    world.town.cogs = 57;
    world.farmer.basket = [3, 5];
    world.farmer.pos = vec2(15.0 * T, 27.2 * T);
}

/// Ten days on: everybody knows the farmer, some better than others.
fn friends(world: &mut World) {
    let life = &mut world.town.life;
    life.day = 9;
    for (bond, points) in life.bonds.iter_mut().zip([26, 14, 20, 23, 40]) {
        bond.points = points;
        bond.level = crate::LEVELS.iter().filter(|&&at| points >= at).count() as u32;
        bond.gifts = 2;
        bond.last = Some(Thing::Find(Find::Button));
        bond.tastes = 0b1011_0110;
    }
    life.pocket = [3, 1, 2, 0, 1, 4, 0, 1];
    life.known = 0b1011_1111;
    life.secret = 3;
}

/// The farmer beside somebody, who begins to speak.
fn speak(world: &mut World, who: Who) {
    let at = world.town.find(who).map_or(world.farmer.pos, |v| v.pos);
    world.farmer.pos = world.tuning.wrap.norm(at + vec2(-40.0, 14.0));
    world.farmer.facing = crate::Facing::Right;
    world.cam = world.farmer.pos + vec2(0.0, -30.0);
    world.begin_talk(who, &mut Vec::new());
}

fn fill(world: &mut World) {
    world.cargo = [world.goal(); 2];
    world.by_robots = world.goal() * 2 - world.by_hand;
    world.told_full = true;
    world.give_big_can();
    world.learn_then();
}
