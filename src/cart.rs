//! The cart under Roundabout: an old mine's railway goes round in a ring down there, and the
//! last cart on it never learned to stop. It bowls over whoever is on the rails, the farmer, the
//! small ones and the mole alike. Once the cave is cleared it calms down, and carries what the
//! extractors draw up out of the cave by itself, a load each time round. Nothing here draws
//! from `World::rng`.

use crate::cave;
use crate::den::{Den, Mine, ores, within};
use crate::pest_art::Antic;
use crate::planet::T;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// The corners of the ring, in tiles, and how round each is.
const RING: [(f32, f32); 8] = [
    (7.0, 8.1),
    (13.0, 7.3),
    (22.4, 7.9),
    (29.0, 7.3),
    (29.3, 15.7),
    (21.6, 16.5),
    (13.4, 15.9),
    (6.6, 16.6),
];
const ROUND: f32 = 2.6 * T;

/// How far off the rails somebody still stands in the cart's way, sideways and up the picture.
const WIDE: Vec2 = vec2(40.0, 26.0);
/// Pixels it rolls from one clack of the rails to the next.
const CLACK: f32 = 112.0;
/// Pixels from one toll of its bell to the next.
const TOLL: f32 = 336.0;

/// The rails: a closed line, and how far along it things are.
pub struct Rails {
    pub line: Vec<Vec2>,
    /// How far along each point lies.
    sums: Vec<f32>,
    pub long: f32,
    /// Where the cart stops for each ore, in the plan's order.
    pub stops: Vec<f32>,
    /// And where it hands its load up, by the way out.
    pub gate: f32,
}

impl Rails {
    fn new(plan: &[&str]) -> Rails {
        let corners = RING.map(|(x, y)| vec2(x, y) * T);
        let n = corners.len();
        let mut line: Vec<Vec2> = Vec::new();
        for i in 0..n {
            let (a, b, c) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
            let (back, on) = ((a - b).normalized(), (c - b).normalized());
            let r = ROUND.min(a.distance(b) * 0.46).min(c.distance(b) * 0.46);
            // round the corner from one side to the other
            for k in 0..=10 {
                let u = k as f32 / 10.0;
                let (p, q) = (b + back * (r * (1.0 - u)), b + on * (r * u));
                line.push(p + (q - p) * u);
            }
        }
        // in steps of even length, so nothing on it goes faster round a bend
        let mut even: Vec<Vec2> = Vec::new();
        let mut left = 0.0;
        for i in 0..line.len() {
            let (a, b) = (line[i], line[(i + 1) % line.len()]);
            let far = a.distance(b);
            while left < far {
                even.push(a + (b - a) * (left / far.max(0.001)));
                left += 12.0;
            }
            left -= far;
        }
        let mut sums = Vec::new();
        let mut long = 0.0;
        for i in 0..even.len() {
            sums.push(long);
            long += even[i].distance(even[(i + 1) % even.len()]);
        }
        let mut rails = Rails {
            line: even,
            sums,
            long,
            stops: Vec::new(),
            gate: 0.0,
        };
        rails.stops = ores(plan).iter().map(|o| rails.near(o.1).0).collect();
        let door = cave::door(plan);
        rails.gate = rails.near(vec2(door.x, door.y - 7.0 * T)).0;
        rails
    }

    /// The place so far along, and which way the rails go there.
    pub fn at(&self, s: f32) -> (Vec2, Vec2) {
        let s = s.rem_euclid(self.long);
        let i = self.sums.partition_point(|&far| far <= s).max(1) - 1;
        let (a, b) = (self.line[i], self.line[(i + 1) % self.line.len()]);
        let e = b - a;
        (a + e.normalized() * (s - self.sums[i]), e.normalized())
    }

    /// How far along the rails the nearest place on them is, and how far off it lies.
    pub fn near(&self, at: Vec2) -> (f32, f32) {
        let mut best = (0.0, f32::MAX);
        for (&q, &s) in self.line.iter().zip(&self.sums) {
            let far = q.distance(at);
            if far < best.1 {
                best = (s, far);
            }
        }
        best
    }
}

/// The rails of a planet's cave, if it has any.
pub fn rails(planet: u32) -> Option<&'static Rails> {
    static RAILS: OnceLock<Rails> = OnceLock::new();
    (planet == crate::planet::MAIN)
        .then(|| RAILS.get_or_init(|| Rails::new(cave::floor(planet, 0))))
}

