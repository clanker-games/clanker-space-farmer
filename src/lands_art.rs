//! What stands on the dry planet and on the dark one. On the dry one: the pump, its pipes and the
//! water tower, cactuses, striped rocks, and a boat with nowhere to go. On the dark one, which is
//! drawn ahead and not in the game yet: mushrooms as tall as trees, crystals, moths, and a
//! lighthouse that looks about. `sheet:lands` shows them alone.

use crate::later_art::LIME;
use crate::pen::{pal::*, *};
use crate::view::VIEW;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const CACTUS: Color = Color::hex(0x5fa777);
const CACTUS_S: Color = Color::hex(0x3f7f5b);
const CACTUS_L: Color = Color::hex(0x9ed3a0);
const BLOOM: Color = Color::hex(0xf07ba2);
const BLOOM_L: Color = Color::hex(0xffc2d6);
const CLAY: Color = Color::hex(0xc9573d);
const CLAY_S: Color = Color::hex(0x9d3f31);
const CLAY_L: Color = Color::hex(0xe98a5c);
const CLAY_P: Color = Color::hex(0xf6bd84);
pub const HOSE: Color = Color::hex(0x4b9bd1);
const HOSE_S: Color = Color::hex(0x2f77ab);
const HOSE_H: Color = Color::hex(0xa9d8f0);

/// The dark planet's lights: what glows, its shade and its shine.
pub const GLOWS: [[Color; 3]; 3] = [
    [
        Color::hex(0x6fe0cc),
        Color::hex(0x3a988f),
        Color::hex(0xe4fff5),
    ],
    [
        Color::hex(0xb89df5),
        Color::hex(0x7358bd),
        Color::hex(0xf3eaff),
    ],
    [
        Color::hex(0xf7b765),
        Color::hex(0xbf7434),
        Color::hex(0xfff0cf),
    ],
];

// ---- the dry planet ----

/// A tall cactus with its arms up. Most of them sleep in the heat; one in three looks about.
pub fn cactus(p: &mut Pen, seed: u32, wind: f32) {
    let t = p.t;
    let f = seed as f32;
    let h = 66.0 + (seed * 11 % 24) as f32;
    let side = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let beat = bounce(t * 0.5 + f * 0.21);
    let w = trig::sin(t * 1.4 + f) * 1.6 + wind * 7.0;
    p.shadow(4.0, 0.0, 26.0, 7.0);
    // each arm goes out, then up; the later beat makes it look boneless
    for (i, (s, y, out, up)) in [(side, 0.42, 25.0, 27.0), (-side, 0.58, 22.0, 20.0)]
        .into_iter()
        .enumerate()
    {
        if i == 1 && seed % 5 == 3 {
            continue;
        }
        let late = trig::sin(t * 1.4 + f - 0.7 - i as f32 * 0.5) * 2.2 + wind * 9.0;
        let arm = [
            (0.0, -h * y),
            (s * out * 0.7, -h * y + 1.0),
            (s * out + late * 0.3, -h * y - 8.0),
            (s * out + late, -h * y - up - beat * 1.4),
        ];
        p.line(&arm, 18.0, INK);
        p.line(&arm, 13.6, CACTUS);
        let lit: Vec<(f32, f32)> = arm[2..].iter().map(|&(x, y)| (x - 2.6, y + 1.0)).collect();
        p.line(&lit, 2.2, CACTUS_L);
    }
    let body = [(0.0, -2.0), (w * 0.2, -h * 0.5), (w, -h)];
    p.line(&body, 31.0, INK);
    p.line(&body, 26.4, CACTUS);
    // ribs down it, the shaded side darker
    p.line(
        &[(8.0, -4.0), (8.4 + w * 0.2, -h * 0.5), (7.6 + w, -h - 3.0)],
        7.0,
        CACTUS_S,
    );
    p.line(
        &[
            (-6.6 + w * 0.2, -h * 0.5),
            (-6.4 + w * 0.6, -h * 0.76),
            (-6.0 + w, -h - 4.0),
        ],
        2.4,
        CACTUS_L,
    );
    for i in 0..4 {
        let y = -14.0 - i as f32 * h * 0.24;
        let x = [-1.0, 4.0, 0.0, 5.0][i] + w * (y / -h) * 0.6;
        p.path(
            &[vec2(x - 2.0, y - 3.0), vec2(x, y), vec2(x + 2.0, y - 3.0)],
            1.6,
            INK,
        );
    }
    if seed.is_multiple_of(3) {
        let look = (trig::sin(t * 0.6 + f), 0.2);
        let y = -h * 0.8;
        p.eye_ink(
            w * 0.8 - 5.0,
            y,
            4.0,
            5.4,
            look,
            blink(t, seed + 2) * 0.8,
            1.4,
        );
        p.eye_ink(
            w * 0.8 + 5.0,
            y,
            4.0,
            5.4,
            look,
            blink(t, seed + 2) * 0.8,
            1.4,
        );
        p.smile(w * 0.7, y + 10.0, 4.0, 2.6);
    }
    // a flower for a hat
    if seed % 4 != 1 {
        p.at(w, -h - 13.0, w * 0.03, 1.0, 1.0, bloom);
    }
}

fn bloom(p: &mut Pen) {
    for lean in [-1.0, 1.0, -0.45, 0.45] {
        p.at(0.0, 2.0, lean, 1.0, 1.0, |p| {
            p.sh1(
                if f32::abs(lean) > 0.6 { BLOOM } else { BLOOM_L },
                1.6,
                blob(&[(0.0, 1.0), (-4.0, -6.0), (0.0, -12.0), (4.0, -6.0)], 0.2),
            );
        });
    }
    p.fill(GOLD, &ell(0.0, 0.0, 3.4, 2.6));
}

