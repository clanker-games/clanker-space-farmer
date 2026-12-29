//! The small ones in the cave's walls. They come out in lots, nippers that run at you, flappers
//! that swoop and, below the cave, rollers in a shell no wrench gets through. Moths and dust are
//! a matter of light (`wicks.rs`). The brute sleeps
//! until the last of them is gone. As with him, who steps aside has them where they are easy to
//! hit. They go for whoever is nearest, the farmer or one of the robots. Nothing here draws from
//! `World::rng`.

use crate::cave;
use crate::den::{Den, Mark, apart, slide, within};
use crate::later_art::Brutal;
use crate::looks::LONG;
use crate::pest_art::{Antic, Critter, Vermin};
use crate::planet::{DARK, DRY, MAIN};
use crate::robot_art::Kind;
use crate::view::hash;
use crate::{Event, Way, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// How many lots of them live in a planet's cave.
pub const WAVES: u32 = 2;

/// And on a floor of it: three in the cellar, two before the brute's bed, and three in the old
/// mine and in the wet cave.
pub fn waves(planet: u32, floor: u32) -> u32 {
    if floor == 1 || cave::floors(planet) == 1 {
        3
    } else {
        WAVES
    }
}

/// Who comes in the lot of this number on a planet's floor.
pub fn lot(planet: u32, floor: u32, wave: u32) -> &'static [Vermin] {
    use Vermin::{Digger, Flapper, Fluff, Hopper, Moth, Nipper, Roller};
    match (planet, wave) {
        // the mole's pupils, and whoever moved in with them
        (MAIN, 0) => return &[Digger, Digger, Nipper],
        (MAIN, 1) => return &[Digger, Flapper, Digger, Flapper],
        (MAIN, _) => return &[Digger, Roller, Digger, Nipper, Digger],
        // the toad's children
        (DRY, 0) => return &[Hopper, Nipper, Hopper],
        (DRY, 1) => return &[Flapper, Hopper, Hopper, Flapper],
        (DRY, _) => return &[Hopper, Nipper, Hopper, Flapper, Hopper],
        // whoever likes it dark, and whoever does not
        (DARK, 0) => return &[Moth, Nipper, Moth],
        (DARK, 1) => return &[Fluff, Moth, Fluff, Moth],
        (DARK, _) => return &[Fluff, Moth, Roller, Fluff, Moth],
        _ => {}
    }
    match (planet % 2, floor, wave) {
        (0, 0, 0) => &[Nipper, Nipper, Nipper],
        (0, 0, 1) => &[Nipper, Flapper, Nipper, Flapper],
        (1, 0, 0) => &[Flapper, Nipper, Flapper, Nipper],
        (1, 0, 1) => &[Nipper, Flapper, Nipper, Flapper, Nipper],
        // the cellar is the bats' and the shells'
        (0, 1, 0) => &[Roller, Flapper, Flapper],
        (0, 1, 1) => &[Flapper, Roller, Flapper, Flapper],
        (0, 1, 2) => &[Roller, Flapper, Roller, Flapper],
        (1, 1, 0) => &[Flapper, Roller, Flapper, Flapper],
        (1, 1, 1) => &[Roller, Flapper, Flapper, Roller, Flapper],
        (1, 1, 2) => &[Roller, Flapper, Roller, Flapper, Roller],
        // and before his bed run the crabs
        (0, 2, 0) => &[Nipper, Nipper, Roller, Nipper],
        (0, 2, 1) => &[Nipper, Flapper, Nipper, Nipper, Roller],
        (1, 2, 0) => &[Nipper, Roller, Nipper, Nipper, Nipper],
        (1, 2, 1) => &[Nipper, Roller, Nipper, Flapper, Nipper, Nipper],
        _ => &[],
    }
}

/// How near somebody has to come to a lair below the cave.
const HEARS: f32 = 250.0;

