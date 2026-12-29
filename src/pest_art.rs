//! The small ones who live in the cave's walls: a crab under a pebble, and a bat.

use crate::brood_art;
use crate::moth_art;
use crate::pen::{pal::*, *};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vermin {
    /// A crab with a shell like a mossy pebble. It runs at you, and lands on its back.
    Nipper,
    /// A bat, all mouth. It swoops, and is dizzy after.
    Flapper,
    /// A pill bug in a shell. It rolls up and at you, and lies there kicking if it misses.
    Roller,
    /// A mole's pupil in a pot of a helmet. It digs, comes up where you stood, and cannot see a
    /// thing in the light.
    Digger,
    /// A young toad. It jumps where you stood, and lands on its belly.
    Hopper,
    /// A young moth in pajamas. It swoops as a bat does, unless a lamp is lit.
    Moth,
    /// A dust bunny. In the dark it comes together again after every blow.
    Fluff,
}

impl Vermin {
    /// It keeps off the ground.
    pub fn flies(self) -> bool {
        matches!(self, Vermin::Flapper | Vermin::Moth)
    }

    /// It is another matter by lamplight.
    pub fn minds_light(self) -> bool {
        matches!(self, Vermin::Moth | Vermin::Fluff)
    }
}

/// What one of them is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Antic {
    /// Out of a hole in the wall, and down to the floor.
    Out,
    Roam,
    /// It draws itself in, and can be seen coming.
    Crouch,
    Dash,
    /// It missed: on its back, or dizzy.
    Flat,
    /// Knocked away for good.
    Off,
}

/// One of them, as it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Critter {
    pub kind: Vermin,
    pub act: Antic,
    /// How far through the act, 0 to 1.
    pub u: f32,
    /// How high off the ground.
    pub high: f32,
    /// The way it goes, or is about to.
    pub way: Vec2,
    /// Its walk in turns, and how far it goes in one.
    pub walked: f32,
    pub stride: Vec2,
    pub seed: u32,
}

const MOSS: Color = Color::hex(0xa3cf5f);
const MOSS_S: Color = Color::hex(0x6d9c40);
const MOSS_L: Color = Color::hex(0xd3ee9c);
const FUR: Color = Color::hex(0x9b78c9);
const FUR_S: Color = Color::hex(0x6f509f);
const WING: Color = Color::hex(0xd9a3c4);

pub fn critter(p: &mut Pen, o: &Critter) {
    let small = (1.0 - o.high / 260.0).clamp(0.4, 1.0);
    if o.act != Antic::Out || o.high < 40.0 {
        p.shadow(0.0, 0.0, 25.0 * small, 6.5 * small);
    }
    match o.kind {
        Vermin::Nipper => nipper(p, o),
        Vermin::Flapper => flapper(p, o),
        Vermin::Roller => roller(p, o),
        Vermin::Digger => crate::brood_art::digger(p, o),
        Vermin::Hopper => crate::brood_art::hopper(p, o),
        Vermin::Moth => crate::moth_art::young(p, o),
        Vermin::Fluff => crate::moth_art::fluff(p, o),
    }
}

pub(crate) fn crosses(p: &mut Pen, x: f32, y: f32, r: f32) {
    for d in [-1.0, 1.0] {
        p.path(&[vec2(x - r, y - r * d), vec2(x + r, y + r * d)], 2.6, INK);
    }
}

/// A claw at the end of an arm, open by `gape` from 0 to 1.
fn pincer(p: &mut Pen, at: Vec2, turn: f32, side: f32, gape: f32) {
    p.at(at.x, at.y, turn, side, 1.0, |p| {
        for (k, long) in [(1.0, 1.0), (-1.0, 0.8)] {
            p.at(0.0, 0.0, k * (0.1 + gape * 0.5), k, 1.0, |p| {
                let jaw = p.sh1(
                    MOSS,
                    2.0,
                    blob(
                        &[
                            (-1.0, 5.0),
                            (9.0, 2.0),
                            (11.0, -8.0),
                            (5.0, -19.0 * long),
                            (4.0, -9.0),
                            (-1.0, -3.0),
                        ],
                        0.15,
                    ),
                );
                p.shade(MOSS_S, &jaw, &ell(12.0, -2.0, 4.6, 11.0));
            });
        }
    });
}

