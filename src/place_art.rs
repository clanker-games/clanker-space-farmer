//! What stands on the planet: the rocket, curled trees, swirled rocks, star flowers.

use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::PI;

/// The rocket you came in, now the barn. `gulp` 1 to 0 as it swallows a load, `fire` when it
/// lifts off, `ready` once it is full.
pub fn rocket(p: &mut Pen, gulp: f32, fire: bool, ready: bool) {
    let t = p.t;
    let q = bounce(t * 0.5) * 0.006
        + gulp * 0.04
        + if ready && !fire {
            bounce(t).max(0.0) * 0.015
        } else {
            0.0
        };
    if fire {
        let s = 1.0 + trig::sin(t * 50.0) * 0.12;
        p.sh1(
            FLAME,
            3.0,
            blob(
                &[
                    (-26.0, -10.0),
                    (0.0, -16.0),
                    (26.0, -10.0),
                    (18.0, 40.0 * s),
                    (0.0, 96.0 * s),
                    (-18.0, 40.0 * s),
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
                    (0.0, 52.0 * s),
                    (-8.0, 24.0 * s),
                ],
                0.17,
            ),
        );
    } else {
        p.shadow(6.0, 0.0, 84.0, 16.0);
    }
    p.at(0.0, 0.0, 0.0, 1.0 + q, 1.0 - q, |p| {
        for f in [-1.0, 1.0] {
            let fin = p.sh1(
                RED,
                3.0,
                blob(
                    &[
                        (f * 40.0, -92.0),
                        (f * 66.0, -66.0),
                        (f * 80.0, -22.0),
                        (f * 82.0, 0.0),
                        (f * 60.0, -4.0),
                        (f * 38.0, -22.0),
                    ],
                    0.14,
                ),
            );
            p.shade(RED_S, &fin, &ell(f * 70.0, -4.0, 40.0, 22.0));
        }
        p.line(&[(62.0, -96.0), (40.0, -100.0)], 14.0, INK);
        p.line(&[(62.0, -96.0), (40.0, -100.0)], 8.0, STEEL);
        let hull = p.sh1(
            CREAM,
            3.0,
            blob(
                &[
                    (-34.0, -8.0),
                    (-50.0, -60.0),
                    (-46.0, -120.0),
                    (-24.0, -164.0),
                    (0.0, -178.0),
                    (24.0, -164.0),
                    (46.0, -120.0),
                    (50.0, -60.0),
                    (34.0, -8.0),
                    (0.0, -4.0),
                ],
                0.15,
            ),
        );
        p.shade(GLOVE_S, &hull, &rr(30.0, -142.0, 40.0, 140.0, 0.0));
        p.shade(RED, &hull, &rr(-60.0, -200.0, 120.0, 58.0, 0.0));
        p.shade(TEAL, &hull, &rr(-60.0, -36.0, 120.0, 13.0, 0.0));
        p.line(&[(-41.0, -142.0), (0.0, -138.0), (41.0, -142.0)], 3.0, INK);
        p.line(&[(-44.0, -36.0), (0.0, -33.0), (44.0, -36.0)], 2.6, INK);
        p.line(&[(-40.0, -23.0), (0.0, -20.0), (40.0, -23.0)], 2.6, INK);
        p.line(&[(0.0, -178.0), (0.0, -192.0)], 4.0, INK);
        p.sh1(GOLD, 2.4, ell(0.0, -196.0, 5.6, 5.6));
        p.sh1(GOLD, 2.6, ell(0.0, -106.0, 18.0, 18.0));
        let glass = p.sh1(NIGHT, 2.0, ell(0.0, -106.0, 12.4, 12.4));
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
        p.fill(CREAM, &ell(-2.0, -98.0, 1.0, 1.0));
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
            p.fill(INK, &ell(x, y, 2.0, 2.0));
        }
        p.sh1(
            GOLD,
            2.6,
            poly(&[
                (50.0, -122.0),
                (86.0, -122.0),
                (76.0, -98.0),
                (76.0, -86.0),
                (60.0, -86.0),
                (60.0, -98.0),
            ]),
        );
        p.line(&[(49.0, -122.0), (87.0, -122.0)], 6.0, INK);
    });
}

pub fn curl_tree(p: &mut Pen, seed: u32) {
    let t = p.t;
    let f = seed as f32;
    let (color, light) = if seed % 3 == 1 {
        (Color::hex(0xd9674e), Color::hex(0xf0a08a))
    } else {
        (TEAL, TEAL_L)
    };
    p.shadow(2.0, 0.0, 20.0, 6.0);
    let w = trig::sin(t * 1.6 + f) * 2.5 + bounce(t) * 0.6;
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

pub fn star_flower(p: &mut Pen, seed: u32) {
    let sway = trig::sin(p.t + seed as f32);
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