/// Seconds after the last is gone until the farmer has every heart back, and he wakes.
const HEALS: f32 = 0.7;
const ROUSED: f32 = 2.6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pest {
    pub kind: Vermin,
    pub act: Antic,
    /// Seconds into the act; below 0 it has yet to show.
    pub spent: f32,
    pub pos: Vec2,
    pub high: f32,
    /// The foot of the wall under the hole it comes out of.
    from: Vec2,
    /// The way it dashes, or looks.
    pub way: Vec2,
    /// How fast it dashes.
    pace: f32,
    /// Hits it can still take.
    pub left: u32,
    pub walked: f32,
    pub stride: Vec2,
    /// Seconds since it was hit.
    pub stung: f32,
    /// It has got its bite in, this dash.
    bit: bool,
    /// Where about whom it is after it likes to be, as an angle.
    side: f32,
    /// It is in the light of a lamp.
    pub lit: bool,
    /// Whom it is after: a robot by its id, or the farmer.
    pub prey: Option<u32>,
    pub seed: u32,
}

impl Pest {
    pub(crate) fn begin(&mut self, act: Antic) {
        self.act = act;
        self.spent = 0.0;
        self.bit = false;
    }

    /// Seconds an act lasts.
    fn lasts(&self) -> f32 {
        let of = |nipper, flapper, roller, digger, hopper, moth, fluff| match self.kind {
            Vermin::Nipper => nipper,
            Vermin::Flapper => flapper,
            Vermin::Roller => roller,
            Vermin::Digger => digger,
            Vermin::Hopper => hopper,
            Vermin::Moth => moth,
            Vermin::Fluff => fluff,
        };
        match self.act {
            Antic::Out => 0.8,
            Antic::Roam => LONG,
            Antic::Crouch => of(0.6, 0.6, 0.8, 0.8, 0.6, 0.6, 0.65),
            Antic::Dash => of(0.42, 0.85, 0.8, 0.45, 0.6, 0.95, 0.75),
            Antic::Flat => of(1.8, 1.1, 2.3, 1.9, 1.6, 2.0, 1.5),
            Antic::Off => 0.7,
        }
    }

    /// The farmer still has to do with it.
    pub fn about(&self) -> bool {
        self.act != Antic::Off
    }

    /// Whether the wrench can get at it.
    pub fn open(&self) -> bool {
        self.about() && !self.under() && (self.act != Antic::Out || self.spent > 0.5)
    }

    /// Under the ground, where only a mound shows.
    pub fn under(&self) -> bool {
        self.kind == Vermin::Digger && matches!(self.act, Antic::Roam | Antic::Crouch)
    }

    /// Whether a robot's tool gets at it: water, a drill and a hook also get at who is under
    /// the ground.
    pub(crate) fn open_to(&self, kind: Kind) -> bool {
        self.open() || self.under() && matches!(kind, Kind::Waterer | Kind::Planter | Kind::Hauler)
    }

    /// No wrench does anything to it: a shell keeps it off, but on its back, and dust comes
    /// together again, but by lamplight.
    pub fn shut(&self) -> bool {
        match self.kind {
            Vermin::Roller => self.act != Antic::Flat,
            Vermin::Fluff => self.act != Antic::Flat && !self.lit,
            _ => false,
        }
    }

    /// It goes for somebody, or is about to.
    pub fn comes(&self) -> bool {
        matches!(self.act, Antic::Crouch | Antic::Dash)
    }

    /// As it is drawn. In its hole it is not.
    pub fn looks(&self) -> Option<Critter> {
        (self.spent >= 0.0).then(|| Critter {
            kind: self.kind,
            act: self.act,
            u: (self.spent / self.lasts()).min(1.0),
            high: self.high,
            way: self.way,
            walked: self.walked,
            stride: self.stride,
            seed: self.seed,
        })
    }
}

/// What a hit does to one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hit {
    /// So many hits' worth, as a wrench: on its back one is enough, and a shell keeps it off.
    Blow(u32),
    /// The same, through any shell.
    Drill(u32),
    /// Over on its back, or down out of the air.
    Flip,
    /// Water: it keeps a runner off and takes a flier's wings.
    Splash,
}

impl World {
    /// The small ones are gone from the floor the farmer is on.
    pub fn quiet(&self) -> bool {
        self.quiet_on(self.floor())
    }

    pub fn quiet_on(&self, floor: u32) -> bool {
        self.mine.clear(floor) || self.mine.gone(floor) >= waves(self.planet, floor)
    }

    /// Whether a place on the floor the farmer is on is ground.
    pub fn stands_free(&self, at: Vec2) -> bool {
        cave::inside(cave::floor(self.planet, self.floor()), at)
    }