/// A round one, low on the ground, with a crown of flowers.
pub fn barrel(p: &mut Pen, seed: u32) {
    let q = 1.0 + bounce(p.t * 0.5 + seed as f32 * 0.3) * 0.03;
    p.shadow(3.0, 0.0, 24.0, 6.0);
    p.at(0.0, 2.0, 0.0, 2.0 - q, q, |p| {
        let ball = p.sh1(CACTUS, 2.2, ell(0.0, -16.0, 21.0, 17.0));
        p.shade(CACTUS_S, &ball, &ell(9.0, -7.0, 18.0, 13.0));
        for x in [-0.72, -0.28, 0.2, 0.66] {
            p.line(
                &[(x * 11.0, -31.0), (x * 21.0, -17.0), (x * 14.0, -2.0)],
                1.6,
                INK,
            );
        }
        for (x, s) in [(-7.0, 0.62), (7.0, 0.62), (0.0, 0.84)] {
            p.at(x, -33.0, x * 0.05, s, s, bloom);
        }
    });
}

/// A band round something tall, from `low` up to `high`, that bows down in the middle as a
/// line round a barrel does.
fn band(p: &mut Pen, color: Color, on: &[Vec2], half: f32, low: f32, high: f32, bow: f32) {
    // with the bow taken out of the whole thing the band has straight edges, so it is cut out
    // there in one piece, and then bent back
    let sag = |x: f32| bow * (1.0 - (x / half) * (x / half));
    let flat: Vec<Vec2> = on.iter().map(|q| vec2(q.x, q.y - sag(q.x))).collect();
    let cut = clipped(&flat, &rr(-half, high, half * 2.0, low - high, 0.0));
    let mut out = Vec::with_capacity(cut.len() + 24);
    for (i, &a) in cut.iter().enumerate() {
        let b = cut[(i + 1) % cut.len()];
        let steps = ((b.x - a.x).abs() / 14.0) as i32 + 1;
        out.extend((0..steps).map(|k| {
            let q = a + (b - a) * (k as f32 / steps as f32);
            q + vec2(0.0, sag(q.x))
        }));
    }
    p.fill(color, &out);
}

/// Bands of clay across a rock, from the ground up.
fn bands(p: &mut Pen, on: &[Vec2], half: f32, high: f32) {
    for (y, tall, color) in [
        (0.13, 0.12, CLAY_L),
        (0.4, 0.08, CLAY_P),
        (0.6, 0.12, CLAY_L),
        (0.87, 0.3, CLAY_P),
    ] {
        band(
            p,
            color,
            on,
            half,
            -high * y,
            -high * (y + tall),
            high * 0.05,
        );
    }
}

fn swirl(p: &mut Pen, x: f32, y: f32, r: f32, way: f32) {
    let curl: Vec<Vec2> = (0..12)
        .map(|i| {
            vec2(x, y)
                + Vec2::from_angle(2.4 + i as f32 * 0.55 * way) * (r * (1.0 - i as f32 / 14.0))
        })
        .collect();
    p.path(&curl, 2.3, INK);
}

/// A striped table of rock.
pub fn mesa(p: &mut Pen, seed: u32, s: f32) {
    p.shadow(8.0 * s, 0.0, 46.0 * s, 10.0 * s);
    p.at(0.0, 0.0, 0.0, if seed % 2 == 1 { -s } else { s }, s, |p| {
        let out = p.sh1(
            CLAY,
            2.6 / s,
            blob(
                &[
                    (-42.0, 1.0),
                    (-36.0, -20.0),
                    (-27.0, -58.0),
                    (-6.0, -63.0),
                    (15.0, -60.0),
                    (19.0, -40.0),
                    (33.0, -36.0),
                    (42.0, -2.0),
                    (10.0, 6.0),
                    (-20.0, 6.0),
                ],
                0.13,
            ),
        );
        bands(p, &out, 46.0, 66.0);
        p.shade(CLAY_S, &out, &ell_r(38.0, -12.0, 16.0, 40.0, 0.2));
        swirl(p, -11.0, -24.0, 10.0, 1.0);
        p.line(&[(13.0, -30.0), (10.0, -20.0), (14.0, -10.0)], 2.2, INK);
    });
}

/// A bridge of striped rock that the wind has worn through, wide enough to walk under.
pub fn arch(p: &mut Pen) {
    p.shadow(-88.0, 0.0, 42.0, 10.0);
    p.shadow(92.0, 0.0, 40.0, 10.0);
    let out = p.sh1(
        CLAY,
        3.0,
        blob(
            &[
                (-122.0, 2.0),
                (-114.0, -58.0),
                (-98.0, -112.0),
                (-54.0, -148.0),
                (8.0, -158.0),
                (66.0, -146.0),
                (104.0, -110.0),
                (116.0, -54.0),
                (124.0, 2.0),
                (92.0, 8.0),
                (62.0, 2.0),
                (60.0, -48.0),
                (40.0, -88.0),
                (0.0, -102.0),
                (-42.0, -86.0),
                (-60.0, -46.0),
                (-56.0, 2.0),
                (-90.0, 8.0),
            ],
            0.14,
        ),
    );
    bands(p, &out, 128.0, 158.0);
    p.shade(CLAY_S, &out, &ell_r(118.0, -30.0, 24.0, 78.0, -0.08));
    p.shade(CLAY_S, &out, &ell_r(-52.0, -30.0, 13.0, 60.0, 0.1));
    swirl(p, -84.0, -66.0, 12.0, 1.0);
    swirl(p, 74.0, -112.0, 13.0, -1.0);
    swirl(p, 90.0, -30.0, 9.0, 1.0);
    // it naps: two shut eyes over the way through
    let y = -124.0 + bounce(p.t * 0.25) * 0.8;
    for x in [-15.0, 11.0] {
        p.line(&[(x - 7.0, y), (x, y + 4.4), (x + 7.0, y)], 3.0, INK);
    }
    p.smile(-2.0, y + 9.0, 5.0, 2.4);
}