fn nipper(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.37;
    let b = bounce(t * 0.9);
    let (step, _) = trig::sin_cos(o.walked * TAU);
    let runs = o.act == Antic::Roam;
    // how it holds itself: down, tall, lean, how high the claws are and how far they gape
    let [down, tall, lean, claw, gape] = match o.act {
        Antic::Out | Antic::Roam => [
            -step.abs() * 2.6,
            1.0 + b * 0.03,
            step * 0.07,
            5.0 + b * 2.0,
            0.25,
        ],
        Antic::Crouch => {
            let snap = (o.u * 5.0).fract();
            let [d, h, c] = keys(
                o.u,
                &[
                    (0.0, [0.0, 1.0, 5.0]),
                    (0.3, [6.0, 0.72, 26.0]),
                    (1.0, [7.0, 0.68, 30.0]),
                ],
            );
            [
                d,
                h,
                trig::sin(t * 44.0) * 0.05 * o.u,
                c,
                if snap < 0.5 { 1.0 } else { 0.0 },
            ]
        }
        Antic::Dash => [-4.0, 0.9, o.way.x * 0.34, 14.0, 1.0],
        Antic::Flat => [0.0, 1.0, 0.0, 0.0, 0.5],
        Antic::Off => [0.0, 1.0, 0.0, 10.0, 1.0],
    };
    let upset = matches!(o.act, Antic::Flat | Antic::Off);
    let turn = match o.act {
        // over on its back, rocking, and with a flip up again
        Antic::Flat => {
            let over = ease(o.u * 9.0) - ease((o.u - 0.86) / 0.14);
            PI * over + trig::sin(t * 9.0) * 0.12 * over
        }
        Antic::Off => o.u * 13.0 * if o.way.x < 0.0 { -1.0 } else { 1.0 },
        _ => 0.0,
    };
    let lift = if upset {
        20.0 * (1.0 - trig::cos(turn)) * 0.5
    } else {
        0.0
    };
    p.at(0.0, -o.high - 20.0 - lift * 0.1, turn, 1.0, 1.0, |p| {
        // about the middle of its shell: the ground is 20 under it
        for f in [-1.0, 1.0] {
            for (i, (hip, out)) in [(9.0, 13.0), (16.0, 26.0)].into_iter().enumerate() {
                // one foot forward and the one across from it
                let odd = (i == 0) == (f > 0.0);
                let q = (o.walked + if odd { 0.0 } else { 0.5 }).rem_euclid(1.0);
                let ahead = if q < 0.5 {
                    ease(q * 2.0) * 0.5 - 0.25
                } else {
                    0.25 - (q - 0.5)
                };
                let up = if q < 0.5 {
                    trig::sin(q * TAU) * 7.0
                } else {
                    0.0
                };
                let foot = if upset {
                    let kick = trig::sin(t * 17.0 + i as f32 * 1.9 + f);
                    vec2(f * (out + 2.0) + kick * 3.0, 24.0 + kick * 5.0)
                } else if runs || o.act == Antic::Dash {
                    vec2(
                        f * out + o.stride.x * ahead,
                        20.0 - i as f32 * 3.0 + o.stride.y * ahead - up,
                    )
                } else {
                    vec2(f * (out + 3.0), 20.0 - i as f32 * 3.0)
                };
                let hip = vec2(f * hip, 5.0 + down);
                let knee = vec2((hip.x + foot.x) * 0.5 + f * 5.0, hip.y.min(foot.y) - 1.0);
                let leg = spline(&spline(&[hip, knee, foot]));
                p.path(&leg, 7.4, INK);
                p.path(&leg, 3.8, MOSS_S);
            }
        }
        // the arms, from under the shell
        for f in [-1.0, 1.0] {
            let wave = if upset {
                trig::sin(t * 13.0 + f) * 5.0
            } else {
                0.0
            };
            let hand = vec2(f * (29.0 + claw * 0.12), 2.0 + down - claw + wave);
            let from = vec2(f * 17.0, 3.0 + down);
            let elbow = vec2(f * 28.0, 9.0 + down - claw * 0.3);
            let arm = spline(&spline(&[from, elbow, hand]));
            p.path(&arm, 8.4, INK);
            p.path(&arm, 4.6, MOSS_S);
            pincer(p, hand, f * (0.34 - claw * 0.012), f, gape);
        }
        p.at(0.0, 10.0 + down, lean, 2.0 - tall, tall, |p| {
            let shell = p.sh1(
                MOSS,
                2.5,
                blob(
                    &[
                        (-25.0, -4.0),
                        (-23.0, -19.0),
                        (-11.0, -31.0),
                        (5.0, -33.0),
                        (20.0, -23.0),
                        (25.0, -6.0),
                        (14.0, 3.0),
                        (-14.0, 3.0),
                    ],
                    0.16,
                ),
            );
            p.shade(MOSS_S, &shell, &ell_r(20.0, -5.0, 12.0, 26.0, 0.5));
            p.fill(MOSS_L, &ell_r(-13.0, -21.0, 5.4, 3.2, -0.7));
            for (x, y, r) in [(8.0, -27.0, 3.0), (16.0, -20.0, 2.0), (-3.0, -29.0, 1.8)] {
                p.fill(MOSS_S, &ell(x, y, r * 1.3, r));
            }
            if upset {
                // its belly, which nobody was to see
                let belly = p.sh1(CREAM, 1.8, ell(0.0, -6.0, 15.0, 9.0));
                p.shade(GLOVE_S, &belly, &ell(0.0, 1.0, 13.0, 5.0));
                p.line(&[(-9.0, -6.0), (0.0, -4.0), (9.0, -6.0)], 1.8, GLOVE_S);
            }
            // the face, out from under the brim
            let face = p.sh1(CREAM, 2.0, ell(0.0, -8.0, 15.6, 10.4));
            p.shade(GLOVE_S, &face, &ell(3.0, 1.0, 14.0, 5.0));
            for f in [-1.0, 1.0] {
                let x = f * 6.4;
                if upset {
                    crosses(p, x, -11.0, 3.2);
                    continue;
                }
                let wide = if o.act == Antic::Crouch { 1.2 } else { 1.0 };
                p.eye_ink(
                    x,
                    -11.0,
                    4.9 * wide,
                    6.2 * wide,
                    (o.way.x * 0.8, 0.3 + o.way.y * 0.5),
                    blink(t, o.seed + 3),
                    1.6,
                );
                // a cross brow
                p.path(
                    &[vec2(x + f * 6.0, -20.5), vec2(x - f * 4.0, -16.0)],
                    3.0,
                    INK,
                );
            }
            if upset {
                p.oh(0.0, -5.0, 7.0, 3.6);
            } else if matches!(o.act, Antic::Crouch | Antic::Dash) {
                let m = p.sh1(MOUTH, 1.5, ell(0.0, -2.4, 6.6, 3.2));
                p.shade(GLOVE, &m, &rr(-5.0, -6.0, 10.0, 3.2, 0.5));
            } else {
                p.line(&[(-5.0, -3.4), (0.0, -2.0), (5.0, -3.4)], 2.0, INK);
                p.sh1(GLOVE, 1.0, poly(&[(1.0, -2.6), (4.6, -3.0), (3.0, 1.4)]));
            }
        });
    });
}

