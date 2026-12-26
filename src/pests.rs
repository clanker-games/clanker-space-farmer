//! The small ones in the cave's walls. They come out in two lots, nippers that run at you and
//! flappers that swoop, and the brute sleeps until the last of them is gone. As with him, who
//! steps aside has them where they are easy to hit. Nothing here draws from `World::rng`.

use crate::cave;
use crate::den::{Den, Way, apart, plan, slide, within};
use crate::later_art::Brutal;
use crate::looks::LONG;
use crate::pest_art::{Antic, Critter, Vermin};
use crate::view::hash;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// How many lots of them live in a cave.
pub const WAVES: u32 = 2;

/// Who comes in a planet's lot of this number.
pub fn lot(planet: u32, wave: u32) -> &'static [Vermin] {
    use Vermin::{Flapper, Nipper};
    match (planet % 2, wave) {
        (0, 0) => &[Nipper, Nipper, Nipper],
        (0, 1) => &[Nipper, Flapper, Nipper, Flapper],
        (1, 0) => &[Flapper, Nipper, Flapper, Nipper],
        (1, 1) => &[Nipper, Flapper, Nipper, Flapper, Nipper],
        _ => &[],
    }
}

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
    /// Where about the farmer it likes to be, as an angle.
    side: f32,
    pub seed: u32,
}

impl Pest {
    fn begin(&mut self, act: Antic) {
        self.act = act;
        self.spent = 0.0;
        self.bit = false;
    }

    /// Seconds an act lasts.
    fn lasts(&self) -> f32 {
        let flies = self.kind == Vermin::Flapper;
        match self.act {
            Antic::Out => 0.8,
            Antic::Roam => LONG,
            Antic::Crouch => 0.6,
            Antic::Dash => {
                if flies {
                    0.85
                } else {
                    0.42
                }
            }
            Antic::Flat => {
                if flies {
                    1.1
                } else {
                    1.8
                }
            }
            Antic::Off => 0.7,
        }
    }

    /// The farmer still has to do with it.
    pub fn about(&self) -> bool {
        self.act != Antic::Off
    }

