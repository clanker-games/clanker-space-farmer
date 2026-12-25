//! The soil, and the farmer's own hands.

use crate::crop_art::{Crop, RIPE};
use crate::farmer_art::View;
use crate::planet::*;
use crate::robots::{Nap, bank};
use crate::weld::Weld;
use crate::{Event, Fly, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub tilled: bool,
    pub crop: Option<Crop>,
    /// 0, just planted, to ripe.
    pub stage: u8,
    /// Seconds into this stage; once ripe, until it drops a seed.
    pub grown: f32,
    /// Seconds until it is dry.
    pub wet: f32,
}

impl Tile {
    pub fn ripe(&self) -> Option<Crop> {
        self.crop.filter(|_| self.stage >= RIPE)
    }
    /// It would drink: something grows here.
    pub fn thirsty(&self) -> bool {
        self.crop.is_some() && self.stage < RIPE
    }
    pub fn clear(&mut self) {
        self.crop = None;
        self.stage = 0;
        self.grown = 0.0;
    }
    pub fn plant(&mut self, crop: Crop) {
        self.clear();
        self.crop = Some(crop);
    }
}

pub fn field(tilled_ring: bool) -> Vec<Tile> {
    (0..TILES)
        .map(|i| Tile {
            tilled: i < PLOT * 2 || tilled_ring,
            crop: None,
            stage: 0,
            grown: 0.0,
            wet: 0.0,
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

impl Facing {
    pub fn view(self) -> View {
        match self {
            Facing::Down => View::Front,
            Facing::Up => View::Back,
            _ => View::Side,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Farmer {
    pub pos: Vec2,
    pub facing: Facing,
    pub phase: f32,
    pub moving: f32,
    /// The seed in hand.
    pub seed: Crop,
    pub can: u32,
    pub basket: [u32; 2],
    /// Seconds left of the chore in hand.
    pub busy: f32,
    /// Seconds left of a wave.
    pub wave: f32,
    pub driving: bool,
}

impl Farmer {
    pub fn new(can: u32) -> Farmer {
        Farmer {
            pos: DOOR + vec2(-70.0, 34.0),
            facing: Facing::Down,
            phase: 0.0,
            moving: 0.0,
            seed: Crop::Melon,
            can,
            basket: [0, 0],
            busy: 0.0,
            wave: 0.0,
            driving: false,
        }
    }
    pub fn carries(&self) -> u32 {
        self.basket[0] + self.basket[1]
    }
}

/// What A would do, here and now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chore {
    Pick(u32),
    Plant(u32),
    Water(u32),
    Fill(u32),
    Tip,
    Drop(u32),
    Take(u32),
    Weld,
    Drive,
    Oil(u32),
    Launch,
}

/// What stops the nearest tile's chore, for the line that says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuck {
    CanEmpty,
    BasketFull,
    CrateFull,
    Growing,
}

impl World {
    /// The tile's chore, if the farmer can do it.
    fn tile_chore(&self, i: usize) -> Result<Chore, Option<Stuck>> {
        let tile = &self.tiles[i];
        if !tile.tilled {
            return Err(None);
        }
        if tile.ripe().is_some() {
            return if self.farmer.carries() < self.tuning.basket {
                Ok(Chore::Pick(i as u32))
            } else {
                Err(Some(Stuck::BasketFull))
            };
        }
        if tile.crop.is_none() {
            return Ok(Chore::Plant(i as u32));
        }
        // a wet tile needs nothing yet
        if tile.wet > self.tuning.wet * 0.35 {
            return Err(Some(Stuck::Growing));
        }
        if self.farmer.can > 0 {
            Ok(Chore::Water(i as u32))
        } else {
            Err(Some(Stuck::CanEmpty))
        }
    }

    /// The chore at hand: of all that is in reach, the nearest.
    pub fn chore(&self) -> Result<Chore, Option<Stuck>> {
        let f = &self.farmer;
        let wrap = self.tuning.wrap;
        let lean = match f.facing {
            Facing::Left => vec2(-1.0, 0.0),
            Facing::Right => vec2(1.0, 0.0),
            Facing::Up => vec2(0.0, -1.0),
            Facing::Down => vec2(0.0, 1.0),
        };
        let from = f.pos + lean * 14.0;
        let far = |at: Vec2| wrap.distance(from, at);
        if self.full() && far(DOOR) < 62.0 {
            return Ok(Chore::Launch);
        }
        if f.carries() > 0 && far(HOPPER) < 58.0 {
            return Ok(Chore::Tip);
        }
        for (c, &at) in CRATES.iter().enumerate() {
            let stock: u32 = self.crates[c].iter().sum();
            if far(at) < 48.0 && (f.carries() > 0 || stock > 0) {
                if f.carries() == 0 {
                    return Ok(Chore::Take(c as u32));
                }
                return if stock < self.tuning.crate_room {
                    Ok(Chore::Drop(c as u32))
                } else {
                    Err(Some(Stuck::CrateFull))
                };
            }
        }
        // the tractor is long: how far its side is
        let e = wrap.delta(from, self.tractor.pos);
        let tractor = vec2((e.x.abs() - 46.0).max(0.0), e.y).length();
        let mut best: Option<(f32, Result<Chore, Option<Stuck>>)> = None;
        for i in 0..TILES {
            let d = far(tile_at(i));
            if d > 60.0 || !self.tiles[i].tilled {
                continue;
            }
            let chore = self.tile_chore(i);
            // a tile that needs nothing is the last to be looked at
            let cost = d + if chore.is_ok() { 0.0 } else { 200.0 };
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, chore));
            }
        }
        if tractor < 48.0 && best.as_ref().is_none_or(|b| tractor < b.0) {
            return Ok(if self.tractor.broken() {
                Chore::Weld
            } else {
                Chore::Drive
            });
        }
        if let Some((_, Ok(chore))) = best {
            return Ok(chore);
        }
        for r in &self.robots {
            if r.wear > 0.4 && far(r.pos) < 46.0 {
                return Ok(Chore::Oil(r.id));
            }
        }
        if f.can < self.tuning.can {
            for (p, (at, r)) in PONDS.iter().enumerate() {
                let e = wrap.delta(*at, f.pos);
                if vec2(e.x / (r.x + 44.0), e.y / (r.y + 44.0)).length() < 1.0 {
                    return Ok(Chore::Fill(p as u32));
                }
            }
        }
        match best {
            Some((_, stuck)) => stuck,
            None => Err(None),
        }
    }

    /// Crops into the rocket.
    pub fn deliver(&mut self, load: [u32; 2], by_hand: bool, from: Vec2, events: &mut Vec<Event>) {
        for crop in Crop::ALL {
            let n = load[crop.index()];
            if n > 0 {
                self.cargo[crop.index()] += n;
                self.fly(crop, from, Fly::Rocket, n);
            }
        }
        let n = load[0] + load[1];
        if by_hand {
            self.by_hand += n;
        } else {
            self.by_robots += n;
        }
        self.gulp = 1.0;
        events.push(Event::Delivered { n, by_hand });
        while self.robots.len() < 4
            && self.cargo[0] + self.cargo[1] >= self.tuning.wakes[self.robots.len()]
        {
            let kind = crate::robot_art::Kind::ALL[self.robots.len()];
            self.wake(kind);
            events.push(Event::Woke { kind });
        }
        if self.full() && !self.told_full {
            self.told_full = true;
            events.push(Event::Full);
        }
    }

    pub fn step_farmer(&mut self, input: &Input, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let wrap = self.tuning.wrap;
        self.farmer.busy = (self.farmer.busy - DT).max(0.0);
        self.farmer.wave = (self.farmer.wave - DT).max(0.0);
        if self.farmer.driving {
            self.drive(input, blocks, events);
            return;
        }
        if pressed.b {
            self.farmer.seed = self.farmer.seed.other();
            events.push(Event::Swapped {
                crop: self.farmer.seed,
            });
        }
        let way = vec2(input.axis_x(), input.axis_y());
        let held_up = self.farmer.busy > self.tuning.chore * 0.45;
        if way != Vec2::ZERO && !held_up {
            let f = &mut self.farmer;
            f.pos = walk(
                wrap,
                blocks,
                f.pos,
                way.normalized() * (self.tuning.walk_speed * DT),
            );
            let was = f.phase;
            f.phase += DT * 12.5;
            f.moving = (f.moving + DT * 9.0).min(1.0);
            if (was / std::f32::consts::PI).floor() != (f.phase / std::f32::consts::PI).floor() {
                events.push(Event::Stepped);
            }
            f.facing = match (way.x != 0.0, way.x > 0.0, way.y > 0.0) {
                (true, true, _) => Facing::Right,
                (true, false, _) => Facing::Left,
                (false, _, true) => Facing::Down,
                (false, _, false) => Facing::Up,
            };
        } else {
            self.farmer.moving = (self.farmer.moving - DT * 9.0).max(0.0);
        }
        if !input.a || self.farmer.busy > 0.0 {
            return;
        }
        let Ok(chore) = self.chore() else { return };
        // held, A goes on with the row; what starts something else wants a press
        if !pressed.a
            && !matches!(
                chore,
                Chore::Pick(_) | Chore::Plant(_) | Chore::Water(_) | Chore::Fill(_) | Chore::Tip
            )
        {
            return;
        }
        self.farmer.busy = self.tuning.chore;
        let from = self.farmer.pos;
        match chore {
            Chore::Pick(i) => {
                let tile = &mut self.tiles[i as usize];
                if let Some(crop) = tile.ripe() {
                    tile.clear();
                    self.farmer.basket[crop.index()] += 1;
                    let at = tile_at(i as usize);
                    self.fly(crop, at, Fly::Farmer, 1);
                    events.push(Event::Picked {
                        crop,
                        by_hand: true,
                        x: at.x,
                        y: at.y,
                    });
                }
            }
            Chore::Plant(i) => {
                let crop = self.farmer.seed;
                self.tiles[i as usize].plant(crop);
                let at = tile_at(i as usize);
                events.push(Event::Planted {
                    crop,
                    by_hand: true,
                    x: at.x,
                    y: at.y,
                });
            }
            Chore::Water(i) => {
                self.tiles[i as usize].wet = self.tuning.wet;
                self.farmer.can -= 1;
                let at = tile_at(i as usize);
                self.splash(at);
                events.push(Event::Watered {
                    by_hand: true,
                    x: at.x,
                    y: at.y,
                });
            }
            Chore::Fill(p) => {
                self.farmer.can = self.tuning.can;
                self.fills += 1;
                self.farmer.busy = 0.45;
                let at = bank(self, p as usize, from);
                self.splash(at);
                events.push(Event::Filled {
                    by_hand: true,
                    x: from.x,
                    y: from.y,
                });
            }
            Chore::Tip => {
                let load = std::mem::take(&mut self.farmer.basket);
                self.farmer.busy = 0.35;
                self.deliver(load, true, from + vec2(0.0, -40.0), events);
            }
            Chore::Drop(c) => {
                let c = c as usize;
                let mut room = self
                    .tuning
                    .crate_room
                    .saturating_sub(self.crates[c].iter().sum());
                for crop in Crop::ALL {
                    let n = self.farmer.basket[crop.index()].min(room);
                    room -= n;
                    self.farmer.basket[crop.index()] -= n;
                    self.crates[c][crop.index()] += n;
                    if n > 0 {
                        self.fly(crop, from + vec2(0.0, -40.0), Fly::Crate(c as u32), n);
                    }
                }
                events.push(Event::Crated {
                    x: from.x,
                    y: from.y,
                });
            }
            Chore::Take(c) => {
                let c = c as usize;
                let mut room = self.tuning.basket;
                for crop in Crop::ALL {
                    let n = self.crates[c][crop.index()].min(room);
                    room -= n;
                    self.crates[c][crop.index()] -= n;
                    self.farmer.basket[crop.index()] += n;
                    if n > 0 {
                        self.fly(crop, CRATES[c], Fly::Farmer, n);
                    }
                }
                events.push(Event::Lifted {
                    x: from.x,
                    y: from.y,
                });
            }
            Chore::Weld => {
                self.weld = Some(Weld::new(&mut self.rng));
                self.scene = Scene::Weld;
                events.push(Event::WeldBegan);
            }
            Chore::Drive => {
                self.farmer.driving = true;
                events.push(Event::Engine);
            }
            Chore::Oil(id) => {
                if let Some(r) = self.robots.iter_mut().find(|r| r.id == id) {
                    r.wear = 0.0;
                    let (x, y) = (r.pos.x, r.pos.y);
                    events.push(Event::Oiled { robot: id, x, y });
                }
            }
            Chore::Launch => {
                self.scene = Scene::Launch;
                self.scene_age = 0;
                events.push(Event::Launched);
            }
        }
    }

    fn drive(&mut self, input: &Input, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let wrap = self.tuning.wrap;
        if (pressed.a || pressed.b) && self.farmer.busy <= 0.0 {
            self.get_off();
            return;
        }
        let mut way = vec2(input.axis_x(), input.axis_y());
        let e = wrap.delta(self.tractor.pos, vec2(self.tractor.pos.x, RING_Y + 14.0));
        // near the long row it settles onto it
        let on_row = e.y.abs() < 30.0;
        if on_row && way.y == 0.0 && way.x != 0.0 {
            way.y = (e.y / 24.0).clamp(-0.5, 0.5);
        }
        let k = &mut self.tractor;
        k.moving = way != Vec2::ZERO;
        if input.axis_x() != 0.0 {
            k.face = input.axis_x();
        }
        if k.moving {
            let was = k.pos;
            k.pos = walk(
                wrap,
                blocks,
                k.pos,
                way.normalized() * (self.tuning.drive_speed * DT),
            );
            k.roll += wrap.distance(was, k.pos) / 30.0;
        }
        k.down = on_row && input.axis_x() != 0.0;
        self.farmer.pos = wrap.norm(k.pos + vec2(0.0, 2.0));
        if k.down {
            let share = wrap.norm(k.pos + vec2(-k.face * 86.0, 0.0));
            let i = PLOT * 2 + ((share.x / T) as usize).min(RING - 1);
            if !self.tiles[i].tilled {
                self.tiles[i].tilled = true;
                self.tractor.strength = self.tractor.strength.saturating_sub(1);
                let at = tile_at(i);
                self.dust(at);
                events.push(Event::Plowed { x: at.x, y: at.y });
                if self.tiles[PLOT * 2..].iter().all(|t| t.tilled) {
                    events.push(Event::Round);
                    self.round = 1;
                } else if self.tractor.strength == 0 {
                    events.push(Event::Cracked { x: at.x, y: at.y });
                    self.get_off();
                }
            }
        }
    }

    fn get_off(&mut self) {
        self.farmer.driving = false;
        self.farmer.busy = 0.25;
        self.tractor.moving = false;
        self.tractor.down = false;
        self.farmer.pos = self
            .tuning
            .wrap
            .norm(self.tractor.pos + vec2(-8.0 * self.tractor.face, 26.0));
        self.farmer.facing = Facing::Down;
    }

    /// Left on the long row, the tractor rolls off it, so it stands on no tile.
    pub fn park(&mut self) {
        let e = self
            .tuning
            .wrap
            .delta(self.tractor.pos, vec2(self.tractor.pos.x, RING_Y));
        if !self.farmer.driving && e.y.abs() < 45.0 {
            self.tractor.pos = self
                .tuning
                .wrap
                .norm(self.tractor.pos - vec2(0.0, 70.0 * DT));
            self.tractor.roll += 1.4 * DT;
        }
    }

    /// Crops drink and grow, and a ripe one left alone drops a seed beside it.
    pub fn grow(&mut self, events: &mut Vec<Event>) {
        for i in 0..TILES {
            let tile = &mut self.tiles[i];
            tile.wet = (tile.wet - DT).max(0.0);
            let Some(crop) = tile.crop else { continue };
            if tile.stage < RIPE {
                if tile.wet > 0.0 {
                    tile.grown += DT;
                    if tile.grown >= self.tuning.stage {
                        tile.grown = 0.0;
                        tile.stage += 1;
                        if tile.stage == RIPE {
                            let at = tile_at(i);
                            events.push(Event::Ripened {
                                crop,
                                x: at.x,
                                y: at.y,
                            });
                        }
                    }
                }
                continue;
            }
            tile.grown += DT;
            if tile.grown < self.tuning.reseed {
                continue;
            }
            tile.grown = 0.0;
            for j in beside(i) {
                if self.tiles[j].tilled && self.tiles[j].crop.is_none() {
                    self.tiles[j].plant(crop);
                    let at = tile_at(j);
                    events.push(Event::Reseeded {
                        crop,
                        x: at.x,
                        y: at.y,
                    });
                    break;
                }
            }
        }
    }

    /// The robot nobody has told what to do, if there is one.
    pub fn waiting(&self) -> Option<&crate::robots::Robot> {
        self.robots
            .iter()
            .find(|r| !r.ordered && r.nap == Some(Nap::NoOrder))
    }
}

/// The tiles left and right of a tile in its row; the long row meets itself.
fn beside(i: usize) -> Vec<usize> {
    if i >= PLOT * 2 {
        let k = i - PLOT * 2;
        return vec![PLOT * 2 + (k + 1) % RING, PLOT * 2 + (k + RING - 1) % RING];
    }
    let mut out = Vec::new();
    if i % COLS + 1 < COLS {
        out.push(i + 1);
    }
    if !i.is_multiple_of(COLS) {
        out.push(i - 1);
    }
    out
}

/// The tractor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tractor {
    pub pos: Vec2,
    pub face: f32,
    pub roll: f32,
    pub moving: bool,
    /// The plow is in the ground.
    pub down: bool,
    /// Tiles it will plow before the weld gives.
    pub strength: u32,
    pub welds: u32,
}

impl Tractor {
    pub fn broken(&self) -> bool {
        self.strength == 0
    }
}
