//! Welding the tractor, close up. Metal builds while the flame sits on a spot: too quick
//! leaves a gap, too slow burns through.

use crate::irons::Piece;
use crate::parts::Make;
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// Spots along the crack, less one.
pub const SEAM: usize = 72;
/// The same of a robot's.
pub const JOINT: usize = 40;
/// Less metal than this is a gap, and more than the other burns through.
pub const GAP: f32 = 0.55;
pub const BURNT: f32 = 3.4;
/// A cut so far off the chalk is a crooked one.
pub const STRAYS: f32 = 16.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spark {
    pub pos: Vec2,
    pub vel: Vec2,
    pub left: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weld {
    pub points: Vec<Vec2>,
    pub metal: Vec<f32>,
    pub torch: Vec2,
    /// Where the hand is going.
    pub aim: Vec2,
    pub pointer: Option<(i32, i32)>,
    pub on: bool,
    /// The spot under the flame.
    pub near: Option<u32>,
    pub sparks: Vec<Spark>,
    pub steps: u32,
    /// Steps since the crack was closed, 0 before.
    pub done: u32,
    /// It is one of Burr's pans, and not the tractor.
    pub pan: bool,
    /// Or a robot, body to feet.
    pub robot: Option<Make>,
    /// Or the skybean's next hoop.
    #[serde(default)]
    pub hoop: bool,
    /// Or a piece of metal: first cut out along its chalk line, and then welded on.
    pub piece: Option<Piece>,
}

impl Weld {
    pub fn new(rng: &mut Rng) -> Weld {
        let mut jag = 0.0;
        let points = (0..=SEAM)
            .map(|i| {
                jag = jag * 0.72 + (rng.f32() - 0.5) * 26.0;
                let u = i as f32 / SEAM as f32;
                vec2(
                    250.0 + u * 780.0,
                    372.0 + trig::sin(u * 5.2 + 0.5) * 62.0 + jag,
                )
            })
            .collect();
        Weld {
            points,
            metal: vec![0.0; SEAM + 1],
            torch: vec2(236.0, 330.0),
            aim: vec2(236.0, 330.0),
            pointer: None,
            on: false,
            near: None,
            sparks: Vec::new(),
            steps: 0,
            done: 0,
            pan: false,
            hoop: false,
            robot: None,
            piece: None,
        }
    }

    /// A sheet of metal with a chalk line on it.
    pub fn iron(mut piece: Piece) -> Weld {
        let points = piece.iron.outline(piece.make.map(|m| m.mover));
        piece.edge = points.clone();
        let from = points[0] + vec2(70.0, 40.0);
        Weld {
            metal: vec![0.0; points.len()],
            points,
            torch: from,
            aim: from,
            pointer: None,
            on: false,
            near: None,
            sparks: Vec::new(),
            steps: 0,
            done: 0,
            pan: false,
            hoop: false,
            robot: None,
            piece: Some(piece),
        }
    }

    /// The flame goes through a sheet, and does not close a crack.
    pub fn cutting(&self) -> bool {
        self.piece.as_ref().is_some_and(|p| p.cut.is_none())
    }

    /// The piece is out of its sheet: it goes where it belongs, to be welded along its foot.
    pub fn join(&mut self) {
        let clean = self.clean();
        let Some(piece) = &mut self.piece else { return };
        piece.cut = Some(clean);
        let mut seam = self.points[..=self.points.len() / 2].to_vec();
        seam.reverse();
        self.metal = vec![0.0; seam.len()];
        self.points = seam;
        self.torch = self.points[0] + vec2(-40.0, -30.0);
        self.aim = self.torch;
        (self.steps, self.done, self.near) = (0, 0, None);
        self.sparks.clear();
    }

    /// Whether the flame went through on the chalk here, and not beside it.
    pub fn on_the_line(&self, i: usize) -> bool {
        let Some(piece) = &self.piece else {
            return true;
        };
        !self.cutting() || piece.edge[i].distance(self.points[i]) < STRAYS
    }

    /// A robot's: shorter, and straighter, since the parts were made to fit.
    pub fn robot(rng: &mut Rng, make: Make) -> Weld {
        let mut weld = Weld::new(rng);
        let points = (0..=JOINT).map(|i| {
            let u = i as f32 / JOINT as f32;
            let jag = weld.points[i].y - weld.points[i + 1].y;
            vec2(
                424.0 + u * 432.0,
                404.0 + trig::sin(u * PI) * 34.0 + jag * 0.4,
            )
        });
        weld.points = points.collect();
        weld.metal = vec![0.0; JOINT + 1];
        weld.torch = vec2(400.0, 360.0);
        weld.aim = weld.torch;
        weld.robot = Some(make);
        weld
    }

    /// The skybean's hoop, whose two ends meet before the stalk: up and down, and a little bent.
    pub fn hoop(rng: &mut Rng) -> Weld {
        let mut weld = Weld::new(rng);
        let points = (0..=JOINT).map(|i| {
            let u = i as f32 / JOINT as f32;
            let jag = weld.points[i].y - weld.points[i + 1].y;
            vec2(
                640.0 + trig::sin(u * PI * 1.5) * 22.0 + jag * 0.4,
                246.0 + u * 330.0,
            )
        });
        weld.points = points.collect();
        weld.metal = vec![0.0; JOINT + 1];
        weld.torch = vec2(600.0, 226.0);
        weld.aim = weld.torch;
        weld.hoop = true;
        weld
    }

    /// The share of the crack with any metal in it.
    pub fn filled(&self) -> f32 {
        self.metal.iter().filter(|&&m| m > GAP).count() as f32 / self.metal.len() as f32
    }

    /// The share that is neither a gap nor burnt.
    pub fn clean(&self) -> f32 {
        let good = |&(i, &m): &(usize, &f32)| m > GAP && m < BURNT && self.on_the_line(i);
        self.metal.iter().enumerate().filter(good).count() as f32 / self.metal.len() as f32
    }

    pub fn step(&mut self, input: &Input, rng: &mut Rng, speed: f32) {
        self.steps += 1;
        // the hand follows the mouse once it moves or presses, and the arrows otherwise
        if let Some((x, y)) = input.pointer {
            if input.mouse_left || self.pointer.is_some_and(|was| was != (x, y)) {
                self.aim = vec2(x as f32, y as f32);
            }
            self.pointer = input.pointer;
        }
        self.aim += vec2(input.axis_x(), input.axis_y()) * (speed * DT);
        self.aim = vec2(
            self.aim.x.clamp(120.0, 1160.0),
            self.aim.y.clamp(200.0, 620.0),
        );
        self.torch = self.torch + (self.aim - self.torch) * 0.31;
        self.on = (input.a || input.mouse_left) && self.done == 0 && self.steps > 12;
        let mut near = (f32::MAX, 0);
        for (i, &p) in self.points.iter().enumerate() {
            let d = p.distance(self.torch);
            if d < near.0 {
                near = (d, i);
            }
        }
        self.near = (near.0 < 46.0).then_some(near.1 as u32);
        if self.on {
            if self.near.is_some() {
                let cutting = self.cutting();
                for i in near.1.saturating_sub(1)..=(near.1 + 1).min(self.metal.len() - 1) {
                    let was = self.metal[i];
                    self.metal[i] += DT * if i == near.1 { 7.5 } else { 4.2 };
                    if cutting
                        && (was..self.metal[i]).contains(&GAP)
                        && let Some(piece) = &mut self.piece
                    {
                        // the edge is where the flame was, and not where it should have been
                        piece.edge[i] = self.torch + (self.points[i] - self.points[near.1]);
                    }
                }
            }
            let a = -PI * rng.range_f32(0.1, 0.9);
            let v = rng.range_f32(160.0, 490.0);
            self.sparks.push(Spark {
                pos: self.torch,
                vel: Vec2::from_angle(a) * v,
                left: rng.range_f32(0.3, 0.8),
            });
        }
        for spark in &mut self.sparks {
            spark.left -= DT;
            spark.pos += spark.vel * DT;
            spark.vel.y += 900.0 * DT;
        }
        self.sparks.retain(|spark| spark.left > 0.0);
        if self.done > 0 || self.filled() > 0.97 {
            self.done += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sweeps the crack from end to end, a spot every so many steps.
    fn sweep(steps: f32) -> Weld {
        let mut rng = Rng::new(3);
        let mut weld = Weld::new(&mut rng);
        for _ in 0..30 {
            weld.aim = weld.points[0];
            weld.step(&Input::NONE, &mut rng, 0.0);
        }
        for i in 0..(steps * SEAM as f32) as usize + 40 {
            weld.aim = weld.points[((i as f32 / steps) as usize).min(SEAM)];
            weld.step(
                &Input {
                    a: true,
                    ..Input::NONE
                },
                &mut rng,
                0.0,
            );
        }
        weld
    }

    #[test]
    fn a_steady_hand_closes_the_crack_and_a_slow_one_burns_it() {
        let steady = sweep(4.0);
        assert!(
            steady.done > 0 && steady.clean() > 0.85,
            "{} {}",
            steady.filled(),
            steady.clean()
        );
        let slow = sweep(16.0);
        assert!(slow.clean() < 0.4, "{}", slow.clean());
        let quick = sweep(1.0);
        assert!(quick.clean() < 0.8 && quick.done == 0, "{}", quick.clean());
    }
}
