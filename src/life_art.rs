//! What the days bring, drawn: the small finds, the supper table, the place kept for you, and a
//! letter.

use crate::crop_art::picked;
use crate::life::{Find, Thing};
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// A find, about the middle of its foot, some thirty pixels high.
pub fn find(p: &mut Pen, what: Find) {
    match what {
        Find::Crumb => {
            // a corner of a star
            let bit = p.sh1(
                GOLD_L,
                2.0,
                poly(&[
                    (0.0, -27.0),
                    (4.0, -16.0),
                    (13.0, -14.0),
                    (6.0, -8.0),
                    (9.0, 0.0),
                    (-3.0, -3.0),
                    (-11.0, 0.0),
                    (-6.0, -12.0),
                ]),
            );
            p.shade(GOLD, &bit, &ell(5.0, -1.0, 12.0, 7.0));
            p.fill(FLAME_L, &ell(-1.0, -13.0, 2.6, 2.6));
        }
        Find::Button => {
            let disc = p.sh1(RED, 2.0, ell(0.0, -12.0, 12.0, 12.0));
            p.shade(RED_S, &disc, &ell(4.0, -5.0, 11.0, 7.0));
            p.fill(RED_L, &ell(0.0, -12.0, 7.6, 7.6));
            p.fill(RED, &ell(0.6, -11.4, 6.8, 6.8));
            for (x, y) in [(-2.6, -14.4), (2.6, -14.4), (-2.6, -9.6), (2.6, -9.6)] {
                p.fill(INK, &ell(x, y, 1.6, 1.6));
            }
        }
        Find::Shell => {
            let fan = p.sh1(
                BLUE_PALE,
                2.0,
                blob(
                    &[
                        (0.0, 0.0),
                        (-11.0, -9.0),
                        (-13.0, -19.0),
                        (-6.0, -26.0),
                        (6.0, -26.0),
                        (13.0, -19.0),
                        (11.0, -9.0),
                    ],
                    0.15,
                ),
            );
            for x in [-8.0, -3.0, 3.0, 8.0] {
                p.path(&[vec2(x * 0.2, -3.0), vec2(x, -22.0)], 1.5, BLUE);
            }
            p.shade(BLUE, &fan, &ell(0.0, 1.0, 9.0, 5.0));
        }
        Find::Feather => {
            p.at(0.0, 0.0, 0.42, 1.0, 1.0, |p| {
                let vane = p.sh1(
                    TEAL_L,
                    1.9,
                    blob(
                        &[
                            (0.0, -5.0),
                            (-6.0, -14.0),
                            (-5.0, -25.0),
                            (1.0, -33.0),
                            (6.0, -23.0),
                            (5.0, -12.0),
                        ],
                        0.16,
                    ),
                );
                p.shade(TEAL, &vane, &ell_r(5.0, -17.0, 3.6, 16.0, 0.05));
                p.line(&[(0.0, 0.0), (0.4, -14.0), (1.0, -29.0)], 1.7, INK);
            });
        }
        Find::Sock => {
            let sock = p.sh1(
                CREAM,
                2.0,
                blob(
                    &[
                        (-8.0, -28.0),
                        (3.0, -28.0),
                        (4.0, -13.0),
                        (13.0, -7.0),
                        (12.0, 0.0),
                        (0.0, 0.0),
                        (-7.0, -5.0),
                    ],
                    0.13,
                ),
            );
            for y in [-24.0, -16.0] {
                p.shade(RED, &sock, &rr(-14.0, y, 28.0, 4.4, 0.0));
            }
            p.shade(RED, &sock, &ell(12.0, -2.0, 6.0, 6.0));
        }
        Find::Stone => {
            let stone = p.sh1(
                ROCK,
                2.0,
                blob(
                    &[
                        (-13.0, -4.0),
                        (-10.0, -15.0),
                        (1.0, -20.0),
                        (12.0, -13.0),
                        (13.0, -3.0),
                        (0.0, 1.0),
                    ],
                    0.16,
                ),
            );
            p.shade(ROCK_S, &stone, &ell(4.0, 0.0, 14.0, 5.6));
            p.line(&[(-8.0, -9.0), (-5.0, -14.0), (1.0, -16.4)], 2.2, GLOVE);
        }
        Find::Ticket => {
            p.at(0.0, -10.0, -0.22, 1.0, 1.0, |p| {
                p.sh1(GOLD_L, 1.9, rr(-16.0, -8.0, 32.0, 16.0, 5.0));
                p.path(&[vec2(6.0, -7.0), vec2(6.0, 7.0)], 1.5, GOLD_S);
                for y in [-3.0, 1.6] {
                    p.path(&[vec2(-12.0, y), vec2(2.0, y)], 1.9, BROWN);
                }
                p.fill(RED, &ell(11.0, 0.0, 2.8, 2.8));
            });
        }
        Find::Spring => {
            let coil: Vec<Vec2> = (0..=36)
                .map(|i| {
                    let u = i as f32 / 36.0;
                    let (s, c) = trig::sin_cos(u * TAU * 4.0);
                    vec2(c * 8.0, -3.0 - u * 21.0 + s * 2.4)
                })
                .collect();
            p.path(&coil, 5.6, INK);
            p.path(&coil, 2.4, STEEL);
        }
    }
}

const BLUE_PALE: Color = Color::hex(0xc4e2f0);

