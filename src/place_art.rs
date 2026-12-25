//! What stands on the planet: the rocket, curled trees, swirled rocks, star flowers.

use crate::crop_art::{BERRY, Crop, RUST};
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::PI;

/// How the rocket stands.
#[derive(Clone, Copy)]
pub struct Rocket {
    /// 1 to 0 as it swallows a load.
    pub gulp: f32,
    /// It is on its way.
    pub fire: bool,
    /// How long the flame is, 0 to 1.
    pub burn: f32,
    /// It is full.
    pub ready: bool,
    /// Stretched or squashed, from its feet.
    pub tall: f32,
    /// What looks out of its window.
    pub aboard: Option<Crop>,
}

impl Rocket {
    pub const STILL: Rocket = Rocket {
        gulp: 0.0,
        fire: false,
        burn: 0.0,
        ready: false,
        tall: 1.0,
        aboard: None,
    };
}

/// The rocket you came in, now the barn.
pub fn rocket(p: &mut Pen, o: &Rocket) {
    let t = p.t;
    let down = 1.0 - o.gulp;
    // a mouthful bulges its way down the hull, and it settles with a burp
    let swallows = o.gulp > 0.0;
    let low = -150.0 + ease(down * 1.35) * 130.0;
    let swell = if swallows {
        (1.0 - ease(down * 1.5 - 0.5)) * 0.32
    } else {
        0.0
    };
    let burp = if swallows {
        wobble((down - 0.55) / 0.45, 1.5) * 0.05 + wobble(down / 0.3, 1.0) * 0.04
    } else {
        0.0
    };
    let hum = bounce(t * 0.5) * 0.008
        + if o.ready && !o.fire {
            bounce(t).max(0.0) * 0.02
        } else {
            0.0
        };
    let tall = o.tall - hum + burp;
    if !o.fire || o.burn < 0.3 {
        p.shadow(6.0, 0.0, 84.0, 16.0);
    }
    if o.burn > 0.0 {
        // the flame licks: each of its three tongues on its own time
        let s = o.burn * (1.0 + trig::sin(t * 50.0) * 0.12 + (o.tall - 1.0) * 1.5);
        let lick = trig::sin(t * 31.0) * 5.0;
        p.sh1(
            FLAME,
            3.0,
            blob(
                &[
                    (-26.0, -10.0),
                    (0.0, -16.0),
                    (26.0, -10.0),
                    (21.0 + lick * 0.4, 40.0 * s),
                    (lick, 96.0 * s),
                    (-21.0 + lick * 0.4, 40.0 * s),
                ],
                0.17,
            ),
        );
        p.fill(
            FLAME_L,
            &blob(
                &[
                    (-13.0, -8.0),
                    (13.0, -8.0),
                    (8.0, 24.0 * s),
                    (lick * 0.6, 54.0 * s),
                    (-8.0, 24.0 * s),
                ],
                0.17,
            ),
        );
    }
    p.at(0.0, 0.0, 0.0, 1.0 + (1.0 - tall) * 0.7, tall, |p| {
        // how wide it is where the mouthful is
        let at = |y: f32| 1.0 + swell * (1.0 - ((y - low) / 58.0) * ((y - low) / 58.0)).max(0.0);
        for f in [-1.0, 1.0] {
            // the fins splay as it squashes
            let out = f * (1.0 - o.tall) * 26.0;
            let fin = p.sh1(
                RED,
                3.0,
                blob(
                    &[
                        (f * 40.0, -92.0),
                        (f * 66.0, -66.0),
                        (f * 80.0 + out, -22.0),
                        (f * 82.0 + out, 0.0),
                        (f * 60.0 + out, -4.0),
                        (f * 38.0, -22.0),
                    ],
                    0.14,
                ),
            );
            p.shade(RED_S, &fin, &ell(f * 70.0, -4.0, 40.0, 22.0));
        }
        p.line(&[(62.0, -96.0), (40.0, -100.0)], 14.0, INK);
        p.line(&[(62.0, -96.0), (40.0, -100.0)], 8.0, STEEL);
        let sides = [(34.0, -8.0), (50.0, -60.0), (46.0, -120.0), (24.0, -164.0)];
        let mut hull: Vec<(f32, f32)> = sides.iter().map(|&(x, y)| (-x * at(y), y)).collect();
        hull.push((0.0, -178.0));
        hull.extend(sides.iter().rev().map(|&(x, y)| (x * at(y), y)));
        hull.push((0.0, -4.0));
        let hull = p.sh1(CREAM, 3.0, blob(&hull, 0.15));
        p.shade(GLOVE_S, &hull, &rr(30.0, -142.0, 40.0, 140.0, 0.0));
        p.shade(RED, &hull, &rr(-60.0, -200.0, 120.0, 58.0, 0.0));
        p.shade(TEAL, &hull, &rr(-66.0, -36.0, 132.0, 13.0, 0.0));
        for (x, y, bow) in [(41.0, -142.0, 4.0), (44.0, -36.0, 3.0), (40.0, -23.0, 3.0)] {
            let x = x * at(y);
            p.line(&[(-x, y), (0.0, y + bow), (x, y)], 2.8, INK);
        }
        // the ball on its nose is on a spring
        let nod = trig::sin(t * 5.0) * if o.fire { 3.0 } else { 0.6 } + burp * 120.0;
        p.line(
            &[(0.0, -178.0), (nod * 0.4, -186.0), (nod, -192.0)],
            4.0,
            INK,
        );
        p.sh1(GOLD, 2.4, ell(nod, -196.0, 5.6, 5.6));
        let k = at(-106.0);
        p.sh1(GOLD, 2.6, ell(0.0, -106.0, 18.0 * k, 18.0 * k));
        let glass = p.sh1(NIGHT, 2.0, ell(0.0, -106.0, 12.4, 12.4));
        // something aboard looks out now and then, and always as a load goes down
        let turn = t * 0.3;
        let peek = if swallows || o.fire {
            1.0
        } else {
            pop((turn.fract() - 0.3) * 6.0) * ease((0.85 - turn.fract()) * 12.0)
        };
        match o.aboard {
            Some(crop) if peek > 0.1 => {
                let (skin, leaf) = if crop == Crop::Melon {
                    (GOLD_L, RUST)
                } else {
                    (BERRY, LEAF)
                };
                let y = -96.0 + (1.0 - peek) * 14.0 - bounce(t) * peek;
                p.shade(leaf, &glass, &ell(0.0, y - 10.0, 2.4, 5.0));
                p.shade(skin, &glass, &ell(0.0, y, 10.0, 8.6));
                if peek > 0.8 {
                    p.eye_ink(
                        -3.6,
                        y - 3.4,
                        2.7,
                        3.6,
                        (trig::sin(turn * 5.0) * 0.8, 0.1),
                        blink(t, 3),
                        1.0,
                    );
                    p.eye_ink(
                        3.6,
                        y - 3.4,
                        2.7,
                        3.6,
                        (trig::sin(turn * 5.0) * 0.8, 0.1),
                        blink(t, 3),
                        1.0,
                    );
                }
            }
            _ => {
                p.shade(
                    NIGHT_2,
                    &glass,
                    &poly(&[
                        (-14.0, -110.0),
                        (-4.0, -122.0),
                        (4.0, -122.0),
                        (-14.0, -98.0),
                    ]),
                );
                p.fill(CREAM, &ell(4.0, -103.0, 1.4, 1.4));
            }
        }
        let mut door = vec![vec2(-17.0, -5.0)];
        for i in 0..=8 {
            let (s, c) = trig::sin_cos(PI + i as f32 / 8.0 * PI);
            door.push(vec2(c * 17.0, -48.0 + s * 15.0));
        }
        door.push(vec2(17.0, -5.0));
        p.sh1(BROWN, 2.6, door);
        p.line(&[(0.0, -61.0), (0.0, -6.0)], 1.8, INK);
        p.fill(GOLD, &ell(-4.5, -32.0, 2.4, 2.4));
        for (x, y) in [
            (-34.0, -80.0),
            (34.0, -80.0),
            (-36.0, -118.0),
            (36.0, -118.0),
        ] {
            p.fill(INK, &ell(x * at(y), y, 2.0, 2.0));
        }
        // the hopper opens its mouth for a load
        let gape = if swallows {
            (1.0 - down * 3.0).max(0.0) * 7.0
        } else {
            0.0
        };
        p.sh1(
            GOLD,
            2.6,
            poly(&[
                (50.0 - gape, -122.0 - gape),
                (86.0 + gape, -122.0 - gape),
                (76.0, -98.0),
                (76.0, -86.0),
                (60.0, -86.0),
                (60.0, -98.0),
            ]),
        );
        p.line(
            &[(49.0 - gape, -122.0 - gape), (87.0 + gape, -122.0 - gape)],
            6.0,
            INK,
        );
    });
}

