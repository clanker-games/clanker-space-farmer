//! The soil, and the farmer's own hands.

use crate::crop_art::{Crop, RIPE};
use crate::crops::Crops;
use crate::farmer_art::{Act, View};
use crate::folk_art::Who;
use crate::lab::{Odds, Quirk, Quirks, SILENT};
use crate::looks::LONG;
use crate::planet::*;
use crate::robots::{Nap, bank};
use crate::town_art::House;
use crate::weld::Weld;
use crate::{Event, Fly, Mote, Scene, World};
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
    /// Seconds since its crop last changed: how it stands, wet or dry.
    pub since: f32,
    /// Times this plant has been picked: one that grows back is spent in the end.
    pub picks: u32,
    /// What it was given at the biology table.
    pub quirks: Quirks,
    /// Seconds since it last sang.
    pub sang: f32,
    /// Seconds it still grows by the light it has had, where it is always night.
    #[serde(default)]
    pub lit: f32,
}

impl Tile {
    /// Grass, or soil with nothing in it.
    pub fn bare() -> Tile {
        Tile {
            tilled: false,
            crop: None,
            stage: 0,
            grown: 0.0,
            wet: 0.0,
            since: LONG,
            picks: 0,
            quirks: Quirks::NONE,
            sang: SILENT,
            lit: 0.0,
        }
    }

    pub fn ripe(&self) -> Option<Crop> {
        self.crop.filter(|_| self.stage >= RIPE)
    }
    /// It would drink: something grows here.
    pub fn thirsty(&self) -> bool {
        self.crop.is_some_and(Crop::drinks) && self.stage < RIPE
    }
    pub fn clear(&mut self) {
        self.lit = 0.0;
        self.crop = None;
        self.stage = 0;
        self.grown = 0.0;
        self.picks = 0;
        self.quirks = Quirks::NONE;
        self.sang = SILENT;
    }
    /// Takes the ripe crop: the plant goes with it, unless it grows back.
    pub fn pick(&mut self, vine_picks: u32) -> Option<Crop> {
        let crop = self.ripe()?;
        self.picks += 1;
        if crop.regrows() && self.picks < vine_picks {
            // half grown again, its leaves still on it
            self.stage = RIPE / 2;
            self.grown = 0.0;
            self.since = 0.0;
        } else {
            self.clear();
        }
        Some(crop)
    }
    pub fn plant(&mut self, crop: Crop) {
        self.clear();
        self.crop = Some(crop);
        self.since = 0.0;
    }
    pub fn plant_quirky(&mut self, crop: Crop, quirks: Quirks) {
        self.plant(crop);
        self.quirks = quirks;
    }
}