/// The cart, wild or at work.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cart {
    /// How far along the rails it is, and how fast it goes.
    pub s: f32,
    pub pace: f32,
    /// What it carries, and what it has brought out since the farmer flew away.
    pub load: [u32; 3],
    pub pile: [u32; 3],
    /// All it ever brought out.
    pub brought: u32,
    /// Seconds it still stands where it stopped.
    pub waits: f32,
    /// The stop it saw to last, so it goes on from there: an ore's number, or `GATE`.
    last: u32,
    /// For the eye alone: seconds since it ran into somebody, was loaded or handed its load up.
    #[serde(skip)]
    pub since: f32,
    /// Somebody stands before it.
    #[serde(skip)]
    pub halts: bool,
}

/// The stop by the way out.
const GATE: u32 = 99;
/// And none at all.
const NONE: u32 = 0;

impl Cart {
    pub fn loaded(&self) -> u32 {
        self.load.iter().sum()
    }

    /// On along the rails at up to so much, and how far that was.
    fn rolls(&mut self, rails: &Rails, most: f32) -> f32 {
        let gain = if most > self.pace { 260.0 } else { 520.0 };
        self.pace += (most - self.pace).clamp(-gain * DT, gain * DT);
        let far = self.pace * DT;
        self.s = (self.s + far).rem_euclid(rails.long);
        far
    }
}

/// How far on from `a` to `b`, the way the cart goes.
fn ahead(rails: &Rails, a: f32, b: f32) -> f32 {
    (b - a).rem_euclid(rails.long)
}

impl Mine {
    /// One step of the cart at work: it stops by each extractor with something in its glass,
    /// and by the way out. What it hands up there.
    pub(crate) fn haul(&mut self, planet: u32, room: u32, speed: f32) -> [u32; 3] {
        let Some(rails) = rails(planet).filter(|_| self.cleared) else {
            return [0; 3];
        };
        let cart = &mut self.cart;
        cart.since += DT;
        if cart.waits > 0.0 {
            cart.pace = 0.0;
            cart.waits -= DT;
            return [0; 3];
        }
        if cart.halts {
            cart.pace = (cart.pace - 700.0 * DT).max(0.0);
        } else {
            cart.rolls(rails, speed);
        }
        let there = |stop: f32| ahead(rails, stop, cart.s) < 6.0;
        if cart.last != GATE && cart.loaded() > 0 && there(rails.gate) {
            cart.last = GATE;
            cart.waits = 1.3;
            cart.since = 0.0;
            cart.brought += cart.loaded();
            return std::mem::take(&mut cart.load);
        }
        let plan = ores(cave::floor(planet, 0));
        for (i, (own, _)) in plan.into_iter().enumerate() {
            let left = room.saturating_sub(cart.loaded());
            let work = &mut self.works[i];
            let n = (work.glass as u32).min(left);
            // what goes up by balloon is no business of the cart's
            let its = work.runs() && !work.dig.floats && n > 0;
            if cart.last != i as u32 + 1 && its && there(rails.stops[i]) {
                cart.last = i as u32 + 1;
                cart.waits = 1.0;
                cart.since = 0.0;
                cart.load[work.kind(own) as usize] += n;
                work.take(n);
            }
        }
        if cart.pace > 0.0 && cart.last != NONE {
            // past it, and it may stop there again the next time round
            let stop = if cart.last == GATE {
                rails.gate
            } else {
                rails.stops[cart.last as usize - 1]
            };
            if ahead(rails, stop, cart.s) > 40.0 {
                cart.last = NONE;
            }
        }
        [0; 3]
    }
}

impl World {
    /// Where the cart is in the cave of this planet, which way it goes and how fast.
    pub fn cart(&self) -> Option<(Vec2, Vec2, f32)> {
        let (at, way) = rails(self.planet)?.at(self.mine.cart.s);
        Some((at, way, self.mine.cart.pace))
    }

    /// The way off the rails, for whoever the cart is about to run into.
    pub(crate) fn off_the_rails(&self, at: Vec2, soon: f32) -> Option<Vec2> {
        let rails = rails(self.planet).filter(|_| !self.mine.cleared)?;
        let cart = &self.mine.cart;
        let (s, far) = rails.near(at);
        let comes = ahead(rails, cart.s, s);
        if far > 46.0 || comes > cart.pace * soon + 40.0 {
            return None;
        }
        let (q, way) = rails.at(s);
        let side = vec2(-way.y, way.x);
        let e = at - q;
        let to = side * if e.dot(side) < 0.0 { -1.0 } else { 1.0 };
        Some(to)
    }

