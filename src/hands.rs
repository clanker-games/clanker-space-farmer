//! The farmer's robots in the cave: what each part of one is good for down there, and how it
//! fights. The body is how much it can take, the way to move how it gets out of the way, and
//! the tool what it does to whom. `crew.rs` sends them and brings them home. Nothing here draws
//! from `World::rng`.

use crate::bosses::Boss;
use crate::cave;
use crate::cave_art::Ore;
use crate::den::{Den, Mark, Way, apart, ores, slide, within};
use crate::later_art::Brutal;
use crate::looks::LONG;
use crate::parts::{Body, Make, Mover};
use crate::pest_art::{Antic, Vermin};
use crate::pests::Hit;
use crate::robot_art::Kind;
use crate::view::hash;
use crate::{Event, Mote, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// Where a robot keeps itself: the first blank of its sentence for the cave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stand {
    /// First to everybody, and the one they go for.
    Front,
    #[default]
    Among,
    /// Out of reach of all it can keep away from.
    Back,
}

impl Stand {
    pub const ALL: [Stand; 3] = [Stand::Front, Stand::Among, Stand::Back];

    pub fn says(self) -> &'static str {
        match self {
            Stand::Front => "goes in front",
            Stand::Among => "stays with the others",
            Stand::Back => "hangs back",
        }
    }
}

/// Whom it sees to first: the second blank, with three to choose from for each tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pick {
    #[default]
    Near,
    Bats,
    Crabs,
    Shells,
    /// Whoever lies on their back, or has their claws stuck.
    Flat,
    /// Whoever is about to run at somebody.
    Coming,
    /// Of its own side: who has lost the most hearts, who is down, or the farmer.
    Hurt,
    Fallen,
    You,
}

impl Pick {
    pub fn all(kind: Kind) -> [Pick; 3] {
        match kind {
            Kind::Waterer => [Pick::Bats, Pick::Crabs, Pick::Near],
            Kind::Picker => [Pick::Near, Pick::Flat, Pick::Bats],
            Kind::Planter => [Pick::Shells, Pick::Flat, Pick::Near],
            Kind::Hauler => [Pick::Shells, Pick::Coming, Pick::Near],
            Kind::Oiler => [Pick::Hurt, Pick::Fallen, Pick::You],
            Kind::Mender => [Pick::Crabs, Pick::Shells, Pick::Near],
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Pick::Near => "whoever is nearest",
            Pick::Bats => "bats first",
            Pick::Crabs => "crabs first",
            Pick::Shells => "shells first",
            Pick::Flat => "whoever is on their back",
            Pick::Coming => "whoever is about to run",
            Pick::Hurt => "whoever is hurt most",
            Pick::Fallen => "whoever has gone down",
            Pick::You => "you first",
        }
    }
}

/// What it is told for the cave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ways {
    pub stand: Stand,
    pub pick: Pick,
}

impl Ways {
    /// What a robot is offered to begin with.
    pub fn first(kind: Kind, make: &Make) -> Ways {
        let stand = match (kind, make.body) {
            (Kind::Waterer | Kind::Oiler, _) => Stand::Back,
            (_, Body::Barrel) => Stand::Front,
            _ => Stand::Among,
        };
        Ways {
            stand,
            pick: Pick::all(kind)[0],
        }
    }

    /// One its tool knows nothing of is as good as the first.
    pub fn picks(&self, kind: Kind) -> Pick {
        let all = Pick::all(kind);
        if all.contains(&self.pick) {
            self.pick
        } else {
            all[0]
        }
    }
}

/// What it does with its tool down there, as its sentence says it.
pub fn verb(kind: Kind) -> &'static str {
    match kind {
        Kind::Waterer => "squirts",
        Kind::Picker => "boxes",
        Kind::Planter => "drills",
        Kind::Hauler => "hooks",
        Kind::Oiler => "patches up",
        Kind::Mender => "singes",
    }
}

/// What a robot in the cave is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Doing {
    /// On its way, or looking about.
    Ready,
    /// At somebody with its tool.
    Strike,
    /// At one of its own side with the oil can.
    Patch,
    /// At an extractor: a bolt, or its glass.
    Bolt,
    Load,
    /// Knocked back.
    Hurt,
    /// Out of hearts, and sitting there.
    Down,
    /// The lamps are on.
    Cheer,
}

/// A robot in the cave.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hand {
    /// Its id among the farmer's robots.
    pub robot: u32,
    pub kind: Kind,
    pub make: Make,
    pub ways: Ways,
    pub wear: f32,
    pub pos: Vec2,
    pub hearts: u32,
    pub most: u32,
    pub act: Doing,
    /// Seconds into it.
    pub spent: f32,
    /// How long this one lasts.
    pub lasts: f32,
    /// Where it is done to.
    pub aim: Vec2,
    /// It has had its effect.
    done: bool,
    /// The pest it is at, by its number in its lot.
    at: Option<u32>,
    /// The mate or the extractor, by its place.
    with: Option<u32>,
    /// The lamp it winds up, by its place.
    lights: Option<u32>,
    /// Seconds until its tool is ready again.
    pub rest: f32,
    /// Water or oil it has left.
    pub charge: f32,
    pub load: [u32; crate::den::ORES],
    pub safe: f32,
    pub push: Vec2,
    pub stung: f32,
    /// Seconds it has seen something come at it, and goes on getting out of the way.
    wary: f32,
    dodges: f32,
    way: Vec2,
    /// Seconds it got nowhere, and the way round it takes then.
    stuck: f32,
    round: f32,
    /// Where it was when it last got anywhere, and seconds it has wanted to go on since.
    was: Vec2,
    wants: f32,
    /// How high it is, on a spring over what runs at it.
    pub high: f32,
    pub hops: f32,
    /// For the eye: the way it faces, how far round it has turned, its walk and its stride.
    pub face: f32,
    pub turn: f32,
    pub phase: f32,
    pub run: f32,
    pub stride: Vec2,
}

