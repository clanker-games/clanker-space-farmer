//! A visit to a planet's cave: in at the sleeping rock's mouth, a fight with the brute, and the
//! extractors that work there once he has gone. The cave's shape and its look are `cave.rs`;
//! this is what happens in it. Nothing here draws from `World::rng`, so a farm grows the same
//! whether or not anybody goes in.

use crate::bosses::{Boss, boss};
use crate::cart::Cart;
use crate::cave;
use crate::cave_art::Ore;
use crate::digs::{Balloon, Dig};
use crate::farm::{Facing, STEPS};
use crate::farmer_art::Act;
use crate::hands::Hand;
use crate::later_art::Brutal;
use crate::looks::LONG;
use crate::pests::{Pest, waves};
use crate::wicks::Wick;
use crate::{Event, Fx, Mote, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// How many kinds of ore there are.
pub const ORES: usize = 4;

/// Turns of the wrench that set up an extractor.
pub const BOLTS: u8 = 3;

/// An extractor, on its ore or still to be set up there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Work {
    /// Turns of the wrench it has had; it runs from `BOLTS` on.
    pub bolts: u8,
    /// Ore in its glass, and the part of the next one.
    pub glass: f32,
    /// For the eye alone: seconds since the last turn of the wrench.
    #[serde(default)]
    pub since: f32,
    /// What it was told. One from before there were orders was told nothing.
    #[serde(default)]
    pub dig: Dig,
    /// What it is filling its glass with, once it was told something: until the glass is empty
    /// it stays at that. None for the heap it stands on.
    #[serde(default)]
    pub holds: Option<Ore>,
    /// That is not what lies there, so it takes longer.
    #[serde(default)]
    pub aside: bool,
}

impl Work {
    pub fn runs(&self) -> bool {
        self.bolts >= BOLTS
    }
}

/// What stays of a floor below the cave when nobody is there.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Floor {
    pub cleared: bool,
    pub pests: u32,
    pub works: Vec<Work>,
}

/// What stays of a planet's cave when nobody is in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    pub visits: u32,
    /// The brute has gone, and the lamps are lit.
    pub cleared: bool,
    /// How many lots of the small ones are gone for good. An old save says nothing of it.
    #[serde(default)]
    pub pests: u32,
    /// One for each place with ore, in the plan's order.
    pub works: Vec<Work>,
    /// All the ore ever carried out, of each kind. It comes along to the next planet. A save from
    /// before there was metal has three.
    #[serde(deserialize_with = "crate::kept::padded")]
    pub ore: [u32; ORES],
    /// The floors below it, the first of them right under the cave. An old save has none yet.
    #[serde(default)]
    pub deep: Vec<Floor>,
    /// The cart on the rails under Roundabout.
    #[serde(default)]
    pub cart: Cart,
    /// The balloon, for extractors that were told to send theirs up.
    #[serde(default)]
    pub balloon: Balloon,
    /// The farmer has seen that extractors take orders.
    #[serde(default)]
    pub read: bool,
}

impl Mine {
    pub fn new(planet: u32) -> Mine {
        Mine {
            works: vec![Work::default(); ores(plan(planet)).len()],
            deep: Mine::bare(planet),
            ..Mine::default()
        }
    }

    /// The lower floors as nobody has been there yet.
    fn bare(planet: u32) -> Vec<Floor> {
        let bare = |floor| Floor {
            works: vec![Work::default(); ores(cave::floor(planet, floor)).len()],
            ..Floor::default()
        };
        (1..cave::floors(planet)).map(bare).collect()
    }

    /// How many floors it has, the cave itself the first.
    pub fn floors(&self) -> u32 {
        self.deep.len() as u32 + 1
    }

    /// What a save says of a planet's cave, or a fresh one with its ore and visits: there were
    /// planets that had none yet, and what was written down for them fits no cave.
    pub(crate) fn fitted(self, planet: u32) -> Mine {
        let new = Mine::new(planet);
        if self.works.len() != new.works.len() {
            return Mine {
                ore: self.ore,
                visits: self.visits,
                ..new
            };
        }
        let deep = if self.deep.len() == new.deep.len() {
            self.deep
        } else {
            new.deep
        };
        Mine { deep, ..self }
    }

    fn below(&self, floor: u32) -> Option<&Floor> {
        self.deep.get((floor as usize).checked_sub(1)?)
    }

    /// Whether a floor is cleared, 0 for the cave itself.
    pub fn clear(&self, floor: u32) -> bool {
        self.below(floor).map_or(self.cleared, |f| f.cleared)
    }

    /// How many lots of the small ones are gone from a floor.
    pub fn gone(&self, floor: u32) -> u32 {
        self.below(floor).map_or(self.pests, |f| f.pests)
    }

    /// A floor's extractors, in its plan's order.
    pub fn rigs(&self, floor: u32) -> &[Work] {
        self.below(floor).map_or(&self.works, |f| &f.works)
    }

    pub(crate) fn rigs_mut(&mut self, floor: u32) -> &mut Vec<Work> {
        match floor {
            0 => &mut self.works,
            _ => &mut self.deep[floor as usize - 1].works,
        }
    }

    pub(crate) fn set_clear(&mut self, floor: u32) {
        match floor {
            0 => self.cleared = true,
            _ => self.deep[floor as usize - 1].cleared = true,
        }
    }

    pub(crate) fn beat_lot(&mut self, floor: u32) -> u32 {
        let gone = match floor {
            0 => &mut self.pests,
            _ => &mut self.deep[floor as usize - 1].pests,
        };
        *gone += 1;
        *gone
    }

    /// Whether a floor can be got to: the one over it is cleared.
    pub fn reached(&self, floor: u32) -> bool {
        floor == 0 || floor < self.floors() && self.clear(floor - 1)
    }

    /// The first floor somebody still has to clear.
    pub fn next(&self) -> Option<u32> {
        (0..self.floors()).find(|&f| !self.clear(f))
    }
}

/// How far a visit is along.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// Into the mouth, and up into the cave.
    In,
    Here,
    /// Down the passage, and out of the mouth.
    Out,
    /// No hearts left: flat on their back.
    Down,
    /// Outside again, getting up.
    Thrown,
    /// Into the hole, to the floor below.
    Sink,
    /// The farmer is somewhere else, and only their robots are here.
    Away,
}

/// Steps of `In` and `Out` on the first side of the mouth, and in all.
const HALF: u32 = 44;
const WHOLE: u32 = 88;
const LIES: u32 = 100;
const GETS_UP: u32 = 60;

/// The brute.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foe {
    pub pos: Vec2,
    pub act: Brutal,
    /// Seconds into the act.
    pub spent: f32,
    /// Which arm he strikes with: 1 swings toward the left.
    pub side: f32,
    /// Hits he can still take.
    pub left: u32,
    /// Past half he is quicker.
    pub mad: bool,
    /// His walk, in turns, and how far it goes in one.
    pub walked: f32,
    pub stride: Vec2,
    /// Seconds since he was hit.
    pub stung: f32,
    /// This swipe has come down, and his claws are in the ground.
    pub landed: bool,
    /// Hits he took since: the third shakes him loose.
    pub took: u32,
    /// Beaten, he has got up and is on his way out.
    pub leaves: bool,
    /// Seconds a robot's hook still holds his claws where they stick, or he lies there after
    /// something larger hit him.
    pub held: f32,
    /// Who it is, and what only the mole and the toad need: where a blow comes down and where
    /// it began, how high she is, whether it is her tongue, and how many blows there were.
    pub who: Boss,
    pub aim: Vec2,
    pub from: Vec2,
    pub high: f32,
    pub lash: bool,
    pub turns: u32,
    /// The moth is into the glass of a lamp, which costs her as she comes out of this step.
    pub(crate) glass: bool,
    /// Steps he has got nowhere, and the way he goes round what is in his way until it is 0.
    stuck: u32,
    round: i32,
}