const SHELL: Color = Color::hex(0xe08a4f);
const SHELL_S: Color = Color::hex(0xb05f33);
const SHELL_L: Color = Color::hex(0xf5b983);

fn roller(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.31;
    // it looks the way it walks
    let ahead = if o.act == Antic::Roam && o.stride.x.abs() > 5.0 {
        o.stride.x
    } else {
        o.way.x
    };
    let side = if ahead < 0.0 { -1.0 } else { 1.0 };
    // rolled up from 0 to 1
    let ball = match o.act {
        Antic::Crouch => ease(o.u * 2.4),
        Antic::Dash | Antic::Off => 1.0,
        _ => 0.0,
    };
    if ball > 0.6 {
        let turn = match o.act {
            // it winds itself up on the spot
            Antic::Crouch => (o.u - 0.25).max(0.0) * 9.0 * side,
            Antic::Dash => o.u * 15.0 * side,
            _ => o.u * 13.0 * side,
        };
        let shake = if o.act == Antic::Crouch {
            trig::sin(t * 48.0) * 1.8 * o.u
        } else {
            0.0
        };
        if o.act == Antic::Dash {
            for (i, y) in [-34.0, -22.0, -10.0].into_iter().enumerate() {
                let x = -side * (32.0 + i as f32 * 5.0);
                p.path(&[vec2(x, y), vec2(x - side * 20.0, y)], 2.6, GLOVE);
            }
        }
        p.at(shake, -o.high - 22.0, turn, 1.0, 1.0, |p| {
            let out = p.sh1(SHELL, 2.6, ell(0.0, 0.0, 23.5, 22.5));
            p.shade(SHELL_S, &out, &ell_r(11.0, 11.0, 24.0, 9.0, -0.8));
            // its plates, all from one side of it
            for i in 0..5 {
                let a = i as f32 * 0.62 + 0.3;
                let from = vec2(-9.0, 8.0);
                let to = Vec2::from_angle(a - PI * 0.62) * 22.0;
                let mid = (from + to) * 0.5 + Vec2::from_angle(a + 0.4) * 5.0;
                p.path(&spline(&[from, mid, to]), 2.4, INK);
            }
            p.sh1(CREAM, 1.8, ell(-9.0, 8.0, 5.0, 4.4));
            p.fill(SHELL_L, &ell_r(-10.0, -13.0, 5.0, 2.8, -0.7));
        });
        return;
    }
    let upset = o.act == Antic::Flat;
    let (step, _) = trig::sin_cos(o.walked * TAU);
    let turn = if upset {
        let over = ease(o.u * 9.0) - ease((o.u - 0.86) / 0.14);
        PI * over + trig::sin(t * 7.0) * 0.2 * over
    } else {
        0.0
    };
    let squat = ball * 6.0;
    p.at(0.0, -o.high - 17.0, turn * side, side, 1.0, |p| {
        // about the middle of its shell, facing right: the ground is 17 under it
        for i in 0..4 {
            let q = (o.walked * 1.3 + i as f32 * 0.31).rem_euclid(1.0);
            let hip = -14.0 + i as f32 * 9.0;
            let foot = if upset {
                let kick = trig::sin(t * 16.0 + i as f32 * 1.7);
                vec2(hip + kick * 5.0, 19.0 + kick * 3.0)
            } else if o.act == Antic::Roam {
                let ahead = if q < 0.5 {
                    ease(q * 2.0) - 0.5
                } else {
                    0.5 - (q - 0.5) * 2.0
                };
                let up = if q < 0.5 {
                    trig::sin(q * TAU) * 5.0
                } else {
                    0.0
                };
                vec2(hip + ahead * o.stride.x.abs().min(11.0), 17.0 - up)
            } else {
                vec2(hip, 17.0)
            };
            let leg = [vec2(hip, 3.0), foot];
            p.path(&leg, 6.4, INK);
            p.path(&leg, 3.0, CREAM);
            p.sh1(BROWN, 1.3, ell(foot.x + 1.4, foot.y - 1.6, 4.2, 2.8));
        }
        // the head, out from under the front
        let nod = if upset { 3.0 } else { step * 1.4 };
        let head = p.sh1(CREAM, 2.2, ell(25.0 - squat, 1.0 + nod, 13.0, 11.4));
        p.shade(GLOVE_S, &head, &ell(28.0 - squat, 11.0 + nod, 13.0, 5.4));
        for f in [-1.0, 1.0] {
            let x = 26.0 - squat + f * 4.4;
            let feeler = [
                vec2(x, -8.0 + nod),
                vec2(x + 3.0 + f, -16.0 + nod),
                vec2(
                    x + 8.0 + f * 2.0,
                    -17.0 + nod + trig::sin(t * 6.0 + f) * 2.0,
                ),
            ];
            p.path(&spline(&feeler), 2.2, INK);
            p.fill(INK, &ell(feeler[2].x, feeler[2].y, 2.0, 2.0));
        }
        if upset {
            crosses(p, 23.0, -1.0 + nod, 2.6);
            crosses(p, 32.0, -1.0 + nod, 2.6);
        } else {
            for x in [22.6, 31.4] {
                p.eye_ink(
                    x - squat,
                    nod - 1.0,
                    4.2,
                    5.6,
                    (0.7, 0.2 + o.way.y * 0.4),
                    blink(t, o.seed + 5),
                    1.4,
                );
            }
            p.path(
                &[
                    vec2(16.0 - squat, -10.0 + nod),
                    vec2(25.0 - squat, -6.6 + nod),
                ],
                2.6,
                INK,
            );
            p.path(
                &[
                    vec2(37.0 - squat, -10.0 + nod),
                    vec2(29.0 - squat, -6.6 + nod),
                ],
                2.6,
                INK,
            );
            p.smile(27.0 - squat, 8.6 + nod, 4.6, -1.0);
        }
        let shell = p.sh1(
            SHELL,
            2.6,
            blob(
                &[
                    (-27.0, 7.0),
                    (-25.0, -8.0),
                    (-13.0, -21.0),
                    (3.0, -23.0),
                    (15.0, -14.0),
                    (18.0, -1.0),
                    (14.0, 7.0),
                    (-10.0, 9.0),
                ],
                0.15,
            ),
        );
        p.shade(SHELL_S, &shell, &ell_r(-8.0, 9.0, 24.0, 8.0, 0.05));
        for (i, x) in [-17.0, -7.0, 3.0, 11.0].into_iter().enumerate() {
            let h = [15.0, 21.0, 22.0, 17.0][i];
            p.path(
                &spline(&[
                    vec2(x - 1.0, -h),
                    vec2(x + 4.0, -h * 0.4),
                    vec2(x + 1.0, 7.4),
                ]),
                2.2,
                INK,
            );
        }
        p.fill(SHELL_L, &ell_r(-11.0, -15.0, 4.6, 2.4, -0.7));
    });
}