pub fn field(map: &Places, tilled_ring: bool) -> Vec<Tile> {
    (0..map.tiles())
        .map(|i| Tile {
            tilled: i < PLOT * 2 || tilled_ring,
            ..Tile::bare()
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
    /// It is of the quirky kind, as the biology table has it now.
    pub quirky: bool,
    pub can: u32,
    /// The can in hand is the big one.
    pub big_can: bool,
    pub big_basket: bool,
    pub basket: Crops,
    /// Which of them are quirky.
    pub odds: Odds,
    /// Seconds left of the chore in hand.
    pub busy: f32,
    /// Seconds left of a wave.
    pub wave: f32,
    pub driving: bool,
    /// For the eye alone, as `looks.rs` says: the chore last begun and the seconds since, the
    /// seconds with nothing to do, and since the walk last stopped or turned round.
    pub act: Act,
    pub tipped: Crops,
    pub spent: f32,
    pub idle: f32,
    pub still: f32,
    /// How far the walk goes in a radian of its phase.
    pub stride: Vec2,
}

impl Farmer {
    pub fn new(can: u32) -> Farmer {
        Farmer {
            pos: DOOR + vec2(-70.0, 34.0),
            facing: Facing::Down,
            phase: 0.0,
            moving: 0.0,
            seed: Crop::Melon,
            quirky: false,
            can,
            big_can: false,
            big_basket: false,
            basket: Crops::NONE,
            odds: Odds::default(),
            busy: 0.0,
            wave: 0.0,
            driving: false,
            act: Act::None,
            tipped: Crops::NONE,
            spent: LONG,
            idle: 0.0,
            still: LONG,
            stride: Vec2::ZERO,
        }
    }
    pub fn carries(&self) -> u32 {
        self.basket.sum()
    }

    /// The legs of one step of a walk, at `speed` and so many times as quick as at first:
    /// whether a foot came down.
    pub(crate) fn stride_out(
        &mut self,
        way: Vec2,
        speed: f32,
        quick: f32,
        events: &mut Vec<Event>,
    ) -> bool {
        use std::f32::consts::PI;
        let steps = STEPS * quick;
        let (was, faced) = (self.phase, self.facing);
        self.phase += DT * steps;
        self.stride = way.normalized() * (speed / steps);
        self.moving = (self.moving + DT * 9.0).min(1.0);
        let stepped = (was / PI).floor() != (self.phase / PI).floor();
        if stepped {
            events.push(Event::Stepped);
        }
        self.facing = match (way.x != 0.0, way.x > 0.0, way.y > 0.0) {
            (true, true, _) => Facing::Right,
            (true, false, _) => Facing::Left,
            (false, _, true) => Facing::Down,
            (false, _, false) => Facing::Up,
        };
        if self.facing != faced && self.moving > 0.8 {
            self.still = 0.0;
        }
        stepped
    }

    /// The legs of one step of standing still.
    pub(crate) fn stand(&mut self) {
        if self.moving >= 0.9 {
            self.still = 0.0;
        }
        self.moving = (self.moving - DT * 9.0).max(0.0);
    }
}

/// Which way the front of a side view is; 0 seen from the front or the back.
fn lean_x(facing: Facing) -> f32 {
    match facing {
        Facing::Left => -1.0,
        Facing::Right => 1.0,
        _ => 0.0,
    }
}

/// Radians of the walk in a second: two steps to a turn.
pub(crate) const STEPS: f32 = 12.5;

/// The pump's place among the ponds.
const PUMP: u32 = 9;
/// And the lake's, once it is back.
const LAKE: u32 = 8;

/// What A would do, here and now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Chore {
    Pick(u32),
    Plant(u32),
    Water(u32),
    /// At a pond, or at the pump in town.
    Fill(u32),
    Tip,
    Drop(u32),
    Take(u32),
    Weld,
    Drive,
    Oil(u32),
    Launch,
    /// The rocket flies: the star map.
    Fly,
    Talk(Who),
    /// A decoration, by its number.
    Touch(u32),
    Shop,
    /// Through a door.
    GoIn(House),
    /// The one thing there is to use in a house.
    Use(House),
    Stall,
    Board,
    /// What waits in the mailbox, or what was read before.
    Mail,
    /// In with everybody, of an evening.
    Join,
    /// In at the mouth of the cave.
    Enter,
    /// The biology table.
    Lab,
    /// The robot bench.
    Forge,
    /// The bell for the crew.
    Ring,
    /// The pups' landing rings.
    Routes,
    /// Take the end of a hose, at the tower or at a tap that has water.
    Hose(u8),
    /// The hose in hand goes on a tap.
    Lay(u8),
    /// The hose goes back where it came from.
    Coil,
    /// A larger wheel for the pump, for so many cogs.
    Wheel(u32),
    /// A lamp off the rack, or one that stands about, by its number.
    Unhook,
    Lift(u8),
    /// The lamp in hand goes on the ground, or back on the rack.
    Stand,
    Hang,
    /// One lamp more, or a larger lens for the lighthouse, for so many cogs.
    MoreLamp(u32),
    Lens(u32),
    /// The bean goes in the ground, its page, its next hoop, and a look at the flower.
    PlantBean,
    Bean,
    Hoop,
    Flower,
    /// The sewing machine's page.
    Sew,
}

/// What stops the nearest tile's chore, for the line that says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuck {
    CanEmpty,
    BasketFull,
    CrateFull,
    Growing,
    /// Too few crops in the basket for a pie.
    NoFilling,
    /// Burr has no pan to mend yet.
    NoPan,
    NothingToSend,
    NoRobots,
    NoneWorn,
    /// It costs this many.
    Cogs(u32),
    /// Nobody goes into the cave with empty hands.
    NoWrench,
    /// The table's box is shut until the rocket holds this many crops.
    Shut([u32; 2]),
    /// The robot bench, before so many crops.
    Nailed([u32; 2]),
    /// Nobody was built yet who would come at the bell.
    NoCrew,
    /// There is nothing yet to put about the room.
    NoBox,
    /// A hose in hand, and no tap near.
    Hosing,
    /// The tower has run dry.
    TowerDry,
    /// The pump has the largest wheel there is.
    BestWheel,
    /// What grows here has no light to grow by.
    Asleep,
    /// A lamp in hand, and no room for it here.
    NoStand,
    /// Every lamp there is to have is out.
    AllLamps,
    /// The lighthouse has the largest lens there is.
    BestLens,
    /// Nothing grows on the skybean's plot yet.
    BarePlot,
}

impl World {
    /// The tile's chore, if the farmer can do it.
    fn tile_chore(&self, i: usize) -> Result<Chore, Option<Stuck>> {
        let tile = &self.tiles[i];
        if !tile.tilled {
            return Err(None);
        }
        if tile.ripe().is_some() {
            return if self.farmer.carries() < self.basket_room() {
                Ok(Chore::Pick(i as u32))
            } else {
                Err(Some(Stuck::BasketFull))
            };
        }
        if tile.crop.is_none() {
            return Ok(Chore::Plant(i as u32));
        }
        // a wet tile needs nothing yet, and some crops never do
        if !tile.thirsty() || tile.wet > self.tuning.wet * 0.35 {
            return Err(Some(if self.sleeps(i) {
                Stuck::Asleep
            } else {
                Stuck::Growing
            }));
        }
        if self.farmer.can > 0 {
            Ok(Chore::Water(i as u32))
        } else {
            Err(Some(Stuck::CanEmpty))
        }
    }