/// A visit, from the mouth and back to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Den {
    pub way: Way,
    /// Steps into it.
    pub age: u32,
    /// 0 the cave itself, and then the floors below it.
    pub floor: u32,
    /// The farmer came up out of the hole, not in by the passage.
    pub rises: bool,
    /// The robots who are here.
    pub crew: Vec<Hand>,
    /// Where the farmer stands in the cave.
    pub pos: Vec2,
    pub hearts: u32,
    /// Seconds until the farmer can be hurt again.
    pub safe: f32,
    /// How fast a blow still carries the farmer.
    pub push: Vec2,
    /// The swing under way has yet to land.
    pub swings: bool,
    pub foe: Option<Foe>,
    /// The small ones who are out, whether a lot of them is, and seconds without one.
    pub pests: Vec<Pest>,
    pub out: bool,
    pub lull: f32,
    /// Seconds until the next of them goes for the farmer.
    pub rest: f32,
    /// Seconds since the last of them went, until he wakes; 0 before and after.
    pub rouse: f32,
    /// Seconds since he was beaten: the lamps come on by it. `LONG` in a cleared cave.
    pub lit: f32,
    pub cam: Vec2,
    pub fx: Vec<Fx>,
    /// How hard the ground shakes, and steps for which all holds still after a blow.
    pub shake: f32,
    pub hush: u32,
    /// Seconds the spouts have had since somebody came: each blows on a beat of it.
    pub tide: f32,
    /// The clockwork lamps of the lamp works.
    pub wicks: Vec<Wick>,
}

/// What A would do in the cave, here and now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    Swing,
    /// A turn of the wrench on the extractor at the ore of this number.
    Bolt(u32),
    /// The glass of that one into the farmer's pockets.
    Empty(u32),
    /// That one runs, and there is nothing in its glass yet.
    Wait(u32),
    /// Down the hole to the next floor.
    Climb,
    Nothing,
}

/// The plan of a planet's cave.
pub fn plan(planet: u32) -> &'static [&'static str] {
    cave::floor(planet, 0)
}

/// The places with ore, in the plan's order.
pub fn ores(plan: &[&str]) -> Vec<(Ore, Vec2)> {
    cave::spots(plan, "1234")
        .into_iter()
        .map(|(c, at)| (cave::ore_of(c), at))
        .collect()
}

/// Something in the way: an oval, its middle and how far it reaches.
type Block = (Vec2, Vec2);

/// Out of whatever is in the way, and a little along it.
pub(crate) fn slide(blocks: &[Block], at: Vec2, step: Vec2) -> Vec2 {
    let mut to = at + step;
    for &(middle, r) in blocks {
        let e = to - middle;
        let q = vec2(e.x / r.x, e.y / r.y).length();
        if q >= 1.0 {
            continue;
        }
        let e = if q < 0.05 { vec2(0.0, r.y * 0.05) } else { e };
        let q = q.max(0.05);
        let side = if e.x * step.y / r.x - e.y * step.x / r.y > 0.0 {
            1.0
        } else {
            -1.0
        };
        let along = vec2(-e.y / r.y * r.x, e.x / r.x * r.y) * (side / q);
        to = to + e * (1.0 / q - 1.0) + along.normalized() * (step.length() * 0.8);
    }
    to
}

/// How far off somebody is, up and down counting for more, as the ground lies.
pub(crate) fn apart(a: Vec2, b: Vec2) -> f32 {
    vec2(b.x - a.x, (b.y - a.y) * 1.6).length()
}

/// Whether `at` lies in an oval.
pub(crate) fn within(at: Vec2, middle: Vec2, r: Vec2) -> bool {
    vec2((at.x - middle.x) / r.x, (at.y - middle.y) / r.y).length() < 1.0
}

impl Foe {
    pub(crate) fn new(who: Boss, pos: Vec2, left: u32) -> Foe {
        Foe {
            who,
            aim: pos,
            from: pos,
            high: 0.0,
            lash: false,
            glass: false,
            turns: 0,
            pos,
            act: Brutal::Doze,
            spent: 0.0,
            side: 1.0,
            left,
            mad: false,
            walked: 0.0,
            stride: Vec2::ZERO,
            stung: LONG,
            landed: false,
            took: 0,
            leaves: false,
            stuck: 0,
            round: 0,
            held: 0.0,
        }
    }

    pub(crate) fn begin(&mut self, act: Brutal) {
        self.act = act;
        self.spent = 0.0;
        if act != Brutal::Winded {
            self.landed = false;
        }
    }

    /// Seconds an act lasts.
    pub fn lasts(&self) -> f32 {
        let quick = if self.mad { 0.82 } else { 1.0 };
        match self.act {
            Brutal::Roar => 1.5,
            Brutal::Swipe if matches!(self.who, Boss::Toad | Boss::Moth) => 1.35 * quick,
            Brutal::Swipe => 1.2 * quick,
            Brutal::Winded => 1.25 * quick,
            Brutal::Reel => 0.5,
            Brutal::Beaten => 3.4,
            Brutal::Idle | Brutal::Doze | Brutal::Stomp | Brutal::Sulk => LONG,
        }
    }

    /// How far through the act, for whoever draws him.
    pub fn u(&self) -> f32 {
        match self.act {
            Brutal::Stomp | Brutal::Sulk => self.walked,
            Brutal::Idle | Brutal::Doze => 0.0,
            _ => (self.spent / self.lasts()).min(1.0),
        }
    }

    pub fn awake(&self) -> bool {
        self.act != Brutal::Doze
    }

    /// He gets up on his hind legs and says so, or whistles, or croaks.
    pub(crate) fn roars(&mut self) -> Event {
        self.begin(Brutal::Roar);
        let (x, y) = (self.pos.x, self.pos.y);
        match self.who {
            Boss::Brute => Event::Roared { x, y },
            Boss::Mole => Event::Whistled { x, y },
            Boss::Toad => Event::Croaked { x, y },
            Boss::Moth => Event::Yawned { x, y },
        }
    }

    /// His claws are stuck, and a hit counts for two.
    pub fn open(&self) -> bool {
        self.landed && matches!(self.act, Brutal::Swipe | Brutal::Winded)
    }

    /// He may be hit.
    pub fn fights(&self) -> bool {
        self.left > 0
    }
}

impl Den {
    /// The farm is what shows, and not the cave.
    pub fn outside(&self) -> bool {
        match self.way {
            Way::In => self.age < HALF,
            Way::Out => self.age >= HALF,
            Way::Thrown | Way::Away => true,
            Way::Here | Way::Down | Way::Sink => false,
        }
    }