/// The pump over the only water there is: its long neck nods, and each nod sends a swallow
/// down the pipes. Its well is at the origin.
pub fn pump(p: &mut Pen) {
    let t = p.t;
    // up slowly, down with a will
    let beat = (t * 0.55).fract();
    let [nod] = keys(
        beat,
        &[
            (0.0, [0.17]),
            (0.5, [-0.2]),
            (0.62, [-0.22]),
            (0.84, [0.21]),
            (1.0, [0.17]),
        ],
    );
    let hinge = vec2(66.0, -102.0);
    let (s, c) = trig::sin_cos(nod);
    let on = |x: f32, y: f32| hinge + vec2(x * c - y * s, x * s + y * c);
    p.shadow(62.0, 2.0, 62.0, 12.0);
    p.shadow(0.0, 2.0, 32.0, 9.0);
    // the weight that goes round behind the legs
    let turn = beat * TAU;
    let (ws, wc) = trig::sin_cos(turn);
    let tail = on(50.0, 6.0);
    p.path(&[tail, vec2(112.0 + wc * 8.0, -34.0 + ws * 9.0)], 8.0, INK);
    p.path(
        &[tail, vec2(112.0 + wc * 8.0, -34.0 + ws * 9.0)],
        3.4,
        STEEL,
    );
    p.at(112.0, -30.0, turn, 1.0, 1.0, |p| {
        let wheel = p.sh1(TEAL, 2.6, ell(0.0, 0.0, 21.0, 21.0));
        p.shade(TEAL_S, &wheel, &rr(-30.0, 3.0, 60.0, 30.0, 0.0));
        p.sh1(GOLD, 2.0, ell(0.0, 0.0, 5.0, 5.0));
    });
    // two bowed legs in boots
    for f in [-1.0, 1.0] {
        let foot = (hinge.x + f * 30.0, -5.0);
        p.hose(
            (hinge.x + f * 3.0, hinge.y + 4.0),
            foot,
            103.0,
            f * 0.7,
            11.0,
            None,
        );
        p.sh1(
            RED,
            2.2,
            blob(
                &[
                    (foot.0 - 13.0, 3.0),
                    (foot.0 - 9.0, -8.0),
                    (foot.0 + 9.0, -8.0),
                    (foot.0 + 13.0, 3.0),
                ],
                0.15,
            ),
        );
    }
    // the well, and the rod that goes down it
    let chin = on(-72.0, 19.0);
    for i in 0..7 {
        let (ss, cc) = trig::sin_cos(PI + i as f32 * PI / 6.0);
        p.sh1(ROCK, 2.0, ell(cc * 24.0, -3.0 + ss * 8.0, 7.6, 6.0));
    }
    p.fill(Color::hex(0x2b4b66), &ell(0.0, -2.0, 20.0, 7.0));
    p.path(&[chin, vec2(0.0, -4.0)], 6.4, INK);
    p.path(&[chin, vec2(0.0, -4.0)], 2.8, STEEL);
    for i in 0..5 {
        let (ss, cc) = trig::sin_cos(0.3 + i as f32 * 0.63);
        p.sh1(ROCK, 2.0, ell(cc * 24.0, -2.0 + ss * 9.0, 8.4, 6.8));
    }
    // the neck, with a head like a patient horse's
    p.at(hinge.x, hinge.y, nod, 1.0, 1.0, |p| {
        p.line(&[(52.0, 6.0), (0.0, -3.0), (-46.0, -4.0)], 24.0, INK);
        p.line(&[(52.0, 6.0), (0.0, -3.0), (-46.0, -4.0)], 18.4, RED);
        p.line(&[(46.0, 0.0), (0.0, -8.6), (-40.0, -10.0)], 3.0, RED_L);
        p.sh1(STEEL, 2.2, ell(52.0, 6.0, 8.0, 8.0));
        let head = p.sh1(
            RED,
            2.8,
            blob(
                &[
                    (-44.0, -24.0),
                    (-62.0, -30.0),
                    (-82.0, -20.0),
                    (-92.0, 2.0),
                    (-88.0, 22.0),
                    (-70.0, 28.0),
                    (-54.0, 18.0),
                    (-42.0, 10.0),
                ],
                0.17,
            ),
        );
        p.shade(RED_S, &head, &ell(-60.0, 24.0, 26.0, 14.0));
        // two ears, which flick a little after the nod
        for (x, lean) in [(-52.0, 0.5), (-64.0, -0.1)] {
            let late = trig::sin((beat - 0.08) * TAU) * 0.2;
            p.at(x, -27.0, lean + late, 1.0, 1.0, |p| {
                p.sh1(
                    RED,
                    2.0,
                    blob(
                        &[(-5.0, 2.0), (-3.0, -11.0), (2.0, -15.0), (5.0, 2.0)],
                        0.16,
                    ),
                );
            });
        }
        let look = (-0.5, 0.7);
        p.eye(-66.0, -10.0, 6.0, 8.4, look, blink(p.t, 5));
        p.eye(-80.0, -8.0, 5.4, 7.8, look, blink(p.t, 5));
        // the muzzle
        p.sh1(CREAM, 2.2, ell_r(-80.0, 14.0, 13.6, 10.0, -0.2));
        p.fill(INK, &ell(-86.0, 10.0, 1.8, 2.4));
        p.fill(INK, &ell(-78.0, 9.0, 1.8, 2.4));
        p.smile(-80.0, 17.0, 6.0, 3.0);
    });
    p.sh1(GOLD, 2.4, ell(hinge.x, hinge.y, 9.0, 9.0));
    p.fill(INK, &ell(hinge.x, hinge.y, 2.6, 2.6));
}