    /// The chore at hand: of all that is in reach, the nearest.
    pub fn chore(&self) -> Result<Chore, Option<Stuck>> {
        if let Some(inside) = &self.inside {
            return self.room_chore(inside);
        }
        let f = &self.farmer;
        let lean = match f.facing {
            Facing::Left => vec2(-1.0, 0.0),
            Facing::Right => vec2(1.0, 0.0),
            Facing::Up => vec2(0.0, -1.0),
            Facing::Down => vec2(0.0, 1.0),
        };
        let from = f.pos + lean * 14.0;
        // with a hose in hand there is one thing to do
        if self.water.hose.is_some() {
            return match self.tap_at_hand(from).or(self.tap_at_hand(f.pos)) {
                Some(tap) => Ok(Chore::Lay(tap)),
                None if self.by_its_start(f.pos) => Ok(Chore::Coil),
                None => Err(Some(Stuck::Hosing)),
            };
        }
        // and so there is with a lamp
        if self.night.held {
            return if self.by_the_rack(from) || self.by_the_rack(f.pos) {
                Ok(Chore::Hang)
            } else if self.lamp_spot().is_some() {
                Ok(Chore::Stand)
            } else {
                Err(Some(Stuck::NoStand))
            };
        }
        // the place kept for you of an evening goes before all else
        let far = |at: Vec2| self.globe().distance(f.pos, at);
        if !self.has_joined() && self.kept_seat().is_some_and(|at| far(at) < 34.0) {
            return Ok(Chore::Join);
        }
        match self.at_hand(from) {
            // whoever has nothing new to say is in nobody's way
            Some((_, who)) if !self.has_news(who) => {
                self.chore_beside(from, None).or(Ok(Chore::Talk(who)))
            }
            Some((near, who)) if near < 26.0 && !self.full() => Ok(Chore::Talk(who)),
            folk => self.chore_beside(from, folk),
        }
    }