/// How a tool is used on somebody: how far off, seconds it takes, and seconds until the next.
struct Use {
    reach: f32,
    lasts: f32,
    rest: f32,
}

fn used(kind: Kind) -> Use {
    let (reach, lasts, rest) = match kind {
        Kind::Waterer => (205.0, 0.7, 1.0),
        Kind::Picker => (54.0, 0.46, 0.3),
        Kind::Planter => (58.0, 0.85, 0.55),
        Kind::Hauler => (96.0, 0.75, 1.1),
        Kind::Oiler => (54.0, 0.7, 1.0),
        Kind::Mender => (74.0, 0.8, 0.7),
    };
    Use { reach, lasts, rest }
}

/// What a hand would do next.
enum Next {
    /// Go there, and stop within so many pixels.
    Go(Vec2, f32),
    /// Use its tool on the pest at this place in the list, or on the brute.
    Pest(usize),
    Brute,
    /// Its oil on a mate, or on the farmer.
    Mate(usize),
    You,
    Rig(usize, bool),
    /// A lamp to be wound up.
    Wick(usize),
    Stay,
}

impl Hand {
    pub fn new(robot: &crate::Robot, make: Make, k: &crate::Tuning, at: Vec2) -> Hand {
        let hearts = k.hearts_of(&make);
        let mut hand = Hand {
            robot: robot.id,
            kind: robot.kind,
            make,
            ways: robot.ways.unwrap_or(Ways::first(robot.kind, &make)),
            wear: robot.wear,
            pos: at,
            hearts,
            most: hearts,
            act: Doing::Ready,
            spent: 0.0,
            lasts: 0.0,
            aim: at,
            done: false,
            at: None,
            with: None,
            rest: hash(robot.id, 11) * 0.6,
            charge: 0.0,
            load: [0; crate::den::ORES],
            lights: None,
            safe: 0.0,
            push: Vec2::ZERO,
            stung: LONG,
            wary: 0.0,
            dodges: 0.0,
            way: Vec2::ZERO,
            stuck: 0.0,
            round: 0.0,
            was: at,
            wants: 0.0,
            high: 0.0,
            hops: 0.0,
            face: 1.0,
            turn: 1.0,
            phase: 0.0,
            run: 0.0,
            stride: Vec2::ZERO,
        };
        hand.charge = hand.holds(k);
        hand
    }

    /// As somebody to go for.
    pub(crate) fn mark(&self, i: usize) -> Option<Mark> {
        self.up().then_some(Mark {
            at: self.pos,
            who: Some(i),
            flies: self.flies() || self.high > 14.0,
            pull: match self.ways.stand {
                Stand::Front => 0.55,
                Stand::Among => 1.0,
                Stand::Back => 1.5,
            },
        })
    }

    pub fn flies(&self) -> bool {
        self.make.mover == Mover::Balloon
    }

    /// On its feet, and in it with the rest.
    pub fn up(&self) -> bool {
        self.hearts > 0
    }

    pub(crate) fn shove(&mut self, push: Vec2) {
        // a barrel hardly moves, and legs find their feet
        let k = match (self.make.body, self.make.mover) {
            (Body::Barrel, _) => 0.3,
            (_, Mover::Legs) => 0.55,
            _ => 1.0,
        };
        self.push = push * k;
    }

    /// The mate or the extractor it is at.
    pub(crate) fn with(&self) -> Option<u32> {
        self.with
    }

    pub(crate) fn begin(&mut self, act: Doing, lasts: f32) {
        self.act = act;
        self.spent = 0.0;
        self.lasts = lasts;
        self.done = false;
    }

    /// How far through what it does, 0 to 1.
    pub fn u(&self) -> f32 {
        if self.lasts <= 0.0 {
            0.0
        } else {
            (self.spent / self.lasts).min(1.0)
        }
    }

    /// Squirts or drops of oil there is room for.
    fn holds(&self, k: &crate::Tuning) -> f32 {
        match self.kind {
            Kind::Waterer | Kind::Oiler => k.holds(&self.make, self.kind) as f32,
            _ => 1.0,
        }
    }

    /// Ore it can carry.
    pub fn room(&self, k: &crate::Tuning) -> u32 {
        match self.kind {
            Kind::Hauler => k.holds(&self.make, Kind::Hauler),
            _ => k.pockets,
        }
    }

    pub fn loaded(&self) -> u32 {
        self.load.iter().sum()
    }
}