fn flapper(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.29;
    let dizzy = o.act == Antic::Flat;
    // -1 with its wings down to 1 with them up
    let flap = match o.act {
        Antic::Dash => 0.75 - trig::sin(o.u * PI) * 0.35,
        Antic::Crouch => trig::sin(t * 40.0) * 0.35 + 0.6,
        Antic::Off => trig::sin(t * 30.0) * 0.3 - 0.4,
        Antic::Flat => trig::sin(t * 13.0) * 0.8,
        _ => trig::sin(t * 21.0),
    };
    let turn = match o.act {
        Antic::Dash => o.way.x * 0.5,
        Antic::Off => o.u * 11.0 * if o.way.x < 0.0 { -1.0 } else { 1.0 },
        Antic::Flat => trig::sin(t * 5.0) * 0.3,
        _ => o.way.x * 0.12 + trig::sin(t * 3.0) * 0.06,
    };
    let bob = if o.act == Antic::Dash {
        0.0
    } else {
        -flap * 4.0
    };
    p.at(0.0, -o.high - 18.0 - bob, turn, 1.0, 1.0, |p| {
        for f in [-1.0, 1.0] {
            p.at(f * 11.0, -4.0, 0.0, f, 1.0, |p| {
                let y = -flap * 21.0;
                let wing = p.sh1(
                    FUR_S,
                    2.4,
                    blob(
                        &[
                            (-3.0, -5.0),
                            (13.0, y * 0.75 - 9.0),
                            (33.0, y - 6.0),
                            (39.0, y + 7.0),
                            (29.0, y * 0.7 + 7.0),
                            (22.0, y * 0.55 + 14.0),
                            (14.0, y * 0.35 + 9.0),
                            (5.0, 11.0),
                            (-3.0, 7.0),
                        ],
                        0.12,
                    ),
                );
                p.shade(
                    WING,
                    &wing,
                    &ell_r(17.0, y * 0.45 + 4.0, 17.0, 5.8, -flap * 0.55),
                );
            });
        }
        // tall ears
        for f in [-1.0, 1.0] {
            let ear = p.sh1(
                FUR,
                2.2,
                blob(
                    &[
                        (f * 3.0, -11.0),
                        (f * 8.0, -29.0),
                        (f * 14.0, -26.0),
                        (f * 14.0, -8.0),
                    ],
                    0.12,
                ),
            );
            p.shade(WING, &ear, &ell_r(f * 9.6, -18.0, 2.8, 7.0, f * 0.2));
        }
        for f in [-1.0, 1.0] {
            p.sh1(GLOVE, 1.5, ell(f * 5.0, 15.5, 3.6, 2.6));
        }
        let body = p.sh1(FUR, 2.5, ell(0.0, 0.0, 16.5, 15.5));
        p.shade(FUR_S, &body, &ell_r(9.0, 9.0, 16.0, 7.0, -0.5));
        for f in [-1.0, 1.0] {
            let x = f * 6.2;
            if dizzy || o.act == Antic::Off {
                crosses(p, x, -4.0, 3.2);
                continue;
            }
            p.eye_ink(
                x,
                -4.0,
                5.2,
                6.0,
                (o.way.x * 0.8, 0.5),
                blink(t, o.seed + 7),
                1.6,
            );
            p.path(
                &[vec2(x + f * 6.0, -13.0), vec2(x - f * 4.0, -9.0)],
                3.0,
                INK,
            );
        }
        let gape = match o.act {
            Antic::Dash => 1.0,
            Antic::Crouch => 0.6,
            _ => 0.0,
        };
        if gape > 0.0 {
            let m = p.sh1(MOUTH, 1.6, ell(0.0, 6.6, 8.6, 3.0 + gape * 3.4));
            p.shade(TONGUE, &m, &ell(0.0, 11.0, 5.4, 3.0));
            for x in [-4.6, 4.6] {
                p.fill(GLOVE, &poly(&[(x - 2.4, 2.4), (x + 2.4, 2.4), (x, 8.4)]));
            }
        } else if dizzy || o.act == Antic::Off {
            p.line(
                &[(-6.0, 6.0), (-2.0, 4.4), (2.0, 7.0), (6.0, 5.0)],
                2.0,
                INK,
            );
        } else {
            p.line(&[(-6.4, 4.4), (0.0, 7.2), (6.4, 4.4)], 2.0, INK);
            for x in [-3.8, 3.8] {
                p.sh1(
                    GLOVE,
                    1.0,
                    poly(&[(x - 1.8, 5.6), (x + 1.8, 5.6), (x, 10.4)]),
                );
            }
        }
    });
    if dizzy {
        for i in 0..3 {
            let a = t * 6.0 + i as f32 * TAU / 3.0;
            let (s, c) = trig::sin_cos(a);
            let q = vec2(c * 20.0, -o.high - 46.0 + s * 5.0);
            let star: Vec<Vec2> = (0..10)
                .map(|j| {
                    q + Vec2::from_angle(j as f32 * PI / 5.0 + a)
                        * if j % 2 == 0 { 5.4 } else { 2.4 }
                })
                .collect();
            p.sh1(GOLD_L, 1.5, star);
        }
    }
}