    /// The chore at hand with somebody standing by.
    fn chore_beside(&self, from: Vec2, folk: Option<(f32, Who)>) -> Result<Chore, Option<Stuck>> {
        let f = &self.farmer;
        let wrap = self.globe();
        let far = |at: Vec2| wrap.distance(from, at);
        if self.full() && far(DOOR) < 62.0 {
            return Ok(Chore::Launch);
        }
        if f.carries() > 0 && far(HOPPER) < 58.0 {
            return Ok(Chore::Tip);
        }
        // once any rocket was filled it flies from everywhere, so nobody is ever stranded on a
        // planet with the robots on another
        if self.flown != 0 && far(DOOR) < 46.0 {
            return Ok(Chore::Fly);
        }
        if !self.pups.is_empty() && self.by_the_rings(from) {
            return Ok(Chore::Routes);
        }
        if self.mouth().is_some_and(|at| far(at) < 58.0) {
            return if self.wrench() {
                Ok(Chore::Enter)
            } else {
                Err(Some(Stuck::NoWrench))
            };
        }
        for (c, &at) in self.map().crates.iter().enumerate() {
            let stock: u32 = self.crates[c].sum();
            if far(at) < 48.0 && (f.carries() > 0 || stock > 0) {
                if f.carries() == 0 {
                    return Ok(Chore::Take(c as u32));
                }
                return if stock < self.crate_room() {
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
        for i in 0..self.tiles.len() {
            let d = far(self.tile_at(i));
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
        // a tap is right beside a row: whichever is nearer
        if let Some(hose) = self.hose_at_hand(f.pos)
            && best
                .as_ref()
                .is_none_or(|b| wrap.distance(f.pos, self.source(hose)) < b.0)
        {
            return Ok(Chore::Hose(hose));
        }
        // whoever stops right at a lamp means the lamp, and whoever walks past it the row
        if f.moving < 0.2
            && let Some(lamp) = self.lamp_at_hand(f.pos, 16.0)
        {
            return Ok(Chore::Lift(lamp as u8));
        }
        if let Some((_, Ok(chore))) = best {
            return Ok(chore);
        }
        if let Some(lamp) = self.lamp_at_hand(f.pos, 40.0) {
            return Ok(Chore::Lift(lamp as u8));
        }
        // a door, the stall and the board, all in town
        if let Some(house) = self.door_at_hand() {
            return Ok(Chore::GoIn(house));
        }
        // somebody right before you goes before what they stand by
        let first = |at: f32, reach: f32| at < reach && folk.is_none_or(|(near, _)| at < near);
        if let Some(table) = self.table()
            && first(far(table + vec2(0.0, 8.0)), 56.0)
            && !self
                .robots
                .iter()
                .any(|r| r.wear > 0.4 && r.here() && far(r.pos) < 46.0)
        {
            return if self.lab.open {
                Ok(Chore::Lab)
            } else {
                Err(Some(Stuck::Shut(self.tuning.lab_at)))
            };
        }
        if first(far(self.forge_at() + vec2(0.0, 12.0)), crate::forge::REACH)
            && !self
                .robots
                .iter()
                .any(|r| r.wear > 0.4 && r.here() && far(r.pos) < 46.0)
        {
            return if self.forge.open {
                Ok(Chore::Forge)
            } else {
                Err(Some(Stuck::Nailed(self.tuning.bench_at)))
            };
        }
        if self.bell_front().is_some_and(|at| first(far(at), 50.0)) {
            // the wrench goes in before anybody else does
            return if self.crew().next().is_none() {
                Err(Some(Stuck::NoCrew))
            } else if !self.wrench() {
                Err(Some(Stuck::NoWrench))
            } else {
                Ok(Chore::Ring)
            };
        }
        if self.by_the_bean(from) && folk.is_none_or(|(near, _)| near > 26.0) {
            return if !self.bean.came {
                Err(Some(Stuck::BarePlot))
            } else if !self.bean.planted {
                Ok(Chore::PlantBean)
            } else if self.in_flower() {
                Ok(Chore::Flower)
            } else if self.wants_a_hoop() {
                Ok(Chore::Hoop)
            } else {
                Ok(Chore::Bean)
            };
        }
        if self.by_the_machine(from).is_some_and(|at| first(at, 74.0)) {
            return Ok(Chore::Sew);
        }
        if self.has_letters() && first(far(crate::life::rounds::MAILBOX + vec2(0.0, 8.0)), 46.0) {
            return Ok(Chore::Mail);
        }
        if self.stall().is_some_and(|at| first(far(at), 52.0)) {
            return Ok(Chore::Stall);
        }
        if self.board().is_some_and(|at| first(far(at), 46.0)) {
            return Ok(Chore::Board);
        }
        // somebody to talk to, or the hatch of the shop
        if (self.map().hatch).is_some_and(|at| first(far(at), 46.0)) {
            return Ok(Chore::Shop);
        }
        if let Some((_, who)) = folk {
            return Ok(Chore::Talk(who));
        }
        for r in &self.robots {
            if r.wear > 0.4 && r.here() && far(r.pos) < 46.0 {
                return Ok(Chore::Oil(r.id));
            }
        }
        if let Some(from) = self.hose_at_hand(f.pos) {
            return Ok(Chore::Hose(from));
        }
        if let Some(well) = self.map().well
            && far(well.pump + crate::water::WHEEL + vec2(0.0, 22.0)) < 44.0
        {
            return match self.next_wheel() {
                Some(n) if n <= self.town.cogs => Ok(Chore::Wheel(n)),
                Some(n) => Err(Some(Stuck::Cogs(n))),
                None => Err(Some(Stuck::BestWheel)),
            };
        }
        if self.by_the_rack(from) {
            return match self.next_lamp() {
                _ if self.racked() > 0 => Ok(Chore::Unhook),
                Some(n) if n <= self.town.cogs => Ok(Chore::MoreLamp(n)),
                Some(n) => Err(Some(Stuck::Cogs(n))),
                None => Err(Some(Stuck::AllLamps)),
            };
        }
        if (self.lighthouse()).is_some_and(|at| first(far(at + vec2(0.0, 14.0)), 52.0)) {
            return match self.next_lens() {
                Some(n) if n <= self.town.cogs => Ok(Chore::Lens(n)),
                Some(n) => Err(Some(Stuck::Cogs(n))),
                None => Err(Some(Stuck::BestLens)),
            };
        }
        if f.can < self.can_room() {
            let beside = |(at, r): (Vec2, Vec2)| {
                let e = wrap.delta(at, f.pos);
                vec2(e.x / (r.x + 44.0), e.y / (r.y + 44.0)).length() < 1.0
            };
            for (p, &pond) in self.map().ponds.iter().enumerate() {
                if beside(pond) {
                    return Ok(Chore::Fill(p as u32));
                }
            }
            if self.map().well.is_some() {
                if beside(self.map().water(0)) {
                    return Ok(Chore::Fill(0));
                }
                let shore = self.map().well.map(|well| well.lake);
                if self.lake() >= 1.0 && shore.is_some_and(beside) {
                    return Ok(Chore::Fill(LAKE));
                }
                if beside(self.map().water(1)) {
                    return if self.water.works.level >= 1.0 {
                        Ok(Chore::Fill(1))
                    } else {
                        Err(Some(Stuck::TowerDry))
                    };
                }
            }
            if self.pump().is_some_and(|at| far(at) < 44.0) {
                return Ok(Chore::Fill(PUMP));
            }
        }
        // last of all, so no decoration ever keeps the hands from the farm
        if let Some(i) = self.to_touch(f.pos) {
            return Ok(Chore::Touch(i as u32));
        }
        match best {
            Some((_, stuck)) => stuck,
            None => Err(None),
        }
    }

    /// Where the town's pump stands, if this planet has one.
    fn pump(&self) -> Option<Vec2> {
        let pump = |p: &&(crate::town_art::Prop, Vec2)| p.0 == crate::town_art::Prop::Pump;
        self.map().props.iter().find(pump).map(|p| p.1)
    }

    /// Seconds a chore by hand takes: less with a warm pie inside.
    fn chore_lasts(&self) -> f32 {
        self.tuning.chore
            / match self.taste() {
                Some(Quirk::Hasty) => self.tuning.pie_quick * 1.4,
                _ if self.town.warm > 0.0 => self.tuning.pie_quick,
                _ => 1.0,
            }
    }

    /// How many tiles a full can waters.
    pub fn can_room(&self) -> u32 {
        if self.farmer.big_can {
            self.tuning.big_can
        } else {
            self.tuning.can
        }
    }

    /// How many crops the farmer carries.
    pub fn basket_room(&self) -> u32 {
        if self.farmer.big_basket {
            self.tuning.big_basket
        } else {
            self.tuning.basket
        }
    }

    /// The big can for the old one, and full.
    pub(crate) fn give_big_can(&mut self) {
        self.farmer.big_can = true;
        self.farmer.can = self.can_room();
    }

    /// Planets the farmer has been on, this one too.
    pub fn farms(&self) -> u32 {
        let filled = (self.flown & !(1 << self.planet)).count_ones();
        filled.max(self.away.len() as u32) + 1
    }

    /// Whether something the rocket brings is due: on which planet of the farmer's, counted as
    /// they were found, and with how many crops in the rocket.
    pub(crate) fn due(&self, [farm, crops]: [u32; 2]) -> bool {
        self.farms() >= farm && self.cargo.sum() >= crops
    }

    /// Crops into the rocket.
    pub fn deliver(&mut self, load: Crops, by_hand: bool, from: Vec2, events: &mut Vec<Event>) {
        if self.afar {
            return self.deliver_afar(load, events);
        }
        for crop in self.crops().iter().copied() {
            let n = load[crop];
            if n > 0 {
                self.cargo[crop] += n;
                self.store[crop as usize] += n;
                self.fly(crop, from, Fly::Rocket, n);
            }
        }
        let n = load.sum();
        if by_hand {
            self.by_hand += n;
        } else {
            self.by_robots += n;
        }
        self.gulp = 1.0;
        events.push(Event::Delivered { n, by_hand });
        self.crops_pay(n, events);
        // four in all come with the rocket, wherever they work by now
        while let Some(&at) = self.tuning.wakes.get(self.woken())
            && self.cargo.sum() >= at
        {
            let kind = crate::robot_art::Kind::WOKEN[self.woken()];
            self.wake(kind);
            events.push(Event::Woke { kind });
        }
        if !self.lab.open && self.due(self.tuning.lab_at) {
            self.open_lab();
            events.push(Event::LabOpened);
        }
        if !self.forge.open && self.due(self.tuning.bench_at) {
            self.open_forge();
            events.push(Event::ForgeOpened);
        }
        if self.chips_due() {
            self.open_chips();
            events.push(Event::ChipsCame);
        }
        if !self.farmer.big_can && self.due(self.tuning.big_can_at) {
            self.give_big_can();
            self.stars(self.farmer.pos + vec2(0.0, -44.0), 7, 0.0);
            events.push(Event::BigCan);
        }
        if !self.farmer.big_basket && self.due(self.tuning.big_basket_at) {
            self.farmer.big_basket = true;
            self.stars(self.farmer.pos + vec2(0.0, -44.0), 7, 0.0);
            events.push(Event::BigBasket);
        }
        if !self.knows_then && self.due(self.tuning.then_at) {
            self.learn_then();
            for r in &mut self.robots {
                r.glad = 0.0;
            }
            events.push(Event::Learned);
        }
        if self.full() && !self.told_full {
            self.told_full = true;
            self.filled = self.steps;
            events.push(Event::Full);
        }
    }

    pub fn step_farmer(&mut self, input: &Input, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let wrap = self.globe();
        self.farmer.busy = (self.farmer.busy - DT).max(0.0);
        self.farmer.wave = (self.farmer.wave - DT).max(0.0);
        if self.farmer.driving {
            self.drive(input, blocks, events);
            return;
        }
        if pressed.b && self.water.hose.is_some() {
            self.drop_hose(events);
        } else if pressed.b && self.night.held {
            // off it goes along the row, or back to where it hangs
            if self.by_the_rack(self.farmer.pos) {
                self.hang_lamp(events);
            } else {
                self.stand_lamp(true, events);
            }
        } else if pressed.b && self.crops().len() > 2 {
            self.open_seeds(events);
            return;
        } else if pressed.b {
            self.next_seed();
            events.push(Event::Swapped {
                crop: self.farmer.seed,
            });
        }
        let way = vec2(input.axis_x(), input.axis_y());
        if self.sits() {
            if way == Vec2::ZERO && !pressed.a {
                self.farmer.stand();
                return;
            }
            self.get_up();
            if pressed.a {
                // the press that got them up does nothing else
                self.farmer.busy = 0.2;
                return;
            }
        }
        let chore_lasts = self.chore_lasts();
        let held_up = self.farmer.busy > chore_lasts * 0.45;
        // on springs the steps are longer and a little quicker
        let quick = if self.town.owns(crate::town::Good::Boots) {
            self.tuning.boots
        } else {
            1.0
        };
        let quick = if self.taste() == Some(Quirk::Strolling) {
            quick * 1.2
        } else {
            quick
        };
        let speed = self.tuning.walk_speed * quick;
        let steps = STEPS * quick.sqrt();
        if way != Vec2::ZERO && !held_up {
            // whoever walks up to a door stays before it, and does not slide along the wall
            let door = way.x == 0.0 && self.door_at_hand().is_some();
            let f = &mut self.farmer;
            let was = f.pos;
            f.pos = walk(wrap, blocks, f.pos, way.normalized() * (speed * DT));
            if door && way.y < 0.0 {
                f.pos.x = was.x;
            }
            if f.stride_out(way, speed, steps / STEPS, events) {
                let heel = f.pos - way.normalized() * 8.0;
                self.add(
                    Mote::Dust {
                        dx: -way.x * 5.0,
                        size: 0.42,
                    },
                    heel,
                    0.0,
                );
            }
        } else {
            self.farmer.stand();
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
        self.farmer.busy = chore_lasts;
        let from = self.farmer.pos;
        self.farmer.begin(match chore {
            Chore::Pick(_) => Act::Pick,
            Chore::Plant(_) => Act::Plant,
            Chore::Water(_) => Act::Water,
            Chore::Fill(_) => Act::Fill,
            Chore::Tip | Chore::Drop(_) => Act::Tip,
            Chore::Take(_) => Act::Load,
            Chore::Oil(_) => Act::Oil,
            Chore::Weld
            | Chore::Drive
            | Chore::Launch
            | Chore::Fly
            | Chore::Talk(_)
            | Chore::Touch(_)
            | Chore::Shop
            | Chore::GoIn(_)
            | Chore::Use(_)
            | Chore::Stall
            | Chore::Board
            | Chore::Mail
            | Chore::Join
            | Chore::Enter
            | Chore::Lab
            | Chore::Forge
            | Chore::Ring
            | Chore::Routes
            | Chore::Coil
            | Chore::Bean
            | Chore::Hoop
            | Chore::Flower
            | Chore::Sew
            | Chore::Hang => Act::None,
            Chore::PlantBean => Act::Plant,
            Chore::Hose(_) | Chore::Unhook | Chore::Lift(_) | Chore::Stand => Act::Load,
            Chore::Lay(_) => Act::Oil,
            Chore::Wheel(_) | Chore::MoreLamp(_) | Chore::Lens(_) => Act::Oil,
        });
        self.farmer.tipped = self.farmer.basket;
        let flying = self.fx.len();
        match chore {
            Chore::Pick(i) => {
                if let Some((crop, n, quirks)) = self.reap(i as usize, events) {
                    let n = n.min(self.basket_room() - self.farmer.carries());
                    self.farmer.basket[crop] += n;
                    self.farmer.odds.add(crop as usize, quirks, n);
                    let at = self.tile_at(i as usize);
                    self.pull(crop, quirks, at);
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
                let quirks = self.in_hand();
                self.tiles[i as usize].plant_quirky(crop, quirks);
                // the seeds are still in the hand
                self.tiles[i as usize].since = -0.16;
                let at = self.tile_at(i as usize);
                self.clods(at, 3, 0.3);
                events.push(Event::Planted {
                    crop,
                    by_hand: true,
                    x: at.x,
                    y: at.y,
                });
            }
            Chore::Water(i) => {
                self.tiles[i as usize].wet = self.stays_wet();
                if self.taste() != Some(Quirk::Thrifty) {
                    self.farmer.can -= 1;
                }
                let at = self.tile_at(i as usize);
                self.splash(at, 0.14);
                events.push(Event::Watered {
                    by_hand: true,
                    x: at.x,
                    y: at.y,
                });
            }
            Chore::Fill(p) => {
                let room = self.can_room();
                let n = self.draw_from(p as usize, room - self.farmer.can);
                self.farmer.can += n;
                self.fills += 1;
                self.farmer.busy = 0.45;
                let at = match self.pump() {
                    Some(at) if p == PUMP => at + vec2(-22.0, 2.0),
                    _ if p == LAKE => from + vec2(16.0 * lean_x(self.farmer.facing), 4.0),
                    _ => bank(self, p as usize, from),
                };
                self.splash(at, 0.12);
                events.push(Event::Filled {
                    by_hand: true,
                    x: from.x,
                    y: from.y,
                });
            }
            Chore::Tip => {
                let load = std::mem::take(&mut self.farmer.basket);
                self.farmer.busy = 0.35;
                self.deliver(
                    load,
                    true,
                    from + vec2(12.0 * lean_x(self.farmer.facing), -104.0),
                    events,
                );
            }
            Chore::Drop(c) => {
                let c = c as usize;
                let mut room = self.crate_room().saturating_sub(self.crates[c].sum());
                for crop in self.crops().iter().copied() {
                    let had = self.farmer.basket[crop];
                    let n = had.min(room);
                    room -= n;
                    let odds = self.farmer.odds.shift(crop as usize, n, had);
                    self.crate_odds[c].join(odds);
                    self.farmer.basket[crop] -= n;
                    self.crates[c][crop] += n;
                    if n > 0 {
                        self.fly(crop, from + vec2(0.0, -100.0), Fly::Crate(c as u32), n);
                        self.thuds[c] = -0.4;
                    }
                }
                events.push(Event::Crated {
                    x: from.x,
                    y: from.y,
                });
            }
            Chore::Take(c) => {
                let c = c as usize;
                let mut room = self.basket_room();
                for crop in self.crops().iter().copied() {
                    let had = self.crates[c][crop];
                    let n = had.min(room);
                    room -= n;
                    let odds = self.crate_odds[c].shift(crop as usize, n, had);
                    self.farmer.odds.join(odds);
                    self.crates[c][crop] -= n;
                    self.farmer.basket[crop] += n;
                    if n > 0 {
                        self.fly(crop, self.map().crates[c], Fly::Farmer, n);
                        self.thuds[c] = 0.0;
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
                    r.oiled = -0.35;
                    self.town.oiled += 1;
                    let (x, y) = (r.pos.x, r.pos.y);
                    self.stars(vec2(x, y - 30.0), 6, 0.4);
                    events.push(Event::Oiled { robot: id, x, y });
                }
            }
            Chore::Talk(who) => self.begin_talk(who, events),
            Chore::Touch(i) => self.touch(i as usize, events),
            Chore::Shop => self.open_shop(events),
            Chore::GoIn(house) => self.go_into(house, events),
            Chore::Stall => self.open_stall(events),
            Chore::Board => self.open_board(events),
            Chore::Mail => self.open_letter(events),
            Chore::Join => self.join_in(events),
            Chore::Lab => self.open_bench(events),
            Chore::Forge => self.open_forge_page(events),
            Chore::Ring => self.open_crew_page(events),
            Chore::Routes => self.open_routes(None, events),
            Chore::Sew => self.open_sewing(events),
            Chore::Hose(from) => self.take_hose(from, events),
            Chore::Lay(tap) => self.lay_pipe(tap, events),
            Chore::Coil => self.drop_hose(events),
            Chore::Wheel(_) => self.buy_wheel(events),
            Chore::Unhook => self.take_lamp(None, events),
            Chore::Lift(lamp) => self.take_lamp(Some(lamp as usize), events),
            Chore::Stand => self.stand_lamp(false, events),
            Chore::Hang => self.hang_lamp(events),
            Chore::MoreLamp(_) => self.buy_lamp(events),
            Chore::Lens(_) => self.buy_lens(events),
            Chore::PlantBean => self.plant_bean(events),
            Chore::Bean => self.open_bean(events),
            Chore::Hoop => self.weld_hoop(events),
            Chore::Flower => {
                self.farmer.moving = 0.0;
                self.go(Scene::Flower);
                events.push(Event::FlowerOpened);
            }
            // only in a room
            Chore::Use(_) => {}
            Chore::Enter => {
                self.go_in();
                events.push(Event::Entered);
            }
            Chore::Fly => self.open_stars(false, events),
            Chore::Launch => {
                self.crew_at_once();
                self.scene = Scene::Launch;
                self.scene_age = 0;
                events.push(Event::Launched);
            }
        }
        if matches!(chore, Chore::Tip | Chore::Drop(_)) {
            // nothing flies until the basket is over
            for fx in &mut self.fx[flying..] {
                fx.age -= 0.16;
            }
        }
    }

    fn drive(&mut self, input: &Input, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let wrap = self.globe();
        // on ground that can be plowed all over, A is the plow's
        let plows = self.in_yard();
        if (pressed.a && !plows || pressed.b) && self.farmer.busy <= 0.0 {
            self.get_off();
            return;
        }
        self.tractor.tool = match self.tractor.tool {
            _ if !plows => Tool::Up,
            Tool::Up if pressed.a => Tool::Plow,
            Tool::Up if pressed.held(crate::TURN) => Tool::Rake,
            Tool::Plow if input.a => Tool::Plow,
            Tool::Rake if input.held(crate::TURN) => Tool::Rake,
            _ => Tool::Up,
        };
        let mut way = vec2(input.axis_x(), input.axis_y());
        let e = wrap.delta(self.tractor.pos, vec2(self.tractor.pos.x, RING_Y + 14.0));
        // near the long row it settles onto it
        let on_row = self.on_long_row();
        if on_row && way.y == 0.0 && way.x != 0.0 {
            way.y = (e.y / 24.0).clamp(-0.5, 0.5);
        }
        // and with its plow down onto the row it plows, whichever that is
        let digs = !on_row && self.tractor.tool != Tool::Up;
        if digs
            && way.y == 0.0
            && way.x != 0.0
            && let Some(cell) = self.under_plow()
        {
            let row = self.map().cell_at(cell).y + 14.0;
            way.y = ((row - self.tractor.pos.y) / 24.0).clamp(-0.5, 0.5);
        }
        // there is no plowing on a road, so it gets a move on
        let grounds = crate::ground::grounds(self.planet);
        let road = !on_row && grounds.on_road(wrap, self.tractor.pos);
        let speed = if road {
            self.tuning.road_speed
        } else {
            self.tuning.drive_speed
        } * (1.0 + self.tuning.iron_drive * self.tractor_iron(crate::Iron::Wheels));
        let k = &mut self.tractor;
        k.moving = way != Vec2::ZERO;
        if input.axis_x() != 0.0 {
            k.face = input.axis_x();
        }
        if k.moving {
            let was = k.pos;
            k.pos = walk(wrap, blocks, k.pos, way.normalized() * (speed * DT));
            k.roll += wrap.distance(was, k.pos) / 30.0;
        }
        k.down = on_row && input.axis_x() != 0.0 || digs;
        self.farmer.pos = wrap.norm(k.pos + vec2(0.0, 2.0));
        if digs {
            self.plow_or_rake(events);
        } else if self.tractor.down {
            let k = &self.tractor;
            let share = wrap.norm(k.pos + vec2(-k.face * SHARE, 0.0));
            let i = PLOT * 2 + ((share.x / T) as usize).min(self.map().ring() - 1);
            if !self.tiles[i].tilled {
                self.tiles[i].tilled = true;
                if self.tractor_iron(crate::Iron::Wheels) <= 0.0 {
                    self.tractor.strength = self.tractor.strength.saturating_sub(1);
                }
                let at = self.tile_at(i);
                self.dust(at);
                events.push(Event::Plowed { x: at.x, y: at.y });
                if self.tiles[PLOT * 2..self.first_own()]
                    .iter()
                    .all(|t| t.tilled)
                {
                    events.push(Event::Round);
                    self.round = 1;
                } else if self.tractor.strength == 0 {
                    self.cracks(at, events);
                }
            }
            self.sows(i, events);
        }
    }

    /// Whether the farmer may plow fields of their own here.
    pub fn has_yard(&self) -> bool {
        self.tuning.own[nth(self.planet)] > 0
    }

    /// Whether the tractor is on that ground, or all but.
    pub fn in_yard(&self) -> bool {
        let near = 2.0 * T;
        let at = self.tractor.pos;
        self.has_yard()
            && self.map().yard.is_none_or(|(a, b)| {
                (a.x - near..b.x + near).contains(&at.x) && (a.y - near..b.y + near).contains(&at.y)
            })
    }

    /// Whether the tractor is so near the long row that it plows that.
    pub fn on_long_row(&self) -> bool {
        let row = vec2(self.tractor.pos.x, RING_Y + 14.0);
        self.map().has_beds() && self.globe().delta(self.tractor.pos, row).y.abs() < 30.0
    }

    /// The tile of the net under the plow, behind the tractor.
    pub fn under_plow(&self) -> Option<(u8, u8)> {
        let k = &self.tractor;
        let share = k.pos + vec2(-k.face * SHARE, -14.0);
        self.map().cell_of(self.globe().norm(share))
    }

    /// One step with the plow or the rake in the ground, off the long row.
    fn plow_or_rake(&mut self, events: &mut Vec<Event>) {
        let Some(cell) = self.under_plow() else {
            return;
        };
        if self.tractor.tool == Tool::Rake {
            let Some(tile) = self.plowed_at(cell) else {
                return;
            };
            if self.let_go(tile) {
                let at = self.map().cell_at(cell);
                self.dust(at);
                self.pipes_follow();
                events.push(Event::Raked { x: at.x, y: at.y });
            }
            return;
        }
        let known = self.own_fields();
        if let Ok(tile) = self.plow_cell(cell) {
            if self.tractor_iron(crate::Iron::Wheels) <= 0.0 {
                self.tractor.strength = self.tractor.strength.saturating_sub(1);
            }
            let at = self.tile_at(tile);
            self.dust(at);
            self.pipes_follow();
            events.push(Event::Plowed { x: at.x, y: at.y });
            let field = self.field_of(tile) as u8;
            if !known.contains(&field) {
                events.push(Event::NewField { field });
            }
            if self.tractor.strength == 0 {
                self.cracks(at, events);
            }
        }
        if let Some(tile) = self.plowed_at(cell) {
            self.sows(tile, events);
        }
    }

    /// The weld gives, and the farmer gets off to look at it.
    fn cracks(&mut self, at: Vec2, events: &mut Vec<Event>) {
        events.push(Event::Cracked { x: at.x, y: at.y });
        self.get_off();
        self.steam(self.tractor.pos + vec2(20.0, -50.0), 6, 0.0);
    }

    fn get_off(&mut self) {
        self.farmer.driving = false;
        self.farmer.busy = 0.25;
        self.tractor.moving = false;
        self.tractor.down = false;
        self.tractor.tool = Tool::Up;
        self.farmer.pos = self
            .globe()
            .norm(self.tractor.pos + vec2(-8.0 * self.tractor.face, 26.0));
        self.farmer.facing = Facing::Down;
    }

    /// Left on the long row, the tractor rolls off it, so it stands on no tile.
    pub fn park(&mut self) {
        let e = self
            .globe()
            .delta(self.tractor.pos, vec2(self.tractor.pos.x, RING_Y));
        if self.map().has_beds() && !self.farmer.driving && e.y.abs() < 45.0 {
            self.tractor.pos = self.globe().norm(self.tractor.pos - vec2(0.0, 70.0 * DT));
            self.tractor.roll += 1.4 * DT;
        }
    }

    /// Crops drink and grow, and a ripe one left alone drops a seed beside it.
    pub fn grow(&mut self, events: &mut Vec<Event>) {
        let pools = self.pools();
        // the skybean's flower shines on every farm
        let light = self.flower_light();
        for i in 0..self.tiles.len() {
            // where it is always night, what no light falls on sleeps: it takes no harm
            let by = if self.is_dark() {
                self.light_on(i, &pools)
            } else {
                1.0
            };
            if by <= 0.0 && self.tiles[i].crop.is_some() {
                self.tiles[i].sang = (self.tiles[i].sang + DT).min(LONG);
                continue;
            }
            let by = by * light;
            let by = self.tiles[i]
                .crop
                .map_or(by, |crop| by * self.at_home_on(i, crop));
            let (dries, lit) = self.pace_of(&self.tiles[i]);
            let lasts = self.tiles[i]
                .crop
                .map_or(0.0, |crop| self.stage_for(crop, self.tiles[i].quirks));
            let tile = &mut self.tiles[i];
            tile.wet = (tile.wet - DT * dries).max(0.0);
            tile.sang = (tile.sang + DT).min(LONG);
            let Some(crop) = tile.crop else { continue };
            if tile.stage < RIPE {
                if tile.wet > 0.0 || !crop.drinks() || lit {
                    tile.grown += DT * by;
                    if tile.grown >= lasts {
                        tile.grown = 0.0;
                        tile.stage += 1;
                        tile.since = 0.0;
                        if tile.stage == RIPE {
                            let at = self.tile_at(i);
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
            // what grows back drops no seed, or it would soon stand on every tile
            if crop.regrows() {
                continue;
            }
            tile.grown += DT;
            let reseed = if crop == Crop::Tip {
                self.tuning.tip_reseed
            } else {
                self.tuning.reseed
            };
            if tile.grown < reseed {
                continue;
            }
            tile.grown = 0.0;
            tile.since = 0.0;
            for j in self.next_to(i).into_iter().flatten() {
                if self.tiles[j].tilled && self.tiles[j].crop.is_none() {
                    let quirks = self.tiles[i].quirks;
                    self.tiles[j].plant_quirky(crop, quirks);
                    let at = self.tile_at(j);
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

impl crate::Tuning {
    /// Seconds a crop needs for each stage.
    pub fn stage_of(&self, crop: Crop) -> f32 {
        if crop.drinks() {
            self.stage
        } else {
            self.root_stage
        }
    }
}

/// How far behind the tractor its plow bites.
const SHARE: f32 = 86.0;

/// What the farmer does with the ground off the long row, as long as they hold the button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    #[default]
    Up,
    Plow,
    /// Soil goes back to grass.
    Rake,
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
    #[serde(default)]
    pub tool: Tool,
    /// Tiles it will plow before the weld gives.
    pub strength: u32,
    pub welds: u32,
    /// For the eye alone, as `looks.rs` says: how much it is under way, how far its nose is up
    /// and how fast that changes, seconds since a weld, and how far round it has turned.
    pub run: f32,
    pub nose: f32,
    pub pitch: f32,
    pub glad: f32,
    pub turn: f32,
}

impl Tractor {
    pub fn broken(&self) -> bool {
        self.strength == 0
    }
}
