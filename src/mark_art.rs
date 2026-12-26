//! What one steers by on the larger planets: a windmill, a giant robot asleep to its nose in the
//! ground, a kettle that boils by itself, the rocket somebody came in long ago, stones that hum,
//! and the clock in the middle of town. Each is drawn about the middle of its foot.

use crate::pen::{pal::*, *};
use crate::town_art::{COPPER, COPPER_L, COPPER_S, GLOW, ROOM, arch, porthole, puffs, sign};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// A mill whose sails go round with the wind. It grinds what Crumb bakes with.
pub fn windmill(p: &mut Pen) {
    let t = p.t;
    p.shadow(6.0, 2.0, 74.0, 14.0);
    let wall = p.sh1(
        CREAM,
        3.0,
        blob(
            &[
                (-54.0, 0.0),
                (-46.0, -70.0),
                (-36.0, -142.0),
                (36.0, -142.0),
                (46.0, -70.0),
                (54.0, 0.0),
                (0.0, 5.0),
            ],
            0.06,
        ),
    );
    p.shade(GLOVE_S, &wall, &ell_r(44.0, -60.0, 20.0, 92.0, -0.1));
    // a band of brick round its foot
    p.shade(BROWN, &wall, &rr(-80.0, -20.0, 160.0, 40.0, 0.0));
    for i in 0..5 {
        let x = -42.0 + i as f32 * 21.0;
        p.path(&[vec2(x, -17.0), vec2(x, -10.0)], 1.8, BROWN_S);
        p.path(&[vec2(x + 10.0, -8.0), vec2(x + 10.0, -1.0)], 1.8, BROWN_S);
    }
    let door = p.sh1(TEAL, 2.6, arch(0.0, 0.0, 34.0, 50.0));
    p.shade(TEAL_S, &door, &rr(7.0, -60.0, 20.0, 64.0, 0.0));
    p.sh1(GOLD, 1.4, ell(-9.0, -21.0, 2.6, 2.6));
    porthole(p, 0.0, -82.0, 10.0, RED_L);
    // a cap that nods as the sails pull at it
    let nod = trig::sin(t * 1.6) * 0.015;
    p.at(0.0, -140.0, nod, 1.0, 1.0, |p| {
        let cap = p.sh1(
            RED,
            3.0,
            blob(
                &[
                    (-46.0, 0.0),
                    (-34.0, -30.0),
                    (0.0, -50.0),
                    (34.0, -30.0),
                    (46.0, 0.0),
                    (0.0, 7.0),
                ],
                0.15,
            ),
        );
        p.shade(RED_S, &cap, &ell_r(34.0, -8.0, 20.0, 34.0, -0.3));
        p.line(&[(-28.0, -20.0), (-16.0, -34.0)], 3.8, RED_L);
    });
    p.at(0.0, -152.0, t * 0.55, 1.0, 1.0, |p| {
        for i in 0..4 {
            p.at(0.0, 0.0, i as f32 * PI / 2.0, 1.0, 1.0, |p| {
                p.path(&[vec2(0.0, 0.0), vec2(0.0, -96.0)], 9.0, INK);
                p.path(&[vec2(0.0, 0.0), vec2(0.0, -96.0)], 4.2, WOOD);
                p.sh1(GLOVE, 2.2, rr(3.0, -94.0, 23.0, 66.0, 5.0));
                for k in 0..3 {
                    let y = -80.0 + k as f32 * 18.0;
                    p.path(&[vec2(5.0, y), vec2(24.0, y)], 1.8, GLOVE_S);
                }
            });
        }
        p.sh1(GOLD, 2.6, ell(0.0, 0.0, 9.0, 9.0));
    });
}

/// How high the mill reaches.
pub const MILL: f32 = 262.0;

