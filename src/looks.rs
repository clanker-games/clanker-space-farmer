//! What only the eye needs: how long a pose has been held, and the small things that fly.
//! No rule reads any of it, and none of it draws from the world's random numbers, so motion
//! can change without changing how the farm plays.

use crate::farm::{Farmer, Tractor};
use crate::farmer_art::Act;
use crate::robots::Robot;
use crate::{Fly, Fx, Mote, World};
use engine::prelude::*;

/// Long enough ago to be over.
pub const LONG: f32 = 99.0;

impl Act {
    /// Seconds from the first pose to the last.
    pub fn lasts(self) -> f32 {
        match self {
            Act::Fill | Act::Tip | Act::Load => 0.5,
            Act::Oil => 0.7,
            Act::Hurt => 0.55,
            // as long as `den.rs` leaves the farmer lying
            Act::Down => 2.6,
            _ => 0.42,
        }
    }
}

impl Farmer {
    pub(crate) fn begin(&mut self, act: Act) {
        self.act = act;
        self.spent = 0.0;
    }

    fn tick(&mut self) {
        self.spent = (self.spent + DT).min(LONG);
        self.still = (self.still + DT).min(LONG);
        let busy = self.moving > 0.0 || self.driving || self.spent < self.act.lasts() + 0.3;
        self.idle = if busy { 0.0 } else { self.idle + DT };
    }
}

impl Robot {
    fn tick(&mut self) {
        self.glad = (self.glad + DT).min(LONG);
        self.oiled = (self.oiled + DT).min(LONG);
        self.run += (self.moving - self.run) * 0.22;
        self.turn = turned(self.turn, self.face);
    }
}

/// Turns round by way of its thin side, in a tenth of a second.
fn turned(turn: f32, face: f32) -> f32 {
    let step = DT * 18.0;
    turn + (face - turn).clamp(-step, step)
}

/// The width to draw a thing at that is turning round: never quite edge on.
pub fn width(turn: f32) -> f32 {
    turn.signum() * turn.abs().max(0.3)
}

impl Tractor {
    /// Its nose hangs on a spring: up as it pulls off, down as it stops.
    fn tick(&mut self) {
        let was = self.run;
        self.run += (if self.moving { 1.0 } else { 0.0 } - self.run) * 0.12;
        self.pitch += ((self.run - was) * 34.0 - self.nose * 210.0 - self.pitch * 11.0) * DT;
        self.nose = (self.nose + self.pitch * DT).clamp(-0.2, 0.2);
        self.glad = (self.glad + DT).min(LONG);
        self.turn = turned(self.turn, self.face);
    }
}

impl World {
    /// One step of everything that only shows.
    pub(crate) fn tick_looks(&mut self) {
        self.gulp = (self.gulp - DT * 1.5).max(0.0);
        for fx in &mut self.fx {
            fx.age += DT;
        }
        self.fx.retain(|fx| fx.age < fx.life());
        self.farmer.tick();
        self.tractor.tick();
        self.tick_town();
        for r in &mut self.robots {
            r.tick();
        }
        crate::clear::move_over(self);
        for tile in &mut self.tiles {
            tile.since = (tile.since + DT).min(LONG);
        }
        for thud in &mut self.thuds {
            *thud = (*thud + DT).min(LONG);
        }
        self.trail();
    }

    /// Dust from the farmer's heels and the tractor's wheels, and the breath of tired robots.
    fn trail(&mut self) {
        if self.farmer.driving && self.tractor.moving && self.clock.is_multiple_of(7) {
            let k = &self.tractor;
            let (at, face) = (k.pos + vec2(-36.0 * k.face, 3.0), k.face);
            self.add(
                Mote::Dust {
                    dx: -16.0 * face,
                    size: 0.8,
                },
                at,
                0.0,
            );
            if self.tractor.down {
                let back = self.tractor.pos + vec2(-112.0 * face, 2.0);
                let k = (self.clock / 7 % 3) as f32 - 1.0;
                self.add(
                    Mote::Clod {
                        dx: -30.0 * face + k * 14.0,
                        up: 30.0 + k * 9.0,
                    },
                    back,
                    0.0,
                );
            }
        }
    }

    pub(crate) fn add(&mut self, mote: Mote, at: Vec2, late: f32) {
        let at = self.globe().norm(at);
        self.fx.push(Fx {
            mote,
            at,
            age: -late,
        });
    }

    /// Earth thrown up: where a crop comes out or a seed goes in.
    pub(crate) fn clods(&mut self, at: Vec2, n: u32, late: f32) {
        for i in 0..n {
            let k = i as f32 - (n - 1) as f32 * 0.5;
            let up = 38.0 - k.abs() * 7.0 + (i % 2) as f32 * 9.0;
            self.add(
                Mote::Clod { dx: k * 15.0, up },
                at + vec2(k * 4.0, 0.0),
                late,
            );
        }
    }

    /// A ring of stars, for joy.
    pub(crate) fn stars(&mut self, at: Vec2, n: u32, late: f32) {
        for i in 0..n {
            let way = Vec2::from_angle(
                -std::f32::consts::PI * (0.08 + 0.84 * i as f32 / (n - 1).max(1) as f32),
            );
            self.add(
                Mote::Star {
                    dx: way.x * 58.0,
                    dy: way.y * 46.0,
                },
                at,
                late,
            );
        }
    }

    pub(crate) fn steam(&mut self, at: Vec2, n: u32, late: f32) {
        for i in 0..n {
            let k = i as f32 - (n - 1) as f32 * 0.5;
            self.add(
                Mote::Steam { dx: k * 18.0 },
                at + vec2(k * 5.0, 0.0),
                late + i as f32 * 0.04,
            );
        }
    }

    /// A picked crop: it holds on to the ground until the farmer's tug, then flies.
    pub(crate) fn pull(&mut self, crop: crate::Crop, quirks: crate::Quirks, at: Vec2) {
        let mote = Mote::Crop {
            crop,
            to: Fly::Farmer,
            late: 0.2,
            rooted: true,
            quirks,
        };
        self.fx.push(Fx { mote, at, age: 0.0 });
        self.clods(at, 5, 0.2);
    }
}