    /// How far the picture is open, 0 shut to 1.
    pub fn open(&self) -> f32 {
        let part = |from: u32, lasts: f32| (self.age as f32 - from as f32).max(0.0) / lasts;
        match self.way {
            Way::In if self.outside() => 1.0 - part(HALF - 18, 17.0),
            Way::In => part(HALF, 20.0),
            Way::Out if self.outside() => part(HALF, 20.0),
            Way::Out | Way::Sink => 1.0 - part(HALF - 18, 17.0),
            Way::Down => 1.0 - part(LIES - 20, 19.0),
            Way::Thrown => part(0, 20.0),
            Way::Here | Way::Away => 1.0,
        }
        .clamp(0.0, 1.0)
    }

    /// 1 to 0 as the rock breathes in whoever goes in.
    pub fn gulp(&self) -> f32 {
        if self.way == Way::In && self.outside() {
            1.0 - ((self.age as f32 - 16.0) / 26.0).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub(crate) fn turn(&mut self, way: Way) {
        self.way = way;
        self.age = 0;
    }

    /// How light it is, 0 with nobody's lamp on to 1.
    pub fn light(&self) -> f32 {
        crate::pen::ease((self.lit - 0.9) / 1.9)
    }

    /// How far the lamp of this number is on.
    pub fn lamp(&self, i: usize) -> f32 {
        let u = (self.lit - 0.9 - i as f32 * 0.35) / 0.3;
        if self.lit <= 0.0 {
            0.0
        } else if u <= 0.0 {
            0.001
        } else {
            crate::pen::ease(u) + crate::pen::pop((u - 0.6) * 0.8) * 0.12
        }
    }

    pub(crate) fn add(&mut self, mote: Mote, at: Vec2, late: f32) {
        self.fx.push(Fx {
            mote,
            at,
            age: -late,
        });
    }

    pub(crate) fn stars(&mut self, at: Vec2, n: u32, size: f32) {
        for i in 0..n {
            let way = Vec2::from_angle(i as f32 * 2.0 * PI / n as f32 + 0.3);
            self.add(
                Mote::Star {
                    dx: way.x * 56.0 * size,
                    dy: way.y * 44.0 * size,
                },
                at,
                0.0,
            );
        }
    }

    pub(crate) fn dust(&mut self, at: Vec2, n: u32, size: f32) {
        for i in 0..n {
            let k = i as f32 - (n - 1) as f32 * 0.5;
            // no two puffs alike
            let own = crate::view::hash(self.age * 7 + i, 61);
            self.add(
                Mote::Dust {
                    dx: k * 22.0 * size,
                    size: size * (0.55 + own * 0.8),
                },
                at + vec2(k * 13.0, (own - 0.5) * 16.0),
                own * 0.1,
            );
        }
    }

    fn aim_cam(&self, plan: &[&str], ahead: Vec2) -> Vec2 {
        let (w, h) = cave::size(plan);
        let view = crate::view::VIEW;
        let keep = |at: f32, long: f32, view: f32| {
            if long <= view {
                long * 0.5
            } else {
                at.clamp(view * 0.5, long - view * 0.5)
            }
        };
        let at = self.pos + vec2(0.0, -50.0) + ahead;
        vec2(keep(at.x, w, view.x), keep(at.y, h, view.y))
    }
}

fn faced(way: Vec2, was: Facing) -> Facing {
    if way == Vec2::ZERO {
        was
    } else if way.x.abs() >= way.y.abs() * 0.8 {
        if way.x > 0.0 {
            Facing::Right
        } else {
            Facing::Left
        }
    } else if way.y > 0.0 {
        Facing::Down
    } else {
        Facing::Up
    }
}

impl World {
    /// Where one stands to go into the cave of this planet, if it has one.
    pub fn mouth(&self) -> Option<Vec2> {
        self.map().cave.map(|at| at + vec2(0.0, 24.0))
    }

    /// The farmer has the wrench that the first weld was done with.
    pub fn wrench(&self) -> bool {
        self.tractor.welds > 0 || self.planet > 0 || self.mine.visits > 0
    }

    /// How many hits the brute of a floor can take.
    pub fn brute_hits(&self, floor: u32) -> u32 {
        let k = &self.tuning;
        let hits: &[u32] = if floor == 0 {
            &k.brute_hits
        } else {
            &k.bed_hits
        };
        hits[self.planet as usize % hits.len()]
    }

    /// The floor the farmer is on, 0 outside too.
    pub fn floor(&self) -> u32 {
        self.den.as_ref().map_or(0, |den| den.floor)
    }

    /// Enough of this ore has been carried out for what it does.
    pub fn boon(&self, ore: Ore) -> bool {
        self.boon_step(ore) > 0
    }

    /// How much an ore does by now: nothing, what enough of it does, or what the deep makes of
    /// a great deal more.
    pub fn boon_step(&self, ore: Ore) -> u32 {
        let k = &self.tuning;
        let at = |of: &[u32; 3]| of.get(ore as usize).copied().unwrap_or(u32::MAX);
        let n = self.mine.ore[ore as usize];
        u32::from(n >= at(&k.boons)) + u32::from(n >= at(&k.deep_boons))
    }

    /// How many times as much a thing is by an ore.
    pub(crate) fn boon_of(&self, ore: Ore) -> f32 {
        let k = &self.tuning;
        let (once, twice) = match ore {
            // it does what is made of it
            Ore::Metal => return 1.0,
            Ore::Shard => (k.shard_wet, k.deep_wet),
            Ore::Ember => (k.ember_pace, k.deep_pace),
            Ore::Curl => (k.curl_pace, k.deep_hands),
        };
        [1.0, once, twice][self.boon_step(ore) as usize]
    }

    /// Seconds a watering lasts.
    pub fn stays_wet(&self) -> f32 {
        self.tuning.wet * self.boon_of(Ore::Shard)
    }

    /// Ore into the farmer's stores, and what enough of it does begins.
    pub(crate) fn bank(&mut self, ore: Ore, n: u32, events: &mut Vec<Event>) {
        if ore == Ore::Metal {
            // kept for the bench
            if self.mine.ore[ore as usize] == 0 && n > 0 {
                events.push(Event::FirstMetal);
            }
            self.mine.ore[ore as usize] += n;
            return;
        }
        let had = self.boon_step(ore);
        // ore there is nothing left to make of goes for cogs
        let over = |all: u32| {
            all.saturating_sub(self.tuning.deep_boons[ore as usize]) / self.tuning.ore_a_cog
        };
        let was = self.mine.ore[ore as usize];
        self.town.cogs += over(was + n) - over(was);
        self.mine.ore[ore as usize] += n;
        if self.boon_step(ore) > had {
            for r in &mut self.robots {
                r.glad = 0.0;
            }
            events.push(Event::Boon { ore });
        }
    }

    /// An extractor's glass is full to the brim, and nobody has come for it.
    pub fn brims(&self) -> bool {
        let full = |w: &Work| w.glass >= w.dig.room(&self.tuning) as f32;
        let mut works = self.mine.works.iter();
        works.any(|w| w.runs() && !w.dig.floats && full(w))
    }

    /// Whole bits of ore that wait in the glasses of a floor, but for what the balloon sees to.
    pub fn waits(&self, floor: u32) -> u32 {
        let rigs = self.mine.rigs(floor).iter().filter(|w| !w.dig.floats);
        rigs.map(|w| w.glass.floor() as u32).sum()
    }

    /// The extractors work, wherever the farmer is.
    pub(crate) fn extract(&mut self, events: &mut Vec<Event>) {
        let has = self.has_ore();
        self.mine.extract(self.planet, &self.tuning, has);
        if let Some((ore, n)) = self.mine.float(self.planet, &self.tuning) {
            self.balloon_lands(ore, n, events);
        }
        if self.den.is_none() && self.below.is_none() {
            self.mine.cart.halts = false;
        }
        let k = &self.tuning;
        let got = self.mine.haul(self.planet, k.cart_room, k.cart_calm);
        self.take_haul(got, events);
        let (pile, floated) = (self.mine.cart.pile, self.mine.balloon.pile);
        let n: u32 = pile.iter().chain(&floated).sum();
        if n > 0 && self.landing == 0 && self.news.is_none() {
            // what waited in the bin for the farmer to come home
            self.mine.cart.pile = [0; 3];
            self.take_haul(pile, events);
            // and beside the rock
            self.mine.balloon.pile = [0; ORES];
            for (ore, n) in Ore::ALL.into_iter().zip(floated).filter(|p| p.1 > 0) {
                self.bank(ore, n, events);
            }
            events.push(Event::Hauled { n });
        }
    }

    /// A floor with nobody on it yet.
    pub(crate) fn fresh_den(&self, floor: u32) -> Den {
        let plan = cave::floor(self.planet, floor);
        let cleared = self.mine.clear(floor);
        let left = self.brute_hits(floor);
        Den {
            way: Way::Away,
            age: 0,
            floor,
            rises: false,
            crew: Vec::new(),
            pos: cave::door(plan) + vec2(0.0, 34.0),
            hearts: self.tuning.hearts,
            safe: 0.0,
            push: Vec2::ZERO,
            swings: false,
            pests: Vec::new(),
            out: false,
            lull: 0.0,
            rest: 0.0,
            rouse: 0.0,
            foe: cave::spots(plan, "B")
                .first()
                .filter(|_| !cleared)
                .map(|&(_, at)| Foe::new(boss(self.planet), at, left)),
            lit: if cleared { LONG } else { 0.0 },
            cam: Vec2::ZERO,
            fx: Vec::new(),
            shake: 0.0,
            hush: 0,
            tide: 0.0,
            wicks: crate::wicks::cold(self.planet),
        }
    }

    /// The farmer comes to a floor: the one their robots are on, or one with nobody there.
    pub(crate) fn enter(&mut self, floor: u32, way: Way, age: u32, pos: Vec2) {
        let crewed = self.below.take_if(|den| den.floor == floor);
        let mut den = crewed.unwrap_or_else(|| self.fresh_den(floor));
        den.way = way;
        den.age = age;
        den.rises = false;
        den.pos = pos;
        den.hearts = self.tuning.hearts;
        den.safe = 0.0;
        den.push = Vec2::ZERO;
        den.swings = false;
        den.hush = 0;
        den.cam = den.aim_cam(cave::floor(self.planet, floor), Vec2::ZERO);
        self.den = Some(den);
    }

    /// The farmer leaves a floor. Whoever else is there goes on without them.
    fn leave_den(&mut self, mut den: Den) {
        if !den.crew.is_empty() {
            den.way = Way::Away;
            den.swings = false;
            den.hush = 0;
            self.below = Some(den);
        }
    }

    /// In at the mouth.
    pub(crate) fn go_in(&mut self) {
        self.mine.visits += 1;
        let at = cave::door(plan(self.planet)) + vec2(0.0, 34.0);
        self.enter(0, Way::In, 0, at);
        self.farmer.moving = 0.0;
        self.farmer.wave = 0.0;
        self.go(Scene::Cave);
    }

    /// The farm goes on while the farmer is in the cave. Only its news is told down there.
    fn farm_goes_on(&mut self, events: &mut Vec<Event>) {
        let blocks = self.map().blocks();
        self.steps += 1;
        if self.round > 0 {
            self.round = self.round.saturating_add(1);
        }
        self.tick_looks();
        let mut told = Vec::new();
        self.step_lights();
        self.grow(&mut told);
        self.park();
        crate::robots::step(self, blocks, &mut told);
        self.step_water(&mut told);
        self.step_quirks(blocks, &mut told);
        // before the day goes on, so it is as late there as it is here
        self.step_afar(&mut told);
        self.step_town(blocks, &mut told);
        self.extract(&mut told);
        self.step_crew(&mut told);
        self.step_pups(&mut told);
        events.extend(told.into_iter().filter(|event| {
            matches!(
                event,
                Event::Delivered { .. }
                    | Event::Woke { .. }
                    | Event::BigCan
                    | Event::BigBasket
                    | Event::Learned
                    | Event::Full
                    | Event::FullAfar { .. }
                    | Event::MailOut
            ) || event.is_the_crews()
        }));
        self.follow();
        if !self.brawls() {
            self.tick_news();
        }
    }

    /// The brute is there, or somebody else to fight: whatever is new on the farm waits until
    /// that is done with.
    pub(crate) fn brawls(&self) -> bool {
        self.den.as_ref().is_some_and(|den| {
            den.foe.as_ref().is_some_and(crate::den::Foe::fights)
                || den.floor > 0 && den.pests.iter().any(crate::pests::Pest::about)
        })
    }

    pub(crate) fn step_cave(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.farm_goes_on(events);
        let Some(mut den) = self.den.take() else {
            self.go(Scene::Farm);
            return;
        };
        den.age = den.age.saturating_add(1);
        for fx in &mut den.fx {
            fx.age += DT;
        }
        den.fx.retain(|fx| fx.age < fx.life());
        den.shake = (den.shake - DT * 26.0).max(0.0);
        let plan = cave::floor(self.planet, den.floor);
        let crewed = !den.crew.is_empty();
        if crewed && !matches!(den.way, Way::Here) {
            // they go on whatever the farmer is at
            self.live(&mut den, plan, events);
        }
        match den.way {
            Way::Away => {
                self.leave_den(den);
                self.go(Scene::Farm);
                return;
            }
            Way::In | Way::Out | Way::Sink => self.pass(&mut den, events),
            Way::Here => self.step_den(&mut den, input, events),
            Way::Down => {
                self.farmer.moving = 0.0;
                self.carry(&mut den, plan);
                if !crewed {
                    World::gloat(&mut den);
                }
                if !crewed
                    && let Some(foe) = &mut den.foe
                    && foe.awake()
                {
                    // he ends his blow, and has something to roar about
                    foe.spent += DT;
                    foe.stung = (foe.stung + DT).min(LONG);
                    if foe.act != Brutal::Roar && foe.spent >= foe.lasts().min(1.0) {
                        events.push(foe.roars());
                    }
                }
                if den.age >= LIES {
                    den.turn(Way::Thrown);
                    if let Some(at) = self.mouth() {
                        self.farmer.pos = self.globe().norm(at + vec2(-30.0, 26.0));
                        self.cam = self.globe().norm(self.farmer.pos + vec2(0.0, -30.0));
                    }
                    self.farmer.facing = Facing::Down;
                    events.push(Event::ThrownOut);
                }
            }
            Way::Thrown => {
                if den.age >= GETS_UP {
                    self.farmer.act = Act::None;
                    self.farmer.busy = 0.2;
                    self.leave_den(den);
                    self.go(Scene::Farm);
                    return;
                }
            }
        }
        if den.way == Way::Out && den.age >= HALF && den.floor > 0 {
            // up through the hole of the floor above
            let floor = den.floor - 1;
            let hole = cave::hole(cave::floor(self.planet, floor), floor);
            self.leave_den(den);
            self.enter(floor, Way::In, HALF, hole.unwrap_or(Vec2::ZERO));
            if let Some(den) = &mut self.den {
                den.rises = true;
            }
            return;
        }
        if den.way == Way::Sink && den.age >= HALF {
            let floor = den.floor + 1;
            let door = cave::door(cave::floor(self.planet, floor));
            self.leave_den(den);
            self.enter(floor, Way::In, HALF, door + vec2(0.0, 34.0));
            self.farmer.act = Act::None;
            self.farmer.facing = Facing::Up;
            return;
        }
        if den.way == Way::Out && den.age >= WHOLE {
            // the press that walked out does no chore
            self.farmer.busy = 0.2;
            self.leave_den(den);
            self.go(Scene::Farm);
            return;
        }
        if !den.outside() {
            let ahead = match self.farmer.facing {
                Facing::Left => vec2(-70.0, 0.0),
                Facing::Right => vec2(70.0, 0.0),
                _ => Vec2::ZERO,
            };
            let to = den.aim_cam(plan, ahead);
            den.cam += (to - den.cam) * 0.07;
        }
        let here = den.way == Way::Here && self.farmer.busy <= 0.0;
        self.den = Some(den);
        Lessons::step_in(self, crate::lessons::CAVE, |w| &mut w.lessons);
        let pressed = input.newly_pressed(&self.prev);
        if here && (pressed.b || pressed.start) {
            // the orders of the extractor at hand, or all of them where nobody minds
            let at = self.rig_at_hand();
            if at.is_some() || pressed.start && self.mine.clear(self.floor()) {
                self.open_digs(at, events);
            }
        }
    }

    /// The walk through the mouth, which nobody steers.
    fn pass(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        let speed = self.tuning.walk_speed;
        let plan = cave::floor(self.planet, den.floor);
        if den.way == Way::Sink {
            // to the edge of the hole, and in with a hop
            let hole = cave::hole(plan, den.floor).unwrap_or(den.pos);
            let way = hole + vec2(0.0, 2.0) - den.pos;
            den.pos += way.normalized() * (speed * DT).min(way.length());
            self.farmer.moving = (self.farmer.moving - DT * 9.0).max(0.0);
            return;
        }
        let into = den.way == Way::In;
        if den.outside() {
            let Some(mouth) = self.mouth() else { return };
            let wrap = self.globe();
            if !into && den.age == HALF {
                self.farmer.pos = mouth + vec2(0.0, -16.0);
                self.cam = wrap.norm(self.farmer.pos + vec2(0.0, -30.0));
            }
            let to = if into {
                mouth + vec2(0.0, -18.0)
            } else {
                mouth + vec2(0.0, 40.0)
            };
            let way = wrap.delta(self.farmer.pos, to);
            let step = way.normalized() * (speed * DT).min(way.length());
            // a crooked way in would look as if the farmer fell in
            let step = if into && way.x.abs() > 6.0 {
                vec2(way.x.signum() * speed * DT, 0.0)
            } else {
                step
            };
            self.farmer.pos = wrap.norm(self.farmer.pos + step);
            self.stride_on(step, events);
            if into && den.age + 1 == HALF {
                self.farmer.facing = Facing::Up;
            }
            return;
        }
        let y = if into && !den.rises { -1.0 } else { 1.0 };
        let door = cave::door(plan);
        let x = (door.x - den.pos.x).clamp(-1.0, 1.0) * if into { 0.0 } else { 1.0 };
        let step = vec2(x, y * speed * DT);
        den.pos += step;
        self.stride_on(step, events);
        if into && den.age >= if den.rises { HALF + 26 } else { WHOLE } {
            den.turn(Way::Here);
        }
    }

    /// The farmer's legs go as far as the farmer does.
    fn stride_on(&mut self, step: Vec2, events: &mut Vec<Event>) {
        let f = &mut self.farmer;
        if step.length() < 0.05 {
            f.moving = (f.moving - DT * 9.0).max(0.0);
            return;
        }
        let speed = step.length() / DT;
        let turns = STEPS * (speed / self.tuning.walk_speed).sqrt();
        let was = f.phase;
        f.phase += DT * turns;
        f.stride = step.normalized() * (speed / turns);
        f.moving = (f.moving + DT * 9.0).min(1.0);
        f.facing = faced(step, f.facing);
        if (was / PI).floor() != (f.phase / PI).floor() {
            events.push(Event::Stepped);
        }
    }

    /// What stands in the farmer's way, or in his.
    pub(crate) fn in_the_way(&self, den: &Den, his: bool) -> Vec<Block> {
        let plan = cave::floor(self.planet, den.floor);
        let more = if his { 1.25 } else { 1.0 };
        let mut out: Vec<Block> = ores(plan)
            .into_iter()
            .map(|(_, at)| (at + vec2(0.0, -4.0), vec2(44.0, 19.0) * more))
            .collect();
        out.extend(
            cave::spots(plan, "b")
                .into_iter()
                .map(|(_, at)| (at + BED.0, BED.1 * more)),
        );
        // the lamps of the lamp works stand there from the first
        let stands = if self.mine.clear(den.floor) || !den.wicks.is_empty() {
            "sklan"
        } else {
            "skan"
        };
        out.extend(
            cave::spots(plan, stands)
                .into_iter()
                .map(|(_, at)| (at + vec2(0.0, -3.0), vec2(24.0, 12.0) * more)),
        );
        if let Some(foe) = &den.foe
            && !his
            && !foe.leaves
            && !foe.hidden()
        {
            out.push((foe.pos + vec2(0.0, -6.0), vec2(60.0, 25.0)));
        }
        out
    }

    /// The push of a blow, which wears off.
    fn carry(&mut self, den: &mut Den, plan: &'static [&'static str]) {
        if den.push != Vec2::ZERO {
            let blocks = self.in_the_way(den, false);
            let to = slide(&blocks, den.pos, den.push * DT);
            den.pos = cave::keep_in(plan, den.pos, to, 17.0);
            den.push *= 0.88;
            if den.push.length() < 12.0 {
                den.push = Vec2::ZERO;
            }
        }
    }

    /// What A would do, for the button's line and for the farmer.
    pub fn job(&self) -> Job {
        let Some(den) = &self.den else {
            return Job::Nothing;
        };
        if den.foe.as_ref().is_some_and(Foe::fights) {
            return Job::Swing;
        }
        let plan = cave::floor(self.planet, den.floor);
        if !self.mine.clear(den.floor) {
            // below there is somebody else to swing at
            return if den.floor > 0 {
                Job::Swing
            } else {
                Job::Nothing
            };
        }
        let near = ores(plan)
            .into_iter()
            .enumerate()
            .map(|(i, (_, at))| (apart(den.pos, at), i))
            .filter(|(far, _)| *far < 84.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = near else {
            let hole = cave::hole(plan, den.floor);
            let there = den.foe.is_none() && hole.is_some_and(|at| apart(den.pos, at) < 78.0);
            return if there { Job::Climb } else { Job::Nothing };
        };
        let work = &self.mine.rigs(den.floor)[i];
        if !work.runs() {
            Job::Bolt(i as u32)
        } else if work.glass >= 1.0 {
            Job::Empty(i as u32)
        } else {
            Job::Wait(i as u32)
        }
    }

    fn step_den(&mut self, den: &mut Den, input: &Input, events: &mut Vec<Event>) {
        if den.hush > 0 {
            // a blow lands: all of it holds its breath
            den.hush -= 1;
            return;
        }
        let plan = cave::floor(self.planet, den.floor);
        let pressed = input.newly_pressed(&self.prev);
        den.safe = (den.safe - DT).max(0.0);
        self.farmer.busy = (self.farmer.busy - DT).max(0.0);
        // the walk
        let way = vec2(input.axis_x(), input.axis_y());
        let reels = self.farmer.act == Act::Hurt && self.farmer.spent < 0.34;
        let plants = self.farmer.act == Act::Swing && self.farmer.spent < 0.2;
        if way != Vec2::ZERO && !reels && !plants {
            let quick = if self.town.owns(crate::Good::Boots) {
                self.tuning.boots
            } else {
                1.0
            };
            let step = way.normalized() * (self.tuning.walk_speed * quick * DT);
            let blocks = self.in_the_way(den, false);
            let to = slide(&blocks, den.pos, step);
            den.pos = cave::keep_in(plan, den.pos, to, 17.0);
            let was = self.farmer.phase;
            self.stride_on(step, events);
            if (was / PI).floor() != (self.farmer.phase / PI).floor() {
                den.dust(den.pos - way.normalized() * 8.0, 1, 0.42);
            }
        } else {
            if self.farmer.moving >= 0.9 {
                self.farmer.still = 0.0;
            }
            self.farmer.moving = (self.farmer.moving - DT * 9.0).max(0.0);
        }
        self.carry(den, plan);
        if den.pos.y > cave::door(plan).y {
            den.turn(Way::Out);
            den.push = Vec2::ZERO;
            return;
        }
        self.den = Some(den.clone());
        let job = self.job();
        self.den = None;
        let held = input.a && matches!(job, Job::Swing | Job::Bolt(_));
        if (pressed.a || held) && self.farmer.busy <= 0.0 && !reels {
            self.begin_job(den, job, events);
        }
        if den.swings && self.farmer.spent >= 0.14 {
            den.swings = false;
            self.land(den, job, events);
        }
        self.live(den, plan, events);
        if den.hearts == 0 && den.way == Way::Here {
            den.turn(Way::Down);
            den.swings = false;
            self.farmer.facing = Facing::Right;
            self.farmer.begin(Act::Down);
            events.push(Event::Fell {
                x: den.pos.x,
                y: den.pos.y,
            });
        }
    }

    /// Everybody on a floor but the farmer: the robots, the small ones and the brute.
    pub(crate) fn live(
        &mut self,
        den: &mut Den,
        plan: &'static [&'static str],
        events: &mut Vec<Event>,
    ) {
        if den.foe.is_none() && self.mine.clear(den.floor) || den.lit > 0.0 {
            den.lit = (den.lit + DT).min(LONG);
        }
        self.step_cart(den, events);
        self.step_spouts(den, events);
        self.step_wicks(den, events);
        self.step_hands(den, plan, events);
        self.step_pests(den, plan, events);
        self.step_foe(den, plan, events);
    }

    fn begin_job(&mut self, den: &mut Den, job: Job, events: &mut Vec<Event>) {
        let plan = cave::floor(self.planet, den.floor);
        let look = |f: &mut crate::Farmer, at: Vec2| {
            let e = at - den.pos;
            f.facing = faced(vec2(e.x, e.y * 0.7), f.facing);
        };
        match job {
            Job::Swing | Job::Bolt(_) => {
                let near = den
                    .pests
                    .iter()
                    .filter(|p| p.open())
                    .map(|p| (apart(den.pos, p.pos), p.pos))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                match (job, &den.foe) {
                    (Job::Bolt(i), _) => {
                        let at = ores(plan)[i as usize].1;
                        look(&mut self.farmer, at);
                    }
                    _ if near.is_some_and(|(far, _)| far < 150.0) => {
                        look(&mut self.farmer, near.map_or(den.pos, |n| n.1));
                    }
                    _ if self.wick_at_hand(den, den.pos).is_some() => {
                        let at = self.wick_at_hand(den, den.pos).map(|i| den.wicks[i].at);
                        look(&mut self.farmer, at.unwrap_or(den.pos));
                    }
                    // near him the farmer turns to him, so a swing is never at the air behind
                    (_, Some(foe))
                        if self.quiet_on(den.floor) && apart(den.pos, foe.pos) < 150.0 =>
                    {
                        look(&mut self.farmer, foe.pos);
                    }
                    _ => {}
                }
                self.farmer.begin(Act::Swing);
                self.farmer.busy = 0.36;
                den.swings = true;
                events.push(Event::Swung {
                    x: den.pos.x,
                    y: den.pos.y,
                });
            }
            Job::Empty(i) => {
                let at = ores(plan)[i as usize].1;
                look(&mut self.farmer, at);
                self.farmer.begin(Act::Load);
                self.farmer.busy = 0.4;
                let (ore, n) = self.mine.empties(self.planet, den.floor, i as usize);
                den.add(Mote::Plus { n }, at + vec2(-26.0, -30.0), 0.0);
                den.stars(at + vec2(0.0, -60.0), 6, 0.8);
                events.push(Event::Emptied {
                    ore,
                    n,
                    x: at.x,
                    y: at.y,
                });
                self.bank(ore, n, events);
            }
            Job::Climb => {
                den.turn(Way::Sink);
                den.push = Vec2::ZERO;
                self.farmer.facing = Facing::Down;
                events.push(Event::ClimbedDown);
            }
            Job::Wait(_) | Job::Nothing => {}
        }
    }

    /// The wrench comes down.
    fn land(&mut self, den: &mut Den, job: Job, events: &mut Vec<Event>) {
        if let Job::Bolt(i) = job {
            self.bolt(den, i as usize, events);
            return;
        }
        let lean = match self.farmer.facing {
            Facing::Left => vec2(-30.0, 0.0),
            Facing::Right => vec2(30.0, 0.0),
            Facing::Up => vec2(0.0, -20.0),
            Facing::Down => vec2(0.0, 20.0),
        };
        let from = den.pos + lean;
        // a lamp in reach is wound up whatever else the wrench hits
        if let Some(i) = self.wick_at_hand(den, den.pos) {
            self.light_wick(den, i, events);
        }
        if self.swat(den, from, events) {
            return;
        }
        let Some(foe) = &den.foe else { return };
        if !within(foe.pos, from, vec2(98.0, 58.0)) {
            return;
        }
        let from = den.pos;
        // with his claws in the ground he feels it twice as much
        if let Some(open) = self.beat_brute(den, from, [1, 2], events) {
            den.hush = if open { 5 } else { 3 };
        }
    }

    /// A turn of the wrench on the extractor at the ore of this number, whoever does it.
    pub(crate) fn bolt(&mut self, den: &mut Den, i: usize, events: &mut Vec<Event>) {
        let (_, at) = ores(cave::floor(self.planet, den.floor))[i];
        let work = &mut self.mine.rigs_mut(den.floor)[i];
        if work.runs() {
            return;
        }
        work.bolts += 1;
        work.since = 0.0;
        den.stars(at + vec2(0.0, -34.0), 5, 0.6);
        den.dust(at + vec2(0.0, 2.0), 4, 0.7);
        let (x, y) = (at.x, at.y);
        events.push(Event::Bolted { x, y });
        let works = self.mine.rigs(den.floor);
        if works[i].runs() {
            events.push(Event::SetUp {
                n: works.iter().filter(|w| w.runs()).count() as u32,
                of: works.len() as u32,
            });
        }
    }

    /// The brute takes a hit from somebody at `from`: so many while he is up, and so many while
    /// his claws stick. Whether they did, unless he felt nothing.
    pub(crate) fn beat_brute(
        &mut self,
        den: &mut Den,
        from: Vec2,
        hits: [u32; 2],
        events: &mut Vec<Event>,
    ) -> Option<bool> {
        // in his sleep he feels nothing
        let sound = !self.quiet_on(den.floor) || den.rouse > 0.0;
        let half = self.brute_hits(den.floor) / 2;
        let foe = den.foe.as_mut()?;
        if sound || !foe.fights() || foe.hidden() {
            return None;
        }
        let open = foe.open();
        foe.left = foe.left.saturating_sub(hits[usize::from(open)]);
        foe.stung = 0.0;
        let at = foe.pos + vec2((from.x - foe.pos.x) * 0.45, -56.0);
        let (x, y) = (foe.pos.x, foe.pos.y);
        if foe.left == 0 {
            foe.begin(Brutal::Beaten);
            events.push(Event::Beaten { x, y });
            self.clear_floor(den, events);
        } else if !foe.mad && foe.left <= half {
            foe.mad = true;
            foe.held = 0.0;
            events.push(foe.roars());
        } else if foe.act == Brutal::Doze {
            events.push(foe.roars());
        } else if open {
            foe.took += 1;
            if foe.took == 3 && foe.held <= 0.0 {
                foe.begin(Brutal::Reel);
            }
        }
        events.push(Event::Bonked { hard: open, x, y });
        den.shake = den.shake.max(if open { 5.0 } else { 2.5 });
        den.stars(at, if open { 9 } else { 5 }, if open { 1.0 } else { 0.7 });
        Some(open)
    }

    /// Nobody is left on a floor who minds: the lamps come on.
    pub(crate) fn clear_floor(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        self.mine.set_clear(den.floor);
        for h in den.crew.iter_mut().filter(|h| h.up()) {
            h.begin(crate::hands::Doing::Cheer, 1.5);
        }
        den.lit = DT;
        den.shake = 9.0;
        match boss(self.planet) {
            // nobody sits on the spring any more
            Boss::Toad => self.water.works.spring = true,
            Boss::Moth => self.moths_move_up(),
            _ => {}
        }
        if den.floor == 0 {
            events.push(Event::Cleared);
        } else {
            // what somebody lost down there, or kept under a bed
            let cogs = self.tuning.deep_cogs[den.floor as usize - 1];
            self.town.cogs += cogs;
            events.push(Event::FloorCleared {
                floor: den.floor,
                cogs,
            });
        }
    }

    /// The brute: he waits, he comes, he swings, and his claws stick.
    fn step_foe(&mut self, den: &mut Den, plan: &'static [&'static str], events: &mut Vec<Event>) {
        let Some(mut foe) = den.foe.take() else {
            return;
        };
        if foe.held > 0.0 && foe.act == Brutal::Winded {
            // somebody has him by the claws
            foe.held -= DT;
        } else {
            foe.spent += DT;
        }
        foe.stung = (foe.stung + DT).min(LONG);
        let over = foe.spent >= foe.lasts();
        let marks = den.marks();
        // whoever is nearest, or stands there to be hit
        let near = marks.iter().min_by(|a, b| {
            let far = |m: &Mark| apart(m.at, foe.pos) * m.pull;
            far(a).total_cmp(&far(b))
        });
        let near = near.map(|m| m.at);
        let e = near.map_or(vec2(0.0, 200.0), |at| at - foe.pos);
        let (x, y) = (foe.pos.x, foe.pos.y);
        if self.step_other(den, &mut foe, plan, &marks, near, over, events) {
            if std::mem::take(&mut foe.glass) {
                den.foe = Some(foe);
                self.batter(den, self.tuning.ram, self.tuning.ram_holds, events);
            } else if foe.pos.y <= cave::size(plan).1 + 170.0 {
                den.foe = Some(foe);
            }
            return;
        }
        match foe.act {
            Brutal::Idle | Brutal::Doze => {
                // through the small ones he sleeps, and a little longer
                if self.quiet_on(den.floor)
                    && den.rouse <= 0.0
                    && near.is_some_and(|at| apart(at, foe.pos) < self.tuning.brute_hears)
                {
                    events.push(foe.roars());
                }
            }
            Brutal::Roar => {
                let u = foe.u();
                if (0.36..0.85).contains(&u) {
                    den.shake = den.shake.max(4.0);
                    // it blows you off your feet, and hurts nobody
                    for m in &marks {
                        let e = m.at - foe.pos;
                        if apart(m.at, foe.pos) < 170.0 {
                            let way = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
                            den.shove(m.who, way.normalized() * 260.0);
                        }
                    }
                }
                if over {
                    foe.begin(Brutal::Stomp);
                }
            }
            Brutal::Sulk => {
                self.leave(den, &mut foe, plan, events);
                if foe.pos.y > cave::size(plan).1 + 170.0 {
                    return;
                }
            }
            Brutal::Stomp => {
                if near.is_none() {
                    // nobody left to go for
                    if foe.spent > 1.0 {
                        foe.begin(Brutal::Idle);
                    }
                } else if within(foe.pos + e, foe.pos, vec2(116.0, 62.0)) {
                    foe.side = if e.x > 0.0 { -1.0 } else { 1.0 };
                    foe.begin(Brutal::Swipe);
                    foe.took = 0;
                    events.push(Event::Wound { x, y });
                } else {
                    let speed = self.tuning.brute_speed * if foe.mad { 1.35 } else { 1.0 };
                    let blocks = self.in_the_way(den, true);
                    tread(den, &mut foe, plan, &blocks, e, speed, events);
                }
            }
            Brutal::Swipe => {
                let u = foe.u();
                if u >= 0.58 && !foe.landed {
                    foe.landed = true;
                    den.shake = den.shake.max(5.0);
                    den.dust(foe.pos + vec2(-foe.side * 60.0, 12.0), 5, 0.9);
                    events.push(Event::Swiped { x, y });
                    let middle = foe.pos + vec2(-foe.side * 30.0, 12.0);
                    for m in &marks {
                        if within(m.at, middle, vec2(118.0, 66.0)) {
                            self.strike(den, m.who, foe.pos, 460.0, events);
                        }
                    }
                }
                if over {
                    foe.begin(Brutal::Winded);
                }
            }
            Brutal::Winded | Brutal::Reel => {
                if over {
                    foe.begin(Brutal::Stomp);
                }
            }
            Brutal::Beaten => {
                if over {
                    foe.leaves = true;
                    foe.mad = false;
                    foe.begin(Brutal::Sulk);
                    foe.stuck = 0;
                }
            }
        }
        den.foe = Some(foe);
    }