    /// Everybody who has yet to be dealt with down here, and whether they have been, in the
    /// order they come.
    pub(crate) fn tally(&self, den: &Den) -> Vec<(Vermin, bool)> {
        let mut out = Vec::new();
        let lots = self.mine.gone(den.floor);
        for wave in 0..waves(self.planet, den.floor) {
            for (i, &kind) in lot(self.planet, den.floor, wave).iter().enumerate() {
                let gone = wave < lots
                    || wave == lots
                        && den.out
                        && !den.pests.iter().any(|p| p.seed as usize == i && p.about());
                out.push((kind, gone));
            }
        }
        out
    }

    /// The lair somebody has to go to for the next lot: in the cave itself they come by
    /// themselves.
    pub fn lair(&self, floor: u32) -> Option<Vec2> {
        if self.quiet_on(floor) {
            return None;
        }
        let all = cave::lairs(cave::floor(self.planet, floor));
        all.get(self.mine.gone(floor) as usize).copied()
    }

    fn next_lot(&self, den: &mut Den) {
        let plan = cave::floor(self.planet, den.floor);
        let mut holes = cave::holes(plan);
        let gone = self.mine.gone(den.floor);
        if let Some(lair) = self.lair(den.floor) {
            // out of the walls about their own place
            holes.sort_by(|&a, &b| apart(lair, a).total_cmp(&apart(lair, b)));
            holes.truncate(3);
        }
        for (i, &kind) in lot(self.planet, den.floor, gone).iter().enumerate() {
            let from = holes[(i + gone as usize) % holes.len()];
            den.pests.push(Pest {
                kind,
                act: Antic::Out,
                spent: -(i as f32) * 0.55,
                pos: from,
                high: 45.0,
                from,
                way: vec2(0.0, 1.0),
                pace: 0.0,
                left: match kind {
                    Vermin::Nipper => self.tuning.nipper_hits,
                    Vermin::Flapper => self.tuning.flapper_hits,
                    Vermin::Roller => self.tuning.roller_hits,
                    Vermin::Digger => 1,
                    Vermin::Hopper => self.tuning.hopper_hits,
                    Vermin::Moth => self.tuning.moth_hits,
                    Vermin::Fluff => 1,
                },
                lit: false,
                walked: 0.0,
                stride: Vec2::ZERO,
                stung: LONG,
                bit: false,
                side: i as f32 * 2.4 + 0.6,
                prey: None,
                seed: i as u32,
            });
        }
        den.out = true;
        den.lull = 0.0;
    }