/// A robot as large as a house, sunk to its nose. It snores, and a bird's nest is on its head.
pub fn sleeper(p: &mut Pen) {
    let t = p.t;
    let breath = trig::sin(t * 0.9);
    p.shadow(4.0, 2.0, 108.0, 17.0);
    p.at(
        0.0,
        0.0,
        -0.09,
        1.0 - breath * 0.006,
        1.0 + breath * 0.012,
        |p| {
            // an ear like a bolt on either side
            for x in [-1.0, 1.0] {
                p.sh1(STEEL_S, 2.8, rr(x * 92.0 - 12.0, -66.0, 24.0, 40.0, 9.0));
                p.sh1(STEEL, 2.4, rr(x * 104.0 - 7.0, -58.0, 14.0, 24.0, 6.0));
            }
            let head = p.sh1(
                COPPER,
                3.4,
                blob(
                    &[
                        (-92.0, 6.0),
                        (-94.0, -60.0),
                        (-72.0, -112.0),
                        (0.0, -130.0),
                        (72.0, -112.0),
                        (94.0, -60.0),
                        (92.0, 6.0),
                        (0.0, 12.0),
                    ],
                    0.13,
                ),
            );
            p.shade(COPPER_S, &head, &ell_r(82.0, -40.0, 34.0, 96.0, -0.1));
            // moss has got as far as its brow
            for (x, y, r) in [
                (-70.0, -8.0, 30.0),
                (62.0, -2.0, 26.0),
                (-30.0, -126.0, 22.0),
            ] {
                p.shade(LEAF, &head, &ell(x, y, r, r * 0.6));
            }
            p.line(
                &[(-70.0, -78.0), (-58.0, -100.0), (-34.0, -114.0)],
                5.0,
                COPPER_L,
            );
            for x in [-52.0, -18.0, 18.0, 52.0] {
                p.sh1(COPPER_L, 1.6, ell(x, -104.0 + x.abs() * 0.18, 3.4, 3.4));
            }
            // shut eyes under heavy lids, and a mouth that comes open with each breath
            for x in [-36.0, 34.0] {
                let lid = p.sh1(COPPER_L, 2.6, ell(x, -58.0, 21.0, 17.0));
                p.shade(COPPER, &lid, &ell(x, -48.0, 21.0, 8.0));
                p.line(
                    &[(x - 20.0, -55.0), (x, -46.0), (x + 20.0, -55.0)],
                    4.0,
                    INK,
                );
            }
            p.oh(-2.0, -18.0, 12.0 + breath * 3.0, 7.0 + breath * 3.4);
            // the nest, and who lives in it
            p.sh1(STRAW_S, 2.2, ell(34.0, -122.0, 22.0, 9.0));
            let up = bounce(t * 0.7) * 3.0;
            let bird = p.sh1(BLUE, 2.0, ell(34.0, -133.0 - up, 11.0, 9.6));
            p.shade(GLOVE, &bird, &ell(31.0, -127.0 - up, 7.0, 5.0));
            p.sh1(
                GOLD,
                1.4,
                poly(&[
                    (43.0, -136.0 - up),
                    (52.0, -133.0 - up),
                    (43.0, -130.0 - up),
                ]),
            );
            p.eye_ink(37.0, -135.0 - up, 2.4, 3.2, (0.6, 0.0), blink(t, 3), 1.0);
        },
    );
    for i in 0..3 {
        let u = (t * 0.22 + i as f32 / 3.0).fract();
        let a = ease(u * 5.0) * (1.0 - ease((u - 0.7) * 3.4));
        if a > 0.05 {
            let (x, y) = (62.0 + u * 34.0 + trig::sin(u * 7.0) * 7.0, -96.0 - u * 84.0);
            snore(p, x, y, (12.0 + u * 13.0) * a);
        }
    }
}

/// A letter of a snore.
fn snore(p: &mut Pen, x: f32, y: f32, s: f32) {
    let z = [
        (x - s * 0.5, y - s * 0.5),
        (x + s * 0.5, y - s * 0.5),
        (x - s * 0.5, y + s * 0.5),
        (x + s * 0.5, y + s * 0.5),
    ];
    let z: Vec<Vec2> = z.iter().map(|&(x, y)| vec2(x, y)).collect();
    p.path(&z, s * 0.42, INK);
    p.path(&z, s * 0.2, GLOVE);
}