    /// The cart in a cave that is not cleared yet: round and round, and into whoever is there.
    /// In a cleared one it only waits for whoever stands before it.
    pub(crate) fn step_cart(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        let Some(rails) = rails(self.planet) else {
            return;
        };
        if self.mine.clear(den.floor) {
            let cart = &mut self.mine.cart;
            let (at, way) = rails.at(cart.s + 58.0);
            cart.halts = den
                .marks()
                .iter()
                .any(|m| !m.flies && within(m.at, at + way * 6.0, vec2(48.0, 32.0)));
            return;
        }
        let was = self.mine.cart.s;
        self.mine.cart.since += DT;
        let far = self.mine.cart.rolls(rails, self.tuning.cart_speed);
        let (at, way) = rails.at(self.mine.cart.s);
        let (x, y) = (at.x, at.y);
        if (was / CLACK).floor() != (self.mine.cart.s / CLACK).floor() && far > 0.0 {
            events.push(Event::Clacked { x, y });
        }
        if (was / TOLL).floor() != (self.mine.cart.s / TOLL).floor() {
            events.push(Event::Tolled { x, y });
        }
        let front = at + way * 16.0;
        let mut bumps = false;
        for m in den.marks() {
            if m.flies || !within(m.at, front, WIDE) {
                continue;
            }
            // off to the side, and not on along the rails
            let side = vec2(-way.y, way.x);
            let e = m.at - at;
            let off = side * if e.dot(side) < 0.0 { -1.0 } else { 1.0 };
            let from = m.at - off * 20.0 - way * 8.0;
            bumps |= self.strike(den, m.who, from, 390.0, events);
        }
        for p in &mut den.pests {
            if !p.about() || p.act == Antic::Out || p.under() || p.high > 34.0 {
                continue;
            }
            if within(p.pos, front, WIDE) {
                p.left = 0;
                p.begin(Antic::Off);
                p.way = (way + vec2(0.0, -0.3)).normalized();
                bumps = true;
                events.push(Event::Swatted {
                    x: p.pos.x,
                    y: p.pos.y,
                });
            }
        }
        let foe = den.foe.as_ref().filter(|f| f.fights() && f.awake());
        if let Some(foe) = foe
            && foe.on_the_ground()
            && foe.held <= 0.0
            && within(foe.pos, front, vec2(66.0, 40.0))
        {
            // it does to him what no wrench does
            bumps = true;
            let n = self.tuning.ram;
            self.batter(den, n, self.tuning.ram_holds, events);
        }
        if bumps {
            self.mine.cart.pace *= 0.35;
            self.mine.cart.since = 0.0;
            den.shake = den.shake.max(6.0);
            den.stars(front + vec2(0.0, -30.0), 7, 0.9);
            events.push(Event::Rammed { x, y });
        }
    }

    /// What the cart brought up goes into the farmer's stores.
    pub(crate) fn take_haul(&mut self, got: [u32; 3], events: &mut Vec<Event>) {
        let n: u32 = got.iter().sum();
        if n == 0 {
            return;
        }
        for (ore, n) in crate::Ore::BOONS.into_iter().zip(got) {
            if n > 0 {
                self.bank(ore, n, events);
            }
        }
        events.push(Event::Carted { n });
        if self.den.is_none()
            && let Some(at) = self.bin()
        {
            self.stars(at + vec2(0.0, -46.0), 5, 0.1);
        }
    }

    /// The bin beside the rock's mouth, where the cart tips what it carries.
    pub fn bin(&self) -> Option<Vec2> {
        rails(self.planet)?;
        Some(self.map().cave? + vec2(BIN.x, BIN.y))
    }
}

/// Where the bin stands, from the rock.
pub const BIN: Vec2 = vec2(142.0, 34.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rails_go_round_over_floor_and_past_every_ore() {
        let plan = cave::floor(2, 0);
        let rails = rails(2).unwrap();
        for (i, &q) in rails.line.iter().enumerate() {
            assert!(cave::inside(plan, q), "{q:?} is in the rock");
            let next = rails.line[(i + 1) % rails.line.len()];
            assert!(q.distance(next) < 13.0, "{q:?} to {next:?}");
        }
        for ((_, at), &stop) in ores(plan).iter().zip(&rails.stops) {
            let far = rails.at(stop).0.distance(*at);
            assert!(
                (55.0..112.0).contains(&far),
                "{at:?} is {far} off the rails"
            );
        }
        assert!((1800.0..3200.0).contains(&rails.long), "{}", rails.long);
    }
}