    pub(crate) fn hurt(&mut self, den: &mut Den, from: Vec2, push: f32, events: &mut Vec<Event>) {
        den.hearts = den.hearts.saturating_sub(1);
        den.safe = 1.3;
        den.hush = 5;
        den.swings = false;
        let e = den.pos - from;
        let way = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
        den.push = way.normalized() * push;
        den.stars(den.pos + vec2(0.0, -56.0), 6, 0.8);
        // the farmer still looks at him
        self.farmer.facing = faced(-way, self.farmer.facing);
        self.farmer.begin(Act::Hurt);
        self.farmer.busy = 0.34;
        events.push(Event::Hurt {
            x: den.pos.x,
            y: den.pos.y,
        });
    }

    /// A blow lands on somebody, unless they were hit only just now. Whether it did.
    pub(crate) fn strike(
        &mut self,
        den: &mut Den,
        who: Option<usize>,
        from: Vec2,
        push: f32,
        events: &mut Vec<Event>,
    ) -> bool {
        match who {
            None if den.safe > 0.0 => return false,
            None => self.hurt(den, from, push, events),
            Some(i) => return self.dent(den, i, from, push, events),
        }
        true
    }

    /// Beaten, he goes out the way the farmer came in: round to the passage, then down it.
    fn leave(
        &mut self,
        den: &mut Den,
        foe: &mut Foe,
        plan: &'static [&'static str],
        events: &mut Vec<Event>,
    ) {
        let door = cave::door(plan);
        let e = door - foe.pos;
        let speed = self.tuning.brute_speed * 1.7;
        if e.x.abs() < 8.0 || foe.pos.y > door.y - 40.0 || foe.spent > 14.0 {
            // the passage is narrow for him
            let step = vec2(e.x.clamp(-1.0, 1.0), speed * DT);
            foe.pos += step;
            his_steps(den, foe, step, events);
        } else {
            let to = door + vec2(0.0, -230.0);
            let way = if e.x.abs() < 60.0 { e } else { to - foe.pos };
            let blocks = self.in_the_way(den, true);
            tread(den, foe, plan, &blocks, way, speed, events);
        }
    }
}