/// A kettle grown out of the ground over a hot place. Now and then it boils, and its lid hops.
pub fn kettle(p: &mut Pen) {
    let t = p.t;
    // it sings for a third of its time
    let turn = (t * 0.09).fract();
    let boils = ease((turn - 0.58) * 9.0) * (1.0 - ease((turn - 0.93) * 14.0));
    p.shadow(6.0, 2.0, 96.0, 17.0);
    for (x, y, r) in [
        (-78.0, 2.0, 15.0),
        (82.0, 0.0, 17.0),
        (-54.0, 9.0, 12.0),
        (56.0, 9.0, 13.0),
    ] {
        let stone = p.sh1(ROCK, 2.4, ell(x, y - r * 0.5, r * 1.25, r));
        p.shade(ROCK_S, &stone, &ell(x + r * 0.5, y, r, r * 0.8));
    }
    let shake = trig::sin(t * 40.0) * 0.012 * boils;
    if boils > 0.02 {
        puffs(p, 118.0, -128.0, 5, 19.0 * boils, 150.0);
    }
    p.at(0.0, 0.0, shake, 1.0, 1.0, |p| {
        // the handle, over the top of it
        let grip = [
            (-52.0, -104.0),
            (-58.0, -164.0),
            (0.0, -188.0),
            (58.0, -164.0),
            (52.0, -104.0),
        ];
        p.line(&grip, 18.0, INK);
        p.line(&grip, 11.0, TEAL_S);
        let spout = [
            (60.0, -48.0),
            (92.0, -62.0),
            (98.0, -102.0),
            (116.0, -122.0),
        ];
        p.line(&spout, 32.0, INK);
        p.line(&spout, 24.0, TEAL);
        p.sh1(TEAL_S, 2.4, ell_r(118.0, -124.0, 9.0, 14.0, 0.7));
        let pot = p.sh1(
            TEAL,
            3.4,
            blob(
                &[
                    (-86.0, -30.0),
                    (-78.0, -84.0),
                    (-40.0, -118.0),
                    (0.0, -124.0),
                    (40.0, -118.0),
                    (78.0, -84.0),
                    (86.0, -30.0),
                    (50.0, 2.0),
                    (0.0, 7.0),
                    (-50.0, 2.0),
                ],
                0.15,
            ),
        );
        p.shade(TEAL_S, &pot, &ell_r(62.0, -34.0, 44.0, 74.0, 0.1));
        p.line(
            &[(-66.0, -58.0), (-54.0, -86.0), (-32.0, -102.0)],
            6.0,
            TEAL_L,
        );
        let hop = trig::sin(t * 17.0).abs() * 9.0 * boils;
        p.at(
            0.0,
            -118.0 - hop,
            trig::sin(t * 19.0) * 0.05 * boils,
            1.0,
            1.0,
            |p| {
                let lid = p.sh1(TEAL, 2.8, ell(0.0, 0.0, 46.0, 13.0));
                p.shade(TEAL_S, &lid, &ell(16.0, 8.0, 40.0, 8.0));
                p.sh1(GOLD, 2.4, ell(0.0, -17.0, 9.0, 8.0));
            },
        );
        // it looks pleased with itself, and more so when it sings
        for x in [-24.0, 24.0] {
            p.eye_ink(x, -66.0, 10.0, 14.0, (0.2, 0.1), blink(t, 11), 2.4);
        }
        if boils > 0.4 {
            p.oh(0.0, -38.0, 11.0, 9.0);
        } else {
            p.smile(0.0, -42.0, 15.0, 8.0);
        }
    });
}

/// How high its steam goes.
pub const STEAM: f32 = 300.0;