/// The clouds a rocket stands in: `u` from 0, the first puff, to 1, blown away. They roll out
/// along the ground to both sides.
pub fn billows(p: &mut Pen, u: f32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let ball = |i: u32| {
        let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        let k = (i / 2) as f32 / 4.0;
        let out = ease(u * 1.8 - k * 0.25);
        let x = side * (20.0 + out * (52.0 + k * 120.0));
        let r = (13.0 + 19.0 * out * (1.2 - k * 0.6)) * (1.0 - ease(u * 2.4 - 1.4));
        (x, -r * 0.5 - trig::sin(p_wave(u, i)) * 5.0, r)
    };
    // every rim first, so the clouds run together
    for i in 0..10 {
        let (x, y, r) = ball(i);
        if r > 1.0 {
            p.fill(INK, &ell(x, y, r + 2.6, r * 0.86 + 2.6));
        }
    }
    for i in 0..10 {
        let (x, y, r) = ball(i);
        if r > 1.0 {
            p.fill(CREAM, &ell(x, y, r, r * 0.86));
            p.fill(GLOVE_S, &ell(x + r * 0.2, y + r * 0.44, r * 0.6, r * 0.28));
        }
    }
}

fn p_wave(u: f32, i: u32) -> f32 {
    u * 40.0 + i as f32 * 1.7
}