    pub(crate) fn step_pests(
        &mut self,
        den: &mut Den,
        plan: &'static [&'static str],
        events: &mut Vec<Event>,
    ) {
        if self.quiet_on(den.floor) {
            self.rouse(den, events);
            return;
        }
        let marks = den.marks();
        if !den.out {
            den.lull += DT;
            let near = |lair: Vec2| marks.iter().any(|m| apart(m.at, lair) < HEARS);
            let heard = self.lair(den.floor).is_none_or(near);
            if den.lull > 1.3 && heard {
                self.next_lot(den);
            }
            return;
        }
        if marks.is_empty() {
            World::gloat(den);
            return;
        }
        let blocks = self.in_the_way(den, false);
        // one goes for somebody at a time, more if there are more to go for, and then nobody for
        // a moment
        den.rest = (den.rest - DT).max(0.0);
        let most = 1 + (marks.len() - 1) * 2 / 3;
        let mut busy = den.pests.iter().filter(|p| p.comes()).count();
        let rests = self.tuning.pest_rest[self.planet as usize % crate::PLANETS]
            / (1.0 + (marks.len() - 1) as f32 * 0.3);
        let mut pests = std::mem::take(&mut den.pests);
        for i in 0..pests.len() {
            // they keep out of each other's way
            let mut off = Vec2::ZERO;
            for (j, other) in pests.iter().enumerate() {
                let e = pests[i].pos - other.pos;
                if i != j && other.about() && e.length() < 58.0 {
                    let e = if e.length() < 1.0 {
                        Vec2::from_angle(i as f32)
                    } else {
                        e
                    };
                    off += e.normalized() * 0.7;
                }
            }
            let p = &mut pests[i];
            p.lit = self.by_wicklight(den, p.pos);
            let was = p.spent;
            p.spent += DT;
            p.stung = (p.stung + DT).min(LONG);
            if p.spent < 0.0 {
                continue;
            }
            let (x, y) = (p.pos.x, p.pos.y);
            if p.act == Antic::Out && was <= 0.0 {
                events.push(Event::Crept { x, y });
            }
            let over = p.spent >= p.lasts();
            let flies = p.kind.flies();
            // a lamp is more to a moth than anybody
            let lamp = (p.kind == Vermin::Moth)
                .then(|| self.wick_near(den, p.pos, DRAWN))
                .flatten()
                .map(|i| den.wicks[i].at);
            let Some(mark) = after(den, p, &marks) else {
                continue;
            };
            let e = mark.at - p.pos;
            match p.act {
                Antic::Out => {
                    // it hops down, or flies up
                    let u = (p.spent / p.lasts()).min(1.0);
                    let on = p.from + vec2((hash(p.seed, 91) - 0.5) * 40.0, 46.0);
                    let on = cave::keep_in(plan, on, on, 24.0);
                    p.pos = p.from + (on - p.from) * u;
                    let to = if flies { HOVER } else { 0.0 };
                    p.high = 45.0 + (to - 45.0) * u + (1.0 - u) * u * 110.0;
                    if over {
                        p.begin(Antic::Roam);
                        if !flies {
                            den.dust(p.pos, 2, 0.5);
                        }
                    }
                }
                Antic::Roam => {
                    let (far, speed) = match p.kind {
                        Vermin::Flapper => (172.0, 1.35),
                        Vermin::Nipper => (122.0, 1.0),
                        Vermin::Roller => (150.0, 0.62),
                        Vermin::Digger => (84.0, 1.25),
                        Vermin::Hopper => (150.0, 1.1),
                        Vermin::Moth => (178.0, 1.2),
                        Vermin::Fluff => (128.0, 0.95),
                    };
                    if flies {
                        p.side += DT * 0.8;
                    }
                    let spot =
                        mark.at + vec2(trig::cos(p.side) * far, trig::sin(p.side) * far * 0.6);
                    // round the rock that stands in the middle of a larger cave
                    let spot = if cave::floors(self.planet) == 1 && e.length() > far {
                        cave::toward(plan, p.pos, mark.at)
                    } else {
                        spot
                    };
                    if let Some(at) = lamp
                        && p.spent > 0.5
                        && apart(at, p.pos) < 52.0
                    {
                        // right into the glass
                        p.begin(Antic::Flat);
                        den.rest = den.rest.max(0.3);
                        events.push(Event::Dazzled { x, y });
                        continue;
                    }
                    let (spot, speed) = match lamp {
                        Some(at) => (cave::toward(plan, p.pos, at), speed * 1.7),
                        None => (spot, speed),
                    };
                    let go = spot - p.pos;
                    let pace = self.tuning.pest_speed * speed * DT;
                    // a hopper goes only while it is off the ground
                    let q = (p.spent * 1.7 + hash(p.seed, 23)).fract();
                    let pace = match p.kind {
                        Vermin::Hopper if q < HOPS => pace / HOPS,
                        Vermin::Hopper => 0.0,
                        _ => pace,
                    };
                    let step = go.normalized() * go.length().min(pace) + off;
                    let to = if flies || p.under() {
                        p.pos + step
                    } else {
                        slide(&blocks, p.pos, step)
                    };
                    let to = cave::keep_in(plan, p.pos, to, 22.0);
                    let went = to - p.pos;
                    p.pos = to;
                    if went.length() < step.length() * 0.4 {
                        // that way is shut: it tries another side
                        p.side += DT * 2.5;
                    }
                    walk(p, went);
                    p.way = e.normalized();
                    let to = if flies {
                        HOVER + trig::sin(p.spent * 4.0) * 5.0
                    } else {
                        0.0
                    };
                    if p.kind == Vermin::Hopper && q < HOPS {
                        p.high = trig::sin(q / HOPS * std::f32::consts::PI) * 26.0;
                    } else {
                        p.high += (to - p.high) * 0.14;
                    }
                    let near = match p.kind {
                        Vermin::Flapper => 260.0,
                        Vermin::Nipper => 175.0,
                        Vermin::Roller => 230.0,
                        Vermin::Digger => 130.0,
                        Vermin::Hopper => 270.0,
                        Vermin::Moth => 270.0,
                        Vermin::Fluff => 190.0,
                    };
                    let gets = (flies || !mark.flies) && lamp.is_none();
                    if gets
                        && busy < most
                        && den.rest <= 0.0
                        && p.spent > 0.5
                        && (p.kind != Vermin::Hopper || q >= HOPS)
                        && apart(mark.at, p.pos) < near
                    {
                        p.begin(Antic::Crouch);
                        busy += 1;
                        events.push(Event::Bristled { x, y });
                    }
                }
                Antic::Crouch => {
                    if flies {
                        p.high += (HOVER + 26.0 - p.high) * 0.1;
                    }
                    // it makes up its mind a moment before it goes
                    if p.spent < p.lasts() * 0.6 {
                        p.way = if e.length() < 1.0 {
                            vec2(0.0, 1.0)
                        } else {
                            e.normalized()
                        };
                        let far = match p.kind {
                            Vermin::Flapper => (e.length() * 2.0).clamp(250.0, 420.0),
                            Vermin::Moth => (e.length() * 1.8).clamp(230.0, 400.0),
                            Vermin::Fluff => 250.0,
                            Vermin::Nipper => 195.0,
                            Vermin::Roller => 330.0,
                            Vermin::Digger => 0.0,
                            // to where somebody stands, and no farther
                            Vermin::Hopper => e.length().clamp(60.0, 300.0),
                        };
                        p.pace = far;
                        if p.kind == Vermin::Digger {
                            // under where somebody stands
                            let step = e.normalized() * (300.0 * DT).min(e.length());
                            p.pos = cave::keep_in(plan, p.pos, p.pos + step, 22.0);
                            walk(p, step);
                        }
                    }
                    if over {
                        p.begin(Antic::Dash);
                        p.pace /= p.lasts();
                        events.push(Event::Dashed { x, y });
                    }
                }
                Antic::Dash => {
                    let u = (p.spent / p.lasts()).min(1.0);
                    let step = p.way * (p.pace * DT);
                    // over whatever stands there, until it has to come down
                    let over_it = flies || p.kind == Vermin::Hopper && u < 0.75;
                    let to = if over_it {
                        p.pos + step
                    } else {
                        slide(&blocks, p.pos, step)
                    };
                    p.pos = cave::keep_in(plan, p.pos, to, 20.0);
                    let hop = trig::sin(u * std::f32::consts::PI);
                    p.high = match p.kind {
                        Vermin::Flapper | Vermin::Moth => HOVER + 26.0 - (HOVER + 12.0) * hop,
                        // three bounds, each lower than the last
                        Vermin::Fluff => {
                            trig::sin(u * 3.0 * std::f32::consts::PI).abs() * (46.0 - u * 26.0)
                        }
                        Vermin::Nipper => hop * 15.0,
                        // it rolls, and leaves the ground only where that has a bump
                        Vermin::Roller => (trig::sin(u * 9.0) * 5.0).max(0.0),
                        Vermin::Digger => hop * 30.0,
                        Vermin::Hopper => hop * 92.0,
                    };
                    p.walked += DT * 5.0;
                    let wide = match p.kind {
                        Vermin::Digger => vec2(46.0, 29.0),
                        Vermin::Hopper => vec2(42.0, 26.0),
                        _ => vec2(38.0, 23.0),
                    };
                    // a hopper is felt only as it comes down
                    let falls = p.kind != Vermin::Hopper || u > 0.7;
                    if p.high < 48.0 && falls && !p.bit {
                        let from = p.pos - p.way * 20.0;
                        for m in &marks {
                            let gets = flies || !m.flies;
                            if gets && !p.bit && within(m.at, p.pos, wide) {
                                p.bit = self.strike(den, m.who, from, 300.0, events);
                            }
                        }
                    }
                    if over {
                        // it got its bite in, or it lands on its back
                        let to = if p.bit { Antic::Roam } else { Antic::Flat };
                        p.begin(to);
                        den.rest = rests;
                        if to == Antic::Flat {
                            den.dust(p.pos, 3, 0.55);
                            events.push(Event::Tumbled { x, y });
                        }
                    }
                }
                Antic::Flat => {
                    let to = if flies { 16.0 } else { 0.0 };
                    p.high += (to - p.high) * 0.16;
                    if over {
                        p.begin(Antic::Roam);
                    }
                }
                Antic::Off => {
                    let u = (p.spent / p.lasts()).min(1.0);
                    let step = p.way * (330.0 * (1.0 - u * 0.5) * DT);
                    p.pos = cave::keep_in(plan, p.pos, p.pos + step, 14.0);
                    p.high = 24.0 * (1.0 - u) + 96.0 * 4.0 * u * (1.0 - u);
                    if over {
                        den.dust(p.pos, 5, 0.8);
                        den.stars(p.pos + vec2(0.0, -16.0), 5, 0.6);
                    }
                }
            }
        }
        pests.retain(|p| p.act != Antic::Off || p.spent < p.lasts());
        den.pests = pests;
        if den.pests.is_empty() {
            den.out = false;
            den.lull = 0.0;
            if self.mine.beat_lot(den.floor) >= waves(self.planet, den.floor) {
                if den.foe.is_some() {
                    den.rouse = DT;
                }
                events.push(Event::Quiet);
                if den.foe.is_none() {
                    self.clear_floor(den, events);
                }
            } else if (den.floor > 0 || cave::floors(self.planet) == 1) && den.way == Way::Here {
                // it is a long way down there
                let was = den.hearts;
                den.hearts = (den.hearts + 2).min(self.tuning.hearts);
                if den.hearts > was {
                    den.stars(den.pos + vec2(0.0, -70.0), 5, 0.5);
                    events.push(Event::Mended);
                }
            }
        }
    }

    /// The farmer gets their breath back, and then the silence wakes him.
    fn rouse(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        if den.rouse <= 0.0 {
            return;
        }
        let was = den.rouse;
        den.rouse += DT;
        let beat = |at: f32| ((at - HEALS) / 0.28).floor();
        if den.rouse > HEALS && beat(was) != beat(den.rouse) && den.hearts < self.tuning.hearts {
            den.hearts += 1;
            den.stars(den.pos + vec2(0.0, -70.0), 4, 0.5);
            events.push(Event::Mended);
        }
        let Some(foe) = &mut den.foe else {
            den.rouse = 0.0;
            return;
        };
        if den.rouse > ROUSED {
            den.rouse = 0.0;
            if foe.act == Brutal::Doze {
                events.push(foe.roars());
            }
        }
    }

    /// The farmer lies there, and they hop for joy.
    pub(crate) fn gloat(den: &mut Den) {
        for p in &mut den.pests {
            p.spent += DT;
            if p.spent < 0.0 || !p.about() {
                continue;
            }
            if p.act != Antic::Roam {
                p.begin(Antic::Roam);
            }
            let on = if p.kind.flies() { 40.0 } else { 0.0 };
            let hop = trig::sin(p.spent * 11.0 + p.seed as f32).abs() * 17.0;
            p.high += (on + hop - p.high) * 0.4;
        }
    }

    /// The wrench comes down among them. Whether it hit any.
    pub(crate) fn swat(&mut self, den: &mut Den, from: Vec2, events: &mut Vec<Event>) -> bool {
        let who = den.pos;
        let there = |p: &Pest| p.open() && within(p.pos, from, vec2(80.0, 52.0));
        let near: Vec<usize> = (0..den.pests.len())
            .filter(|&i| there(&den.pests[i]))
            .collect();
        for &i in &near {
            self.hit_pest(den, i, who, Hit::Blow(1), events);
        }
        if !near.is_empty() {
            den.hush = 3;
            den.shake = den.shake.max(2.0);
        }
        !near.is_empty()
    }

    /// One of them is hit by somebody at `from`.
    pub(crate) fn hit_pest(
        &mut self,
        den: &mut Den,
        i: usize,
        from: Vec2,
        hit: Hit,
        events: &mut Vec<Event>,
    ) {
        let plan = cave::floor(self.planet, den.floor);
        let p = &mut den.pests[i];
        let (flat, came) = (p.act == Antic::Flat, p.comes());
        let flies = p.kind.flies();
        let shut = p.shut();
        let e = p.pos - from;
        let away = if e.length() < 1.0 {
            vec2(1.0, 0.0)
        } else {
            e.normalized()
        };
        let (x, y) = (p.pos.x, p.pos.y);
        let star = p.pos + vec2(0.0, -20.0 - p.high);
        p.stung = 0.0;
        // what is left of it, and what it does then
        let (left, then) = match hit {
            Hit::Blow(_) | Hit::Drill(_) if flat => (0, Antic::Off),
            Hit::Blow(_) if shut => (p.left, Antic::Roam),
            // wet dust is only dirt
            Hit::Splash if p.kind == Vermin::Fluff && !flat => (p.left, Antic::Flat),
            Hit::Blow(n) | Hit::Drill(n) => match p.left.saturating_sub(n) {
                0 => (0, Antic::Off),
                left => (left, Antic::Roam),
            },
            // out of the ground with it, and it minds water no more than a frog does
            Hit::Splash if p.under() => (p.left, Antic::Flat),
            Hit::Splash if p.kind == Vermin::Hopper => {
                (p.left, if flat { Antic::Flat } else { Antic::Roam })
            }
            // wings do not dry in a moment
            Hit::Splash if flies && flat => (0, Antic::Off),
            Hit::Splash if flies => (p.left, Antic::Flat),
            // who runs slips on it, and who lies there is washed away
            Hit::Splash if !shut && flat => (0, Antic::Off),
            Hit::Splash if !shut && came => (p.left, Antic::Flat),
            Hit::Splash => (p.left, if flat { Antic::Flat } else { Antic::Roam }),
            Hit::Flip => (p.left, Antic::Flat),
        };
        p.left = left;
        let far = match (hit, then) {
            (_, Antic::Off) => 0.0,
            (Hit::Splash, _) => 52.0,
            (Hit::Flip, _) => 14.0,
            _ if shut && p.kind == Vermin::Fluff => 74.0,
            _ => 34.0,
        };
        if far > 0.0 {
            p.pos = cave::keep_in(plan, p.pos, p.pos + away * far, 20.0);
        }
        if !(flat && then == Antic::Flat) {
            p.begin(then);
        }
        match then {
            Antic::Off => {
                p.way = away;
                events.push(Event::Swatted { x, y });
            }
            Antic::Flat if !flat => events.push(Event::Tumbled { x, y }),
            _ => {}
        }
        match hit {
            Hit::Splash => {}
            Hit::Blow(_) if shut && p.kind == Vermin::Fluff => {
                events.push(Event::Puffed { x, y });
            }
            Hit::Blow(_) if shut => events.push(Event::Clanged { x, y }),
            _ => events.push(Event::Bonked { hard: flat, x, y }),
        }
        den.stars(star, 5, 0.7);
        if came {
            den.rest = den.rest.max(0.5);
        }
    }
}