/// The rocket somebody came in long ago, nose down. Flowers grow out of its tail.
pub fn wreck(p: &mut Pen, seed: u32) {
    let t = p.t;
    p.shadow(-6.0, 2.0, 92.0, 16.0);
    p.at(0.0, 4.0, 2.62, 1.0, 1.0, |p| {
        for x in [-1.0, 1.0] {
            let fin = p.sh1(
                RED_S,
                3.0,
                blob(
                    &[
                        (x * 30.0, 118.0),
                        (x * 74.0, 158.0),
                        (x * 66.0, 184.0),
                        (x * 24.0, 160.0),
                    ],
                    0.12,
                ),
            );
            p.shade(RED, &fin, &ell(x * 40.0, 134.0, 24.0, 18.0));
        }
        let hull = p.sh1(
            GLOVE_S,
            3.2,
            blob(
                &[
                    (0.0, -18.0),
                    (34.0, 24.0),
                    (44.0, 78.0),
                    (36.0, 140.0),
                    (24.0, 168.0),
                    (-24.0, 168.0),
                    (-36.0, 140.0),
                    (-44.0, 78.0),
                    (-34.0, 24.0),
                ],
                0.14,
            ),
        );
        p.shade(STEEL, &hull, &ell_r(-34.0, 90.0, 20.0, 96.0, 0.05));
        p.shade(BROWN, &hull, &ell_r(18.0, 118.0, 13.0, 8.0, 0.5));
        p.shade(BROWN, &hull, &ell_r(-8.0, 54.0, 10.0, 6.0, -0.4));
        for y in [40.0, 132.0] {
            p.shade(STEEL_S, &hull, &rr(-60.0, y, 120.0, 3.6, 0.0));
        }
        // a plank over the window
        porthole(p, 4.0, 88.0, 15.0, STEEL);
        p.at(4.0, 88.0, 0.5, 1.0, 1.0, |p| {
            p.sh1(WOOD, 2.2, rr(-25.0, -5.0, 50.0, 10.0, 2.0));
        });
    });
    // what grows out of its tail now
    let tail = vec2(-84.0, -146.0);
    for i in 0..5 {
        let f = i as f32;
        let sway = trig::sin(t * 1.4 + f) * 3.0;
        let foot = tail + vec2(-18.0 + f * 9.0, 3.0 + f * 5.0);
        let top = foot + vec2(-12.0 + f * 5.0 + sway, -26.0 - (i % 3) as f32 * 9.0);
        p.path(&[foot, (foot + top) * 0.5 + vec2(3.0, 0.0), top], 4.6, INK);
        p.path(&[foot, (foot + top) * 0.5 + vec2(3.0, 0.0), top], 2.2, LEAF);
        let color = [GOLD_L, RED_L, GLOVE][(i + seed as usize) % 3];
        for k in 0..5 {
            let way = Vec2::from_angle(k as f32 * TAU / 5.0 + f);
            let at = top + way * 5.6;
            p.sh1(color, 1.4, ell(at.x, at.y, 4.4, 4.4));
        }
        p.fill(GOLD_S, &ell(top.x, top.y, 3.4, 3.4));
    }
    // the ground it threw up
    for (x, y, r) in [
        (-44.0, 4.0, 17.0),
        (0.0, 9.0, 20.0),
        (46.0, 3.0, 17.0),
        (72.0, 0.0, 10.0),
    ] {
        let clod = p.sh1(SOIL, 2.4, ell(x, y - r * 0.3, r * 1.3, r * 0.75));
        p.shade(SOIL_EDGE, &clod, &ell(x + r * 0.4, y + r * 0.2, r, r * 0.5));
    }
}