/// A tower that holds what the pump brings up, `full` from 0 to 1.
pub fn tower(p: &mut Pen, full: f32) {
    let t = p.t;
    let b = bounce(t * 0.5);
    p.shadow(3.0, 2.0, 50.0, 11.0);
    for (x, foot, bend) in [
        (-20.0, (-27.0, -12.0), 0.5),
        (20.0, (27.0, -12.0), -0.5),
        (-26.0, (-37.0, -2.0), 0.6),
        (26.0, (37.0, -2.0), -0.6),
    ] {
        p.hose((x, -62.0 + b), foot, 62.0, bend, 9.0, None);
        p.sh1(BROWN, 1.9, ell(foot.0, foot.1, 8.0, 5.0));
    }
    let up = -62.0 + b;
    let q = 1.0 + b * 0.012;
    p.at(0.0, up, 0.0, 2.0 - q, q, |p| {
        let tub = p.sh1(
            WOOD,
            2.8,
            blob(
                &[
                    (-40.0, -4.0),
                    (-46.0, -36.0),
                    (-42.0, -72.0),
                    (0.0, -76.0),
                    (42.0, -72.0),
                    (46.0, -36.0),
                    (40.0, -4.0),
                    (0.0, 6.0),
                ],
                0.14,
            ),
        );
        p.shade(WOOD_S, &tub, &ell_r(44.0, -32.0, 16.0, 52.0, 0.0));
        for x in [-29.0, 0.0, 29.0] {
            p.path(&[vec2(x, -72.0), vec2(x, 0.0)], 1.6, WOOD_S);
        }
        for (y, bow) in [(-62.0, 5.0), (-12.0, 6.0)] {
            p.line(&[(-44.0, y), (0.0, y + bow), (44.0, y)], 6.4, INK);
            p.line(&[(-43.0, y), (0.0, y + bow), (43.0, y)], 2.8, STEEL);
        }
        // the glass in its side, where the water shows and slaps to and fro
        let glass = p.sh1(Color::hex(0xcfe8e6), 2.4, rr(20.0, -52.0, 14.0, 36.0, 7.0));
        let y = -16.0 - 36.0 * full;
        let slap = trig::sin(t * 2.2) * 2.0;
        p.shade(
            HOSE,
            &glass,
            &poly(&[(10.0, y - slap), (44.0, y + slap), (44.0, 0.0), (10.0, 0.0)]),
        );
        let look = (trig::sin(t * 0.5) * 0.8, 0.5);
        p.eye(-22.0, -42.0, 6.0, 8.2, look, blink(t, 8));
        p.eye(-5.0, -42.0, 6.0, 8.2, look, blink(t, 8));
        p.grin(-13.0, -30.0, 9.0, 6.0);
        // a hat of a roof
        let hat = p.sh1(
            RED,
            2.8,
            blob(
                &[
                    (-54.0, -68.0),
                    (-30.0, -86.0),
                    (0.0, -108.0),
                    (30.0, -86.0),
                    (54.0, -68.0),
                    (0.0, -62.0),
                ],
                0.1,
            ),
        );
        p.shade(RED_S, &hat, &ell_r(38.0, -76.0, 30.0, 12.0, 0.6));
        p.sh1(GOLD, 2.0, ell(0.0, -108.0, 5.0, 5.0));
    });
}

/// How far apart the swallows go down a pipe, and how fast.
const SWALLOW: f32 = 170.0;
const FLOW: f32 = 95.0;

/// Pipes over the ground: rubber hose, down which the water goes in swallows. `lines` are what
/// lies there, `flows` the ways the water goes along them, and `t` is the clock of the flow,
/// which goes by the frame. A line that goes straight up and down costs next to nothing.
pub fn pipes(p: &mut Pen, lines: &[Vec<Vec2>], flows: &[Vec<Vec2>], wide: f32, t: f32) {
    let mut lumps: Vec<(Vec2, f32)> = Vec::new();
    let near =
        |at: Vec2| (-20.0..VIEW.x + 20.0).contains(&at.x) && (-20.0..VIEW.y + 20.0).contains(&at.y);
    for line in flows {
        let mut left = SWALLOW - (t * FLOW).rem_euclid(SWALLOW);
        for pair in line.windows(2) {
            let long = pair[0].distance(pair[1]);
            while left < long {
                let at = pair[0] + (pair[1] - pair[0]) * (left / long);
                // where two go the same way there is one swallow
                if near(at) && lumps.iter().all(|l| l.0.distance(at) > wide) {
                    lumps.push((at, (pair[1] - pair[0]).angle()));
                }
                left += SWALLOW;
            }
            left -= long;
        }
    }
    let lump = |(at, angle): (Vec2, f32), more: f32| {
        ell_r(at.x, at.y, wide * 1.15 + more, wide * 0.82 + more, angle)
    };
    let along = |p: &mut Pen, off: Vec2, wide: f32, color: Color| {
        for line in lines {
            let line: Vec<Vec2> = line.iter().map(|&q| q + off).collect();
            p.path(&line, wide, color);
        }
    };
    // a shadow, the ink of all of them, then the color, so where they meet they run together
    along(p, vec2(1.0, wide * 0.42), wide + 3.0, INK.with_alpha(51));
    along(p, Vec2::ZERO, wide + 4.6, INK);
    for &at in &lumps {
        p.fill(INK, &lump(at, 2.3));
    }
    along(p, Vec2::ZERO, wide, HOSE);
    for &at in &lumps {
        p.fill(HOSE, &lump(at, 0.0));
    }
    along(p, vec2(wide * 0.2, wide * 0.3), wide * 0.24, HOSE_S);
    along(p, vec2(-wide * 0.16, -wide * 0.22), wide * 0.18, HOSE_H);
    for &(at, _) in &lumps {
        p.fill(
            HOSE_H,
            &ell(
                at.x - wide * 0.2,
                at.y - wide * 0.42,
                wide * 0.4,
                wide * 0.16,
            ),
        );
    }
}

/// The reel the hose hangs on, by the tower: wood, with the hose wound round it.
pub fn reel(p: &mut Pen, bare: bool) {
    p.shadow(2.0, 1.0, 22.0, 6.0);
    for x in [-13.0, 13.0] {
        p.line(&[(x, 1.0), (x * 0.4, -20.0)], 7.4, INK);
        p.line(&[(x, 1.0), (x * 0.4, -20.0)], 3.4, WOOD_S);
    }
    p.sh1(WOOD, 2.2, ell(0.0, -23.0, 21.0, 21.0));
    if !bare {
        p.sh1(HOSE, 1.6, ell(0.0, -23.0, 15.4, 15.4));
        p.fill(HOSE_S, &ell(0.0, -23.0, 11.4, 11.4));
        p.fill(HOSE, &ell(0.0, -23.0, 9.2, 9.2));
        // its end hangs down, and swings
        let sway = trig::sin(p.t * 1.8) * 2.0;
        let end = [(14.0, -26.0), (21.0, -14.0), (19.0 + sway, -5.0)];
        p.line(&end, 8.6, INK);
        p.line(&end, 4.6, HOSE);
        p.sh1(GOLD, 1.5, ell(19.0 + sway, -3.4, 4.2, 3.2));
    }
    p.sh1(GOLD, 1.7, ell(0.0, -23.0, 5.0, 5.0));
}

