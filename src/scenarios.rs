//! Moments of the game to start from, for tests, pictures and tuning: `start` in tuning.toml.

use crate::cave_art::Ore;
use crate::den::{BOLTS, Mine, Way, Work, ores};
use crate::digs::{Dig, Seam};
use crate::farm;
use crate::folk_art::Who;
use crate::lab::{Quirk, Quirks};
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
            world.flown |= 1;
            world.fly_to(1, [0; crate::CROPS]);
            world.news = None;
        }
        "meadow" => settled(world, 1),
        // the main planet: its farm at work, the road to town on the tractor, and the town
        "main" => {
            settled(world, 2);
            seen(world);
            world.town.told[Ask::FirstPie as usize].stage = Stage::Taken;
            world.store[..4].copy_from_slice(&[12, 9, 8, 6]);
        }
        "main_road" => {
            settled(world, 2);
            seen(world);
            world.tractor.pos = crate::roundabout::ROAD[4];
            world.farmer.driving = true;
            world.farmer.pos = world.tractor.pos;
        }
        "main_town" | "main_street" | "main_night" => {
            town(world);
            settled(world, 2);
            friends(world);
            world.town.life.time = 0.16 * world.tuning.day;
            if name == "main_night" {
                world.town.life.day = 43;
                world.town.life.time = (Part::Evening.begins() + 0.2) * world.tuning.day;
            }
            for v in &mut world.town.folk {
                v.leg = 1;
            }
            world.settle_there();
            world.farmer.pos = world.square() + vec2(-10.0, 86.0);
            world.farmer.basket = crate::Crops::pair(world.planet, [4, 3]);
            if name == "main_street" {
                world.town.told[Ask::StreetPie as usize].stage = Stage::Done;
                seen(world);
                world.farmer.pos = world.square() + vec2(40.0, -150.0);
            }
        }
        // the dry planet: its farm at work with most rows on the pipes, the first look at it
        // with none, a hose in hand, and the lake that was
        "dry" | "dry_hose" | "dry_lake" | "dry_ring" | "dry_street" => {
            settled(world, DRY);
            seen(world);
            world.town.cogs = 30;
            world.town.met[DRY as usize] = 1 << Who::Gasket as u32;
            world.water.works.level = 62.0;
            world.water.works.wheel = 2;
            world.lessons.skip("then");
            pipes(world, if name == "dry_hose" { 3 } else { 12 });
            match name {
                "dry_hose" => {
                    world.farmer.pos = world.source(crate::TOWER) + vec2(80.0, 40.0);
                    world.take_hose(crate::TOWER, &mut Vec::new());
                }
                "dry_lake" => {
                    if let Some(well) = world.map().well {
                        world.farmer.pos = well.lake.0 + vec2(-120.0, 110.0);
                        world.town.told[Ask::Mast as usize].stage = Stage::Done;
                    }
                }
                "dry_street" => world.farmer.pos = world.square() + vec2(10.0, 30.0),
                "dry_ring" => world.farmer.pos = vec2(24.0 * T, RING_Y + 50.0),
                _ => {}
            }
        }
        // the dark planet: its farm at work by lamplight, a lamp in the hand, the end of the long
        // row that no lamp reaches, its street, and the first look at it
        "dark" | "dark_lamp" | "dark_ring" | "dark_street" | "dark_mill" => {
            settled(world, DARK);
            seen(world);
            world.town.cogs = 60;
            world.town.met[DARK as usize] = 1 << Who::Burr as u32;
            for told in ["then", "quirks", "build"] {
                world.lessons.skip(told);
            }
            lamps(world);
            match name {
                "dark_lamp" => {
                    world.night.works.lamps.remove(1);
                    world.farmer.pos = world.rack().unwrap_or(HOME) + vec2(20.0, 34.0);
                    world.take_lamp(None, &mut Vec::new());
                    world.farmer.pos =
                        world.map().fields[0] + vec2(4.5 * T, 2.0 * ROW_PITCH + 42.0);
                }
                "dark_ring" => world.farmer.pos = vec2(33.0 * T, RING_Y + 50.0),
                "dark_street" => {
                    world.farmer.pos = world.lighthouse().unwrap_or(HOME) + vec2(-90.0, 60.0);
                }
                "dark_mill" => {
                    let at = world
                        .map()
                        .props
                        .iter()
                        .find(|p| p.0 == crate::town_art::Prop::Dozer);
                    world.farmer.pos = at.map_or(HOME, |p| p.1) + vec2(-10.0, 70.0);
                }
                _ => {}
            }
        }
        "dark_land" | "dark_first" => {
            robots(world);
            world.farmer.big_can = true;
            world.learn_then();
            world.flown |= 1;
            world.fly_to(DARK, [0; crate::CROPS]);
            if name == "dark_land" {
                world.landing = crate::LANDING;
            }
        }
        // a house of the farmer's own, on each of the planets
        "home:0" | "home:1" | "home:2" | "home:3" | "home:4" => {
            settled(world, name[5..].parse().unwrap_or(0));
            seen(world);
            let houses = world.map().houses.iter();
            for &(house, at) in houses.filter(|h| h.0 == crate::House::Home) {
                world.farmer.pos = crate::doorstep(house, at) + vec2(-20.0, 60.0);
            }
        }
        // one of the things to steer by, by its number
        _ if name.starts_with("mark:") => {
            let i: usize = name[5..].parse().unwrap_or(0);
            settled(
                world,
                [MAIN, 1, DRY, DARK][[6, 7, 9].iter().filter(|&&n| i >= n).count()],
            );
            seen(world);
            let marks = world.map().props.iter().filter(|p| p.0.is_a_mark());
            let all: Vec<Vec2> = marks.map(|p| p.1).collect();
            let i = i - [0, 6, 7, 9].into_iter().rfind(|&n| i >= n).unwrap_or(0);
            world.farmer.pos = all[i % all.len()] + vec2(-150.0, 60.0);
        }
        // the market with all its rows, and the star map with a full load to choose from
        "main_stall" => {
            settled(world, 2);
            world.store = [12, 3, 4, 0, 41, 33, 0, 0, 0, 0];
            world.farmer.basket = crate::Crops::pair(world.planet, [4, 3]);
            world.town.cogs = 20;
            world.farmer.pos = world.stall().unwrap_or(HOME);
            world.open_stall(&mut Vec::new());
            return;
        }
        "main_stars" | "dry_stars" | "dark_stars" => {
            let on = match name {
                "main_stars" => MAIN,
                "dry_stars" => DRY,
                _ => DARK,
            };
            settled(world, on);
            world.flown |= 1 << world.planet;
            world.store = [12, 3, 4, 0, 41, 33, 0, 0, 0, 0];
            if name == "dry_stars" {
                world.store = [12, 3, 4, 8, 41, 33, 64, 27, 0, 0];
            }
            if name == "dark_stars" {
                world.store = [12, 3, 4, 8, 5, 6, 14, 27, 52, 38];
            }
            world.open_stars(false, &mut Vec::new());
            return;
        }
        // the rocket's pups on their routes, watched from Cushion or from the main planet, and
        // the page where they get them
        // every farm at work, the farmer on one of them, the star map from there, the same with
        // two farms that have stopped, a landing on one of the others, and the page that asks who
        // stays
        "away" | "away_main" | "away_stars" | "away_home" | "away_stuck" => {
            farms(world, if name == "away_main" { MAIN } else { 1 }, 60 * 100);
            match name {
                "away_stuck" => {
                    // one farm without its picker, another without its hauler
                    for (left, lacks) in world.away.iter_mut().zip([Kind::Hauler, Kind::Picker]) {
                        left.robots.retain(|r| r.kind != lacks);
                    }
                    for _ in 0..60 * 400 {
                        world.step_afar(&mut Vec::new());
                    }
                    world.open_stars(false, &mut Vec::new());
                    return;
                }
                "away_stars" => {
                    world.open_stars(false, &mut Vec::new());
                    return;
                }
                "away_home" => {
                    world.fly_to(0, [0; crate::CROPS]);
                    world.landing = crate::LANDING;
                }
                _ => {}
            }
        }
        // by the rocket with eight robots, about to leave some behind for the first time
        "away_first" => {
            build(world, "crew");
            world.flown |= 1;
            world.robots.truncate(8);
            world.farmer.pos = crate::DOOR + vec2(0.0, 20.0);
            world.farmer.big_can = true;
            for told in ["ring", "pups", "then"] {
                world.lessons.skip(told);
            }
        }
        "stay" | "stay_four" => {
            build(world, if name == "stay" { "crew" } else { "robots" });
            world.flown |= 1;
            for i in [1, 4, 9] {
                if let Some(r) = world.robots.get_mut(i) {
                    r.stays = true;
                }
            }
            world.farmer.pos = crate::DOOR + vec2(0.0, 20.0);
            world.open_stars(false, &mut Vec::new());
            world.open_stay(&mut Vec::new());
            return;
        }
        "route" | "main_route" | "routes" | "route_first" | "route_stars" => {
            let here = if name == "main_route" { 2 } else { 1 };
            pups(world, here);
            if name == "route_first" {
                // the first one has only just come
                world.pups.truncate(1);
                world.flown = 1;
                world.pups[0].on = false;
                world.pups[0].at = crate::At::Down { planet: here };
                for told in [
                    "next_crops",
                    "main_crops",
                    "tractor",
                    "quirks",
                    "build",
                    "ring",
                ] {
                    world.lessons.skip(told);
                }
            }
            if name == "route_stars" {
                world.open_stars(false, &mut Vec::new());
                return;
            }
            if name == "routes" {
                world.scene = Scene::Farm;
                world.open_routes(None, &mut Vec::new());
                return;
            }
        }
        // the skybean on the main planet: its parcel just come, half grown with crops for it, its
        // page and its hoop, the last armful before it flowers, the flower, the farm under it, and
        // the planets with its stalk between them
        "bean_first" | "bean" | "bean_page" | "bean_weld" | "bean_last" | "bean_open"
        | "bean_farm" | "bean_page_last" | "bean_stars" | "bean_routes" => {
            pups(world, MAIN);
            for told in [
                "next_crops",
                "main_crops",
                "tractor",
                "quirks",
                "build",
                "ring",
                "chips",
                "next_short",
                "pups",
                "main_town",
                "main_mine",
            ] {
                world.lessons.skip(told);
            }
            world.town.told[Ask::FirstPie as usize].stage = Stage::Done;
            world.town.told[Ask::MailRound as usize].stage = Stage::Done;
            world.mine.visits = 1;
            let at = world.bean_at().unwrap_or(HOME);
            world.farmer.pos = at + vec2(-46.0, 34.0);
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            if name == "bean_first" {
                return;
            }
            bean(world, name);
            match name {
                "bean_page" | "bean_page_last" => {
                    world.scene = Scene::Farm;
                    world.open_bean(&mut Vec::new());
                    return;
                }
                "bean_weld" => {
                    world.scene = Scene::Farm;
                    world.bean.given = world.bean_wants();
                    world.weld_hoop(&mut Vec::new());
                    return;
                }
                "bean_routes" => {
                    world.scene = Scene::Farm;
                    world.open_routes(None, &mut Vec::new());
                    return;
                }
                "bean_open" => {
                    world.quilt.open = true;
                    world.scene = Scene::Flower;
                    return;
                }
                "bean_stars" => {
                    world.open_stars(false, &mut Vec::new());
                    return;
                }
                _ => {}
            }
        }
        // down on it for the first time, with a load
        "arrive" => {
            robots(world);
            world.farmer.big_can = true;
            world.learn_then();
            world.flown |= 1;
            let load = world.usual_load(2);
            world.fly_to(2, load);
            world.landing = crate::LANDING;
        }
        "dry_land" | "dry_first" => {
            robots(world);
            world.farmer.big_can = true;
            world.learn_then();
            world.flown |= 1;
            world.fly_to(DRY, [0; crate::CROPS]);
            if name == "dry_land" {
                world.landing = crate::LANDING;
            }
        }
        "stars" => {
            robots(world);
            world.flown |= 1;
            world.open_stars(false, &mut Vec::new());
            return;
        }
        // the star map on Pebble once its rocket has flown, with cogs enough for the next planet and
        // not for the farthest; on Cushion with its rocket filled too, and cogs enough for any; the
        // same just after the launch; and the farmer by that rocket while it is on its way to full
        "closed" | "closed_ready" | "closed_opens" | "closed_farm" => {
            robots(world);
            world.give_big_can();
            fill(world);
            if name == "closed" {
                world.flown = 0b1;
                world.opened = 0;
                world.town.cogs = 41;
                world.open_stars_to(DARK, false, &mut Vec::new());
                return;
            }
            world.store = [120, 120, 0, 0, 0, 0, 0, 0, 0, 0];
            world.flown = 0b1;
            world.fly_to(1, [0; crate::CROPS]);
            world.news = None;
            world.learn_then();
            for (i, r) in world.robots.iter_mut().enumerate() {
                r.ordered = true;
                r.nap = None;
                r.order.pond = i as u8 % 2;
            }
            world.town.cogs = 130;
            fill(world);
            match name {
                "closed_ready" => {
                    world.flown = 0b11;
                    world.open_stars_to(DARK, false, &mut Vec::new());
                    return;
                }
                "closed_opens" => {
                    world.rocket_was_filled(&mut Vec::new());
                    world.open_stars(true, &mut Vec::new());
                    return;
                }
                _ => {
                    world.town.cogs = 22;
                    world.cargo = crate::Crops::pair(1, [104, 71]);
                    world.by_robots = 175;
                    world.told_full = false;
                    (world.store[2], world.store[3]) = (104, 71);
                    world.farmer.pos = crate::DOOR + vec2(0.0, 20.0);
                }
            }
        }
        "home" | "home_decorate" => {
            garden(world);
            world.home.paper = 1;
            world.go_into(crate::House::Home, &mut Vec::new());
            world.iris = 1000;
            use crate::Piece::*;
            for (piece, x, y, turn, paint) in [
                (Checkers, 288.0, 336.0, 0, 2),
                (Checkers, 336.0, 336.0, 0, 2),
                (Bench, 264.0, 288.0, 0, 1),
                (Gramophone, 372.0, 288.0, 0, 0),
                (TinLamp, 456.0, 372.0, 0, 0),
                (FlowerBox, 144.0, 372.0, 0, 1),
                (GardenBot, 516.0, 372.0, 0, 0),
            ] {
                world.decor.add(piece, 1);
                let ground = crate::home::INDOORS;
                let cell = crate::cell_for(ground, piece, turn, vec2(x, y));
                if let Err(no) = world.put(piece, turn, paint, cell, &mut Vec::new()) {
                    eprintln!("{piece:?} at {x}, {y}: {no:?}");
                }
            }
            for p in &mut world.home.placed {
                p.since = LONG;
            }
            if let Some(inside) = &mut world.inside {
                inside.pos = vec2(330.0, 350.0);
            }
            if name == "home_decorate" {
                world.begin_decorating(&mut Vec::new());
            }
            return;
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
            world.farmer.basket = crate::Crops::pair(world.planet, [0, 0]);
            speak(world, Who::Burr);
            return;
        }
        "shop" => {
            town(world);
            world.farmer.pos = crate::map(0).hatch.unwrap_or(HOME);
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
            world.cargo = crate::Crops::pair(world.planet, [6, 4]);
            world.store = [6, 4, 0, 0, 0, 0, 0, 0, 0, 0];
            (world.by_hand, world.by_robots) = (10, 0);
            world.town.find_mut(Who::Dash).expect("Dash").pos = DOORSTEP + vec2(60.0, 120.0);
            world.farmer.pos = DOORSTEP + vec2(-110.0, 10.0);
        }
        "moss" => {
            build(world, "meadow");
            world.town.told[Ask::Postcards as usize].stage = Stage::Taken;
            world.town.told[Ask::Soup as usize].stage = Stage::Done;
            world.town.met = [0b11111, 0b100, 0, 0, 0, 0];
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
            if !world.map().houses.iter().any(|h| h.0 == room.house) {
                settled(world, 2);
            }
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
            settled(world, 2);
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
        | "moss_tunesday" | "moss_fryday" | "dry_tunesday" | "dry_thirstday" | "dark_tunesday"
        | "dark_snoozeday" => {
            let (on, name) = match name.split_once('_') {
                Some((on, name)) => (on, name),
                None => ("town", name),
            };
            build(world, on);
            friends(world);
            let day = Weekday::ALL
                .iter()
                .position(|d| d.name().to_lowercase() == name)
                .unwrap_or(0);
            // the week that nobody has a birthday
            world.town.life.day = if on == "dry" || on == "dark" { 0 } else { 42 } + day as u32;
            let part = if name == "starday" {
                Part::Night
            } else {
                Part::Evening
            };
            world.town.life.time = (part.begins() + 0.05) * world.tuning.day;
            world.settle_there();
            let at = world.evening_middle() + vec2(150.0, 70.0);
            world.farmer.pos = world.globe().norm(at);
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
            world.farmer.pos = world.globe().norm(crate::SECRET[0] + vec2(60.0, 40.0));
        }
        // a farm somebody has made their own, and the hand over it
        "decorated" => decorated(world),
        "garden" => garden(world),
        "garden_night" => {
            garden(world);
            world.town.life.time = (Part::Night.begins() + 0.08) * world.tuning.day;
            world.settle_there();
        }
        // somebody's birthday, and everybody at the cake
        "birthday" => {
            build(world, "thirstday");
            world.town.life.day = 10;
            world.settle_there();
        }
        // two of them looking at what stands about
        "guests" => {
            garden(world);
            friends(world);
            world.town.life.day = 7;
            world.town.life.time = 0.12 * world.tuning.day;
            for v in &mut world.town.folk {
                v.leg = 2;
            }
            world.settle_there();
        }
        // everybody over at yours
        "yours" => {
            garden(world);
            friends(world);
            world.town.life.day = 13;
            world.town.life.time = (Part::Evening.begins() + 0.02) * world.tuning.day;
            world.settle_there();
            if let Some(yard) = &world.town.yard {
                world.farmer.pos = world.globe().norm(yard.kept + vec2(60.0, 70.0));
            }
        }
        "boxes" => boxes(world),
        "crowded" => crowded(world),
        "decorate" => {
            decorated(world);
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            world.begin_decorating(&mut Vec::new());
            return;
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
                        ..Work::default()
                    };
                }
                world.mine.ore = [7, 12, 4, 0];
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
        // in the cave, by an extractor whose order can be read, one of each sort about, and the
        // page with all of them
        "digs" | "digs_page" | "digs_metal" | "digs_farm" => {
            build(world, if name == "digs_metal" { "metal_works" } else { "works" });
            world.mine.read = true;
            let heaps = ores(crate::floor_plan(world.planet, 0));
            let told = |what, slow, floats| Dig { what, slow, floats };
            let digs = [
                told(Seam::Here, false, false),
                told(Seam::Here, true, false),
                told(Seam::Here, false, true),
                told(Seam::Ore(Ore::Curl), false, false),
                told(Seam::Short, true, true),
            ];
            for (i, work) in world.mine.works.iter_mut().enumerate() {
                *work = Work {
                    bolts: BOLTS,
                    glass: [7.0, 21.0, 10.0, 6.0, 12.0][i % 5],
                    since: LONG,
                    ..Work::default()
                };
                if name != "digs_metal" {
                    if i == 3 {
                        // at it already
                        work.glass = 0.0;
                    }
                    work.tell(digs[i], heaps[i].0);
                }
            }
            if let Some(den) = &mut world.den {
                den.pos = heaps[1].1 + vec2(-66.0, 10.0);
                den.cam = den.pos;
            }
            world.farmer.facing = crate::Facing::Right;
            if name == "digs_farm" {
                // outside, as a load comes up
                world.den = None;
                world.go(Scene::Farm);
                world.farmer.pos = world.mouth().expect("a cave") + vec2(120.0, 130.0);
                world.cam = world.farmer.pos + vec2(0.0, -30.0);
                world.lessons.skip("quirks");
                seen(world);
                world.news = None;
                world.mine.ore = [14, 16, 10, 0];
                let flight = world.tuning.balloon_flight;
                world.mine.balloon.up = Some(crate::Load {
                    floor: 0,
                    rig: 2,
                    ore: heaps[2].0,
                    n: world.tuning.balloon_load / 2,
                    spent: flight - 5.6,
                });
                return;
            }
            if name != "digs" {
                world.open_digs(Some((0, 1)), &mut Vec::new());
            }
            return;
        }
        // the caves of the larger planets, the old mine and the wet one: outside, just in, whoever
        // sleeps there awake, all of it at work, and by the bell or in there with a crew
        "mine" | "mine_boss" | "mine_works" | "mine_mouth" | "mine_bell" | "mine_raid"
        | "spring" | "spring_boss" | "spring_works" | "spring_mouth" | "spring_bell"
        | "spring_raid" | "spring_lake"
        // the lamp works under Nightcap: the same places, and the farm that its moths light
        | "metal" | "metal_boss" | "metal_works" | "metal_mouth" | "metal_bell" | "metal_raid"
        | "metal_farm" => {
            let wet = name.starts_with("spring");
            let dark = name.starts_with("metal");
            settled(
                world,
                if wet {
                    DRY
                } else if dark {
                    DARK
                } else {
                    MAIN
                },
            );
            seen(world);
            world.town.cogs = 60;
            world.lessons.skip("then");
            if wet {
                world.town.met[DRY as usize] = 1 << Who::Gasket as u32;
                world.water.works.level = 30.0;
                pipes(world, 6);
            }
            if dark {
                world.town.met[DARK as usize] = 1 << Who::Burr as u32;
                lamps(world);
            }
            if name.ends_with("bell") || name.ends_with("raid") {
                world.open_forge();
                crew(world);
                ready(world);
            }
            world.farmer.pos = world.mouth().expect("a cave") + vec2(-96.0, 56.0);
            match name {
                "mine_mouth" | "spring_mouth" | "metal_mouth" => {}
                "mine_bell" | "spring_bell" | "metal_bell" => {
                    world.farmer.pos = world.bell_front().unwrap_or(HOME) + vec2(-30.0, 14.0);
                }
                "metal_farm" => {
                    world.mine.visits = 1;
                    world.mine.cleared = true;
                    world.mine.ore = [9, 14, 5, 40];
                    world.moths_move_up();
                    world.farmer.pos = world.map().fields[0] + vec2(9.5 * T, 3.0 * ROW_PITCH);
                }
                "spring_lake" => {
                    world.mine.visits = 1;
                    world.mine.cleared = true;
                    world.water.works.spring = true;
                    world.water.works.lake = 1.0;
                    if let Some(well) = world.map().well {
                        world.farmer.pos = well.lake.0 + vec2(-120.0, 110.0);
                        world.town.told[Ask::Mast as usize].stage = Stage::Done;
                    }
                }
                _ => {
                    if name.ends_with("works") {
                        world.mine.cleared = true;
                        world.water.works.spring = wet;
                        for (i, work) in world.mine.works.iter_mut().enumerate() {
                            *work = Work {
                                bolts: BOLTS,
                                glass: [4.4, 7.0, 2.2, 5.0, 3.1][i % 5],
                                since: LONG,
                                ..Work::default()
                            };
                        }
                        world.mine.ore = [7, 12, 4, if dark { 20 } else { 0 }];
                        if dark {
                            world.moths_move_up();
                        }
                    }
                    if name.ends_with("boss") {
                        world.mine.pests = crate::waves(world.planet, 0);
                    }
                    if name.ends_with("raid") {
                        world.send_crew(&mut Vec::new());
                        world.crew_at_the_door();
                    }
                    world.mine.visits = 1;
                    world.farmer.pos = world.mouth().expect("a cave");
                    let door = crate::cave::door(crate::cave::floor(world.planet, 0));
                    world.enter(0, Way::Here, 0, door + vec2(0.0, -200.0));
                    if name.ends_with("boss")
                        && let Some(den) = &mut world.den
                    {
                        den.pos = crate::cave::spots(crate::cave::floor(world.planet, 0), "B")[0].1
                            + if wet {
                                vec2(10.0, 170.0)
                            } else if dark {
                                vec2(-40.0, 210.0)
                            } else {
                                vec2(-150.0, -6.0)
                            };
                    }
                    world.go(Scene::Cave);
                    world.farmer.facing = crate::Facing::Up;
                    return;
                }
            }
        }
        // the biology table: by it with things to try, its page, and a drop under its lens
        "lab" | "bench" | "lens" => {
            lab(world);
            let table = world.table().expect("a table");
            world.farmer.pos = table + vec2(-46.0, 34.0);
            world.farmer.facing = crate::Facing::Right;
            seen(world);
            if name != "lab" {
                world.cam = world.farmer.pos + vec2(0.0, -30.0);
                world.open_bench(&mut Vec::new());
                if name == "lens" {
                    let quirk = Quirk::Hasty;
                    world.lens = Some(crate::Lens::new(world.on_bench(), quirk, 1));
                    world.go(Scene::Lens);
                }
                return;
            }
        }
        // the robot bench: by it with parts and cogs, its page, a robot's weld, and a farm with
        // a crew of the farmer's own
        "parts" | "parts_page" | "parts_weld" | "crew" | "crew_orders" | "moss_crew" => {
            if name.starts_with("moss") {
                build(world, "meadow");
            } else {
                robots(world);
            }
            seen(world);
            // the mail and the cave are no news here
            world.mine.visits = 1;
            world.town.told[Ask::MailRound as usize].stage = Stage::Done;
            world.town.met[0] = 1;
            world.town.cogs = 60;
            world.lessons.skip("quirks");
            world.open_forge();
            if name.contains("crew") {
                crew(world);
            }
            let front = world.forge_front();
            world.farmer.pos = front + vec2(-10.0, 8.0);
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            match name {
                "parts_page" => {
                    world.open_forge_page(&mut Vec::new());
                    return;
                }
                "parts_weld" => {
                    let make = world.forge.draft.make();
                    world.weld = Some(Weld::robot(&mut world.rng, make));
                    world.scene = Scene::Weld;
                    return;
                }
                "crew_orders" => {
                    world.open_orders(Some(4), &mut Vec::new());
                    return;
                }
                "crew" | "moss_crew" => {
                    world.farmer.pos = vec2(12.6 * T, 14.0 * T);
                }
                _ => {}
            }
        }
        // metal at work: robots with bellies, shoes and grips of it, and a tractor on metal wheels
        // that plows and sows at once; its page at the bench; a piece half cut, and one to weld on
        "metal_work" | "metal_bench" | "metal_cut" | "metal_weld" => {
            use crate::Iron;
            build(world, "moss_crew");
            for told in ["build", "ring", "then"] {
                world.lessons.skip(told);
            }
            world.flown = 0b11111;
            world.mine.ore[crate::Ore::Metal as usize] = 130;
            if name == "metal_work" {
                for (i, r) in world.robots.iter_mut().enumerate() {
                    if let Some(make) = &mut r.made {
                        make.irons = [[0.94, 0.9, 0.0], [0.88, 0.7, 0.95]][i % 2];
                    }
                }
                world.forge.tractor = [0.95, 0.92];
                let on = world.crew().filter_map(|r| r.made);
                let spent: u32 = on.map(|make| world.metal_in(&make, [false; 3])).sum();
                world.forge.metal = spent + 32;
                world.mine.ore[crate::Ore::Metal as usize] = spent + 32 + 45;
                let at = vec2(15.0 * T, RING_Y + 14.0);
                for i in 11..34 {
                    let tile = &mut world.tiles[PLOT * 2 + i];
                    tile.clear();
                    tile.tilled = false;
                }
                world.tractor.pos = at;
                (world.tractor.strength, world.tractor.welds) = (20, 1);
                world.farmer.driving = true;
                world.farmer.pos = at;
                world.cam = at + vec2(0.0, -60.0);
            } else {
                world.open_smith(&mut Vec::new());
                world.pick = 0;
                let robot = world.crew().nth(1).map(|r| (r.id, r.made));
                world.forge.smith.on = robot.map(|r| r.0);
                if name == "metal_bench" {
                    if let Some(make) = world.robots.iter_mut().find_map(|r| r.made.as_mut()) {
                        make.irons = [0.93, 0.88, 0.0];
                    }
                    world.forge.metal = 16;
                    return;
                }
                let piece = crate::irons::Piece {
                    iron: Iron::Belly,
                    on: robot.map(|r| r.0),
                    make: robot.and_then(|r| r.1),
                    cut: None,
                    edge: Vec::new(),
                };
                let mut weld = Weld::iron(piece);
                if name == "metal_weld" {
                    weld.metal.fill(1.0);
                    weld.join();
                }
                world.weld = Some(weld);
                world.scene = Scene::Weld;
                return;
            }
        }
        // with a repair robot by the bench of each planet, and pans to mend
        "mend_on:0" | "mend_on:1" | "mend_on:2" | "mend_on:3" | "mend_on:4" => {
            settled(world, name[8..].parse().unwrap_or(0));
            seen(world);
            for told in ["build", "ring", "then", "chips"] {
                world.lessons.skip(told);
            }
            world.open_forge();
            crew(world);
            mender(world);
            world.tractor.strength = 40;
            world.farmer.pos = world.forge_front() + vec2(-90.0, 30.0);
        }
        // the repair robot: a torch about to be bought, a farm on which one has a good deal to
        // weld, its page at the bench with parts left for it, its order, landing on a farm that
        // it was left on, and at work between the lamps of Nightcap
        "mend_first" | "mend" | "mend_dark" | "mend_page" | "mend_metal" | "mend_orders"
        | "mend_away" => {
            if name == "mend_dark" {
                build(world, "metal_bell");
                world.farmer.pos = HOME;
            } else {
                build(world, if name == "mend_first" { "parts" } else { "moss_crew" });
            }
            for told in ["build", "ring", "then", "chips", "pups", "quirks", "next_crops"] {
                world.lessons.skip(told);
            }
            world.town.cogs = 40;
            world.forge.best = [0.92, 0.95, 0.0];
            if name == "mend_first" {
                world.tractor.strength = 0;
                return;
            }
            mender(world);
            match name {
                "mend_page" | "mend_metal" => {
                    world.forge.leaves = true;
                    world.robots.retain(|r| r.kind != Kind::Oiler);
                    let front = world.forge_front();
                    world.farmer.pos = front + vec2(-70.0, 18.0);
                    world.cam = world.farmer.pos + vec2(0.0, -30.0);
                    if name == "mend_metal" {
                        world.open_smith(&mut Vec::new());
                        world.pick = 0;
                        let first = world.crew().next().map(|r| r.id);
                        world.forge.smith.on = first;
                    } else {
                        world.open_forge_page(&mut Vec::new());
                        world.pick = crate::forge::WHO;
                    }
                    return;
                }
                "mend_orders" => {
                    let i = world.robots.iter().position(|r| r.kind == Kind::Mender);
                    world.open_orders(i, &mut Vec::new());
                    return;
                }
                "mend_away" => {
                    for r in &mut world.robots {
                        r.stays = true;
                    }
                    world.asked = 0b11111;
                    world.fly_to(0, [0; crate::CROPS]);
                    for _ in 0..60 * 300 {
                        world.step_afar(&mut Vec::new());
                    }
                    // and home again: what the torch did there and what the pans brought
                    world.fly_to(1, [0; crate::CROPS]);
                    world.landing = crate::LANDING;
                }
                _ => {}
            }
        }
        // chips for the robots' orders: the box just about to come, its first chip to be fitted,
        // and a farm that looks after itself by them, with the page that says how
        "chips_first" | "chips" | "smart" | "smart_page" | "smart_crew" => {
            build(
                world,
                if name == "smart_crew" {
                    "moss_crew"
                } else {
                    "meadow"
                },
            );
            if name == "chips_first" {
                // the fourth farm, and a few crops short of what brings the box
                world.flown |= 0b1100;
                let n = world.tuning.chips_at[1].saturating_sub(4);
                world.cargo = crate::Crops::pair(world.planet, [n / 2, n - n / 2]);
                [world.by_hand, world.by_robots] = [0, n];
            }
            seen(world);
            world.town.cogs = 14;
            for told in ["then", "pups", "quirks", "build", "ring", "next_short"] {
                world.lessons.skip(told);
            }
            if name != "chips_first" {
                world.open_chips();
                world.news = None;
            }
            if name.starts_with("smart") {
                world.lessons.skip("chips");
                smart(world);
            }
            world.farmer.pos = vec2(20.4 * T, 15.4 * T);
            match name {
                "chips" => {
                    world.open_orders(Some(2), &mut Vec::new());
                    world.choice.1 = world.robots[2].order.blanks(Kind::Planter).len() as u32;
                    return;
                }
                "smart_page" => {
                    world.open_orders(Some(2), &mut Vec::new());
                    return;
                }
                _ => {}
            }
        }
        // the crew: at the bell with four robots ready, before the cave is cleared and after; its
        // page; and in a floor with them
        "bell" | "bell_deep" | "bell_bed" | "bell_page" | "moss_bell" | "moss_deep"
        | "moss_bed" | "cellar" | "bedroom" | "raid" | "raid_bed" | "moss_raid" | "fetch" => {
            build(
                world,
                if name.starts_with("moss") {
                    "moss_crew"
                } else {
                    "crew"
                },
            );
            ready(world);
            for name in ["ring", "deep", "cave_fight", "cave_works"] {
                world.lessons.skip(name);
            }
            let deep = match name {
                "bell_deep" | "cellar" | "raid" | "moss_raid" | "moss_deep" => 1,
                "bedroom" | "raid_bed" | "bell_bed" | "moss_bed" => 2,
                "fetch" => 3,
                _ => 0,
            };
            for floor in 0..deep {
                world.mine.set_clear(floor);
                for (i, work) in world.mine.rigs_mut(floor).iter_mut().enumerate() {
                    *work = Work {
                        bolts: BOLTS,
                        glass: 3.0 + (i as f32 * 2.7) % 7.0,
                        since: LONG,
                        ..Work::default()
                    };
                }
            }
            world.farmer.pos = world.bell_front().unwrap_or(HOME) + vec2(-30.0, 14.0);
            world.cam = world.farmer.pos + vec2(0.0, -60.0);
            match name {
                "bell_page" => {
                    world.open_crew_page(&mut Vec::new());
                    return;
                }
                "cellar" | "bedroom" | "raid" | "raid_bed" | "moss_raid" => {
                    if name.contains("raid") {
                        world.send_crew(&mut Vec::new());
                        world.crew_at_the_door();
                    }
                    world.farmer.pos = world.mouth().expect("a cave");
                    let door = crate::cave::door(crate::cave::floor(world.planet, deep));
                    world.enter(deep, Way::Here, 0, door + vec2(0.0, -126.0));
                    world.go(Scene::Cave);
                    world.farmer.facing = crate::Facing::Up;
                    return;
                }
                _ => {}
            }
        }
        // a farm of quirky crops by day and by night, and on the second planet
        "quirks" | "quirks_night" | "moss_quirks" => {
            if name == "moss_quirks" {
                build(world, "meadow");
            } else {
                robots(world);
            }
            quirky(world);
            seen(world);
            if name == "quirks_night" {
                world.town.life.time = (Part::Night.begins() + 0.08) * world.tuning.day;
                world.settle_there();
            }
            world.farmer.pos = world.map().fields[0] + vec2(6.4 * T, 2.0 * T);
        }
        // twelve robots at work round a full field, one start for each planet
        "busy" | "busy_moss" | "busy_main" | "busy_dry" | "busy_dark" => {
            if name == "busy" {
                robots(world);
            } else {
                settled(world, 1 + ["moss", "main", "dry", "dark"].iter().position(|p| name.ends_with(p)).unwrap_or(0) as u32);
            }
            seen(world);
            crew(world);
            for r in &mut world.robots {
                // all in the field before the farmer
                r.order.field = 0;
            }
            if world.is_dark() {
                lamps(world);
            }
            for lesson in crate::LESSONS {
                world.lessons.skip(lesson.name);
            }
            world.farmer.pos = world.map().fields[0] + vec2(5.8 * T, 2.0 * ROW_PITCH + 34.0);
        }
        // a farm with as much of its own ground plowed as it holds, and robots for all of it
        "large" | "large_dry" | "large_dark" | "large_bench" | "large_orders" => {
            let planet = match name {
                "large_dry" => DRY,
                "large_dark" => DARK,
                _ => MAIN,
            };
            settled(world, planet);
            seen(world);
            crew(world);
            large(world);
            all_lamps(world);
            for lesson in crate::LESSONS {
                world.lessons.skip(lesson.name);
            }
            let page = match name {
                "large_bench" => World::open_forge_page,
                "large_orders" => |w: &mut World, e: &mut Vec<_>| w.open_orders(Some(13), e),
                _ => |_: &mut World, _: &mut Vec<_>| {},
            };
            world.scene = Scene::Farm;
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            page(world, &mut Vec::new());
            return;
        }
        // the planet that is all the farmer's own: the first landing on it, the farmer out on it
        // for the first time, what has become of it after weeks, its sewing machine, as much on it
        // as it can hold, and how it looks among the others
        "quilt_land" | "quilt_first" | "quilt" | "quilt_sew" | "quilt_seeds" | "quilt_large"
        | "quilt_stars" | "quilt_routes" | "quilt_new" => {
            pups(world, MAIN);
            crew(world);
            bean(world, "bean_farm");
            world.give_big_can();
            for lesson in crate::LESSONS {
                world.lessons.skip(lesson.name);
            }
            if name == "quilt_new" {
                world.quilt.open = true;
                world.landing = 0;
                world.cam = world.farmer.pos + vec2(0.0, -30.0);
                world.open_stars(false, &mut Vec::new());
                return;
            }
            crate::quilt_starts::lands(world);
            match name {
                "quilt_land" => world.landing = crate::LANDING,
                "quilt_first" => {}
                "quilt_large" => crate::quilt_starts::full(world),
                _ => crate::quilt_starts::grown(world),
            }
            if name == "quilt_sew" {
                world.farmer.pos = world.machine().unwrap_or(HOME) + vec2(-24.0, 44.0);
            }
            world.scene = Scene::Farm;
            world.cam = world.farmer.pos + vec2(0.0, -30.0);
            match name {
                "quilt_stars" => world.open_stars(false, &mut Vec::new()),
                "quilt_routes" => world.open_routes(None, &mut Vec::new()),
                "quilt_sew" => world.open_sewing(&mut Vec::new()),
                "quilt_seeds" => world.open_seeds(&mut Vec::new()),
                _ => {}
            }
            return;
        }
        // on the tractor on open ground between the stakes, with nothing plowed there yet
        "yard" | "yard_dry" | "yard_dark" => {
            let planet = match name {
                "yard" => MAIN,
                "yard_dry" => DRY,
                _ => DARK,
            };
            settled(world, planet);
            seen(world);
            world.tractor.welds = 1;
            world.tractor.strength = 400;
            let cell = if planet == DARK { (28, 14) } else { (30, 15) };
            world.tractor.pos = world.map().cell_at(cell) + vec2(24.0, 14.0);
            world.farmer.driving = true;
            world.farmer.pos = world.tractor.pos;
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
            world.rocket_was_filled(&mut Vec::new());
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

/// A farm at work on another planet, as if its farmer had flown there a while ago.
fn settled(world: &mut World, planet: u32) {
    world.planet = planet;
    world.town.folk = Town::new(planet).folk;
    world.mine = Mine::new(planet);
    world.flown |= 1;
    world.robots.clear();
    world.farmer.seed = world.pair()[0];
    world.farmer.basket = crate::Crops::pair(world.planet, [0, 0]);
    world.store = [0; crate::CROPS];
    robots(world);
    world.give_big_can();
    world.learn_then();
}

/// All the planets known, crops in each store, and three pups under way.
fn pups(world: &mut World, here: u32) {
    use crate::{At, Freight, Pup, Route};
    settled(world, here);
    seen(world);
    let orders: Vec<_> = world.robots.iter().map(|r| r.order).collect();
    for planet in (0..WILD as u32).filter(|&p| p != here) {
        world.fly_to(planet, [0; crate::CROPS]);
    }
    world.fly_to(here, [0; crate::CROPS]);
    for (r, order) in world.robots.iter_mut().zip(orders) {
        r.order = order;
        r.ordered = true;
        r.nap = None;
        r.age = 1000;
    }
    world.flown = 0b1111;
    world.news = None;
    world.farmer.big_basket = true;
    world.lessons.skip("then");
    world.farmer.pos = world.map().pad + vec2(-124.0, 30.0);
    world.farmer.facing = crate::Facing::Right;
    for planet in 0..WILD as u32 {
        let stock = [[96, 71], [64, 52], [38, 27], [22, 31], [18, 12]][nth(planet)];
        for (crop, n) in crate::Crop::pair(planet).into_iter().zip(stock) {
            if planet == here {
                world.store[crop as usize] = n;
            } else if let Some(left) = world.away.iter_mut().find(|l| l.planet == planet) {
                left.store[crop as usize] = n;
            }
        }
    }
    let far = if here == MAIN { 1 } else { MAIN };
    let way = world.crossing();
    let route = |what, from, to, full, until| Route {
        what,
        from,
        to,
        full,
        until,
    };
    for (route, at, load) in [
        (
            route(Freight::First, here, far, true, 1),
            At::Down { planet: here },
            0,
        ),
        (
            route(Freight::Both, 0, here, true, 1),
            At::Up {
                from: 0,
                to: here,
                gone: way.saturating_sub(300),
            },
            10,
        ),
        (
            route(Freight::Second, far, here, false, 3),
            At::Up {
                from: here,
                to: far,
                gone: way / 3,
            },
            0,
        ),
    ] {
        let mut pup = Pup {
            route,
            on: true,
            at,
            load: [0; crate::CROPS],
            sat: 0,
            brought: 0,
        };
        for crop in crate::Crop::pair(route.from) {
            pup.load[crop as usize] = load;
        }
        world.pups.push(pup);
    }
}

/// The skybean as far along as a start wants it, with what it gave until then, and crops from all
/// five farms in the store.
fn bean(world: &mut World, name: &str) {
    let grown = match name {
        "bean_last" | "bean_page_last" => 4,
        "bean_open" | "bean_farm" | "bean_stars" => crate::GROWTHS as u32,
        _ => 2,
    };
    world.bean = crate::Bean {
        came: true,
        planted: true,
        grown,
        seen: name == "bean_farm" || name == "bean_stars",
        carried: 120,
        ..crate::Bean::default()
    };
    for (i, hoop) in world.bean.hoops.iter_mut().enumerate() {
        if (i as u32) < grown {
            *hoop = [0.9, 0.7, 1.0, 0.8, 0.95][i];
        }
    }
    let wants = world.bean_wants();
    for crop in crate::Crop::ALL {
        let c = crop as usize;
        world.bean.given[c] = if name == "bean_last" {
            wants[c].saturating_sub(if c < 2 { 6 } else { 0 })
        } else {
            wants[c] * [8, 5, 6, 3, 10, 10, 2, 4, 1, 0][c] / 10
        };
        world.store[c] = [14, 9, 8, 12, 38, 27, 6, 11, 5, 7][c];
    }
    // three that look after a crate where nobody brings anything have time for it
    use crate::parts::{Body::*, Make, Mover::*};
    world.forge.mills = 3;
    world.forge.built = 3;
    world.open_forge();
    world.open_chips();
    world.crates[1] = crate::Crops::NONE;
    for (i, (body, mover)) in [(Thimble, Legs), (Barrel, Wheel), (Tin, Spring)]
        .into_iter()
        .enumerate()
    {
        let make = Make {
            body,
            mover,
            coat: [3, 1, 4][i],
            name: 4 + i as u8,
            clean: 0.95,
            irons: [0.0; 3],
        };
        let id = world.ids.next_id();
        let at = HOPPER + vec2(70.0 + i as f32 * 60.0, 30.0 - i as f32 * 44.0);
        let mut r = crate::Robot::built(id, Kind::Hauler, make, at);
        (r.ordered, r.nap, r.age) = (true, None, 1000);
        r.order.crate_ = 1;
        world.robots.push(r);
    }
    // the pup that came with its first growth brings whatever is asked for
    let mut pup = world.pups[0].clone();
    pup.route.what = crate::Freight::Asked;
    (pup.route.from, pup.route.to) = (DARK, world.planet);
    pup.at = crate::At::Up {
        from: DARK,
        to: world.planet,
        gone: world.crossing() / 2,
    };
    pup.load = [0; crate::CROPS];
    pup.load[crate::Crop::pair(DARK)[0] as usize] = 9;
    world.pups.push(pup);
}

/// So many rows on the pipes, the nearest to the tower first, each from the nearest that has
/// water.
fn pipes(world: &mut World, n: usize) {
    for _ in 0..n {
        let wrap = world.globe();
        let reach = world.hose_reach() - 24.0;
        let from = |w: &World| {
            let laid = w.water.works.laid.iter().map(|p| p.tap);
            std::iter::once(crate::TOWER)
                .chain(laid)
                .collect::<Vec<u8>>()
        };
        let mut best: Option<(f32, u8, u8)> = None;
        for start in from(world) {
            for tap in world.tap_ids() {
                let far = wrap.distance(world.source(start), world.source(tap));
                if !world.is_laid(tap as usize) && far < reach && best.is_none_or(|b| far < b.0) {
                    best = Some((far, start, tap));
                }
            }
        }
        let Some((_, start, tap)) = best else { return };
        world.take_hose(start, &mut Vec::new());
        world.lay_pipe(tap, &mut Vec::new());
        if let Some(run) = world.water.runs.last_mut() {
            run.age = LONG;
        }
    }
    world.fx.clear();
}

/// Four lamps out: two that stand by the first field, one by the long row, and one that strolls
/// along it. The second field has the lighthouse.
fn lamps(world: &mut World) {
    let [north, _] = world.map().fields;
    for (at, strolls) in [
        (north + vec2(1.5 * T, 2.0 * ROW_PITCH + 40.0), false),
        (north + vec2(4.5 * T, 2.0 * ROW_PITCH + 40.0), false),
        (vec2(12.0 * T, RING_Y + 40.0), false),
        (vec2(21.0 * T, RING_Y + 40.0), true),
    ] {
        world.set_lamp(at, strolls);
    }
}

/// Every lamp there is to buy, each stood where most crops sleep that no other wakes.
fn all_lamps(world: &mut World) {
    if !world.is_dark() {
        return;
    }
    world.night.works.more = crate::MORE_LAMPS as u32;
    let (wrap, reach) = (world.globe(), world.lamp_reach());
    let mut asleep: Vec<Vec2> = (0..world.tiles.len()).map(|t| world.tile_at(t)).collect();
    let n = world.racked();
    for _ in 0..n {
        let wakes = |at: Vec2, sleeper: Vec2| {
            let e = wrap.delta(at, sleeper);
            vec2(e.x / reach.x, e.y / reach.y).length() < 1.0
        };
        // over each of them, and under it
        let places = asleep
            .iter()
            .flat_map(|&t| [t + vec2(0.0, -36.0), t + vec2(0.0, 36.0)]);
        let best = places
            .map(|at| wrap.norm(at))
            .filter(|&at| world.lamp_fits(at))
            .max_by_key(|&at| asleep.iter().filter(|&&t| wakes(at, t)).count());
        let Some(at) = best else { return };
        world.set_lamp(at, false);
        asleep.retain(|&t| !wakes(at, t));
    }
}

/// Two fields with something at every stage.
fn growing(world: &mut World) {
    let [one, two] = world.pair();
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

/// The first box is open and every piece it has earned so far is in it, so none of them is news.
fn seen(world: &mut World) {
    world.decor.begun = true;
    for piece in crate::Set::Keepsakes.pieces() {
        if world.earned(piece) && world.decor.got[piece as usize] == 0 {
            world.decor.add(piece, 1);
        }
    }
}

/// The table out of its box, with the first quirk caught, crops in the basket and a pocketful.
fn lab(world: &mut World) {
    robots(world);
    let melon = world.pair()[0];
    let big = Quirks::of(&[Quirk::Big]);
    world.lab.caught[melon as usize] = big;
    world.lab.mix[melon as usize] = big;
    world.farmer.quirky = true;
    world.farmer.basket = crate::Crops::pair(world.planet, [4, 3]);
    world.farmer.odds.add(0, big, 4);
    for (n, find) in [2, 0, 1, 1, 1, 1, 0, 1].into_iter().zip(Find::ALL) {
        world.town.life.pocket[find as usize] = n;
        if n > 0 {
            world.town.life.known |= 1 << find as u32;
        }
    }
    world.town.met[0] = 0b11111;
    world.town.cogs = 20;
}

/// Every quirk growing, a row of each, and seed of two kinds.
fn quirky(world: &mut World) {
    let all = Quirks::of(&Quirk::ALL);
    world.lab.known = all;
    let [one, two] = world.pair();
    for (crop, mix) in [
        (one, [Quirk::Singing, Quirk::Big]),
        (two, [Quirk::Glowing, Quirk::Strolling]),
    ] {
        world.lab.caught[crop as usize] = all;
        world.lab.mix[crop as usize] = Quirks::of(&mix);
    }
    world.robots[2].order.what = What::QuirkyMelons;
    use Quirk::*;
    let rows = [
        [Singing, Singing],
        [Big, Glowing],
        [Hasty, Thrifty],
        [Glowing, Strolling],
        [Strolling, Hasty],
        [Thrifty, Big],
    ];
    for i in 0..world.tiles.len() {
        let row = if i < PLOT * 2 {
            i / COLS
        } else {
            (i - PLOT * 2) / 4 % 6
        };
        let tile = &mut world.tiles[i];
        if tile.crop.is_none() {
            tile.plant(if (i / COLS).is_multiple_of(2) {
                one
            } else {
                two
            });
            tile.stage = 3;
            tile.wet = 12.0;
        }
        if i < PLOT * 2 && i % 2 == 0 {
            tile.stage = crate::RIPE;
        }
        // half of them have only the first
        let mix = rows[row];
        tile.quirks = Quirks::of(if i % COLS < 3 { &mix[..1] } else { &mix });
        tile.since = 0.8 + (i % 5) as f32 * 0.6;
    }
}

/// All four robots at work, and the long row plowed.
pub fn robots(world: &mut World) {
    fields(world);

    let [one, two] = world.pair();
    let north = world.map().fields[0];
    for (i, kind) in Kind::WOKEN.into_iter().enumerate() {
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
    world.crates = [[9, 6], [4, 0]].map(|n| crate::Crops::pair(world.planet, n));
    world.cargo = crate::Crops::pair(world.planet, [41, 33]);
    world.store[one as usize] = 41;
    world.store[two as usize] = 33;
    world.by_hand = 30;
    world.by_robots = 44;
    world.open_lab();
    if world.planet > 0 {
        world.open_forge();
    }
    world.round = 1000;
    world.tractor.strength = 9;
    world.tractor.welds = 1;
}

/// Every tile plowed, and something at every stage on most of them.
fn fields(world: &mut World) {
    world.tiles = farm::field(world.map(), true);
    growing(world);
    let [one, two] = world.pair();
    for i in PLOT * 2..world.tiles.len() {
        world.tiles[i].plant(if i % 4 < 2 { one } else { two });
        world.tiles[i].stage = (i % 5) as u8;
        world.tiles[i].since = LONG;
        world.tiles[i].wet = (i * 7 % 18) as f32;
    }
}

/// Twelve robots on four planets, all of them at work, and the farmer on one of them. So many
/// steps have gone by since the farmer was last on the others.
fn farms(world: &mut World, here: u32, steps: u32) {
    pups(world, here);
    crew(world);
    for r in &mut world.robots {
        r.wear = 0.0;
        r.load = crate::Crops::NONE;
    }
    let mut all: Vec<Option<crate::Robot>> = std::mem::take(&mut world.robots)
        .into_iter()
        .map(Some)
        .collect();
    // by their place among the twelve: the farm underfoot has a picker short
    let teams: [&[usize]; WILD] = [&[4, 6, 9, 7], &[0, 2, 10], &[5, 1, 3], &[8, 11], &[]];
    let runs = std::mem::take(&mut world.water.runs);
    let mut away = std::mem::take(&mut world.away);
    for left in &mut away {
        world.trade_places(left);
        fields(world);
        if world.planet == DRY {
            world.water.works.level = 70.0;
            world.water.works.wheel = 3;
            pipes(world, 14);
        }
        if world.planet == DARK {
            lamps(world);
        }
        world.trade_places(left);
    }
    world.water.runs = runs;
    for (k, i) in teams[..]
        .iter()
        .enumerate()
        .flat_map(|(k, team)| team.iter().map(move |&i| (k, i)))
    {
        let Some(mut r) = all[i].take() else { continue };
        r.order.field = crate::orders::EVERY;
        r.order.crate_ = 0;
        r.order.what = What::Either;
        r.order.own = r.kind == Kind::Planter;
        // each was told on every planet, once
        let others = (0..WILD as u32).filter(|&p| p != k as u32);
        r.past = others.map(|p| (p, r.order)).collect();
        if k as u32 == here {
            world.robots.push(r);
        } else if let Some(left) = away.iter_mut().find(|l| l.planet == k as u32) {
            r.stays = true;
            r.ordered = true;
            r.pos = crate::map(left.planet).fields[0] + vec2(i as f32 * 20.0, T);
            left.robots.push(r);
        }
    }
    world.away = away;
    world.asked = 0b11111;
    world.fx.clear();
    for _ in 0..steps {
        world.step_afar(&mut Vec::new());
    }
}

/// Eight robots of parts at work beside the first four, no two alike, and five windmills.
fn crew(world: &mut World) {
    use crate::parts::{Body::*, Make, Mover::*};
    world.forge.mills = 5;
    world.forge.built = 8;
    let [north, south] = world.map().fields;
    for (i, (body, mover, kind, field, at)) in [
        (Thimble, Legs, Kind::Waterer, 1, south + vec2(1.0 * T, T)),
        (Barrel, Legs, Kind::Waterer, 2, vec2(20.0 * T, 18.6 * T)),
        (Tin, Spring, Kind::Picker, 0, north + vec2(4.0 * T, 1.5 * T)),
        (Barrel, Wheel, Kind::Hauler, 0, vec2(14.0 * T, 14.6 * T)),
        (Tin, Balloon, Kind::Picker, 2, vec2(24.0 * T, 19.2 * T)),
        (
            Thimble,
            Spring,
            Kind::Planter,
            1,
            south + vec2(4.0 * T, 2.0 * T),
        ),
        (Thimble, Wheel, Kind::Oiler, 0, vec2(13.4 * T, 16.0 * T)),
        (Barrel, Balloon, Kind::Hauler, 0, vec2(25.0 * T, 17.4 * T)),
    ]
    .into_iter()
    .enumerate()
    {
        let make = Make {
            body,
            mover,
            coat: (i % 6) as u8,
            name: i as u8,
            clean: [0.96, 0.9, 0.62, 1.0, 0.88, 0.93, 0.97, 0.7][i],
            irons: [0.0; 3],
        };
        let id = world.ids.next_id();
        let mut r = crate::Robot::built(id, kind, make, world.globe().norm(at));
        r.ordered = true;
        r.nap = None;
        r.age = 1000;
        r.wear = [0.1, 0.5, 0.2, 0.65, 0.3, 0.4, 0.0, 0.2][i];
        r.order.field = field;
        r.order.crate_ = u8::from(i == 4 || i == 7);
        r.order.pond = 1;
        if kind == Kind::Picker {
            r.load = crate::Crops::pair(world.planet, [3, 1]);
        }
        world.robots.push(r);
    }
}

/// Fields of the farmer's own on all the ground a farm can hold, with crops of every age on
/// them, as many robots more as there are fields to see to, and the farmer in the middle of it.
fn large(world: &mut World) {
    use crate::parts::{Body::*, Make, Mover::*};
    // from column to column and from row to row of the net
    let fields: &[[u8; 4]] = match world.planet {
        MAIN => &[
            [1, 14, 18, 16],
            [1, 18, 18, 20],
            [25, 14, 44, 16],
            [35, 10, 45, 13],
        ],
        DRY => &[[9, 14, 24, 16], [26, 14, 42, 17], [2, 11, 10, 11]],
        _ => &[[1, 14, 20, 15], [25, 14, 42, 15], [30, 8, 42, 11]],
    };
    let [one, two] = world.pair();
    let mut cells: Vec<(u8, u8)> = Vec::new();
    for &[a, top, b, bottom] in fields {
        cells.extend((top..=bottom).flat_map(|r| (a..=b).map(move |c| (c, r))));
    }
    // and on from there, over whatever lies beside them
    let open = world.map().open_cells();
    loop {
        for cell in cells {
            let Ok(i) = world.plow_cell(cell) else {
                continue;
            };
            let tile = &mut world.tiles[i];
            tile.plant(if cell.1 % 2 == 0 { one } else { two });
            tile.stage = ((usize::from(cell.0) * 3 + usize::from(cell.1) * 5) % 7).min(4) as u8;
            tile.since = LONG;
            tile.wet = f32::from((cell.0 % 18 * 7 + cell.1) % 18);
        }
        let beside = |&(c, r): &(u8, u8)| {
            let at = |cell| world.plowed_at(cell).is_some();
            world.may_plow((c, r)).is_ok()
                && (at((c + 1, r))
                    || c > 0 && at((c - 1, r))
                    || at((c, r + 1))
                    || r > 0 && at((c, r - 1)))
        };
        let more: Vec<(u8, u8)> = open.iter().copied().filter(beside).collect();
        if more.is_empty() {
            break;
        }
        cells = more;
    }
    let more = if world.planet == MAIN { 12 } else { 6 };
    let fields = world.own_fields();
    for i in 0..more {
        let kind = [Kind::Waterer, Kind::Picker, Kind::Planter, Kind::Hauler][i % 4];
        let make = Make {
            body: [Tin, Barrel, Thimble][i / 2 % 3],
            mover: [Legs, Wheel, Spring, Balloon][(i + i / 4) % 4],
            coat: (i * 5 % 6) as u8,
            name: 8 + i as u8,
            clean: 0.9,
            irons: [0.0; 3],
        };
        let field = fields[i % fields.len()];
        let own: Vec<usize> = (world.first_own()..world.tiles.len())
            .filter(|&t| world.field_of(t) == usize::from(field))
            .collect();
        let at = world.tile_at(own[(i * 29 + 7) % own.len()]) + vec2(24.0, 36.0);
        let id = world.ids.next_id();
        let mut r = crate::Robot::built(id, kind, make, world.globe().norm(at));
        (r.ordered, r.nap, r.age, r.can) = (true, None, 1000, 3);
        r.order.field = field;
        r.order.crate_ = (i / 4 % 2) as u8;
        world.robots.push(r);
    }
    world.farmer.pos = match world.planet {
        MAIN => vec2(11.0 * T, 17.4 * ROW_PITCH),
        DRY => vec2(21.0 * T, 15.2 * ROW_PITCH),
        _ => vec2(29.0 * T, 14.2 * ROW_PITCH),
    };
}

/// One with a torch among a crew: the tractor stands cracked by the long row, two robots have
/// poor seams, two have metal that could fit better, and there are pans by the bench.
fn mender(world: &mut World) {
    use crate::parts::{Body, Make, Mover};
    world.mine.ore[crate::Ore::Metal as usize] = 90;
    world.forge.best = [0.93, 0.95, 0.9];
    world.farmer.big_basket = true;
    let near = world.forge_front() + vec2(-60.0, 30.0);
    // in place of the last of the crew: there is a light for each and no more
    if let Some(last) = world.robots.iter().rposition(|r| r.made.is_some()) {
        world.robots.remove(last);
    }
    let make = Make {
        body: Body::Tin,
        mover: Mover::Legs,
        coat: 5,
        name: 1,
        clean: 0.95,
        irons: [0.0; 3],
    };
    let id = world.ids.next_id();
    let mut r = crate::Robot::built(id, Kind::Mender, make, near);
    (r.ordered, r.nap, r.age, r.can) = (true, None, 1000, 4);
    world.robots.push(r);
    for (i, r) in world
        .robots
        .iter_mut()
        .filter(|r| r.made.is_some())
        .enumerate()
    {
        if let Some(make) = &mut r.made
            && r.kind != Kind::Mender
        {
            make.clean = [0.96, 0.9, 0.42, 0.95, 0.3, 0.93, 0.97, 0.5][i];
            if i == 1 || i == 5 {
                make.irons[1] = 0.4;
            }
        }
    }
    let on = world.crew().filter_map(|r| r.made);
    world.forge.metal = on.map(|make| world.metal_in(&make, [false; 3])).sum();
    world.tractor.pos = vec2(20.0 * T, RING_Y - 70.0);
    (world.tractor.strength, world.tractor.welds) = (0, 1);
    world.pans.n = 2;
    world.pans.next = world.tuning.pan_post;
    world.farmer.pos = world.tractor.pos + vec2(-110.0, -40.0);
    world.cam = world.farmer.pos + vec2(60.0, -30.0);
}

/// The four that came with the rocket have chips, and a second order each or a rule: the planter
/// evens out the two crops, the picker sorts them into a crate each and begins with what the
/// rocket is short of, and the hauler goes first to the crate that is filling up.
fn smart(world: &mut World) {
    use crate::orders::{Order, Rule, Then, When};
    let told = |what, field, crate_, when, so| Order {
        what,
        field,
        crate_,
        then: Some(Then::Rest),
        rule: Some(Rule { when, so }),
        ..Order::first(Kind::Picker)
    };
    let any = What::Either;
    let orders = [
        (told(any, 3, 0, When::Needed, false), None),
        (
            told(What::Berries, 3, 1, When::Rocket, true),
            Some(told(What::Melons, 3, 0, When::Needed, false)),
        ),
        (
            told(What::Berries, 3, 0, When::Rocket, true),
            Some(told(What::Melons, 3, 0, When::Needed, false)),
        ),
        (
            told(any, 0, 1, When::BlueCrate, true),
            Some(Order {
                then: Some(Then::Go(1)),
                ..told(any, 0, 0, When::Needed, false)
            }),
        ),
    ];
    for (r, (order, also)) in world.robots.iter_mut().zip(orders) {
        r.order = order;
        r.also = also;
        r.load = crate::Crops::NONE;
    }
    // each crate with what the picker brings there
    world.crates = [[6, 0], [0, 9]].map(|n| crate::Crops::pair(world.planet, n));
}

/// Four of those eight, oiled and with their seats on the crew's page.
fn ready(world: &mut World) {
    let first = world.robots.len() - 8;
    let ids: Vec<u32> = world.robots[first..].iter().map(|r| r.id).collect();
    for r in &mut world.robots {
        r.wear = 0.0;
    }
    for (seat, i) in world.crew.who.iter_mut().zip([2, 5, 1, 6]) {
        *seat = Some(ids[i]);
    }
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
    world.town.met = [0b11111, 0, 0, 0, 0, 0];
    world.town.cogs = 57;
    world.farmer.basket = crate::Crops::pair(world.planet, [3, 5]);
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
    // the cave and the first box are no news by now, nor is what they have earned
    world.mine.visits = world.mine.visits.max(1);
    world.decor.begun = true;
    world.farmer.basket = crate::Crops::pair(world.planet, [0, 0]);
    for piece in crate::Set::Keepsakes.pieces() {
        if world.earned(piece) && world.decor.got[piece as usize] == 0 {
            world.decor.add(piece, 1);
        }
    }
}

/// The farmer beside somebody, who begins to speak.
fn speak(world: &mut World, who: Who) {
    let at = world.town.find(who).map_or(world.farmer.pos, |v| v.pos);
    world.farmer.pos = world.globe().norm(at + vec2(-40.0, 14.0));
    world.farmer.facing = crate::Facing::Right;
    world.cam = world.farmer.pos + vec2(0.0, -30.0);
    world.begin_talk(who, &mut Vec::new());
}

fn fill(world: &mut World) {
    world.cargo = crate::Crops::pair(world.planet, [world.goal(); 2]);
    for crop in world.crops().iter().copied() {
        world.store[crop as usize] = world.goal();
    }
    world.by_robots = world.goal() * 2 - world.by_hand;
    world.told_full = true;
    world.give_big_can();
    world.learn_then();
}

/// The farm with a garden before the rocket: what the first set can do.
fn decorated(world: &mut World) {
    use crate::Piece::*;
    robots(world);
    world.decor.begun = true;
    world.town.met[0] = 1;
    world.town.cogs = 64;
    world.farmer.pos = vec2(17.6 * T, 15.3 * T);
    let mut plan: Plan = vec![
        (Gate, 19.5, 16.75, 0, 0),
        (Lantern, 18.25, 16.25, 0, 0),
        (Lantern, 20.75, 16.25, 1, 0),
        (Bench, 23.0, 15.25, 0, 0),
        (FlowerBox, 24.5, 15.25, 0, 0),
        (Barrow, 18.75, 12.0, 0, 0),
        (StrawFriend, 12.75, 14.75, 0, 0),
    ];
    for k in 0..4 {
        plan.push((Picket, 20.5 + k as f32, 16.75, 0, 0));
        plan.push((Pavers, 19.5, 14.5 + k as f32, 0, 0));
    }
    set_out(world, plan);
    for (piece, n) in [(Picket, 5), (Pavers, 8), (FlowerBox, 1), (Lantern, 2)] {
        world.decor.add(piece, n);
    }
}

type Plan = Vec<(crate::Piece, f32, f32, u8, u8)>;

/// Sets pieces down for a start: each where the middle of its foot is in tiles, with its turn
/// and its paint.
fn set_out(world: &mut World, plan: Plan) {
    for (piece, x, y, turn, paint) in plan {
        world.decor.add(piece, 1);
        let at = vec2(x * T, y * T);
        let cell = crate::cell_for(world.globe(), piece, turn, at);
        if let Err(no) = world.put(piece, turn, paint, cell, &mut Vec::new()) {
            eprintln!("{piece:?} at {x}, {y}: {no:?}");
            continue;
        }
        if let Some(p) = world.decor.placed.last_mut() {
            p.since = LONG;
        }
    }
}

/// A farm of somebody who has been at it for weeks, with pieces of every set.
fn garden(world: &mut World) {
    use crate::Piece::*;
    robots(world);
    world.decor.begun = true;
    world.town.met[0] = 1;
    // the mail and the cave are no news here
    world.mine.visits = 1;
    world.town.told[Ask::MailRound as usize].stage = Stage::Done;
    world.town.cogs = 140;
    world.farmer.pos = vec2(20.2 * T, 15.6 * T);
    let mut plan: Plan = vec![
        // the square: a fountain, two benches and flags all round
        (Fountain, 21.0, 16.25, 0, 0),
        (Bench, 18.75, 17.5, 3, 2),
        (Bench, 23.25, 17.5, 1, 2),
        (FlagPole, 18.25, 15.75, 0, 2),
        (FlagPole, 23.75, 15.75, 0, 1),
        (FlagPole, 18.25, 19.25, 0, 1),
        (FlagPole, 23.75, 19.25, 0, 2),
        (FlowerBox, 20.0, 19.25, 0, 1),
        (FlowerBox, 22.0, 19.25, 0, 4),
        // the fair
        (Carousel, 27.5, 16.5, 0, 0),
        (Popcorn, 25.5, 16.5, 0, 0),
        (Striker, 30.0, 16.25, 0, 0),
        (Balloons, 25.25, 18.75, 0, 0),
        // tea by the picket fence
        (Parasol, 25.25, 11.5, 0, 0),
        (Gramophone, 27.0, 11.75, 0, 0),
        (StrawFriend, 23.25, 10.75, 0, 0),
        (Barrow, 23.25, 12.0, 0, 0),
        // the stargazers' corner
        (Telescope, 19.5, 10.75, 0, 0),
        (MoonSeat, 21.25, 10.75, 0, 0),
        (Orrery, 18.0, 10.75, 0, 0),
        // the robots' own yard
        (GardenBot, 12.75, 14.25, 0, 0),
        (Spinner, 12.25, 13.75, 0, 1),
        (TinLamp, 13.75, 14.75, 0, 0),
        (LittleRocket, 29.25, 18.75, 0, 0),
        (Lantern, 17.0, 19.0, 0, 0),
        (MoonLamp, 27.5, 13.75, 0, 0),
    ];
    for x in 0..6 {
        for y in 0..4 {
            if !(1..5).contains(&x) || !(1..3).contains(&y) {
                plan.push((Checkers, 18.5 + x as f32, 16.0 + y as f32, 0, 2));
            }
        }
    }
    for k in 0..5 {
        plan.push((Picket, 22.5 + k as f32, 12.75, 0, 0));
    }
    // what they have earned by now
    for piece in crate::Set::Keepsakes.pieces() {
        if world.earned(piece) {
            world.decor.add(piece, 1);
        }
    }
    set_out(world, plan);
}

/// As many pieces as a planet takes, of every kind, wherever they fit: what the drawing and the
/// farm have to stand.
fn crowded(world: &mut World) {
    use crate::Piece;
    robots(world);
    world.decor.begun = true;
    world.farmer.pos = vec2(20.2 * T, 15.6 * T);
    let mut rng = Rng::new(7);
    for i in 0..20_000 {
        let piece = Piece::ALL[i % Piece::ALL.len()];
        let turn = rng.range_i32(0, 4) as u8 % piece.card().turns;
        let cell = (rng.range_i32(0, 64) as u8, rng.range_i32(0, 56) as u8);
        if world.fits(piece, turn, cell).is_ok() {
            world.decor.add(piece, 1);
            let paint = if piece.card().paints {
                rng.range_i32(0, 6) as u8
            } else {
                0
            };
            world
                .put(piece, turn, paint, cell, &mut Vec::new())
                .expect("it fits");
        }
    }
}

/// What somebody has set out who had a whole planet to do it on.
pub(crate) fn own_garden(world: &mut World) {
    use crate::Piece::*;
    world.decor.begun = true;
    world.town.cogs = 140;
    let mut plan: Plan = vec![
        // by the rocket, on the way to the sewing machine
        (Lantern, 18.25, 18.25, 0, 0),
        (Carousel, 31.5, 17.5, 0, 0),
        (Popcorn, 34.5, 16.75, 0, 0),
        (Balloons, 29.0, 17.25, 0, 0),
        (Fountain, 15.5, 19.25, 0, 0),
        (Bench, 13.0, 19.0, 3, 2),
        (Parasol, 12.0, 16.75, 0, 0),
        (Gramophone, 13.5, 16.75, 0, 0),
        (Telescope, 24.5, 11.75, 0, 0),
        (MoonSeat, 26.0, 11.25, 0, 0),
        (GardenBot, 17.25, 17.0, 0, 0),
    ];
    for k in 0..7 {
        // the signpost stands in the middle of the path
        if !(2..4).contains(&k) {
            plan.push((Pavers, 21.5, 15.5 + k as f32, 0, 0));
        }
        plan.push((Picket, 23.5 + k as f32, 17.75, 0, 0));
    }
    set_out(world, plan);
}

/// Nothing set out yet, and some of everything in the box: a farm to try things on.
fn boxes(world: &mut World) {
    use crate::Piece;
    robots(world);
    world.decor.begun = true;
    world.town.met[0] = 1;
    // the mail and the cave are no news here
    world.mine.visits = 1;
    world.town.told[Ask::MailRound as usize].stage = Stage::Done;
    world.town.cogs = 200;
    world.farmer.pos = vec2(23.4 * T, 15.2 * T);
    for piece in Piece::ALL {
        let pack = piece.card().pack;
        let n = match pack {
            6 => 18,
            1 if matches!(piece.card().cost, crate::Cost::Earned(_)) => 1,
            _ => 2,
        };
        world.decor.add(piece, n);
    }
}