/// Its face alone, for the count of those still about; one that is gone is a pale round.
pub fn face(p: &mut Pen, kind: Vermin, gone: bool) {
    let (color, shade) = match kind {
        _ if gone => (GLOVE_S, GLOVE_S),
        Vermin::Nipper => (MOSS, MOSS_S),
        Vermin::Flapper => (FUR, FUR_S),
        Vermin::Roller => (SHELL, SHELL_S),
        Vermin::Digger => (brood_art::MOLE, brood_art::MOLE_S),
        Vermin::Hopper => (brood_art::TOAD, brood_art::TOAD_S),
        Vermin::Moth => (moth_art::FUZZ, moth_art::FUZZ_S),
        Vermin::Fluff => (moth_art::DUST, moth_art::DUST_S),
    };
    if kind == Vermin::Flapper {
        for f in [-1.0, 1.0] {
            p.sh1(
                color,
                1.8,
                blob(&[(f * 2.0, -8.0), (f * 7.0, -19.0), (f * 11.0, -5.0)], 0.1),
            );
        }
    }
    let head = p.sh1(color, 2.0, ell(0.0, 0.0, 12.5, 11.0));
    p.shade(shade, &head, &ell_r(7.0, 7.0, 11.0, 5.0, -0.5));
    for x in [-4.4, 4.4] {
        if gone {
            crosses(p, x, 0.0, 2.2);
        } else {
            p.eye_ink(x, 0.0, 3.6, 4.4, (0.0, 0.3), 1.0, 1.3);
        }
    }
}
