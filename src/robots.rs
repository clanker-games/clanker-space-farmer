//! The robots at work. Each reads its order, picks a job nobody else has, and walks there.

use crate::crop_art::Crop;
use crate::lab::Odds;
use crate::looks::LONG;
use crate::orders::{EVERY, Order, What};
use crate::planet::*;
use crate::robot_art::Kind;
use crate::{Event, Fly, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Why a robot stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nap {
    NoOrder,
    NothingDry,
    NothingRipe,
    NoRoom,
    CrateFull,
    CrateEmpty,
    NotTen,
    NotPlowed,
}

impl Nap {
    pub fn says(self) -> &'static str {
        match self {
            Nap::NoOrder => "What should I do?",
            Nap::NothingDry => "All watered",
            Nap::NothingRipe => "Nothing is ripe",
            Nap::NoRoom => "Every tile is planted",
            Nap::CrateFull => "The crate is full",
            Nap::CrateEmpty => "The crate is empty",
            Nap::NotTen => "Waiting for ten",
            Nap::NotPlowed => "It needs plowing first",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Robot {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec2,
    /// 1 when it faces right, -1 left.
    pub face: f32,
    pub phase: f32,
    pub moving: f32,
    pub away: bool,
    pub order: Order,
    pub ordered: bool,
    /// The tile it has picked out.
    pub job: Option<u32>,
    /// The side of the tile it works from: -1 when it stands left of it.
    pub side: f32,
    /// How far through a chore it is, 0 when it is not at one.
    pub work: f32,
    pub can: u32,
    /// A waterer told "then" takes its places in turns, a canful each: this one is the next's.
    pub second: bool,
    pub load: [u32; 2],
    /// Which of them are quirky.
    pub odds: Odds,
    /// From 0, fresh, to 1: a worn robot is slow and never stops.
    pub wear: f32,
    pub nap: Option<Nap>,
    /// Steps since it came.
    pub age: u32,
    /// For the eye alone, as `looks.rs` says: seconds since it got its first order and since it
    /// was oiled, how much it is under way, and how far round it has turned.
    pub glad: f32,
    pub oiled: f32,
    pub run: f32,
    pub turn: f32,
    /// How far it goes in a radian of its phase.
    pub stride: Vec2,
}

impl Robot {
    pub fn new(id: u32, kind: Kind) -> Robot {
        Robot {
            id,
            kind,
            pos: DOOR,
            face: 1.0,
            phase: 0.0,
            moving: 0.0,
            away: false,
            order: Order::first(kind),
            ordered: false,
            job: None,
            side: -1.0,
            work: 0.0,
            can: 0,
            second: false,
            load: [0, 0],
            odds: Odds::default(),
            wear: 0.0,
            nap: Some(Nap::NoOrder),
            age: 0,
            glad: LONG,
            oiled: LONG,
            run: 0.0,
            turn: 1.0,
            stride: Vec2::ZERO,
        }
    }

    pub fn loaded(&self) -> u32 {
        self.load[0] + self.load[1]
    }

    /// The crop there is most of in its load.
    pub fn showing(&self, crops: [Crop; 2]) -> Option<(Crop, u32)> {
        let n = self.loaded();
        let crop = if self.load[0] >= self.load[1] {
            crops[0]
        } else {
            crops[1]
        };
        (n > 0).then_some((crop, n))
    }
}

impl World {
    /// The crate a place is nearest to.
    fn crate_at(&self, pos: Vec2) -> usize {
        let far = |c: usize| self.tuning.wrap.distance(pos, self.map().crates[c]);
        usize::from(far(1) < far(0))
    }

    /// How many of a crop in a crate a hauler told this much would take.
    fn stock_for(&self, what: What, c: usize, crop: Crop) -> u32 {
        let (all, odd) = (
            self.crates[c][crop.index()],
            self.crate_odds[c].of(crop.index()),
        );
        match what {
            What::Plain => all.saturating_sub(odd),
            _ if what.takes(crop, crate::Quirks::NONE) => all,
            _ => 0,
        }
    }
}

/// What it does this step.
enum Do {
    /// Walk there, then start the chore.
    Go(Vec2),
    Nap(Nap),
}

/// Of the tiles that pass, the one with the least of `cost`.
fn least(
    world: &World,
    robot: usize,
    field: u8,
    pass: impl Fn(usize) -> bool,
    cost: impl Fn(usize) -> f32,
) -> Option<u32> {
    let mut best = None;
    let mut low = f32::MAX;
    for tile in 0..TILES {
        if !(field == EVERY || field as usize == field_of(tile)) || !pass(tile) {
            continue;
        }
        if world.robots.iter().enumerate().any(|(i, r)| {
            i != robot && r.job == Some(tile as u32) && r.kind == world.robots[robot].kind
        }) {
            continue;
        }
        let cost = cost(tile);
        if cost < low {
            low = cost;
            best = Some(tile as u32);
        }
    }
    best
}

/// The tile it is at or the next one: of its own field first, then of the one it goes on to.
/// One waterer never gets a whole field wet enough to leave it, so it takes them in turns.
fn find(
    world: &World,
    robot: usize,
    pass: impl Fn(usize) -> bool,
    cost: impl Fn(usize) -> f32,
) -> Option<u32> {
    let r = &world.robots[robot];
    let (first, next) = (r.order.field, r.order.next_place());
    let ours = |tile: usize| {
        r.order.in_field(field_of(tile)) || next.is_some_and(|f| f as usize == field_of(tile))
    };
    let look = |field: u8| least(world, robot, field, &pass, &cost);
    // a job begun is a job done, wherever it is
    r.job
        .filter(|&t| ours(t as usize) && pass(t as usize))
        .or_else(|| next.filter(|_| r.second).and_then(look))
        .or_else(|| look(first))
        .or_else(|| next.and_then(look))
}

fn far(world: &World, robot: usize, tile: usize) -> f32 {
    world
        .tuning
        .wrap
        .distance(world.robots[robot].pos, world.map().tile_at(tile))
}

/// The bank of a pond nearest to a place.
pub fn bank(world: &World, pond: usize, from: Vec2) -> Vec2 {
    let (at, r) = world.map().ponds[pond];
    let e = world.tuning.wrap.delta(at, from);
    let q = vec2(e.x / r.x, e.y / r.y);
    let q = if q.length() < 0.01 {
        vec2(0.0, 1.0)
    } else {
        q.normalized()
    };
    at + vec2(q.x * (r.x + 18.0), q.y * (r.y + 20.0))
}

/// Whether a picker told to leave some for seed leaves this one.
pub fn left_for_seed(tile: usize) -> bool {
    tile % 4 == 1
}

fn plan(world: &mut World, i: usize) -> Do {
    let wrap = world.tuning.wrap;
    let r = &world.robots[i];
    if !r.ordered {
        return Do::Nap(Nap::NoOrder);
    }
    let (kind, order, pos) = (r.kind, r.order, r.pos);
    match kind {
        Kind::Waterer => {
            if r.can == 0 {
                world.robots[i].job = None;
                return Do::Go(bank(world, order.pond as usize, pos));
            }
            let low = world.tuning.wet * 0.45;
            let thirsty = |t: usize| world.tiles[t].thirsty() && world.tiles[t].wet < low;
            let job = find(world, i, thirsty, |t| {
                if order.own {
                    t as f32 * 1000.0 + far(world, i, t)
                } else {
                    world.tiles[t].wet * 60.0 + far(world, i, t)
                }
            });
            take(world, i, job, 34.0, -15.0).unwrap_or(Do::Nap(Nap::NothingDry))
        }
        Kind::Planter => {
            let empty = |t: usize| world.tiles[t].tilled && world.tiles[t].crop.is_none();
            let job = find(world, i, empty, |t| far(world, i, t));
            let nap = if order.field == 2 && !world.tiles[PLOT * 2..].iter().any(|t| t.tilled) {
                Nap::NotPlowed
            } else {
                Nap::NoRoom
            };
            take(world, i, job, 0.0, -4.0).unwrap_or(Do::Nap(nap))
        }
        Kind::Picker => {
            let at = world.map().crates[order.crate_ as usize];
            let full = r.loaded() >= world.tuning.picker_load;
            let ripe = |t: usize| {
                world.tiles[t].ripe().is_some_and(|crop| {
                    // what drops no seed is not left for it
                    let seeds = !crop.regrows();
                    order.what.takes(crop, world.tiles[t].quirks)
                        && !(order.own && seeds && left_for_seed(t))
                })
            };
            let job = if full {
                None
            } else {
                find(world, i, ripe, |t| far(world, i, t))
            };
            if job.is_none() && r.loaded() > 0 {
                let room = world.crate_room() > world.crates[order.crate_ as usize].iter().sum();
                world.robots[i].job = None;
                let side = if wrap.delta(at, pos).x < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let to = at + vec2(side * 36.0, 2.0);
                return if room || wrap.distance(pos, to) > 6.0 {
                    Do::Go(to)
                } else {
                    Do::Nap(Nap::CrateFull)
                };
            }
            take(world, i, job, 25.0, -13.0).unwrap_or(Do::Nap(Nap::NothingRipe))
        }
        Kind::Hauler => {
            if r.loaded() > 0 {
                return Do::Go(HOPPER + vec2(0.0, 10.0));
            }
            let stock = |c: u8| -> u32 {
                let of = |crop: Crop| world.stock_for(order.what, c as usize, crop);
                world.crops().map(of).iter().sum()
            };
            let enough = |c: u8| {
                stock(c)
                    >= if order.own {
                        world.tuning.hauler_load
                    } else {
                        1
                    }
            };
            // the other crate only while its own has no load for it
            let c = order
                .next_place()
                .filter(|&c| !enough(order.crate_) && enough(c))
                .unwrap_or(order.crate_);
            let there = stock(c);
            let to = world.map().crates[c as usize] + vec2(0.0, 3.0);
            if wrap.distance(pos, to) > 6.0 {
                return Do::Go(to);
            }
            if there == 0 {
                Do::Nap(Nap::CrateEmpty)
            } else if order.own && there < world.tuning.hauler_load {
                Do::Nap(Nap::NotTen)
            } else {
                Do::Go(to)
            }
        }
    }
}

/// Sets out for a tile, to stand `aside` of it and `behind`, so the crop stays in front.
fn take(world: &mut World, i: usize, job: Option<u32>, aside: f32, behind: f32) -> Option<Do> {
    let wrap = world.tuning.wrap;
    let map = world.map();
    let r = &mut world.robots[i];
    let Some(tile) = job else {
        r.job = None;
        return None;
    };
    let at = map.tile_at(tile as usize);
    if r.job != job {
        r.job = job;
        // from the side it comes from, once and for all
        r.side = if wrap.delta(at, r.pos).x < 0.0 {
            -1.0
        } else {
            1.0
        };
    }
    Some(Do::Go(at + vec2(r.side * aside, behind)))
}

pub fn step(world: &mut World, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
    let springs = if world.boon(crate::Ore::Curl) {
        world.tuning.curl_pace
    } else {
        1.0
    };
    for i in 0..world.robots.len() {
        world.robots[i].age += 1;
        let pace = 1.0 - world.tuning.wear_slows * world.robots[i].wear;
        // whoever is sung to works to the beat
        let pace = pace * world.to_the_beat(world.robots[i].pos);
        if world.robots[i].work > 0.0 {
            let was = world.robots[i].work;
            let r = &mut world.robots[i];
            r.work += DT * pace * springs / world.tuning.robot_chore;
            r.moving = 0.0;
            if r.kind == Kind::Planter {
                r.phase += DT * 1.6 * pace;
            }
            if was < 0.5 && world.robots[i].work >= 0.5 {
                half_way(world, i, events);
            }
            if world.robots[i].work >= 1.0 {
                world.robots[i].work = 0.0;
                finish(world, i, events);
            }
            continue;
        }
        match plan(world, i) {
            Do::Nap(nap) => {
                let r = &mut world.robots[i];
                r.nap = Some(nap);
                r.moving = 0.0;
                r.away = false;
                // out of the doorway while it waits for its first order
                if nap == Nap::NoOrder && r.age < 70 {
                    let k = i as f32;
                    let step = vec2(-0.55 - 0.42 * k, 0.62) * (pace * 60.0 * DT);
                    r.pos = world.tuning.wrap.norm(r.pos + step);
                    let turns = if r.kind == Kind::Planter { 1.6 } else { 9.0 };
                    r.phase += DT * turns;
                    r.stride = step / (DT * turns);
                    r.moving = 1.0;
                }
            }
            Do::Go(to) => go(world, i, blocks, to, pace),
        }
    }
    apart(world);
}

fn go(world: &mut World, i: usize, blocks: &[(Vec2, Vec2)], to: Vec2, pace: f32) {
    let wrap = world.tuning.wrap;
    let life = world.tuning.robot_life
        / if world.town.owns(crate::town::Good::Grease) {
            world.tuning.grease
        } else {
            1.0
        };
    // a fire of embers in their boilers
    let pace = pace
        * if world.boon(crate::Ore::Ember) {
            world.tuning.ember_pace
        } else {
            1.0
        };
    let speeds = world.tuning.robot_speed;
    let wind = world.tuning.wind;
    let map = world.map();
    let r = &mut world.robots[i];
    r.nap = None;
    r.wear = (r.wear + DT / life).min(1.0);
    let mut way = wrap.delta(r.pos, to);
    let flies = r.kind == Kind::Hauler;
    if way.length() <= 4.0 {
        r.moving = 0.0;
        r.away = false;
        r.work = 0.001;
        if let Some(job) = r.job {
            let x = wrap.delta(r.pos, map.tile_at(job as usize)).x;
            if x.abs() > 4.0 {
                r.face = x.signum();
            }
        }
        return;
    }
    let mut speed = speeds[r.kind as usize] * pace;
    if flies {
        // with the wind: always east, unless the way is up and down or nearly there
        if r.order.wind && way.x < -40.0 {
            way.x += W;
        }
        speed *= 1.0 + wind * (way.x / way.length());
    }
    let step = way * ((speed * DT).min(way.length()) / way.length());
    r.pos = if flies {
        wrap.norm(r.pos + step)
    } else {
        walk(wrap, blocks, r.pos, step)
    };
    r.moving = (r.moving + DT * 6.0).min(1.0);
    let turns = match r.kind {
        Kind::Planter => 1.6,
        // its wheel rolls just as far as it goes
        Kind::Picker => speeds[r.kind as usize] / (crate::robot_art::WHEEL * crate::view::SMALL),
        _ => 15.0,
    };
    r.phase += pace * DT * turns;
    r.stride = step / (pace * DT * turns);
    if way.x.abs() > 8.0 {
        r.face = way.x.signum();
    }
    r.away = way.y < -way.x.abs() * 1.4;
}

/// Two robots never stand in one place.
fn apart(world: &mut World) {
    let wrap = world.tuning.wrap;
    for i in 0..world.robots.len() {
        for j in 0..i {
            let (a, b) = (&world.robots[i], &world.robots[j]);
            if a.kind == Kind::Hauler || b.kind == Kind::Hauler || a.work > 0.0 && b.work > 0.0 {
                continue;
            }
            let e = wrap.delta(b.pos, a.pos);
            let d = vec2(e.x, e.y * 1.6).length();
            if d < 30.0 {
                let push = if d < 1.0 {
                    vec2(1.0, 0.0)
                } else {
                    e.normalized()
                } * 0.9;
                if world.robots[i].work <= 0.0 {
                    world.robots[i].pos = wrap.norm(world.robots[i].pos + push);
                }
                if world.robots[j].work <= 0.0 {
                    world.robots[j].pos = wrap.norm(world.robots[j].pos - push);
                }
            }
        }
    }
}

/// The middle of a chore: the crop leaves the ground.
fn half_way(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let r = &world.robots[i];
    let Some(tile) = r.job.map(|job| job as usize) else {
        return;
    };
    match r.kind {
        Kind::Picker => {
            if let Some((crop, n, quirks)) = world.reap(tile) {
                world.robots[i].load[crop.index()] += n;
                world.robots[i].odds.add(crop.index(), quirks, n);
                world.robots[i].job = None;
                world.clods(world.map().tile_at(tile), 4, 0.0);
                events.push(Event::Picked {
                    crop,
                    by_hand: false,
                    x: world.map().tile_at(tile).x,
                    y: world.map().tile_at(tile).y,
                });
            }
        }
        Kind::Planter => {
            if world.tiles[tile].tilled && world.tiles[tile].crop.is_none() {
                let row = if field_of(tile) == 2 {
                    tile
                } else {
                    row_of(tile)
                };
                let crop = r.order.plants(row, world.crops());
                let quirks = if r.order.plants_quirky(row) {
                    world.lab.mix(crop)
                } else {
                    crate::Quirks::NONE
                };
                world.tiles[tile].plant_quirky(crop, quirks);
                world.clods(world.map().tile_at(tile) + vec2(0.0, 2.0), 3, 0.0);
                events.push(Event::Planted {
                    crop,
                    by_hand: false,
                    x: world.map().tile_at(tile).x,
                    y: world.map().tile_at(tile).y,
                });
            }
            world.robots[i].job = None;
        }
        _ => {}
    }
}

fn finish(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let wet = world.stays_wet();
    let r = &world.robots[i];
    let (pos, order) = (r.pos, r.order);
    match r.kind {
        Kind::Waterer => {
            if let Some(tile) = r.job.map(|job| job as usize) {
                let at = world.map().tile_at(tile);
                world.tiles[tile].wet = wet;
                let r = &mut world.robots[i];
                r.can = r.can.saturating_sub(1);
                r.second ^= r.can == 0;
                r.job = None;
                events.push(Event::Watered {
                    by_hand: false,
                    x: at.x,
                    y: at.y,
                });
            } else {
                world.robots[i].can = world.tuning.robot_can;
                events.push(Event::Filled {
                    by_hand: false,
                    x: pos.x,
                    y: pos.y,
                });
            }
        }
        Kind::Picker => {
            // at the crate; a pick was done half way
            let c = order.crate_ as usize;
            let near = world.tuning.wrap.distance(pos, world.map().crates[c]) < 60.0;
            if near && r.job.is_none() && r.loaded() > 0 {
                let mut room = world
                    .crate_room()
                    .saturating_sub(world.crates[c].iter().sum());
                for crop in world.crops() {
                    let had = world.robots[i].load[crop.index()];
                    let n = had.min(room);
                    room -= n;
                    let odds = world.robots[i].odds.shift(crop.index(), n, had);
                    world.crate_odds[c].join(odds);
                    world.robots[i].load[crop.index()] -= n;
                    world.crates[c][crop.index()] += n;
                    if n > 0 {
                        world.fly(crop, pos + vec2(0.0, -40.0), Fly::Crate(c as u32), n);
                        world.thuds[c] = -0.4;
                    }
                }
                events.push(Event::Crated { x: pos.x, y: pos.y });
            }
        }
        Kind::Hauler => {
            if r.loaded() > 0 {
                let load = r.load;
                world.robots[i].load = [0, 0];
                world.deliver(load, false, pos + vec2(0.0, -20.0), events);
            } else {
                let c = world.crate_at(pos);
                let mut room = world.tuning.hauler_load;
                // first what the rocket still lacks
                let mut crops = world.crops();
                crops.sort_by_key(|&crop| world.cargo[crop.index()] >= world.goal());
                for crop in crops {
                    let had = world.crates[c][crop.index()];
                    let n = world.stock_for(order.what, c, crop).min(room);
                    if n > 0 {
                        room -= n;
                        let odds = world.crate_odds[c].shift(crop.index(), n, had);
                        world.robots[i].odds.join(odds);
                        world.crates[c][crop.index()] -= n;
                        world.robots[i].load[crop.index()] += n;
                    }
                }
                if world.robots[i].loaded() > 0 {
                    world.thuds[c] = 0.0;
                    events.push(Event::Lifted { x: pos.x, y: pos.y });
                }
            }
        }
        Kind::Planter => {}
    }
}