/// Pixels he goes in one turn of his walk, a step with each foot.
const TURN: f32 = 74.0;

/// He walks that way, and round what is in it.
fn tread(
    den: &mut Den,
    foe: &mut Foe,
    plan: &'static [&'static str],
    blocks: &[Block],
    way: Vec2,
    speed: f32,
    events: &mut Vec<Event>,
) {
    let mut dir = way.normalized();
    if foe.round != 0 {
        let turned = Vec2::from_angle(dir.angle() + 1.3 * foe.round.signum() as f32);
        foe.round -= foe.round.signum();
        dir = turned;
    }
    let step = dir * (speed * DT);
    let to = slide(blocks, foe.pos, step);
    let to = cave::keep_in(plan, foe.pos, to, 40.0);
    let went = to - foe.pos;
    foe.pos = to;
    if went.length() < step.length() * 0.4 {
        foe.stuck += 1;
        if foe.stuck > 14 {
            foe.stuck = 0;
            // the other way round next time
            foe.round = if foe.walked.fract() < 0.5 { 60 } else { -60 };
        }
    }
    his_steps(den, foe, went, events);
}

fn his_steps(den: &mut Den, foe: &mut Foe, went: Vec2, events: &mut Vec<Event>) {
    let far = went.length();
    if far < 0.01 {
        return;
    }
    let was = foe.walked;
    foe.walked += far / TURN;
    // drawn so that a foot on the ground stays where it is
    foe.stride += (went.normalized() * TURN - foe.stride) * 0.2;
    if (was * 2.0).floor() != (foe.walked * 2.0).floor() {
        den.shake = den.shake.max(1.6);
        den.dust(foe.pos + vec2(0.0, 4.0), 2, 0.7);
        events.push(Event::Stomped {
            x: foe.pos.x,
            y: foe.pos.y,
        });
    }
}