/// What a tap has to do.
#[derive(Clone, Copy, PartialEq)]
pub enum Tapped {
    /// Nothing: no pipe comes to it.
    Dry,
    /// Nothing, but it would take the hose that is held out to it.
    Wants,
    Drips,
}

/// A tap at the head of a row, with a wheel for a hat, that drips into the channel.
pub fn tap(p: &mut Pen, seed: u32, face: f32, tapped: Tapped) {
    let t = p.t + seed as f32 * 0.37;
    let u = (t * 1.3).fract();
    let q = match tapped {
        Tapped::Dry => 1.0,
        Tapped::Wants => 1.0 + bounce(t) * 0.12,
        Tapped::Drips => 1.0 + trig::sin(u * TAU) * 0.05,
    };
    p.shadow(0.0, 1.0, 9.0, 3.0);
    if tapped == Tapped::Wants {
        // two strokes either side of it, that come and go
        let r = 17.0 + bounce(t) * 3.0;
        for s in [-1.0, 1.0] {
            for y in [-32.0, -12.0] {
                let line = [(s * r, y), (s * (r + 7.0), y + (y + 22.0) * 0.4)];
                p.line(&line, 5.6, INK);
                p.line(&line, 2.6, GOLD_L);
            }
        }
    }
    let (brass, hat) = if tapped == Tapped::Dry {
        (GOLD_S, STEEL)
    } else {
        (GOLD, RED)
    };
    p.at(0.0, 0.0, 0.0, face * (2.0 - q), q, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -20.0)], 10.6, INK);
        p.line(&[(0.0, -20.0), (9.0, -22.0), (14.0, -15.0)], 10.0, INK);
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -20.0)], 6.4, brass);
        p.line(&[(0.0, -20.0), (9.0, -22.0), (14.0, -15.0)], 5.8, brass);
        p.path(&[vec2(0.0, -24.0), vec2(0.0, -30.0)], 4.6, INK);
        p.sh1(hat, 1.8, ell(0.0, -31.0, 8.0, 3.6));
        if tapped != Tapped::Drips {
            return;
        }
        // the drop swells, then falls
        if u < 0.5 {
            let r = 3.0 * ease(u * 2.0);
            p.sh1(WATER, 1.2, ell(14.4, -11.0 + r, r, r * 1.2));
        } else {
            let v = (u - 0.5) * 2.0;
            p.sh1(WATER, 1.2, ell(14.4, -8.0 + 18.0 * v * v, 2.4, 3.6));
        }
    });
}

/// A boat, aground since the lake dried. It still hopes, and more so with a mast of
/// limestalks and a sail. Once the lake is back it floats, and has nothing left to wish for.
pub fn boat(p: &mut Pen, mast: bool, floats: bool) {
    let t = p.t;
    let (up, lean) = if floats {
        for i in 0..2 {
            // rings go out from it
            let q = (t * 0.35 + i as f32 * 0.5).fract();
            let ring = ell(0.0, 2.0, 74.0 + q * 34.0, 14.0 + q * 11.0);
            let ring: Vec<Vec2> = ring.iter().chain(ring.first()).copied().collect();
            p.path(&ring, 3.0 * (1.0 - q), Color::hex(0xe9f8fb));
        }
        (trig::sin(t * 1.5) * 3.0 - 2.0, trig::sin(t * 1.1) * 0.045)
    } else {
        p.shadow(4.0, 4.0, 74.0, 13.0);
        (0.0, -0.09 + trig::sin(t * 0.8) * 0.012)
    };
    p.at(0.0, up, lean, 1.0, 1.0, |p| {
        // the inside, with its two seats
        p.sh1(WOOD_S, 2.8, ell(0.0, -32.0, 66.0, 13.0));
        for x in [-26.0, 20.0] {
            p.sh1(WOOD, 2.0, rr(x - 8.0, -44.0, 16.0, 22.0, 3.0));
        }
        if mast {
            let puff = trig::sin(t * 1.3) * 2.5;
            p.line(&[(-3.0, -30.0), (-3.0, -128.0)], 9.0, INK);
            p.line(&[(-3.0, -30.0), (-3.0, -128.0)], 5.0, LIME);
            for y in [-52.0, -92.0] {
                p.line(&[(-5.6, y), (-0.4, y - 2.0)], 2.4, INK);
            }
            let sail = p.sh1(
                CREAM,
                2.6,
                blob(
                    &[
                        (3.0, -122.0),
                        (34.0 + puff, -92.0),
                        (52.0 + puff, -58.0),
                        (3.0, -54.0),
                    ],
                    0.12,
                ),
            );
            p.shade(RED, &sail, &rr(-10.0, -92.0, 80.0, 13.0, 0.0));
            p.sh1(LIME, 2.4, ell(-3.0, -132.0, 8.0, 8.0));
            p.fill(GOLD_L, &ell(-5.4, -134.6, 2.4, 2.0));
        }
        // an oar over the side
        p.line(&[(-6.0, -60.0), (36.0, -18.0), (60.0, 5.0)], 7.4, INK);
        p.line(&[(-6.0, -60.0), (36.0, -18.0), (60.0, 5.0)], 3.4, WOOD);
        let hull = p.sh1(
            CREAM,
            2.8,
            blob(
                &[
                    (-68.0, -34.0),
                    (-40.0, -23.0),
                    (0.0, -19.0),
                    (40.0, -23.0),
                    (70.0, -36.0),
                    (60.0, -10.0),
                    (38.0, 4.0),
                    (0.0, 8.0),
                    (-38.0, 4.0),
                    (-58.0, -10.0),
                ],
                0.13,
            ),
        );
        p.shade(TEAL, &hull, &rr(-90.0, -8.0, 180.0, 40.0, 0.0));
        p.shade(GLOVE_S, &hull, &ell_r(62.0, -18.0, 12.0, 30.0, 0.5));
        p.line(&[(-60.0, -9.0), (0.0, -7.0), (62.0, -10.0)], 2.2, INK);
        // it looks up the way the rain would come from, and sighs
        let look = if floats { (0.6, 0.0) } else { (0.3, -0.9) };
        let open = blink(t, 11) * 0.86;
        p.eye(-26.0, -9.0, 6.4, 8.4, look, open);
        p.eye(-8.0, -8.0, 6.4, 8.4, look, open);
        if floats {
            p.grin(-17.0, 2.6, 8.0, 5.0);
        } else {
            p.smile(-17.0, 4.4, 6.0, if mast { 3.0 } else { -3.0 });
        }
        // a patch
        p.at(26.0, -4.0, 0.2, 1.0, 1.0, |p| {
            p.sh1(WOOD, 1.7, rr(-7.0, -6.0, 14.0, 11.0, 2.0));
            p.line(&[(-3.0, -3.0), (3.0, 2.0)], 1.5, INK);
            p.line(&[(3.0, -3.0), (-3.0, 2.0)], 1.5, INK);
        });
    });
}