impl World {
    /// How fast a hand goes: slower as it wears, and faster with embers in it.
    fn hand_pace(&self, h: &Hand) -> f32 {
        let k = &self.tuning;
        k.built_speed
            * k.body_pace[h.make.body as usize]
            * k.cave_pace[h.make.mover as usize]
            * (1.0 - k.wear_slows * h.wear)
            * self.boon_of(Ore::Ember)
    }

    /// And how quick it is with its tool.
    fn hand_quick(&self, h: &Hand) -> f32 {
        let k = &self.tuning;
        k.body_hands[h.make.body as usize]
            * k.cave_hands[h.make.mover as usize]
            * (1.0 - k.wear_slows * h.wear)
            * self.boon_of(Ore::Curl)
    }

    /// Something lands on a robot. Whether it felt it.
    pub(crate) fn dent(
        &mut self,
        den: &mut Den,
        i: usize,
        from: Vec2,
        push: f32,
        events: &mut Vec<Event>,
    ) -> bool {
        let h = &mut den.crew[i];
        if h.safe > 0.0 || !h.up() {
            return false;
        }
        // his claws are worth two of anybody else's
        let blow = if push > 400.0 { 2 } else { 1 };
        h.hearts = h.hearts.saturating_sub(blow);
        // and legs find their feet before the next one
        h.safe = if h.make.mover == Mover::Legs {
            1.5
        } else {
            0.9
        };
        h.stung = 0.0;
        let e = h.pos - from;
        let way = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
        h.shove(way.normalized() * push);
        h.face = if e.x > 0.0 { -1.0 } else { 1.0 };
        let (x, y) = (h.pos.x, h.pos.y);
        if h.hearts == 0 {
            h.begin(Doing::Down, 0.0);
            h.high = 0.0;
            h.hops = 0.0;
            events.push(Event::Conked { x, y });
        } else {
            // whoever is a barrel goes on with what it was at
            if h.make.body != Body::Barrel {
                let lasts = if h.make.mover == Mover::Legs {
                    0.25
                } else {
                    0.45
                };
                h.begin(Doing::Hurt, lasts);
            }
            events.push(Event::Dented { x, y });
        }
        let at = h.pos + vec2(0.0, -40.0);
        den.stars(at, 5, 0.7);
        if let Some(trip) = &mut self.crew.out {
            trip.dents += 1;
            trip.downs += u32::from(den.crew[i].hearts == 0);
        }
        true
    }

