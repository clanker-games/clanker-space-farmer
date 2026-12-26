//! Under the lens: a drop of water with germs in it. The hand has a dropper, and has to catch
//! three with the quirk it is after. Nothing is lost by a wrong one but a moment: it is spat
//! out again. The farm stands still meanwhile, as it does at a weld.

use crate::Event;
use crate::crop_art::Crop;
use crate::lab::Quirk;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The drop: its middle on the canvas, and how far a germ may go from it.
pub const DROP: Vec2 = vec2(456.0, 372.0);
pub const REACH: f32 = 262.0;
/// How many have to be caught.
pub const WANTED: u32 = 3;
/// How near the dropper draws a germ in, and seconds it takes.
const PULL: f32 = 58.0;
const GULP: f32 = 0.34;
/// Seconds the dropper splutters after a wrong one.
const SPLUTTER: f32 = 0.7;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Germ {
    pub pos: Vec2,
    pub vel: Vec2,
    /// It has the quirk that is wanted, or is only a germ.
    pub quirky: bool,
    /// Seconds the dropper has had it by the tail.
    pub held: f32,
    pub seed: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub crop: Crop,
    pub quirk: Quirk,
    pub germs: Vec<Germ>,
    pub tip: Vec2,
    /// Where the hand is going.
    pub aim: Vec2,
    pub pointer: Option<(i32, i32)>,
    pub on: bool,
    pub caught: u32,
    /// Seconds since the last was caught, and left of a splutter.
    pub since: f32,
    pub spits: f32,
    pub steps: u32,
    /// Steps since all were caught, 0 before.
    pub done: u32,
    rng: Rng,
}

impl Lens {
    /// The `n`th drop anybody looked at: its luck is its own, so the farm's stays as it was.
    pub fn new(crop: Crop, quirk: Quirk, n: u32) -> Lens {
        let mut rng = Rng::new(0x1ab5 + u64::from(n) * 7919);
        let germs = (0..WANTED + 4)
            .map(|i| {
                let turn = i as f32 * 2.4 + rng.f32();
                let far = 90.0 + rng.f32() * 130.0;
                Germ {
                    pos: DROP + Vec2::from_angle(turn) * far,
                    vel: Vec2::from_angle(rng.f32() * std::f32::consts::TAU) * 40.0,
                    quirky: i % 2 == 0 && i / 2 < WANTED,
                    held: 0.0,
                    seed: i,
                }
            })
            .collect();
        Lens {
            crop,
            quirk,
            germs,
            tip: DROP + vec2(210.0, -170.0),
            aim: DROP + vec2(210.0, -170.0),
            pointer: None,
            on: false,
            caught: 0,
            since: 100.0,
            spits: 0.0,
            steps: 0,
            done: 0,
            rng,
        }
    }

    pub fn step(&mut self, input: &Input, speed: f32, events: &mut Vec<Event>) {
        self.steps += 1;
        self.since = (self.since + DT).min(100.0);
        self.spits = (self.spits - DT).max(0.0);
        // the hand follows the mouse once it moves or presses, and the arrows otherwise
        if let Some((x, y)) = input.pointer {
            if input.mouse_left || self.pointer.is_some_and(|was| was != (x, y)) {
                self.aim = vec2(x as f32, y as f32);
            }
            self.pointer = input.pointer;
        }
        self.aim += vec2(input.axis_x(), input.axis_y()) * (speed * DT);
        let e = self.aim - DROP;
        if e.length() > REACH + 20.0 {
            self.aim = DROP + e.normalized() * (REACH + 20.0);
        }
        self.tip = self.tip + (self.aim - self.tip) * 0.3;
        if self.done > 0 {
            self.done += 1;
            self.on = false;
            return;
        }
        self.on = (input.a || input.mouse_left) && self.spits <= 0.0 && self.steps > 12;
        self.drift();
        if self.on {
            self.draw_in(events);
        } else {
            for germ in &mut self.germs {
                germ.held = 0.0;
            }
        }
        if self.caught >= WANTED {
            self.done = 1;
        }
    }