/// A ball of dry stalks that rolls before the wind, to the right: `roll` in radians, and `up`
/// off the ground.
pub fn weed(p: &mut Pen, roll: f32, up: f32) {
    let k = 1.0 - (up / 60.0).min(0.6);
    p.shadow(0.0, 0.0, 17.0 * k, 5.0 * k);
    p.at(0.0, -16.0 - up, roll, 1.0, 1.0, |p| {
        p.sh1(Color::hex(0xc58d4c), 2.0, ell(0.0, 0.0, 16.0, 16.0));
        for i in 0..5 {
            let a = i as f32 * TAU / 5.0;
            let at = |a: f32, r: f32| {
                let q = Vec2::from_angle(a) * r;
                (q.x, q.y)
            };
            p.line(
                &[
                    at(a, 15.0),
                    at(a + 0.9, 9.0),
                    at(a + 2.2, 8.0),
                    at(a + 3.0, 15.0),
                ],
                2.0,
                if i % 2 == 0 {
                    INK
                } else {
                    Color::hex(0x8a5a2c)
                },
            );
        }
        for i in 0..6 {
            let a = 0.4 + i as f32 * TAU / 6.0;
            let (q, r) = (Vec2::from_angle(a), Vec2::from_angle(a + 0.3));
            p.path(&[q * 15.0, r * 21.0], 2.4, INK);
        }
    });
}

/// A dry twig, or a small red succulent, where home has star flowers.
pub fn twig(p: &mut Pen, seed: u32, wind: f32) {
    let sway = trig::sin(p.t * 1.3 + seed as f32) * 0.05 + wind * 0.25;
    if seed.is_multiple_of(3) {
        for (lean, h) in [
            (-0.95, 12.0),
            (0.95, 12.0),
            (-0.4, 15.0),
            (0.42, 15.0),
            (0.0, 16.0),
        ] {
            p.at(0.0, 0.0, lean + sway * 0.4, 1.0, 1.0, |p| {
                p.sh1(
                    if f32::abs(lean) > 0.5 { TEAL_L } else { BLOOM },
                    1.5,
                    blob(
                        &[(0.0, 1.0), (-3.6, -h * 0.55), (0.0, -h), (3.6, -h * 0.55)],
                        0.2,
                    ),
                );
            });
        }
        return;
    }
    p.at(0.0, 0.0, sway, 1.0, 1.0, |p| {
        for line in [
            [(0.0, 0.0), (1.0, -9.0), (-3.0, -19.0)],
            [(0.6, -7.0), (5.0, -12.0), (8.0, -18.0)],
            [(0.4, -4.0), (-5.0, -8.0), (-9.0, -11.0)],
        ] {
            p.line(&line, 2.6, BROWN_S);
        }
        for (x, y) in [(-3.0, -20.0), (8.0, -19.0), (-9.6, -12.0)] {
            p.sh1(GOLD, 1.2, ell(x, y, 2.4, 2.4));
        }
    });
}

// ---- the dark planet ----

/// A mushroom as tall as a tree, lit from inside, which nods in its sleep.
pub fn shroom(p: &mut Pen, seed: u32, s: f32) {
    let t = p.t;
    let f = seed as f32;
    let [cap, dark, spot] = GLOWS[seed as usize % 3];
    p.at(0.0, 0.0, 0.0, s, s, |p| {
        p.shadow(3.0, 0.0, 30.0, 8.0);
        let beat = bounce(t * 0.35 + f * 0.19);
        let h = 74.0 + (seed * 13 % 22) as f32;
        let side = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
        // a child at its foot, which nods after it
        let late = bounce(t * 0.35 + f * 0.19 - 0.1);
        let small = |p: &mut Pen| {
            let top = (side * 31.0 + late * 1.6, -30.0);
            p.line(&[(side * 18.0, 2.0), (side * 23.0, -14.0), top], 9.0, INK);
            p.line(&[(side * 18.0, 2.0), (side * 23.0, -14.0), top], 5.2, CREAM);
            p.at(top.0, top.1, late * 0.08 + side * 0.12, 1.0, 1.0, |p| {
                hood(p, 14.0, [cap, dark, spot])
            });
        };
        let top = vec2(-side * 5.0 + beat * 3.4, -h);
        let stalk = [(0.0, 1.0), (side * 5.0, -h * 0.4), (top.x, top.y)];
        small(p);
        p.line(&stalk, 19.0, INK);
        p.line(&stalk, 14.4, CREAM);
        p.line(
            &[
                (4.6, 0.0),
                (side * 5.0 + 4.6, -h * 0.4),
                (top.x + 4.4, top.y + 14.0),
            ],
            4.4,
            GLOVE_S,
        );
        p.at(
            top.x,
            top.y,
            beat * 0.07,
            1.0 + beat * 0.03,
            1.0 - beat * 0.03,
            |p| {
                hood(p, 38.0, [cap, dark, spot]);
                // asleep, but for a look now and then
                let peek = (t * 0.11 + f * 0.31).fract();
                let open = if peek > 0.86 {
                    0.7 * blink(t, seed)
                } else {
                    0.0
                };
                let look = (trig::sin(t * 0.9 + f), 0.4);
                p.eye_ink(-5.0, 15.0, 3.8, 5.0, look, open, 1.4);
                p.eye_ink(6.0, 15.0, 3.8, 5.0, look, open, 1.4);
            },
        );
        // spores rise off it
        for i in 0..3 {
            let u = (t * 0.16 + i as f32 / 3.0 + f * 0.13).fract();
            let r = 2.8 * trig::sin(u * PI);
            p.fill(
                cap,
                &ell(
                    (i as f32 - 1.0) * 25.0 + trig::sin(u * 7.0 + i as f32) * 7.0,
                    -h - 26.0 - u * 52.0,
                    r,
                    r,
                ),
            );
        }
    });
}