/// Whom one of them is after: who it was after, until they are gone or it looks round again,
/// and then whoever is nearest that it can get at.
fn after(den: &Den, p: &mut Pest, marks: &[Mark]) -> Option<Mark> {
    let id = |m: &Mark| m.who.map(|i| den.crew[i].robot);
    let was = marks.iter().find(|m| id(m) == p.prey);
    let looks = p.act == Antic::Roam && (p.spent <= DT * 1.5 || p.spent % 1.5 < DT);
    if let Some(m) = was
        && !looks
    {
        return Some(*m);
    }
    let flies = p.kind.flies();
    let far = |m: &Mark| {
        let shy = if m.flies && !flies { 2000.0 } else { 0.0 };
        apart(m.at, p.pos) * m.pull + shy
    };
    let best = marks.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
    p.prey = id(best);
    Some(*best)
}

/// The share of a hopper's hop that it is in the air for.
const HOPS: f32 = 0.55;

/// How far off a moth sees a lamp.
const DRAWN: f32 = 520.0;

/// How high a flapper keeps.
const HOVER: f32 = 70.0;

/// Pixels a nipper goes in one turn of its legs.
const TURN: f32 = 34.0;

fn walk(p: &mut Pest, went: Vec2) {
    let far = went.length();
    if far < 0.01 {
        p.stride *= 0.8;
        return;
    }
    p.walked += far / TURN;
    // drawn so that a foot on the ground stays where it is
    p.stride += (went.normalized() * TURN - p.stride) * 0.3;
}