    /// They swim about, and the wanted ones shy away from the dropper a little.
    fn drift(&mut self) {
        for i in 0..self.germs.len() {
            let turn = self.rng.range_f32(-2.6, 2.6) * DT;
            let germ = &mut self.germs[i];
            let (s, c) = trig::sin_cos(turn * 3.0);
            let v = germ.vel;
            germ.vel = vec2(v.x * c - v.y * s, v.x * s + v.y * c);
            let away = germ.pos - self.tip;
            let mut fast = if germ.quirky { 52.0 } else { 34.0 };
            if germ.quirky && away.length() < 120.0 && germ.held <= 0.0 {
                germ.vel += away.normalized() * (420.0 * DT);
                fast = 96.0;
            }
            let now = germ.vel.length().max(1.0);
            germ.vel = germ.vel * (1.0 + (fast / now - 1.0) * 0.08);
            if germ.held <= 0.0 {
                germ.pos += germ.vel * DT;
            }
            // the skin of the drop turns them back
            let e = germ.pos - DROP;
            if e.length() > REACH - 26.0 {
                let out = e.normalized();
                germ.pos = DROP + out * (REACH - 26.0);
                let into = germ.vel.dot(out);
                if into > 0.0 {
                    germ.vel = germ.vel - out * (into * 1.8);
                }
            }
        }
        // none sits on another
        for i in 0..self.germs.len() {
            for j in 0..i {
                let e = self.germs[i].pos - self.germs[j].pos;
                if e.length() < 52.0 {
                    let push = e.normalized() * 0.7;
                    self.germs[i].pos += push;
                    self.germs[j].pos = self.germs[j].pos - push;
                }
            }
        }
    }

    /// The nearest germ in reach goes up the dropper.
    fn draw_in(&mut self, events: &mut Vec<Event>) {
        let far = |g: &Germ| g.pos.distance(self.tip);
        let near = (0..self.germs.len())
            .filter(|&i| far(&self.germs[i]) < PULL)
            .min_by(|&a, &b| far(&self.germs[a]).total_cmp(&far(&self.germs[b])));
        for (i, germ) in self.germs.iter_mut().enumerate() {
            if Some(i) != near {
                germ.held = 0.0;
            }
        }
        let Some(i) = near else { return };
        let tip = self.tip;
        let germ = &mut self.germs[i];
        germ.held += DT;
        germ.pos += (tip - germ.pos) * (germ.held / GULP).min(1.0) * 0.3;
        if germ.held < GULP {
            return;
        }
        if germ.quirky {
            self.germs.remove(i);
            self.caught += 1;
            self.since = 0.0;
            events.push(Event::Caught { n: self.caught });
        } else {
            // out it comes again
            germ.held = 0.0;
            let way = Vec2::from_angle(self.rng.f32() * std::f32::consts::TAU);
            germ.vel = way * 330.0;
            germ.pos = tip + way * 30.0;
            self.spits = SPLUTTER;
            events.push(Event::Spat);
        }
    }

    /// How far the seed has come since, from 0: the drops go in, it shakes, and it sprouts.
    pub fn grows(&self) -> f32 {
        self.done as f32 / 60.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes after the nearest wanted germ with the arrows alone.
    fn chase(n: u32) -> Lens {
        let mut lens = Lens::new(Crop::Melon, Quirk::Big, n);
        for _ in 0..3600 {
            let to = lens
                .germs
                .iter()
                .filter(|g| g.quirky)
                .map(|g| g.pos - lens.tip)
                .min_by(|a, b| a.length().total_cmp(&b.length()))
                .unwrap_or(Vec2::ZERO);
            let input = Input {
                right: to.x > 6.0,
                left: to.x < -6.0,
                down: to.y > 6.0,
                up: to.y < -6.0,
                a: to.length() < 40.0,
                ..Input::NONE
            };
            lens.step(&input, 330.0, &mut Vec::new());
            if lens.done > 0 {
                break;
            }
        }
        lens
    }

    #[test]
    fn the_arrows_alone_catch_three_in_a_little_while() {
        for n in 0..40 {
            let lens = chase(n);
            assert!(lens.done > 0, "drop {n}: {} caught", lens.caught);
            assert!(lens.steps < 60 * 25, "drop {n} took {} steps", lens.steps);
        }
    }

    #[test]
    fn a_wrong_one_is_spat_out_and_nothing_is_lost() {
        let mut lens = Lens::new(Crop::Melon, Quirk::Big, 3);
        let mut events = Vec::new();
        for _ in 0..600 {
            let at = lens.germs.iter().find(|g| !g.quirky).unwrap().pos;
            lens.aim = at;
            let input = Input {
                a: true,
                ..Input::NONE
            };
            lens.step(&input, 0.0, &mut events);
            if events.contains(&Event::Spat) {
                break;
            }
        }
        assert!(events.contains(&Event::Spat));
        assert!(!lens.on || lens.spits > 0.0);
        assert_eq!(lens.germs.iter().filter(|g| !g.quirky).count(), 4);
        assert!(lens.germs.iter().all(|g| g.pos.distance(DROP) <= REACH));
    }
}