/// Five stones that hum, each its own note, with their mouths open.
pub fn chimes(p: &mut Pen) {
    let t = p.t;
    for (i, (x, y, w, h)) in [
        (-84.0, -8.0, 19.0, 62.0),
        (72.0, -10.0, 20.0, 74.0),
        (-32.0, -14.0, 22.0, 104.0),
        (24.0, -4.0, 21.0, 86.0),
        (-60.0, 10.0, 15.0, 40.0),
    ]
    .into_iter()
    .enumerate()
    {
        let f = i as f32;
        p.shadow(x + 5.0, y + 1.0, w + 9.0, 7.0);
        // they sway to one slow beat, and each sings in its turn
        let sings = ease(trig::sin(t * 1.1 - f * TAU / 5.0) * 2.0);
        p.at(
            x,
            y,
            trig::sin(t * 1.1 + f) * 0.03,
            1.0,
            1.0 + sings * 0.03,
            |p| {
                let stone = p.sh1(
                    [ROCK, PLUM, ROCK, PLUM, ROCK][i],
                    2.8,
                    blob(
                        &[
                            (-w, 0.0),
                            (-w * 0.95, -h * 0.6),
                            (-w * 0.5, -h),
                            (w * 0.55, -h * 0.96),
                            (w, -h * 0.5),
                            (w, 0.0),
                            (0.0, 4.0),
                        ],
                        0.15,
                    ),
                );
                let dark = [ROCK_S, Color::hex(0x6d4f85)][i % 2];
                p.shade(
                    dark,
                    &stone,
                    &ell_r(w * 0.8, -h * 0.35, w * 0.55, h * 0.6, 0.08),
                );
                let y = -h * 0.66;
                for x in [-w * 0.36, w * 0.36] {
                    let shut = [(x - 4.0, y), (x, y + 2.8), (x + 4.0, y)];
                    p.line(&shut, 2.4, INK);
                }
                p.oh(0.0, y + 13.0, 3.0 + sings * 3.4, 1.8 + sings * 4.6);
            },
        );
        if sings > 0.5 {
            let up = (t * 0.6 + f * 0.31).fract();
            let at = vec2(
                x + trig::sin(up * 6.0) * 6.0 + 12.0,
                y - h - 12.0 - up * 34.0,
            );
            p.path(
                &[at, at + vec2(0.0, -16.0), at + vec2(8.0, -12.0)],
                2.6,
                INK,
            );
            p.fill(INK, &ell_r(at.x - 3.4, at.y, 5.0, 3.8, -0.3));
        }
    }
}