    /// Whether the wrench can get at it.
    pub fn open(&self) -> bool {
        self.about() && (self.act != Antic::Out || self.spent > 0.5)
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

impl World {
    /// The small ones are gone from this cave.
    pub fn quiet(&self) -> bool {
        self.mine.cleared || self.mine.pests >= WAVES
    }

    /// Whether a place in this cave is floor.
    pub fn stands_free(&self, at: Vec2) -> bool {
        cave::inside(plan(self.planet), at)
    }

    /// Everybody who has yet to be dealt with down here, and whether they have been, in the
    /// order they come.
    pub(crate) fn tally(&self, den: &Den) -> Vec<(Vermin, bool)> {
        let mut out = Vec::new();
        for wave in 0..WAVES {
            for (i, &kind) in lot(self.planet, wave).iter().enumerate() {
                let gone = wave < self.mine.pests
                    || wave == self.mine.pests
                        && den.out
                        && !den.pests.iter().any(|p| p.seed as usize == i && p.about());
                out.push((kind, gone));
            }
        }
        out
    }

    fn next_lot(&self, den: &mut Den) {
        let plan = plan(self.planet);
        let holes = cave::holes(plan);
        for (i, &kind) in lot(self.planet, self.mine.pests).iter().enumerate() {
            let from = holes[(i + self.mine.pests as usize) % holes.len()];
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
                },
                walked: 0.0,
                stride: Vec2::ZERO,
                stung: LONG,
                bit: false,
                side: i as f32 * 2.4 + 0.6,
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
        if self.quiet() {
            self.rouse(den, events);
            return;
        }
        if !den.out {
            den.lull += DT;
            if den.lull > 1.3 {
                self.next_lot(den);
            }
            return;
        }
        let blocks = self.in_the_way(den, false);
        // one goes for the farmer at a time, and then nobody for a moment
        den.rest = (den.rest - DT).max(0.0);
        let mut busy = den
            .pests
            .iter()
            .any(|p| matches!(p.act, Antic::Crouch | Antic::Dash));
        let rests = self.tuning.pest_rest[self.planet as usize % 2];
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
            let flies = p.kind == Vermin::Flapper;
            let e = den.pos - p.pos;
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
                    let (far, speed) = if flies { (172.0, 1.35) } else { (122.0, 1.0) };
                    if flies {
                        p.side += DT * 0.8;
                    }
                    let spot =
                        den.pos + vec2(trig::cos(p.side) * far, trig::sin(p.side) * far * 0.6);
                    let go = spot - p.pos;
                    let most = self.tuning.pest_speed * speed * DT;
                    let step = go.normalized() * go.length().min(most) + off;
                    let to = if flies {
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
                    p.high += (to - p.high) * 0.14;
                    let near = if flies { 260.0 } else { 175.0 };
                    if !busy && den.rest <= 0.0 && p.spent > 0.5 && apart(den.pos, p.pos) < near {
                        p.begin(Antic::Crouch);
                        busy = true;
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
                        let far = if flies {
                            (e.length() * 2.0).clamp(250.0, 420.0)
                        } else {
                            195.0
                        };
                        p.pace = far;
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
                    let to = if flies {
                        p.pos + step
                    } else {
                        slide(&blocks, p.pos, step)
                    };
                    p.pos = cave::keep_in(plan, p.pos, to, 20.0);
                    p.high = if flies {
                        let top = HOVER + 26.0;
                        top - (top - 14.0) * trig::sin(u * std::f32::consts::PI)
                    } else {
                        trig::sin(u * std::f32::consts::PI) * 15.0
                    };
                    p.walked += DT * 5.0;
                    if p.high < 48.0
                        && !p.bit
                        && den.safe <= 0.0
                        && den.way == Way::Here
                        && within(den.pos, p.pos, vec2(38.0, 23.0))
                    {
                        p.bit = true;
                        let from = p.pos - p.way * 20.0;
                        self.hurt(den, from, 300.0, events);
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
            self.mine.pests += 1;
            if self.mine.pests == WAVES {
                den.rouse = DT;
                events.push(Event::Quiet);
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
                foe.begin(Brutal::Roar);
                events.push(Event::Roared {
                    x: foe.pos.x,
                    y: foe.pos.y,
                });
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
            let on = if p.kind == Vermin::Flapper { 40.0 } else { 0.0 };
            let hop = trig::sin(p.spent * 11.0 + p.seed as f32).abs() * 17.0;
            p.high += (on + hop - p.high) * 0.4;
        }
    }

    /// The wrench comes down among them. Whether it hit any.
    pub(crate) fn swat(&mut self, den: &mut Den, from: Vec2, events: &mut Vec<Event>) -> bool {
        let plan = plan(self.planet);
        let mut hit = false;
        let mut stars = Vec::new();
        let mut rest = false;
        for p in &mut den.pests {
            if !p.open() || !within(p.pos, from, vec2(80.0, 52.0)) {
                continue;
            }
            hit = true;
            let flat = p.act == Antic::Flat;
            p.left = if flat { 0 } else { p.left.saturating_sub(1) };
            p.stung = 0.0;
            rest |= matches!(p.act, Antic::Crouch | Antic::Dash);
            let e = p.pos - den.pos;
            let away = if e.length() < 1.0 {
                vec2(1.0, 0.0)
            } else {
                e.normalized()
            };
            let (x, y) = (p.pos.x, p.pos.y);
            stars.push(p.pos + vec2(0.0, -20.0 - p.high));
            if p.left == 0 {
                p.begin(Antic::Off);
                p.way = away;
                events.push(Event::Swatted { x, y });
            } else {
                p.pos = cave::keep_in(plan, p.pos, p.pos + away * 34.0, 20.0);
                p.begin(Antic::Roam);
            }
            events.push(Event::Bonked { hard: flat, x, y });
        }
        for at in stars {
            den.stars(at, 5, 0.7);
        }
        if rest {
            den.rest = den.rest.max(0.5);
        }
        if hit {
            den.hush = 3;
            den.shake = den.shake.max(2.0);
        }
        hit
    }
}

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