    /// One step of all the robots on a floor.
    pub(crate) fn step_hands(
        &mut self,
        den: &mut Den,
        plan: &'static [&'static str],
        events: &mut Vec<Event>,
    ) {
        if den.crew.is_empty() {
            return;
        }
        let blocks = self.in_the_way(den, false);
        let leads = self.crew_leads(den, plan, events);
        for i in 0..den.crew.len() {
            let mut h = den.crew[i].clone();
            self.step_hand(den, i, &mut h, plan, &blocks, &leads, events);
            den.crew[i] = h;
        }
        self.crew_leaves(den, plan, &leads);
    }

    #[allow(clippy::too_many_arguments)]
    fn step_hand(
        &mut self,
        den: &mut Den,
        i: usize,
        h: &mut Hand,
        plan: &'static [&'static str],
        blocks: &[(Vec2, Vec2)],
        leads: &Leads,
        events: &mut Vec<Event>,
    ) {
        let quick = self.hand_quick(h);
        h.safe = (h.safe - DT).max(0.0);
        h.stung = (h.stung + DT).min(LONG);
        h.rest = (h.rest - DT * quick).max(0.0);
        h.spent += DT;
        let holds = h.holds(&self.tuning);
        // the walls drip, and a can fills by itself, slowly
        if h.act == Doing::Ready {
            let drip = match h.kind {
                Kind::Waterer => 0.55,
                Kind::Oiler => 0.07,
                _ => 1.0,
            };
            h.charge = (h.charge + DT * drip).min(holds);
        }
        if h.push != Vec2::ZERO {
            let to = if h.flies() {
                h.pos + h.push * DT
            } else {
                slide(blocks, h.pos, h.push * DT)
            };
            h.pos = cave::keep_in(plan, h.pos, to, 17.0);
            h.push *= 0.88;
            if h.push.length() < 12.0 {
                h.push = Vec2::ZERO;
            }
        }
        // a hop over what runs along the ground
        if h.hops > 0.0 {
            let was = h.hops;
            h.hops = (h.hops - DT).max(0.0);
            h.high = trig::sin((h.hops / HOP).min(1.0) * PI) * 58.0;
            if was > 0.0 && h.hops == 0.0 {
                den.dust(h.pos, 2, 0.5);
            }
        }
        h.turn += (h.face - h.turn) * 0.3;
        let went = match h.act {
            Doing::Down => {
                if leads.home {
                    // up again, seeing stars, and out
                    h.begin(Doing::Ready, 0.0);
                }
                Vec2::ZERO
            }
            Doing::Hurt | Doing::Cheer => {
                if h.spent >= h.lasts {
                    h.begin(Doing::Ready, 0.0);
                }
                Vec2::ZERO
            }
            Doing::Strike | Doing::Patch | Doing::Bolt | Doing::Load => {
                h.spent += DT * (quick - 1.0);
                if h.spent >= h.lasts * 0.5 && !h.done {
                    h.done = true;
                    self.hand_lands(den, i, h, events);
                }
                if h.spent >= h.lasts {
                    h.begin(Doing::Ready, 0.0);
                }
                Vec2::ZERO
            }
            Doing::Ready if !h.up() => {
                self.hand_goes(den, i, h, leads.out, 6.0, 0.62, plan, blocks)
            }
            Doing::Ready => self.hand_ready(den, i, h, plan, blocks, leads, events),
        };
        // the walk as it is drawn: a foot that stands stays where it is
        let far = went.length();
        if far > 0.05 {
            let pace = 1.0 - self.tuning.wear_slows * h.wear;
            let turns = crate::robots::beat(h.make, far / DT, pace);
            h.phase += DT * turns;
            let per = if h.make.mover == Mover::Spring {
                PI
            } else {
                1.0
            };
            h.stride = went / (DT * turns * per);
            h.run = (h.run + DT * 8.0).min(1.0);
            if went.x.abs() > far * 0.2 {
                h.face = went.x.signum();
            }
        } else {
            h.run = (h.run - DT * 8.0).max(0.0);
        }
    }

    /// Nothing holds it up: out of the way first, then at somebody, then on with the errand.
    #[allow(clippy::too_many_arguments)]
    fn hand_ready(
        &mut self,
        den: &mut Den,
        i: usize,
        h: &mut Hand,
        plan: &'static [&'static str],
        blocks: &[(Vec2, Vec2)],
        leads: &Leads,
        events: &mut Vec<Event>,
    ) -> Vec2 {
        if let Some(went) = self.hand_dodges(den, h, plan, blocks) {
            return went;
        }
        let next = self.hand_next(den, i, h, leads);
        let reach = used(h.kind).reach;
        // to stand beside whom it is at, on the side it is on already
        let beside = |at: Vec2, far: f32| {
            let side = if h.pos.x < at.x { -1.0 } else { 1.0 };
            // the other side where there is rock on this one, or right up to them
            [side, -side]
                .map(|side| at + vec2(side * far, 3.0))
                .into_iter()
                .find(|&to| cave::inside(plan, to))
                .unwrap_or(at)
        };
        let (to, near) = match next {
            Next::Stay => return Vec2::ZERO,
            Next::Go(to, near) => (to, near),
            Next::Pest(j) => {
                let p = &den.pests[j];
                let e = p.pos - h.pos;
                let there = if h.kind == Kind::Waterer {
                    e.length() < reach
                } else {
                    within(h.pos, p.pos, vec2(reach + 14.0, 34.0))
                };
                if there {
                    if h.rest <= 0.0 && self.has_charge(h) {
                        h.at = Some(p.seed);
                        h.with = None;
                        self.hand_starts(h, Doing::Strike, p.pos, events);
                    } else if h.ways.stand == Stand::Back && e.length() < 110.0 {
                        let away = h.pos - e.normalized() * 90.0;
                        return self.hand_goes(den, i, h, away, 6.0, 0.8, plan, blocks);
                    }
                    return Vec2::ZERO;
                }
                (beside(p.pos, reach * 0.85), 5.0)
            }
            Next::Brute => {
                let Some(foe) = &den.foe else {
                    return Vec2::ZERO;
                };
                let e = foe.pos - h.pos;
                let there = if h.kind == Kind::Waterer {
                    e.length() < reach
                } else {
                    within(h.pos, foe.pos, vec2(reach + 40.0, 48.0))
                };
                if there {
                    if h.rest <= 0.0 && self.has_charge(h) {
                        h.at = None;
                        h.with = None;
                        let at = foe.pos;
                        self.hand_starts(h, Doing::Strike, at, events);
                    }
                    return Vec2::ZERO;
                }
                (beside(foe.pos, reach * 0.6 + 34.0), 6.0)
            }
            Next::Mate(j) => {
                let at = den.crew[j].pos;
                if within(h.pos, at, vec2(reach + 12.0, 30.0)) {
                    if h.rest <= 0.0 && h.charge >= 1.0 {
                        h.with = Some(j as u32);
                        self.hand_starts(h, Doing::Patch, at, events);
                    }
                    return Vec2::ZERO;
                }
                (beside(at, reach * 0.8), 5.0)
            }
            Next::You => {
                if within(h.pos, den.pos, vec2(reach + 12.0, 30.0)) {
                    if h.rest <= 0.0 && h.charge >= 1.0 {
                        h.with = None;
                        self.hand_starts(h, Doing::Patch, den.pos, events);
                    }
                    return Vec2::ZERO;
                }
                (beside(den.pos, reach * 0.8), 5.0)
            }
            Next::Wick(k) => {
                let at = den.wicks[k].at;
                if within(h.pos, at, vec2(76.0, 42.0)) {
                    if h.rest <= 0.0 {
                        (h.at, h.with) = (None, None);
                        self.hand_starts(h, Doing::Strike, at, events);
                        h.lights = Some(k as u32);
                    }
                    return Vec2::ZERO;
                }
                (beside(at, 50.0), 5.0)
            }
            Next::Rig(j, bolts) => {
                let at = ores(plan)[j].1;
                if within(h.pos, at, vec2(86.0, 44.0)) {
                    h.with = Some(j as u32);
                    let deed = if bolts { Doing::Bolt } else { Doing::Load };
                    self.hand_starts(h, deed, at, events);
                    return Vec2::ZERO;
                }
                (beside(at, 62.0) + vec2(0.0, 6.0), 5.0)
            }
        };
        self.hand_goes(den, i, h, to, near, 1.0, plan, blocks)
    }

    fn has_charge(&self, h: &Hand) -> bool {
        h.kind != Kind::Waterer || h.charge >= 1.0
    }

    fn hand_starts(&self, h: &mut Hand, deed: Doing, aim: Vec2, events: &mut Vec<Event>) {
        let lasts = match (deed, h.kind) {
            // the drill has them down in no time
            (Doing::Bolt, Kind::Planter) => 0.36,
            (Doing::Bolt, _) => 0.9,
            (Doing::Load, _) => 0.7,
            (Doing::Patch, _) => 0.95,
            _ => used(h.kind).lasts,
        };
        h.begin(deed, lasts);
        h.lights = None;
        h.aim = aim;
        h.face = if aim.x < h.pos.x { -1.0 } else { 1.0 };
        let (x, y) = (h.pos.x, h.pos.y);
        if deed == Doing::Strike {
            events.push(match h.kind {
                Kind::Waterer => Event::Squirted { x, y },
                Kind::Planter => Event::Drilled { x, y },
                _ => Event::Swung { x, y },
            });
        }
    }

    /// A way out of what is coming, if it has noticed anything.
    fn hand_dodges(
        &mut self,
        den: &mut Den,
        h: &mut Hand,
        plan: &'static [&'static str],
        blocks: &[(Vec2, Vec2)],
    ) -> Option<Vec2> {
        let mut away = None;
        for p in den.pests.iter().filter(|p| p.comes()) {
            let e = h.pos - p.pos;
            let gets = p.kind.flies() || !h.flies();
            if !gets || p.prey != Some(h.robot) || e.length() > 330.0 {
                continue;
            }
            if h.make.mover == Mover::Spring && !p.kind.flies() {
                // up and over: it wants to be well timed
                let there = p.act == Antic::Dash && e.length() < 120.0;
                if there && h.hops <= 0.0 && h.rest <= 0.4 {
                    h.hops = HOP;
                    h.rest = h.rest.max(0.5);
                }
                return Some(Vec2::ZERO);
            }
            if matches!(p.kind, Vermin::Digger | Vermin::Hopper) {
                // it comes up, or down, where one stands
                let e = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
                if e.length() < 110.0 || p.kind == Vermin::Hopper {
                    away = Some(if p.kind == Vermin::Digger {
                        e.normalized()
                    } else {
                        let side = vec2(-p.way.y, p.way.x);
                        side * if e.dot(side) < 0.0 { -1.0 } else { 1.0 }
                    });
                }
                continue;
            }
            let side = vec2(-p.way.y, p.way.x);
            away = Some(side * if e.dot(side) < 0.0 { -1.0 } else { 1.0 });
        }
        // his blow, the cart, or a spout; who flies minds only the first
        let threat = den.foe.as_ref().and_then(|foe| foe.threat(h.pos));
        if let Some(way) = threat {
            away = Some(way);
        } else if away.is_none() && !h.flies() {
            away = self.off_the_rails(h.pos, 1.0);
            // a can has nothing against one
            if away.is_none() && h.kind != Kind::Waterer {
                away = self.off_the_spout(den, h.pos);
            }
        }
        if away.is_none() && h.dodges <= 0.0 {
            h.wary = 0.0;
            return None;
        }
        h.wary += DT;
        h.dodges = (h.dodges - DT).max(0.0);
        // it takes one a moment to notice, and each its own
        if h.wary < 0.2 + hash(h.robot + (den.lull * 3.0) as u32, 17) * 0.16 {
            return None;
        }
        if let Some(mut way) = away {
            if h.dodges <= 0.0 && !cave::inside(plan, h.pos + way * 64.0) {
                way *= -1.0;
            }
            if h.dodges <= 0.0 {
                h.way = way;
            }
            h.dodges = 0.12;
        }
        let step = h.way * (self.hand_pace(h) * 1.25 * DT);
        let was = h.pos;
        let to = if h.flies() {
            h.pos + step
        } else {
            slide(blocks, h.pos, step)
        };
        h.pos = cave::keep_in(plan, h.pos, to, 17.0);
        Some(h.pos - was)
    }

    /// Whom or what it sees to now.
    fn hand_next(&self, den: &Den, i: usize, h: &Hand, leads: &Leads) -> Next {
        if leads.home {
            return Next::Go(leads.out, 4.0);
        }
        if let Some(k) = self.wick_for(den, i, leads) {
            return Next::Wick(k);
        }
        let pick = h.ways.picks(h.kind);
        if h.kind == Kind::Oiler
            && h.charge >= 1.0
            && let Some(next) = self.hand_patches(den, i, h, pick)
        {
            return next;
        }
        // how far from the rest it lets itself be drawn
        let leash = match h.ways.stand {
            Stand::Front => 700.0,
            Stand::Among => 360.0,
            Stand::Back => 250.0,
        };
        let first = |j: usize| {
            let p = &den.pests[j];
            match pick {
                Pick::Bats => p.kind.flies(),
                Pick::Crabs => p.kind == Vermin::Nipper,
                Pick::Shells => p.kind == Vermin::Roller,
                Pick::Flat => p.act == Antic::Flat,
                Pick::Coming => p.act == Antic::Crouch,
                _ => false,
            }
        };
        let cost = |j: usize| {
            let p = &den.pests[j];
            let crowd = den.crew.iter().enumerate();
            let others = crowd
                .filter(|(k, o)| *k != i && o.act == Doing::Strike && o.at == Some(p.seed))
                .count() as f32;
            apart(h.pos, p.pos) - if first(j) { 260.0 } else { 0.0 } + others * 40.0
                - if p.act == Antic::Flat && h.kind != Kind::Hauler {
                    120.0
                } else {
                    0.0
                }
        };
        let good = |j: &usize| {
            let p = &den.pests[*j];
            let drawn = apart(p.pos, leads.heart) < leash || apart(p.pos, h.pos) < 130.0;
            p.open_to(h.kind)
                && drawn
                // no use in a blow on a shell, a hook on who lies there, or water on a shell
                && match h.kind {
                    Kind::Picker | Kind::Oiler => !p.shut(),
                    Kind::Hauler => p.act != Antic::Flat,
                    // and a frog likes it
                    Kind::Waterer => !matches!(p.kind, Vermin::Roller | Vermin::Hopper),
                    Kind::Planter | Kind::Mender => true,
                }
        };
        let best = (0..den.pests.len())
            .filter(good)
            .min_by(|&a, &b| cost(a).total_cmp(&cost(b)));
        if let Some(j) = best {
            return Next::Pest(j);
        }
        if let Some(j) = (0..den.pests.len())
            .filter(|&j| den.pests[j].open())
            .min_by(|&a, &b| {
                apart(h.pos, den.pests[a].pos).total_cmp(&apart(h.pos, den.pests[b].pos))
            })
        {
            // nothing it could do to any of them: near the rest, and out of their way
            let p = &den.pests[j];
            let off = apart(h.pos, p.pos);
            if h.kind == Kind::Hauler && p.act == Antic::Flat && off < 700.0 {
                // better than nothing: it bonks who lies there
                return Next::Pest(j);
            }
            if off < 150.0 {
                let e = (h.pos - p.pos).normalized();
                return Next::Go(h.pos + e * 60.0, 6.0);
            }
            return Next::Go(leads.heart, 120.0);
        }
        if let Some(foe) = &den.foe
            && foe.fights()
            && self.quiet_on(den.floor)
            && den.rouse <= 0.0
        {
            return self.hand_and_brute(foe, h);
        }
        if let Some((j, bolts)) = leads.rigs[i] {
            return Next::Rig(j, bolts);
        }
        match (h.ways.stand, leads.to) {
            (_, None) => {
                if apart(h.pos, leads.heart) > 190.0 {
                    Next::Go(leads.heart, 130.0)
                } else {
                    Next::Stay
                }
            }
            (_, Some(to)) if leads.ahead == Some(h.robot) => Next::Go(to, 26.0),
            (Stand::Front, Some(to)) => Next::Go(to, 26.0),
            // the rest keep behind whoever goes ahead
            (Stand::Among, Some(_)) => Next::Go(leads.heart, 74.0),
            (Stand::Back, Some(_)) => Next::Go(leads.heart, 150.0),
        }
    }

    fn hand_and_brute(&self, foe: &crate::Foe, h: &Hand) -> Next {
        let far = apart(h.pos, foe.pos);
        // his claws are in the ground: all of them at him
        if foe.open() {
            return Next::Brute;
        }
        if foe.leaves || matches!(foe.act, Brutal::Beaten | Brutal::Sulk) {
            return Next::Stay;
        }
        let keeps = match (h.kind, h.ways.stand) {
            // who squirts need not go near him
            (Kind::Waterer, _) if foe.who != Boss::Toad => 185.0,
            (_, Stand::Front) => 0.0,
            (_, Stand::Among) => 150.0,
            (_, Stand::Back) => 210.0,
        };
        if h.kind == Kind::Waterer
            && foe.who != Boss::Toad
            && !foe.hidden()
            && far < 205.0
            && h.charge >= 1.0
        {
            return Next::Brute;
        }
        if foe.hidden() {
            // nobody to go for, or to keep away from
            return Next::Stay;
        }
        if keeps == 0.0 {
            return Next::Brute;
        }
        let e = (h.pos - foe.pos).normalized();
        if far < keeps - 14.0 {
            Next::Go(h.pos + e * 60.0, 6.0)
        } else if far > keeps + 40.0 {
            Next::Go(foe.pos + e * keeps, 8.0)
        } else {
            Next::Stay
        }
    }

    /// A lamp this one is the nearest to wind up, while somebody is about whom light helps
    /// against and none burns.
    fn wick_for(&self, den: &Den, i: usize, leads: &Leads) -> Option<usize> {
        if den.wicks.is_empty() || self.mine.clear(den.floor) {
            return None;
        }
        let small = den.pests.iter().any(|p| p.about() && p.kind.minds_light());
        let large = den.foe.as_ref().is_some_and(|foe| {
            foe.fights() && foe.awake() && !foe.open() && self.quiet_on(den.floor)
        });
        if !(small || large) || self.wick_near(den, leads.heart, 560.0).is_some() {
            return None;
        }
        let near = |k: &usize| apart(leads.heart, den.wicks[*k].at);
        let k = (0..den.wicks.len())
            .filter(|&k| den.wicks[k].ready() && near(&k) < 620.0)
            .min_by(|a, b| near(a).total_cmp(&near(b)))?;
        let at = den.wicks[k].at;
        let up = den.crew.iter().enumerate().filter(|(_, o)| o.up());
        let first = up.min_by(|a, b| apart(a.1.pos, at).total_cmp(&apart(b.1.pos, at)))?;
        (first.0 == i).then_some(k)
    }

    /// Whom the oil is for: whoever is hurt of the crew, or the farmer.
    fn hand_patches(&self, den: &Den, i: usize, h: &Hand, pick: Pick) -> Option<Next> {
        let hurts = den.way == Way::Here && den.hearts > 0 && den.hearts < self.tuning.hearts;
        if pick == Pick::You && hurts {
            return Some(Next::You);
        }
        let taken = |j: usize| {
            let crowd = den.crew.iter().enumerate();
            let at = Some(j as u32);
            crowd
                .into_iter()
                .any(|(k, o)| k != i && o.act == Doing::Patch && o.with == at)
        };
        let cost = |j: usize| {
            let o = &den.crew[j];
            let lost = (o.most - o.hearts) as f32 / o.most as f32;
            let down = if o.up() { 0.0 } else { 1.0 };
            let first = if pick == Pick::Fallen {
                down * 3.0
            } else {
                down * 0.4
            };
            apart(h.pos, o.pos) * 0.002 - lost - first
        };
        let best = (0..den.crew.len())
            .filter(|&j| j != i && den.crew[j].hearts < den.crew[j].most && !taken(j))
            // a scratch can wait
            .filter(|&j| den.crew[j].hearts * 2 <= den.crew[j].most || den.pests.is_empty())
            .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
            .map(Next::Mate);
        best.or((hurts && den.hearts <= 3).then_some(Next::You))
    }

    /// What it does half way through.
    fn hand_lands(&mut self, den: &mut Den, i: usize, h: &mut Hand, events: &mut Vec<Event>) {
        match h.act {
            Doing::Bolt => {
                if let Some(j) = h.with {
                    self.bolt(den, j as usize, events);
                }
            }
            Doing::Load => {
                let Some(j) = h.with.map(|j| j as usize) else {
                    return;
                };
                let room = h.room(&self.tuning) - h.loaded().min(h.room(&self.tuning));
                let (ore, at) = ores(cave::floor(self.planet, den.floor))[j];
                let work = &mut self.mine.rigs_mut(den.floor)[j];
                let n = (work.glass.floor() as u32).min(room);
                if n > 0 {
                    work.glass -= n as f32;
                    work.since = 0.0;
                    h.load[ore as usize] += n;
                    den.add(Mote::Plus { n }, at + vec2(-26.0, -30.0), 0.0);
                    events.push(Event::Scooped { x: at.x, y: at.y });
                }
            }
            Doing::Patch => {
                h.charge -= 1.0;
                h.rest = used(h.kind).rest;
                let at = match h.with.map(|j| j as usize) {
                    Some(j) if j != i && j < den.crew.len() => {
                        let o = &mut den.crew[j];
                        let was_down = !o.up();
                        o.hearts = (o.hearts + 2).min(o.most);
                        o.safe = o.safe.max(0.8);
                        if was_down {
                            o.begin(Doing::Ready, 0.0);
                        }
                        o.pos
                    }
                    _ => {
                        den.hearts = (den.hearts + 1).min(self.tuning.hearts);
                        den.pos
                    }
                };
                den.stars(at + vec2(0.0, -46.0), 5, 0.6);
                events.push(Event::Patched { x: at.x, y: at.y });
            }
            Doing::Strike => {
                h.rest = used(h.kind).rest;
                if let Some(k) = h.lights.take() {
                    return self.light_wick(den, k as usize, events);
                }
                if h.kind == Kind::Waterer {
                    h.charge -= 1.0;
                }
                let Some(seed) = h.at else {
                    return self.hand_on_brute(den, h, events);
                };
                let Some(j) = den
                    .pests
                    .iter()
                    .position(|p| p.seed == seed && p.open_to(h.kind))
                else {
                    return;
                };
                let p = &den.pests[j];
                let far = used(h.kind).reach + 34.0;
                if !within(h.pos, p.pos, vec2(far, far.max(70.0) * 0.8)) {
                    return;
                }
                let flat = p.act == Antic::Flat;
                let hit = match h.kind {
                    Kind::Waterer => Hit::Splash,
                    Kind::Picker | Kind::Oiler => Hit::Blow(1),
                    Kind::Planter => Hit::Drill(2),
                    // a shell gets hot, and dust burns
                    Kind::Mender => Hit::Drill(1),
                    Kind::Hauler if flat => Hit::Blow(1),
                    Kind::Hauler => Hit::Flip,
                };
                if h.kind == Kind::Waterer {
                    jet(den, h.aim);
                }
                self.hit_pest(den, j, h.pos, hit, events);
            }
            _ => {}
        }
    }

    /// Its tool on the brute.
    fn hand_on_brute(&mut self, den: &mut Den, h: &mut Hand, events: &mut Vec<Event>) {
        let Some(foe) = &den.foe else { return };
        let far = used(h.kind).reach + 66.0;
        if !within(h.pos, foe.pos, vec2(far, far.max(90.0) * 0.8)) {
            return;
        }
        if foe.hidden() {
            return;
        }
        let sticks = foe.open();
        // up, and while his claws stick
        let hits = match h.kind {
            // she likes it
            Kind::Waterer if foe.who == Boss::Toad => [0, 1],
            Kind::Waterer => [1, 1],
            Kind::Picker => [1, 2],
            Kind::Planter => [1, 4],
            Kind::Hauler => [0, 1],
            Kind::Oiler => [0, 1],
            Kind::Mender => [1, 2],
        };
        if h.kind == Kind::Waterer {
            jet(den, h.aim);
        }
        if h.kind == Kind::Hauler
            && sticks
            && let Some(foe) = &mut den.foe
        {
            // round a claw with it: he stays stuck a while longer
            foe.held = foe.held.max(self.tuning.hook_holds);
            events.push(Event::Hooked {
                x: h.pos.x,
                y: h.pos.y,
            });
        }
        if hits[usize::from(sticks)] > 0 {
            self.beat_brute(den, h.pos, hits, events);
        }
    }

    /// A step toward a place, round what is in between. How far it got.
    #[allow(clippy::too_many_arguments)]
    fn hand_goes(
        &self,
        den: &Den,
        i: usize,
        h: &mut Hand,
        to: Vec2,
        near: f32,
        share: f32,
        plan: &'static [&'static str],
        blocks: &[(Vec2, Vec2)],
    ) -> Vec2 {
        // they keep off each other
        let mut off = Vec2::ZERO;
        for (k, o) in den.crew.iter().enumerate() {
            let e = h.pos - o.pos;
            if k != i && e.length() < 44.0 && o.up() {
                let e = if e.length() < 1.0 {
                    Vec2::from_angle(i as f32 * 1.7)
                } else {
                    e.normalized()
                };
                off += e * 0.7;
            }
        }
        let speed = self.hand_pace(h) * share * DT;
        let e = to - h.pos;
        let mut step = Vec2::ZERO;
        if e.length() > near {
            let next = cave::toward(plan, h.pos, to);
            let way = next - h.pos;
            let mut dir = way.normalized();
            if h.round != 0.0 {
                dir = Vec2::from_angle(dir.angle() + 1.25 * h.round.signum());
                h.round -= h.round.signum() * DT.min(h.round.abs());
            }
            step = dir * speed.min(way.length().max(1.0));
        }
        let was = h.pos;
        let all = step + off;
        // whoever gets nowhere for long squeezes through
        if step == Vec2::ZERO || h.pos.distance(h.was) > 40.0 {
            (h.was, h.wants) = (h.pos, 0.0);
        } else {
            h.wants += DT;
        }
        let at = if h.flies() || h.wants > 2.4 {
            h.pos + all
        } else {
            slide(blocks, h.pos, all)
        };
        h.pos = cave::keep_in(plan, h.pos, at, 17.0);
        let went = h.pos - was;
        if step != Vec2::ZERO && went.length() < step.length() * 0.35 {
            h.stuck += DT;
            if h.stuck > 0.35 {
                h.stuck = 0.0;
                // the other way round next time
                h.round = if hash(h.robot + (h.phase * 3.0) as u32, 5) < 0.5 {
                    0.5
                } else {
                    -0.5
                };
            }
        } else {
            h.stuck = 0.0;
        }
        // to be nudged aside is no walk
        if step == Vec2::ZERO && went.length() < 0.9 {
            return Vec2::ZERO;
        }
        went
    }
}

/// Water where it lands.
fn jet(den: &mut Den, to: Vec2) {
    for k in 0..5 {
        den.add(
            Mote::Drop {
                dx: (k as f32 - 2.0) * 22.0,
            },
            to + vec2(0.0, -14.0),
            0.0,
        );
    }
}

/// Seconds a spring is in the air.
pub const HOP: f32 = 0.62;

/// Where the crew as a whole is going.
pub(crate) struct Leads {
    /// They are done here, or have had enough.
    pub home: bool,
    /// The way they go then: the passage, or the hole.
    pub out: Vec2,
    /// What they go to next.
    pub to: Option<Vec2>,
    /// Who goes ahead, by its id: the farmer if nobody does.
    pub ahead: Option<u32>,
    /// Where most of them are, or whoever goes ahead.
    pub heart: Vec2,
    /// The extractor each sees to, and whether it is to be bolted down.
    pub rigs: Vec<Option<(usize, bool)>>,
}