/// A mushroom's cap, `r` wide either side of the origin.
fn hood(p: &mut Pen, r: f32, [cap, dark, spot]: [Color; 3]) {
    let ink = if r > 20.0 { 2.6 } else { 1.9 };
    let large = r > 20.0;
    // a wood of them is a lot of caps, and a small one shows less
    p.sh1(
        if large { dark } else { spot },
        ink,
        ell(0.0, 2.0, r * 0.9, r * 0.3),
    );
    if large {
        p.fill(spot, &ell(0.0, 5.0, r * 0.62, r * 0.18));
    }
    let out = p.sh1(
        cap,
        ink,
        blob(
            &[
                (-r, 2.0),
                (-r * 0.9, -r * 0.48),
                (-r * 0.42, -r * 0.86),
                (r * 0.1, -r * 0.94),
                (r * 0.64, -r * 0.72),
                (r * 0.98, -r * 0.2),
                (r, 2.0),
                (0.0, -r * 0.06),
            ],
            0.17,
        ),
    );
    if large {
        p.shade(
            dark,
            &out,
            &ell_r(r * 0.86, -r * 0.2, r * 0.26, r * 0.8, 0.24),
        );
    }
    let spots = [
        (-0.5, -0.46, 0.17),
        (0.3, -0.56, 0.16),
        (-0.06, -0.3, 0.1),
        (0.56, -0.2, 0.08),
    ];
    for (x, y, k) in spots.into_iter().take(if large { 4 } else { 2 }) {
        p.fill(spot, &ell(r * x, r * y, r * k * 1.25, r * k));
    }
}

const STONE: Color = Color::hex(0x5a6699);
const STONE_S: Color = Color::hex(0x424b78);
const STONE_L: Color = Color::hex(0x93a1d4);

/// A dark rock with splinters of light in it.
pub fn crystal(p: &mut Pen, seed: u32, s: f32) {
    let [glow, dark, shine] = GLOWS[(seed as usize + 1) % 3];
    let t = p.t;
    p.shadow(5.0 * s, 0.0, 42.0 * s, 9.0 * s);
    p.at(0.0, 0.0, 0.0, if seed % 2 == 1 { -s } else { s }, s, |p| {
        for (x, lean, h, w) in [
            (-8.0, -0.3, 62.0, 9.0),
            (18.0, 0.42, 48.0, 8.0),
            (5.0, 0.04, 76.0, 11.0),
        ] {
            p.at(x, -10.0, lean, 1.0, 1.0, |p| {
                let out = p.sh1(
                    glow,
                    2.2,
                    poly(&[
                        (-w, 0.0),
                        (-w, -h * 0.72),
                        (-w * 0.1, -h),
                        (w, -h * 0.66),
                        (w, 0.0),
                    ]),
                );
                p.shade(dark, &out, &rr(w * 0.2, -h, w, h, 0.0));
                p.path(
                    &[vec2(-w * 0.5, -h * 0.2), vec2(-w * 0.5, -h * 0.62)],
                    2.2,
                    shine,
                );
            });
        }
        let out = p.sh1(
            STONE,
            2.6 / s,
            blob(
                &[
                    (-42.0, 0.0),
                    (-38.0, -18.0),
                    (-20.0, -26.0),
                    (-4.0, -20.0),
                    (14.0, -24.0),
                    (34.0, -17.0),
                    (42.0, -2.0),
                    (18.0, 5.0),
                    (-18.0, 5.0),
                ],
                0.16,
            ),
        );
        p.shade(STONE_S, &out, &ell_r(24.0, 2.0, 32.0, 14.0, -0.15));
        p.fill(STONE_L, &ell_r(-26.0, -17.0, 7.0, 3.0, -0.4));
        swirl(p, -16.0, -8.0, 8.0, 1.0);
        // it winks
        let u = (t * 0.4 + seed as f32 * 0.37).fract() * 5.0;
        if u < 1.0 {
            star(p, 2.0, -70.0, 13.0 * trig::sin(u * PI));
        }
    });
}

fn star(p: &mut Pen, x: f32, y: f32, r: f32) {
    if r > 1.0 {
        let points: Vec<Vec2> = (0..8)
            .map(|i| {
                vec2(x, y)
                    + Vec2::from_angle(i as f32 * PI / 4.0) * if i % 2 == 0 { r } else { r * 0.24 }
            })
            .collect();
        p.fill(GLOVE, &points);
    }
}

/// How high the lamp of the lighthouse is.
pub const LANTERN: f32 = 196.0;

