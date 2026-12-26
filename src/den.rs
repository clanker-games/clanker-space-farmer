//! A visit to a planet's cave: in at the sleeping rock's mouth, a fight with the brute, and the
//! extractors that work there once he has gone. The cave's shape and its look are `cave.rs`;
//! this is what happens in it. Nothing here draws from `World::rng`, so a farm grows the same
//! whether or not anybody goes in.

use crate::cave::{self, DEN, HALL};
use crate::cave_art::Ore;
use crate::farm::{Facing, STEPS};
use crate::farmer_art::Act;
use crate::later_art::Brutal;
use crate::looks::LONG;
use crate::pests::{Pest, WAVES};
use crate::{Event, Fx, Mote, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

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
}

impl Work {
    pub fn runs(&self) -> bool {
        self.bolts >= BOLTS
    }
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
    /// All the ore ever carried out, of each kind. It comes along to the next planet.
    pub ore: [u32; 3],
}

impl Mine {
    pub fn new(planet: u32) -> Mine {
        Mine {
            works: vec![Work::default(); ores(plan(planet)).len()],
            ..Mine::default()
        }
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
}

/// What A would do in the cave, here and now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    Swing,
    /// A turn of the wrench on the extractor at the ore of this number.
    Bolt(u32),
    /// The glass of that one into the farmer's pockets.
    Empty(u32),
    /// It runs, and there is nothing in its glass yet.
    Wait,
    Nothing,
}

/// The plan of a planet's cave.
pub fn plan(planet: u32) -> &'static [&'static str] {
    if planet.is_multiple_of(2) {
        &DEN
    } else {
        &HALL
    }
}