pub fn curl_tree(p: &mut Pen, seed: u32, wind: f32) {
    let t = p.t;
    let f = seed as f32;
    let (color, light) = if seed % 3 == 1 {
        (Color::hex(0xd9674e), Color::hex(0xf0a08a))
    } else {
        (TEAL, TEAL_L)
    };
    p.shadow(2.0, 0.0, 20.0, 6.0);
    let w = trig::sin(t * 1.6 + f) * 2.0 + bounce(t) * 0.6 + wind * 9.0;
    let h = 58.0 + (seed * 7 % 16) as f32;
    let mut points = vec![(0.0, 0.0), (-4.0, -h * 0.4), (w * 0.5, -h * 0.8)];
    let (x, y) = (w + 11.0, -h - 4.0);
    for i in 0..14 {
        let (s, c) = trig::sin_cos(PI + i as f32 * 0.62);
        let r = 19.0 - i as f32 * 1.26;
        points.push((x + c * r + w * 0.3, y + s * r));
    }
    let v: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
    let v = spline(&v);
    p.path(&v, 17.0, INK);
    p.path(&v, 11.6, color);
    let lit: Vec<Vec2> = v.iter().step_by(2).map(|&q| q - vec2(2.0, 2.0)).collect();
    p.path(&lit, 2.4, light);
    for (x, y, f) in [(-3.0, -h * 0.34, -1.0), (0.0, -h * 0.52, 1.0)] {
        p.at(x, y, f * 0.9 + w * 0.02, 1.0, 1.0, |p| {
            p.sh1(
                GOLD,
                1.8,
                blob(&[(0.0, 1.0), (-5.0, -9.0), (0.0, -19.0), (5.0, -9.0)], 0.2),
            );
        });
    }
    p.sh1(
        BROWN,
        2.0,
        blob(
            &[
                (-9.0, 0.0),
                (-6.0, -9.0),
                (6.0, -9.0),
                (9.0, 0.0),
                (0.0, 3.0),
            ],
            0.15,
        ),
    );
}

pub fn rock(p: &mut Pen, seed: u32, s: f32) {
    p.shadow(6.0 * s, 0.0, 40.0 * s, 9.0 * s);
    p.at(0.0, 0.0, 0.0, if seed % 2 == 1 { -s } else { s }, s, |p| {
        let out = p.sh1(
            ROCK,
            2.6 / s,
            blob(
                &[
                    (-40.0, 0.0),
                    (-36.0, -26.0),
                    (-16.0, -44.0),
                    (4.0, -38.0),
                    (16.0, -52.0),
                    (34.0, -34.0),
                    (40.0, -4.0),
                    (20.0, 4.0),
                    (-16.0, 5.0),
                ],
                0.17,
            ),
        );
        p.shade(ROCK_S, &out, &ell_r(26.0, -2.0, 34.0, 20.0, -0.2));
        p.fill(Color::hex(0xa9c1cc), &ell_r(-22.0, -34.0, 9.0, 4.0, -0.6));
        for (x, y, r, d) in [(-14.0, -17.0, 11.0, 1.0), (15.0, -26.0, 9.0, -1.0)] {
            let curl: Vec<Vec2> = (0..12)
                .map(|i| {
                    let (s, c) = trig::sin_cos(2.4 + i as f32 * 0.55 * d);
                    let q = r * (1.0 - i as f32 / 14.0);
                    vec2(x + c * q, y + s * q)
                })
                .collect();
            p.path(&curl, 2.3, INK);
        }
    });
}

pub fn star_flower(p: &mut Pen, seed: u32, wind: f32) {
    let sway = trig::sin(p.t + seed as f32) + wind * 5.0;
    p.line(&[(0.0, 0.0), (sway, -12.0)], 2.6, INK);
    p.at(sway, -14.0, sway * 0.2, 1.0, 1.0, |p| {
        let star: Vec<Vec2> = (0..10)
            .map(|i| {
                let (s, c) = trig::sin_cos(i as f32 * PI / 5.0 - PI / 2.0);
                let r = if i % 2 == 1 { 3.0 } else { 7.0 };
                vec2(c * r, s * r)
            })
            .collect();
        p.sh1(
            if seed % 2 == 1 {
                CREAM
            } else {
                Color::hex(0xef9a80)
            },
            1.5,
            star,
        );
        p.fill(GOLD, &ell(0.0, 0.0, 2.0, 2.0));
    });
}