/// Whatever can be given, small, about the middle of its foot.
pub fn thing(p: &mut Pen, what: Thing) {
    match what {
        Thing::Find(what) => find(p, what),
        Thing::Crop(crop) => p.at(0.0, 0.0, 0.0, 0.8, 0.8, |p| picked(p, crop)),
    }
}

/// One long table with a cloth, a pan of something, a pie and a bowl of peas.
pub fn supper(p: &mut Pen) {
    p.shadow(4.0, 2.0, 162.0, 12.0);
    for x in [-138.0, 138.0] {
        p.path(&[vec2(x, 0.0), vec2(x, -24.0)], 11.0, INK);
        p.path(&[vec2(x, 0.0), vec2(x, -24.0)], 6.0, WOOD_S);
    }
    let cloth = p.sh1(CREAM, 2.6, rr(-156.0, -36.0, 312.0, 27.0, 11.0));
    p.shade(GLOVE_S, &cloth, &rr(-160.0, -17.0, 320.0, 12.0, 0.0));
    for i in 0..10 {
        let x = -140.0 + i as f32 * 31.0;
        p.shade(RED_L, &cloth, &rr(x - 5.0, -26.0, 10.0, 20.0, 0.0));
    }
    let steam = |p: &mut Pen, x: f32, y: f32| {
        for i in 0..2 {
            let u = (p.t * 0.5 + i as f32 * 0.5 + x * 0.01).fract();
            let r = 5.0 * trig::sin(u * PI);
            p.fill(
                GLOVE,
                &ell(x + trig::sin(u * 6.0) * 3.0, y - u * 24.0, r, r * 0.9),
            );
        }
    };
    p.at(-92.0, -35.0, 0.0, 0.8, 0.8, |p| {
        crate::town_art::pan(p, false)
    });
    steam(p, -92.0, -48.0);
    p.at(6.0, -33.0, 0.0, 0.9, 0.9, |p| crate::room_art::pie(p, 0));
    steam(p, 6.0, -58.0);
    // peas, and a jug
    p.sh1(
        TEAL,
        2.0,
        blob(
            &[(72.0, -48.0), (108.0, -48.0), (100.0, -34.0), (80.0, -34.0)],
            0.1,
        ),
    );
    for i in 0..6 {
        p.sh1(
            LEAF,
            1.2,
            ell(
                76.0 + i as f32 * 5.6,
                -49.0 - (i % 2) as f32 * 3.4,
                3.4,
                3.4,
            ),
        );
    }
    p.sh1(
        BLUE,
        2.0,
        blob(
            &[
                (126.0, -58.0),
                (142.0, -58.0),
                (146.0, -44.0),
                (140.0, -34.0),
                (128.0, -34.0),
                (122.0, -44.0),
            ],
            0.14,
        ),
    );
    for x in [-128.0, -44.0, 48.0] {
        p.sh1(GLOVE, 1.8, ell(x, -35.0, 13.0, 4.4));
    }
}

/// A ring of stitches round a pair of footprints: here is room for you.
pub fn seat(p: &mut Pen) {
    let r = 1.0 + trig::sin(p.t * 3.0) * 0.05;
    let at = |k: f32| {
        let (s, c) = trig::sin_cos(k * TAU / 12.0 + p.t * 0.3);
        vec2(c * 28.0 * r, s * 14.0 * r)
    };
    let stitches: Vec<[Vec2; 2]> = (0..12)
        .map(|k| [at(k as f32), at(k as f32 + 0.55)])
        .collect();
    for (wide, color) in [(6.4, INK), (3.4, GOLD_L)] {
        for stitch in &stitches {
            p.path(stitch, wide, color);
        }
    }
    for x in [-6.5, 6.5] {
        p.sh1(GOLD_L, 1.6, ell(x, 0.0, 3.8, 5.0));
    }
}

/// Five hearts in a row from `x`: how many are full.
pub fn hearts(p: &mut Pen, x: f32, y: f32, size: f32, full: u32, of: u32) {
    for i in 0..of {
        let k = size / 10.0;
        p.at(x + i as f32 * size * 2.3, y, 0.0, k, k, |p| {
            let heart = blob(
                &[
                    (0.0, 9.0),
                    (-9.0, 0.0),
                    (-8.6, -7.0),
                    (-3.6, -8.6),
                    (0.0, -4.6),
                    (3.6, -8.6),
                    (8.6, -7.0),
                    (9.0, 0.0),
                ],
                0.16,
            );
            p.sh1(if i < full { RED_L } else { GLOVE_S }, 1.8, heart);
        });
    }
}

/// The sun by day and the moon by night, about its middle.
pub fn sky(p: &mut Pen, x: f32, y: f32, r: f32, night: bool) {
    if night {
        p.sh1(GLOVE, 2.0, ell(x, y, r, r));
        p.fill(
            NIGHT_2,
            &ell(x + r * 0.42, y - r * 0.22, r * 0.76, r * 0.76),
        );
    } else {
        let star: Vec<Vec2> = (0..16)
            .map(|i| {
                let long = if i % 2 == 0 { 1.45 } else { 1.0 };
                vec2(x, y) + Vec2::from_angle(i as f32 * TAU / 16.0) * (r * long)
            })
            .collect();
        p.sh1(GOLD, 2.0, star);
        p.fill(GOLD_L, &ell(x, y, r * 0.72, r * 0.72));
    }
}