/// Somebody in the cave whom one could go for.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mark {
    pub at: Vec2,
    /// A robot by its place in the crew, or the farmer.
    pub who: Option<usize>,
    /// Off the ground, where what runs along it does not get.
    pub flies: bool,
    /// How far off it seems: who stands in front is gone for before the rest.
    pub pull: f32,
}

impl Den {
    /// Everybody on their feet.
    pub(crate) fn marks(&self) -> Vec<Mark> {
        let farmer = (self.way == Way::Here && self.hearts > 0).then_some(Mark {
            at: self.pos,
            who: None,
            flies: false,
            pull: 1.0,
        });
        let crew = self.crew.iter().enumerate();
        farmer
            .into_iter()
            .chain(crew.filter_map(|(i, h)| h.mark(i)))
            .collect()
    }

    pub(crate) fn shove(&mut self, who: Option<usize>, push: Vec2) {
        match who {
            None => self.push = push,
            Some(i) => self.crew[i].shove(push),
        }
    }
}

/// The brute's bed: where it stands from its letter, and how far it reaches.
const BED: (Vec2, Vec2) = (vec2(0.0, -6.0), vec2(96.0, 34.0));

impl World {
    pub(crate) fn check_mine(&self) -> Result<(), String> {
        if self.mine.floors() != cave::floors(self.planet) {
            return Err(format!("{} lower floors", self.mine.deep.len()));
        }
        for floor in 0..self.mine.floors() {
            let (rigs, cleared) = (self.mine.rigs(floor), self.mine.clear(floor));
            let want = ores(cave::floor(self.planet, floor)).len();
            if rigs.len() != want {
                return Err(format!("{} works on floor {floor}, not {want}", rigs.len()));
            }
            if self.mine.gone(floor) > waves(self.planet, floor) {
                return Err(format!(
                    "{} lots of small ones gone from floor {floor}",
                    self.mine.gone(floor)
                ));
            }
            for w in rigs {
                if w.bolts > BOLTS || !(0.0..=1000.0).contains(&w.glass) {
                    return Err(format!("an extractor is {w:?}"));
                }
                if w.bolts > 0 && !cleared {
                    return Err(format!("an extractor stands on floor {floor}, not cleared"));
                }
            }
            if cleared && !self.mine.reached(floor) {
                return Err(format!("floor {floor} is cleared before the one over it"));
            }
        }
        // its orders can be read down there
        let there = matches!(self.scene, Scene::Cave | Scene::Orders);
        if self.scene == Scene::Cave && self.den.is_none() || self.den.is_some() && !there {
            return Err(format!(
                "{:?}, and a visit: {}",
                self.scene,
                self.den.is_some()
            ));
        }
        for den in self.den.iter().chain(&self.below) {
            let plan = cave::floor(self.planet, den.floor);
            if den.way == Way::Here && !cave::inside(plan, den.pos) {
                return Err(format!("the farmer is in the rock at {:?}", den.pos));
            }
            if let Some(p) = den
                .pests
                .iter()
                .find(|p| p.act != crate::Antic::Out && !cave::inside(plan, p.pos))
            {
                return Err(format!("in the rock: {p:?}"));
            }
        }
        self.check_crew()
    }
}