/// The clock in the middle of town. `day` is how far through the day it is, in thousandths.
pub fn clock(p: &mut Pen, day: u32) {
    let t = p.t;
    p.shadow(4.0, 2.0, 48.0, 11.0);
    let base = p.sh1(ROCK, 2.8, rr(-37.0, -22.0, 74.0, 25.0, 6.0));
    p.shade(ROCK_S, &base, &rr(8.0, -30.0, 40.0, 40.0, 0.0));
    let tower = p.sh1(
        CREAM,
        3.0,
        poly(&[
            (-28.0, -20.0),
            (-23.0, -188.0),
            (23.0, -188.0),
            (28.0, -20.0),
        ]),
    );
    p.shade(
        GLOVE_S,
        &tower,
        &poly(&[(8.0, -20.0), (7.0, -190.0), (40.0, -190.0), (40.0, -20.0)]),
    );
    for y in [-52.0, -92.0] {
        let slit = p.sh1(ROOM, 2.0, arch(0.0, y, 12.0, 24.0));
        p.shade(GLOW, &slit, &ell(0.0, y, 7.0, 8.0));
    }
    let tick = trig::sin(t * TAU).signum() * 0.02;
    p.at(0.0, -158.0, tick, 1.0, 1.0, |p| {
        let rim = p.sh1(TEAL, 3.0, ell(0.0, 0.0, 40.0, 40.0));
        p.shade(TEAL_S, &rim, &ell(14.0, 14.0, 40.0, 40.0));
        p.sh1(GLOVE, 2.2, ell(0.0, 0.0, 31.0, 31.0));
        for i in 0..12 {
            let way = Vec2::from_angle(i as f32 * TAU / 12.0);
            let long = if i % 3 == 0 { 21.0 } else { 25.0 };
            p.path(
                &[way * long, way * 28.0],
                if i % 3 == 0 { 3.4 } else { 2.0 },
                INK,
            );
        }
        // once round for the day, and the long hand many times
        let u = day as f32 / 1000.0;
        for (turns, long, wide) in [(1.0, 13.0, 4.6), (12.0, 21.0, 3.0)] {
            let way = Vec2::from_angle(u * turns * TAU - PI / 2.0);
            p.path(&[way * -4.0, way * long], wide, INK);
        }
        p.sh1(RED, 1.6, ell(0.0, 0.0, 4.4, 4.4));
        p.eye_ink(-11.0, 7.0, 4.0, 5.2, (0.0, 0.2), blink(t, 7), 1.4);
        p.eye_ink(11.0, 7.0, 4.0, 5.2, (0.0, 0.2), blink(t, 7), 1.4);
    });
    let roof = p.sh1(
        RED,
        3.0,
        blob(
            &[
                (-40.0, -196.0),
                (-16.0, -226.0),
                (0.0, -262.0),
                (16.0, -226.0),
                (40.0, -196.0),
                (0.0, -190.0),
            ],
            0.1,
        ),
    );
    p.shade(RED_S, &roof, &ell_r(24.0, -204.0, 14.0, 34.0, -0.5));
    p.path(&[vec2(0.0, -260.0), vec2(0.0, -280.0)], 4.6, INK);
    p.sh1(GOLD, 2.0, ell(0.0, -283.0, 6.4, 6.4));
}

/// A round basin with a fish that spouts.
pub fn fountain(p: &mut Pen) {
    let t = p.t;
    p.shadow(3.0, 3.0, 72.0, 14.0);
    let basin = p.sh1(
        ROCK,
        3.0,
        blob(
            &[
                (-66.0, -20.0),
                (66.0, -20.0),
                (56.0, 6.0),
                (0.0, 14.0),
                (-56.0, 6.0),
            ],
            0.1,
        ),
    );
    p.shade(ROCK_S, &basin, &ell(26.0, 8.0, 60.0, 11.0));
    p.sh1(ROCK, 2.8, ell(0.0, -20.0, 67.0, 17.0));
    p.sh1(WATER, 2.0, ell(0.0, -20.0, 56.0, 12.0));
    for i in 0..3 {
        let u = (t * 0.5 + i as f32 / 3.0).fract();
        let ring = ell(0.0, -19.0, 14.0 + u * 38.0, 3.0 + u * 8.0);
        let mut ring = ring;
        ring.push(ring[0]);
        p.path(&ring, 2.4 * (1.0 - u), GLOVE);
    }
    let hop = bounce(t * 0.8) * 2.0;
    p.at(0.0, -20.0 - hop, 0.0, 1.0, 1.0, |p| {
        let tail = p.sh1(
            GOLD,
            2.4,
            blob(
                &[
                    (-6.0, -4.0),
                    (-26.0, 6.0),
                    (0.0, -8.0),
                    (26.0, 6.0),
                    (6.0, -4.0),
                ],
                0.12,
            ),
        );
        p.shade(GOLD_S, &tail, &ell(12.0, 4.0, 16.0, 6.0));
        let fish = p.sh1(
            GOLD,
            2.8,
            blob(
                &[
                    (-13.0, -8.0),
                    (-19.0, -34.0),
                    (-8.0, -56.0),
                    (8.0, -56.0),
                    (19.0, -34.0),
                    (13.0, -8.0),
                ],
                0.16,
            ),
        );
        p.shade(GOLD_S, &fish, &ell_r(16.0, -28.0, 9.0, 26.0, 0.0));
        p.oh(0.0, -54.0, 6.0, 4.0);
        p.eye_ink(-7.0, -39.0, 4.6, 6.0, (0.0, -0.6), blink(t, 5), 1.6);
        p.eye_ink(7.0, -39.0, 4.6, 6.0, (0.0, -0.6), blink(t, 5), 1.6);
    });
    for i in 0..12 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let u = (t * 0.9 + i as f32 / 12.0).fract();
        let x = side * u * (22.0 + (i % 5) as f32 * 5.0);
        let y = -76.0 - hop - trig::sin((u * 0.9 + 0.1) * PI) * 40.0 + u * 56.0;
        p.sh1(WATER, 1.3, ell(x, y, 3.0, 3.8));
    }
}