/// The places with ore, in the plan's order.
pub fn ores(plan: &[&str]) -> Vec<(Ore, Vec2)> {
    cave::spots(plan, "123")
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
    fn new(pos: Vec2, left: u32) -> Foe {
        Foe {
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
            Way::Thrown => true,
            Way::Here | Way::Down => false,
        }
    }

    /// How far the picture is open, 0 shut to 1.
    pub fn open(&self) -> f32 {
        let part = |from: u32, lasts: f32| (self.age as f32 - from as f32).max(0.0) / lasts;
        match self.way {
            Way::In if self.outside() => 1.0 - part(HALF - 18, 17.0),
            Way::In => part(HALF, 20.0),
            Way::Out if self.outside() => part(HALF, 20.0),
            Way::Out => 1.0 - part(HALF - 18, 17.0),
            Way::Down => 1.0 - part(LIES - 20, 19.0),
            Way::Thrown => part(0, 20.0),
            Way::Here => 1.0,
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

    fn turn(&mut self, way: Way) {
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

    fn add(&mut self, mote: Mote, at: Vec2, late: f32) {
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

    /// Enough of this ore has been carried out for what it does.
    pub fn boon(&self, ore: Ore) -> bool {
        self.mine.ore[ore as usize] >= self.tuning.boons[ore as usize]
    }

    /// Seconds a watering lasts.
    pub fn stays_wet(&self) -> f32 {
        self.tuning.wet
            * if self.boon(Ore::Shard) {
                self.tuning.shard_wet
            } else {
                1.0
            }
    }

    /// An extractor's glass is full to the brim, and nobody has come for it.
    pub fn brims(&self) -> bool {
        let room = self.tuning.glass as f32;
        self.mine.works.iter().any(|w| w.runs() && w.glass >= room)
    }

    /// The extractors work, wherever the farmer is.
    pub(crate) fn extract(&mut self) {
        let room = self.tuning.glass as f32;
        for w in &mut self.mine.works {
            w.since = (w.since + DT).min(LONG);
            if w.runs() {
                w.glass = (w.glass + DT / self.tuning.pull).min(room);
            }
        }
    }

    /// In at the mouth.
    pub(crate) fn go_in(&mut self) {
        let plan = plan(self.planet);
        let cleared = self.mine.cleared;
        self.mine.visits += 1;
        let at = cave::door(plan) + vec2(0.0, 34.0);
        let left = self.tuning.brute_hits[self.planet as usize % 2];
        let mut den = Den {
            way: Way::In,
            age: 0,
            pos: at,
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
                .map(|&(_, at)| Foe::new(at, left)),
            lit: if cleared { LONG } else { 0.0 },
            cam: Vec2::ZERO,
            fx: Vec::new(),
            shake: 0.0,
            hush: 0,
        };
        den.cam = den.aim_cam(plan, Vec2::ZERO);
        self.den = Some(den);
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
        self.grow(&mut told);
        self.park();
        crate::robots::step(self, &blocks, &mut told);
        self.step_town(&blocks, &mut told);
        self.extract();
        events.extend(told.into_iter().filter(|event| {
            matches!(
                event,
                Event::Delivered { .. }
                    | Event::Woke { .. }
                    | Event::BigCan
                    | Event::BigBasket
                    | Event::Learned
                    | Event::Full
                    | Event::MailOut
            )
        }));
        self.follow();
        if !self.brawls() {
            self.tick_news();
        }
    }

    /// The brute is there: whatever is new on the farm waits until he is done with.
    pub(crate) fn brawls(&self) -> bool {
        self.den
            .as_ref()
            .is_some_and(|den| den.foe.as_ref().is_some_and(crate::den::Foe::fights))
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
        let plan = plan(self.planet);
        match den.way {
            Way::In | Way::Out => self.pass(&mut den, events),
            Way::Here => self.step_den(&mut den, input, events),
            Way::Down => {
                self.farmer.moving = 0.0;
                self.carry(&mut den, plan);
                World::gloat(&mut den);
                if let Some(foe) = &mut den.foe
                    && foe.awake()
                {
                    // he ends his blow, and has something to roar about
                    foe.spent += DT;
                    foe.stung = (foe.stung + DT).min(LONG);
                    if foe.act != Brutal::Roar && foe.spent >= foe.lasts().min(1.0) {
                        foe.begin(Brutal::Roar);
                        events.push(Event::Roared {
                            x: foe.pos.x,
                            y: foe.pos.y,
                        });
                    }
                }
                if den.age >= LIES {
                    den.turn(Way::Thrown);
                    if let Some(at) = self.mouth() {
                        self.farmer.pos = self.tuning.wrap.norm(at + vec2(-30.0, 26.0));
                        self.cam = self.tuning.wrap.norm(self.farmer.pos + vec2(0.0, -30.0));
                    }
                    self.farmer.facing = Facing::Down;
                    events.push(Event::ThrownOut);
                }
            }
            Way::Thrown => {
                if den.age >= GETS_UP {
                    self.farmer.act = Act::None;
                    self.farmer.busy = 0.2;
                    self.go(Scene::Farm);
                    return;
                }
            }
        }
        if den.way == Way::Out && den.age >= WHOLE {
            // the press that walked out does no chore
            self.farmer.busy = 0.2;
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
        self.den = Some(den);
        Lessons::step_in(self, crate::lessons::CAVE, |w| &mut w.lessons);
    }

    /// The walk through the mouth, which nobody steers.
    fn pass(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        let speed = self.tuning.walk_speed;
        let plan = plan(self.planet);
        let into = den.way == Way::In;
        if den.outside() {
            let Some(mouth) = self.mouth() else { return };
            let wrap = self.tuning.wrap;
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
        let y = if into { -1.0 } else { 1.0 };
        let door = cave::door(plan);
        let x = (door.x - den.pos.x).clamp(-1.0, 1.0) * if into { 0.0 } else { 1.0 };
        let step = vec2(x, y * speed * DT);
        den.pos += step;
        self.stride_on(step, events);
        if into && den.age >= WHOLE {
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
        let plan = plan(self.planet);
        let more = if his { 1.25 } else { 1.0 };
        let mut out: Vec<Block> = ores(plan)
            .into_iter()
            .map(|(_, at)| (at + vec2(0.0, -4.0), vec2(44.0, 19.0) * more))
            .collect();
        let stands = if self.mine.cleared { "sl" } else { "s" };
        out.extend(
            cave::spots(plan, stands)
                .into_iter()
                .map(|(_, at)| (at + vec2(0.0, -3.0), vec2(24.0, 12.0) * more)),
        );
        if let Some(foe) = &den.foe
            && !his
            && !foe.leaves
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
        if !self.mine.cleared {
            return Job::Nothing;
        }
        let near = ores(plan(self.planet))
            .into_iter()
            .enumerate()
            .map(|(i, (_, at))| (apart(den.pos, at), i))
            .filter(|(far, _)| *far < 84.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = near else {
            return Job::Nothing;
        };
        let work = &self.mine.works[i];
        if !work.runs() {
            Job::Bolt(i as u32)
        } else if work.glass >= 1.0 {
            Job::Empty(i as u32)
        } else {
            Job::Wait
        }
    }

    fn step_den(&mut self, den: &mut Den, input: &Input, events: &mut Vec<Event>) {
        if den.hush > 0 {
            // a blow lands: all of it holds its breath
            den.hush -= 1;
            return;
        }
        let plan = plan(self.planet);
        let pressed = input.newly_pressed(&self.prev);
        den.safe = (den.safe - DT).max(0.0);
        self.farmer.busy = (self.farmer.busy - DT).max(0.0);
        if den.foe.is_none() && self.mine.cleared || den.lit > 0.0 {
            den.lit = (den.lit + DT).min(LONG);
        }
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
        self.step_pests(den, plan, events);
        self.step_foe(den, plan, events);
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

    fn begin_job(&mut self, den: &mut Den, job: Job, events: &mut Vec<Event>) {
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
                        let at = ores(plan(self.planet))[i as usize].1;
                        look(&mut self.farmer, at);
                    }
                    _ if near.is_some_and(|(far, _)| far < 150.0) => {
                        look(&mut self.farmer, near.map_or(den.pos, |n| n.1));
                    }
                    // near him the farmer turns to him, so a swing is never at the air behind
                    (_, Some(foe)) if self.quiet() && apart(den.pos, foe.pos) < 150.0 => {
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
                let (ore, at) = ores(plan(self.planet))[i as usize];
                look(&mut self.farmer, at);
                self.farmer.begin(Act::Load);
                self.farmer.busy = 0.4;
                let work = &mut self.mine.works[i as usize];
                let n = work.glass.floor() as u32;
                work.glass -= n as f32;
                work.since = 0.0;
                let had = self.boon(ore);
                self.mine.ore[ore as usize] += n;
                den.add(Mote::Plus { n }, at + vec2(-26.0, -30.0), 0.0);
                den.stars(at + vec2(0.0, -60.0), 6, 0.8);
                events.push(Event::Emptied {
                    ore,
                    n,
                    x: at.x,
                    y: at.y,
                });
                if !had && self.boon(ore) {
                    for r in &mut self.robots {
                        r.glad = 0.0;
                    }
                    events.push(Event::Boon { ore });
                }
            }
            Job::Wait | Job::Nothing => {}
        }
    }

    /// The wrench comes down.
    fn land(&mut self, den: &mut Den, job: Job, events: &mut Vec<Event>) {
        if let Job::Bolt(i) = job {
            let (_, at) = ores(plan(self.planet))[i as usize];
            let work = &mut self.mine.works[i as usize];
            work.bolts += 1;
            work.since = 0.0;
            den.stars(at + vec2(0.0, -34.0), 5, 0.6);
            den.dust(at + vec2(0.0, 2.0), 4, 0.7);
            let (x, y) = (at.x, at.y);
            events.push(Event::Bolted { x, y });
            if self.mine.works[i as usize].runs() {
                let works = &self.mine.works;
                events.push(Event::SetUp {
                    n: works.iter().filter(|w| w.runs()).count() as u32,
                    of: works.len() as u32,
                });
            }
            return;
        }
        let lean = match self.farmer.facing {
            Facing::Left => vec2(-30.0, 0.0),
            Facing::Right => vec2(30.0, 0.0),
            Facing::Up => vec2(0.0, -20.0),
            Facing::Down => vec2(0.0, 20.0),
        };
        let from = den.pos + lean;
        if self.swat(den, from, events) {
            return;
        }
        // in his sleep he feels nothing
        let sound = !self.quiet() || den.rouse > 0.0;
        let Some(foe) = &mut den.foe else { return };
        if sound || !foe.fights() || !within(foe.pos, from, vec2(98.0, 58.0)) {
            return;
        }
        // with his claws in the ground he feels it twice as much
        let open = foe.open();
        let n = if open { 2 } else { 1 };
        foe.left = foe.left.saturating_sub(n);
        foe.stung = 0.0;
        let half = self.tuning.brute_hits[self.planet as usize % 2] / 2;
        let at = foe.pos + vec2((den.pos.x - foe.pos.x) * 0.45, -56.0);
        let (x, y) = (foe.pos.x, foe.pos.y);
        if foe.left == 0 {
            foe.begin(Brutal::Beaten);
            self.mine.cleared = true;
            den.lit = DT;
            den.shake = 9.0;
            events.push(Event::Beaten { x, y });
            events.push(Event::Cleared);
        } else if !foe.mad && foe.left <= half {
            foe.mad = true;
            foe.begin(Brutal::Roar);
            events.push(Event::Roared { x, y });
        } else if foe.act == Brutal::Doze {
            foe.begin(Brutal::Roar);
            events.push(Event::Roared { x, y });
        } else if open {
            foe.took += 1;
            if foe.took == 3 {
                foe.begin(Brutal::Reel);
            }
        }
        events.push(Event::Bonked { hard: open, x, y });
        den.hush = if open { 5 } else { 3 };
        den.shake = den.shake.max(if open { 5.0 } else { 2.5 });
        den.stars(at, if open { 9 } else { 5 }, if open { 1.0 } else { 0.7 });
    }

    /// The brute: he waits, he comes, he swings, and his claws stick.
    fn step_foe(&mut self, den: &mut Den, plan: &'static [&'static str], events: &mut Vec<Event>) {
        let Some(mut foe) = den.foe.take() else {
            return;
        };
        foe.spent += DT;
        foe.stung = (foe.stung + DT).min(LONG);
        let over = foe.spent >= foe.lasts();
        let e = den.pos - foe.pos;
        let (x, y) = (foe.pos.x, foe.pos.y);
        match foe.act {
            Brutal::Idle | Brutal::Doze => {
                // through the small ones he sleeps, and a little longer
                if self.quiet()
                    && den.rouse <= 0.0
                    && apart(den.pos, foe.pos) < self.tuning.brute_hears
                {
                    foe.begin(Brutal::Roar);
                    events.push(Event::Roared { x, y });
                }
            }
            Brutal::Roar => {
                let u = foe.u();
                if (0.36..0.85).contains(&u) {
                    den.shake = den.shake.max(4.0);
                    // it blows you off your feet, and hurts nobody
                    if apart(den.pos, foe.pos) < 170.0 {
                        let way = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
                        den.push = way.normalized() * 260.0;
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
                if within(den.pos, foe.pos, vec2(116.0, 62.0)) {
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
                    if den.safe <= 0.0 && within(den.pos, middle, vec2(118.0, 66.0)) {
                        self.hurt(den, foe.pos, 460.0, events);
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

impl World {
    pub(crate) fn check_mine(&self) -> Result<(), String> {
        let want = ores(plan(self.planet)).len();
        if self.mine.works.len() != want {
            return Err(format!("{} works, not {want}", self.mine.works.len()));
        }
        if self.mine.pests > WAVES {
            return Err(format!("{} lots of small ones gone", self.mine.pests));
        }
        for w in &self.mine.works {
            if w.bolts > BOLTS || !(0.0..=1000.0).contains(&w.glass) {
                return Err(format!("an extractor is {w:?}"));
            }
            if w.bolts > 0 && !self.mine.cleared {
                return Err("an extractor stands in his cave".into());
            }
        }
        if (self.scene == Scene::Cave) != self.den.is_some() {
            return Err(format!(
                "{:?}, and a visit: {}",
                self.scene,
                self.den.is_some()
            ));
        }
        if let Some(den) = &self.den
            && den.way == Way::Here
            && !cave::inside(plan(self.planet), den.pos)
        {
            return Err(format!("the farmer is in the rock at {:?}", den.pos));
        }
        if let Some(den) = &self.den
            && let Some(p) = den
                .pests
                .iter()
                .find(|p| p.act != crate::Antic::Out && !cave::inside(plan(self.planet), p.pos))
        {
            return Err(format!("in the rock: {p:?}"));
        }
        Ok(())
    }
}