/// A lighthouse in a cap. It has one lamp and two eyes, which follow where the light goes:
/// `way` is that, in radians round the planet's ground.
pub fn lighthouse(p: &mut Pen, way: f32) {
    let t = p.t;
    let (ws, wc) = trig::sin_cos(way);
    let b = bounce(t * 0.4);
    let lean = wc * 0.03;
    p.shadow(4.0, 2.0, 60.0, 13.0);
    // the rock it stands on
    let base = p.sh1(
        STONE,
        2.8,
        blob(
            &[
                (-62.0, 2.0),
                (-54.0, -15.0),
                (-28.0, -24.0),
                (28.0, -24.0),
                (56.0, -14.0),
                (62.0, 2.0),
                (24.0, 10.0),
                (-24.0, 10.0),
            ],
            0.16,
        ),
    );
    p.shade(STONE_S, &base, &ell_r(36.0, 2.0, 36.0, 13.0, -0.1));
    p.at(0.0, -14.0, lean, 1.0 - b * 0.008, 1.0 + b * 0.012, |p| {
        let tube = p.sh1(
            CREAM,
            3.0,
            blob(
                &[
                    (-40.0, 0.0),
                    (-33.0, -60.0),
                    (-26.0, -122.0),
                    (-25.0, -150.0),
                    (25.0, -150.0),
                    (26.0, -122.0),
                    (33.0, -60.0),
                    (40.0, 0.0),
                    (0.0, 9.0),
                ],
                0.1,
            ),
        );
        // red bands go round it
        for (y, tall) in [(-34.0, 24.0), (-92.0, 22.0), (-140.0, 16.0)] {
            band(p, RED, &tube, 42.0, y, y - tall, 7.0);
        }
        p.shade(
            INK.with_alpha(46),
            &tube,
            &ell_r(36.0, -60.0, 14.0, 110.0, -0.08),
        );
        // the door
        let mut door = vec![vec2(-12.0, 6.0)];
        for i in 0..=8 {
            let (s, c) = trig::sin_cos(PI + i as f32 / 8.0 * PI);
            door.push(vec2(c * 12.0, -22.0 + s * 11.0));
        }
        door.push(vec2(12.0, 6.0));
        p.sh1(BROWN, 2.4, door);
        p.fill(GOLD, &ell(6.0, -11.0, 2.2, 2.2));
        // its face
        let look = (wc, ws * 0.7);
        p.eye(-9.5, -72.0, 7.4, 10.2, look, blink(t, 21));
        p.eye(9.5, -72.0, 7.4, 10.2, look, blink(t, 21));
        p.line(&[(-11.0, -56.0), (0.0, -51.0), (11.0, -56.0)], 2.6, INK);
        p.sh1(RED_L, 1.8, ell(0.0, -61.0, 4.4, 3.6));
        // the gallery and its rail
        p.sh1(STEEL_S, 2.4, rr(-34.0, -158.0, 68.0, 9.0, 4.0));
        // the lamp
        let glass = p.sh1(FLAME_L, 2.6, rr(-19.0, -192.0, 38.0, 34.0, 6.0));
        p.shade(GLOVE, &glass, &ell(wc * 9.0, -175.0, 11.0, 14.0));
        for x in [-7.0, 7.0] {
            p.path(&[vec2(x, -191.0), vec2(x, -159.0)], 1.8, INK);
        }
        for i in 0..8 {
            let x = -30.0 + i as f32 * 60.0 / 7.0;
            p.path(&[vec2(x, -157.0), vec2(x, -167.0)], 1.8, INK);
        }
        p.path(&[vec2(-32.0, -167.0), vec2(32.0, -167.0)], 2.4, INK);
        let cap = p.sh1(
            RED,
            2.8,
            blob(
                &[
                    (-26.0, -190.0),
                    (-19.0, -205.0),
                    (0.0, -214.0),
                    (19.0, -205.0),
                    (26.0, -190.0),
                    (0.0, -187.0),
                ],
                0.15,
            ),
        );
        p.shade(RED_S, &cap, &ell_r(17.0, -194.0, 13.0, 9.0, 0.5));
        p.sh1(GOLD, 2.0, ell(0.0, -216.0, 5.0, 5.0));
    });
}

/// A moth, about its lamp. `flap` in radians; `face` is the way it goes, 1 to the right.
pub fn moth(p: &mut Pen, flap: f32, face: f32) {
    let open = 0.35 + 0.65 * (trig::sin(flap) * 0.5 + 0.5);
    p.at(0.0, 0.0, 0.0, face, 1.0, |p| {
        for (x, lean, k) in [(1.0, 0.5, 0.8), (-2.0, -0.35, 1.0)] {
            p.at(x, -2.0, lean, 1.0, open * k, |p| {
                p.sh1(
                    if k < 1.0 { PLUM } else { Color::hex(0xcdb6e6) },
                    1.6,
                    blob(
                        &[
                            (0.0, 2.0),
                            (-9.0, -9.0),
                            (-3.0, -20.0),
                            (7.0, -15.0),
                            (5.0, 0.0),
                        ],
                        0.18,
                    ),
                );
            });
        }
        p.sh1(CREAM, 1.6, ell_r(0.0, 0.0, 8.0, 5.0, -0.2));
        p.sh1(CREAM, 1.6, ell(7.0, -3.0, 5.0, 4.8));
        p.eye_ink(8.0, -4.0, 2.4, 3.2, (0.5, 0.0), 1.0, 1.1);
        for lean in [0.0, 5.0] {
            p.line(
                &[
                    (7.0 + lean * 0.5, -7.0),
                    (9.0 + lean, -13.0),
                    (13.0 + lean, -14.0),
                ],
                1.5,
                INK,
            );
        }
    });
}

/// A small light that grows wild, where home has star flowers.
pub fn bellcup(p: &mut Pen, seed: u32) {
    let [cap, dark, spot] = GLOWS[seed as usize % 3];
    let sway = trig::sin(p.t * 1.2 + seed as f32) * 1.6;
    p.line(&[(0.0, 0.0), (1.0, -8.0), (sway, -14.0)], 3.0, INK);
    p.at(sway, -15.0, sway * 0.06, 1.0, 1.0, |p| {
        p.sh1(
            cap,
            1.5,
            blob(
                &[
                    (-6.0, -7.0),
                    (-4.6, 1.0),
                    (0.0, 3.0),
                    (4.6, 1.0),
                    (6.0, -7.0),
                    (0.0, -5.0),
                ],
                0.15,
            ),
        );
        p.fill(dark, &ell(0.0, -6.0, 4.6, 1.8));
        p.fill(spot, &ell(0.0, -8.0, 2.0, 2.0));
    });
}