/// Where the pie shop stood on the first planet: its ring on the ground, and a sign.
pub fn lot(p: &mut Pen) {
    p.shadow(0.0, 0.0, 34.0, 7.0);
    for x in [-26.0, 26.0] {
        p.path(&[vec2(x, 2.0), vec2(x, -54.0)], 10.0, INK);
        p.path(&[vec2(x, 2.0), vec2(x, -54.0)], 5.0, WOOD_S);
    }
    p.at(0.0, -48.0, -0.035, 1.0, 1.0, |p| {
        let board = p.sh1(WOOD, 2.6, rr(-46.0, -25.0, 92.0, 50.0, 7.0));
        p.shade(WOOD_S, &board, &rr(-60.0, 16.0, 120.0, 12.0, 0.0));
        p.fill(CREAM, &rr(-40.0, -19.0, 80.0, 36.0, 4.0));
        sign(p, 0.0, -5.0, 14.0, RED, "PIES");
        // and where they are now
        sign(p, 0.0, 10.0, 10.0, INK, "gone up!");
        let up = bounce(p.t) * 2.0;
        p.path(&[vec2(33.0, 9.0 - up), vec2(33.0, -8.0 - up)], 3.4, RED);
        p.path(
            &[
                vec2(28.0, -3.0 - up),
                vec2(33.0, -9.0 - up),
                vec2(38.0, -3.0 - up),
            ],
            3.4,
            RED,
        );
    });
}

/// The farmer's own house: the dome they sleep under, with a round door and a chimney.
pub fn home(p: &mut Pen) {
    puffs(p, 40.0, -150.0, 3, 8.0, 40.0);
    p.path(&[vec2(40.0, -104.0), vec2(40.0, -142.0)], 21.0, INK);
    p.path(&[vec2(40.0, -104.0), vec2(40.0, -142.0)], 14.4, STEEL);
    p.sh1(STEEL_S, 2.4, rr(28.0, -150.0, 24.0, 10.0, 4.0));
    let dome = p.sh1(
        SUIT,
        3.2,
        blob(
            &[
                (-82.0, 0.0),
                (-84.0, -48.0),
                (-62.0, -98.0),
                (0.0, -124.0),
                (62.0, -98.0),
                (84.0, -48.0),
                (82.0, 0.0),
                (0.0, 4.0),
            ],
            0.15,
        ),
    );
    p.shade(GLOVE_S, &dome, &ell_r(74.0, -40.0, 26.0, 80.0, -0.08));
    // a straw hat for a roof, as the farmer has one
    let hat = p.sh1(
        STRAW,
        3.0,
        blob(
            &[
                (-104.0, -82.0),
                (-54.0, -98.0),
                (-40.0, -130.0),
                (0.0, -142.0),
                (40.0, -130.0),
                (54.0, -98.0),
                (104.0, -82.0),
                (0.0, -66.0),
            ],
            0.13,
        ),
    );
    p.shade(STRAW_S, &hat, &ell(0.0, -66.0, 104.0, 13.0));
    p.shade(RED, &hat, &ell(0.0, -96.0, 54.0, 8.0));
    p.line(&[(-26.0, -120.0), (-10.0, -130.0)], 4.0, GLOVE);
    porthole(p, -52.0, -44.0, 13.0, TEAL_L);
    porthole(p, 52.0, -44.0, 13.0, TEAL_L);
    let door = p.sh1(TEAL, 2.8, arch(0.0, 0.0, 44.0, 58.0));
    p.shade(TEAL_S, &door, &rr(9.0, -64.0, 24.0, 68.0, 0.0));
    p.sh1(GOLD, 1.6, ell(-13.0, -25.0, 3.0, 3.0));
    p.sh1(GLOW, 1.8, ell(0.0, -40.0, 7.0, 7.0));
    // a mat, and a flower in a boot
    p.sh1(RED_L, 2.0, rr(-24.0, -3.0, 48.0, 9.0, 3.0));
    p.at(78.0, 6.0, 0.0, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, -16.0), vec2(2.0, -32.0)], 4.6, INK);
        p.path(&[vec2(0.0, -16.0), vec2(2.0, -32.0)], 2.2, LEAF);
        for k in 0..5 {
            let way = Vec2::from_angle(k as f32 * TAU / 5.0 + trig::sin(p.t) * 0.1);
            p.sh1(
                RED_L,
                1.4,
                ell(2.0 + way.x * 6.0, -36.0 + way.y * 6.0, 4.6, 4.6),
            );
        }
        p.fill(GOLD, &ell(2.0, -36.0, 3.6, 3.6));
        let boot = p.sh1(
            BROWN,
            2.2,
            blob(
                &[
                    (-8.0, -18.0),
                    (7.0, -18.0),
                    (7.0, -7.0),
                    (17.0, -5.0),
                    (17.0, 2.0),
                    (-8.0, 2.0),
                ],
                0.1,
            ),
        );
        p.shade(BROWN_S, &boot, &rr(-12.0, -3.0, 40.0, 8.0, 0.0));
    });
}

/// Toadstools in a ring, as high as whoever comes to look, with their eyes shut.
pub fn caps(p: &mut Pen) {
    let t = p.t;
    for (i, (x, y, s)) in [
        (-52.0, -24.0, 1.0),
        (0.0, -32.0, 1.25),
        (54.0, -22.0, 0.95),
        (-92.0, -2.0, 0.8),
        (92.0, 0.0, 0.85),
        (-40.0, 20.0, 0.62),
        (44.0, 22.0, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let f = i as f32;
        p.shadow(x + 4.0, y + 1.0, 28.0 * s, 7.0 * s);
        let sway = trig::sin(t * 1.3 + f * 0.9);
        p.at(x, y, sway * 0.035, s, s, |p| {
            let stalk = p.sh1(
                CREAM,
                2.6,
                blob(
                    &[
                        (-10.0, 0.0),
                        (-7.0, -34.0),
                        (7.0, -34.0),
                        (10.0, 0.0),
                        (0.0, 4.0),
                    ],
                    0.12,
                ),
            );
            p.shade(GLOVE_S, &stalk, &ell_r(8.0, -14.0, 5.0, 24.0, 0.0));
            let (cap, dark) = [(RED, RED_S), (PLUM, Color::hex(0x6d4f85))][i % 2];
            let hood = p.sh1(
                cap,
                2.8,
                blob(
                    &[
                        (-38.0, -32.0),
                        (-30.0, -58.0),
                        (0.0, -72.0),
                        (30.0, -58.0),
                        (38.0, -32.0),
                        (0.0, -24.0),
                    ],
                    0.16,
                ),
            );
            p.shade(dark, &hood, &ell_r(28.0, -38.0, 18.0, 28.0, -0.2));
            for (x, y, r) in [(-20.0, -48.0, 6.0), (4.0, -60.0, 7.0), (21.0, -44.0, 5.0)] {
                p.shade(CREAM, &hood, &ell(x, y, r, r * 0.8));
            }
            for x in [-4.4, 4.4] {
                p.line(&[(x - 3.0, -16.0), (x, -14.0), (x + 3.0, -16.0)], 1.8, INK);
            }
        });
    }
}
