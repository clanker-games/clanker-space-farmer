//! What stands in the old mine under Roundabout and in the wet cave under Biscuit: the rails and
//! the cart on them, timber, lost luggage, pools, ferns, the spouts and the spring.

use crate::cart::Rails;
use crate::cave_art::Ore;
use crate::pen::{pal::*, *};
use crate::spouts::Spout;
use crate::view::hash;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const RUST: Color = Color::hex(0xc9643e);
const RUST_S: Color = Color::hex(0x98432c);
const TIMBER: Color = Color::hex(0x9c6b43);
const TIMBER_S: Color = Color::hex(0x71492e);
const FOAM: Color = Color::hex(0xe9f8fb);
pub const POOL: Color = Color::hex(0x5fb9cf);
const POOL_S: Color = Color::hex(0x3d8fae);
const FERN: Color = Color::hex(0x5c9d62);
const FERN_S: Color = Color::hex(0x3d7350);
const CLAY: Color = Color::hex(0xc98a63);
const CLAY_S: Color = Color::hex(0x9a5d44);

/// The rails on the floor. `seen` is whether a place is in the view.
/// `dim` how far a place is lost in the dark.
pub fn rails(
    p: &mut Pen,
    rails: &Rails,
    seen: &impl Fn(Vec2, f32) -> bool,
    dim: &impl Fn(Vec2) -> f32,
) {
    // across the rails, as the slanted floor shows it
    let across = |way: Vec2| vec2(-way.y, way.x * 0.62);
    let n = (rails.long / 34.0).round();
    for i in 0..n as u32 {
        let (at, way) = rails.at(i as f32 * rails.long / n);
        if !seen(at, 40.0) {
            continue;
        }
        p.gloom.1 = dim(at);
        let e = across(way) * (28.0 + hash(i, 61) * 4.0);
        // one here and there is loose
        let e = e + way * (hash(i, 62) - 0.5) * 7.0;
        p.path(&[at - e, at + e], 13.0, INK);
        p.path(&[at - e, at + e], 8.4, TIMBER_S);
        p.path(
            &[at - e + vec2(0.0, -1.5), at + e + vec2(0.0, -1.5)],
            3.4,
            TIMBER,
        );
    }
    let k = rails.line.len();
    let mut parts: Vec<(f32, Vec<Vec2>)> = Vec::new();
    for from in (0..k).step_by(14) {
        if !(from..=from + 14).any(|i| seen(rails.line[i % k], 30.0)) {
            continue;
        }
        for f in [-1.0, 1.0] {
            let line = (from..=from + 14).map(|i| {
                let (a, b) = (rails.line[i % k], rails.line[(i + 1) % k]);
                a + across((b - a).normalized()) * f * 17.0
            });
            parts.push((dim(rails.line[(from + 7) % k]), line.collect()));
        }
    }
    // the ink of all of it first, or it would show between one part and the next
    for (dim, line) in &parts {
        p.gloom.1 = *dim;
        p.path(line, 8.0, INK);
    }
    for (dim, line) in &parts {
        p.gloom.1 = *dim;
        p.path(line, 4.2, STEEL_S);
        let lit: Vec<Vec2> = line.iter().map(|&q| q - vec2(0.0, 1.1)).collect();
        p.path(&lit, 1.6, CREAM);
    }
}

/// The cart as it is drawn.
#[derive(Clone, Copy, Debug)]
pub struct Trolley {
    pub at: Vec2,
    pub way: Vec2,
    /// How far along the rails it is, and how fast it goes.
    pub s: f32,
    pub pace: f32,
    pub wild: bool,
    pub load: [u32; 3],
    /// Seconds since it ran into somebody, or was loaded or emptied.
    pub since: f32,
}

pub fn cart(p: &mut Pen, o: &Trolley) {
    let go = (o.pace / 200.0).min(1.0);
    let jog = trig::sin(o.s * TAU / 34.0) * 1.6 * go;
    let hit = wobble(o.since / 0.5, 2.0);
    let tall = 1.0 - hit * 0.16;
    let side = o.way.x.abs() > 0.62;
    let flip = if o.way.x < 0.0 { -1.0 } else { 1.0 };
    p.shadow(0.0, 5.0, if side { 54.0 } else { 38.0 }, 13.0);
    let lean = if side { o.way.y * 0.3 * flip } else { 0.0 };
    p.at(0.0, 0.0, lean, if side { flip } else { 1.0 }, 1.0, |p| {
        if side {
            from_the_side(p, o, jog, tall, go);
        } else {
            from_the_end(p, o, jog, tall, o.way.y > 0.0);
        }
    });
}

/// Ore over its edge, as much as it carries, or, wild, nothing but a loose shovel.
fn heap(p: &mut Pen, o: &Trolley, wide: f32, y: f32) {
    let n: u32 = o.load.iter().sum();
    if o.wild {
        p.at(wide * 0.4, y + 4.0, 0.5, 1.0, 1.0, |p| {
            p.line(&[(0.0, 14.0), (0.0, -30.0)], 7.6, INK);
            p.line(&[(0.0, 14.0), (0.0, -30.0)], 3.8, TIMBER);
            p.path(&[vec2(-8.0, -31.0), vec2(8.0, -31.0)], 8.0, INK);
            p.path(&[vec2(-7.0, -31.0), vec2(7.0, -31.0)], 3.8, RED);
        });
        return;
    }
    if n == 0 {
        return;
    }
    let full = (n as f32 / 10.0).clamp(0.25, 1.0);
    let lumps = (2.0 + full * 5.0) as usize;
    // which kind each lump is, by how much of it there is
    let kind = |i: usize| {
        let mut k = (i as u32 * n) / lumps as u32;
        for ore in Ore::BOONS {
            if k < o.load[ore as usize] {
                return ore;
            }
            k -= o.load[ore as usize];
        }
        Ore::BOONS[0]
    };
    for i in 0..lumps {
        let k = (i as f32 + 0.5) / lumps as f32 * 2.0 - 1.0;
        let up = (1.0 - k * k) * 15.0 * full + (i % 2) as f32 * 5.0;
        let [color, shade, _] = kind(i).colors();
        let r = 10.0 + hash(i as u32, 63) * 3.0;
        let at = vec2(k * wide * 0.8, y - up + 4.0);
        let gem = [
            (at.x - r, at.y + 2.0),
            (at.x - r * 0.5, at.y - r),
            (at.x + r * 0.6, at.y - r * 0.9),
            (at.x + r, at.y + 3.0),
            (at.x, at.y + r),
        ];
        let out = p.sh1(color, 2.2, poly(&gem));
        p.shade(
            shade,
            &out,
            &ell(at.x + r * 0.6, at.y + r * 0.4, r * 0.7, r),
        );
    }
}

fn wheel(p: &mut Pen, x: f32, y: f32, turn: f32) {
    p.sh1(STEEL_S, 2.4, ell(x, y, 10.5, 10.5));
    p.sh1(STEEL, 1.6, ell(x, y, 5.6, 5.6));
    for k in 0..2 {
        let e = Vec2::from_angle(turn + k as f32 * PI * 0.5) * 9.0;
        p.path(&[vec2(x, y) - e, vec2(x, y) + e], 2.2, INK);
    }
    p.fill(INK, &ell(x, y, 2.4, 2.4));
}

fn lantern(p: &mut Pen, at: Vec2, turn: f32) {
    p.at(at.x, at.y, turn, 1.0, 1.0, |p| {
        p.fill(GOLD_L.with_alpha(70), &ell(0.0, 9.0, 21.0, 21.0));
        p.line(&[(0.0, -4.0), (0.0, 1.0)], 3.0, INK);
        p.sh1(FLAME, 2.2, rr(-6.0, 2.0, 12.0, 15.0, 4.0));
        p.fill(GOLD_L, &ell(0.0, 10.0, 3.2, 4.6));
        p.sh1(STEEL_S, 1.8, rr(-8.0, 0.0, 16.0, 4.0, 1.6));
    });
}

fn from_the_side(p: &mut Pen, o: &Trolley, jog: f32, tall: f32, go: f32) {
    let t = p.t;
    // the wheels stay on the rails, and the tub rocks on them
    let turn = o.s / 10.5;
    p.sh1(STEEL_S, 2.2, rr(-42.0, -17.0, 84.0, 8.0, 3.0));
    let rock = trig::sin(o.s * TAU / 68.0) * 0.05 * go - go * 0.04;
    p.at(0.0, -14.0 - jog, rock, 1.0, tall, |p| {
        heap(p, o, 40.0, -46.0);
        let tub = p.sh1(
            RUST,
            2.8,
            poly(&[(-51.0, -46.0), (53.0, -46.0), (40.0, 0.0), (-38.0, 0.0)]),
        );
        p.shade(
            RUST_S,
            &tub,
            &poly(&[(-60.0, -14.0), (60.0, -22.0), (60.0, 9.0), (-60.0, 9.0)]),
        );
        let lip = p.sh1(STEEL, 2.4, rr(-55.0, -51.0, 112.0, 9.0, 4.0));
        p.shade(STEEL_S, &lip, &rr(-55.0, -46.0, 112.0, 6.0, 0.0));
        for x in [-36.0, 34.0] {
            p.fill(RUST_S, &ell(x, -36.0, 2.6, 2.6));
            p.fill(RUST_S, &ell(x * 0.9, -7.0, 2.6, 2.6));
        }
        face(p, o, vec2(12.0, -27.0), 0.8);
        // the bell behind, and the lantern before
        let ring = trig::sin(t * 24.0) * 0.3 * go;
        p.at(-51.0, -52.0, ring, 1.0, 1.0, bell);
        lantern(p, vec2(57.0, -46.0), -ring * 0.6);
    });
    for x in [-24.0, 24.0] {
        wheel(p, x, -7.0, turn);
    }
    if o.wild && go > 0.5 {
        // sparks off the wheels
        for i in 0..3 {
            let q = (t * 3.1 + i as f32 / 3.0).fract();
            let at = vec2(
                -34.0 - q * 30.0,
                -4.0 - trig::sin(q * PI) * (9.0 + i as f32 * 6.0),
            );
            p.path(&[at, at + vec2(7.0, -2.0)], 3.4, GOLD_L);
        }
    }
}

fn bell(p: &mut Pen) {
    p.sh1(GOLD_S, 1.6, ell(0.0, 3.0, 3.2, 3.2));
    let b = p.sh1(
        GOLD,
        2.0,
        blob(
            &[
                (-9.0, 1.0),
                (-6.0, -6.0),
                (-4.0, -13.0),
                (4.0, -13.0),
                (6.0, -6.0),
                (9.0, 1.0),
            ],
            0.12,
        ),
    );
    p.shade(GOLD_S, &b, &ell(5.0, -4.0, 4.0, 9.0));
}

fn from_the_end(p: &mut Pen, o: &Trolley, jog: f32, tall: f32, front: bool) {
    for f in [-1.0, 1.0] {
        p.sh1(STEEL_S, 2.2, rr(f * 17.0 - 4.5, -14.0, 9.0, 19.0, 3.0));
    }
    p.sh1(STEEL_S, 2.0, rr(-25.0, -15.0, 50.0, 7.0, 3.0));
    let rock = trig::sin(o.s * TAU / 68.0) * 0.04;
    p.at(0.0, -14.0 - jog, rock, 1.0, tall, |p| {
        heap(p, o, 27.0, -47.0);
        let tub = p.sh1(
            RUST,
            2.8,
            poly(&[(-37.0, -46.0), (37.0, -46.0), (27.0, 1.0), (-27.0, 1.0)]),
        );
        p.shade(
            RUST_S,
            &tub,
            &poly(&[(-60.0, -12.0), (60.0, -20.0), (60.0, 9.0), (-60.0, 9.0)]),
        );
        let lip = p.sh1(STEEL, 2.4, rr(-41.0, -51.0, 82.0, 9.0, 4.0));
        p.shade(STEEL_S, &lip, &rr(-41.0, -46.0, 82.0, 6.0, 0.0));
        if front {
            face(p, o, vec2(0.0, -27.0), 0.95);
        } else {
            for x in [-20.0, 20.0] {
                p.fill(RUST_S, &ell(x, -36.0, 2.6, 2.6));
                p.fill(RUST_S, &ell(x * 0.85, -7.0, 2.6, 2.6));
            }
            p.path(&[vec2(0.0, -30.0), vec2(0.0, -10.0)], 3.0, RUST_S);
        }
        p.at(-38.0, -52.0, trig::sin(p.t * 24.0) * 0.25, 1.0, 1.0, bell);
        if front {
            lantern(p, vec2(41.0, -47.0), 0.0);
        }
    });
}

/// What the cart thinks of it all.
fn face(p: &mut Pen, o: &Trolley, at: Vec2, size: f32) {
    let t = p.t;
    p.at(at.x, at.y, 0.0, size, size, |p| {
        let look = if o.wild { (0.7, 0.2) } else { (0.3, 0.1) };
        for f in [-1.0, 1.0] {
            let x = f * 13.0;
            if o.since < 0.5 && o.wild {
                p.sh1(GLOVE, 1.8, ell(x, -2.0, 9.0, 10.0));
                crate::pest_art::crosses(p, x, -2.0, 4.0);
                continue;
            }
            p.eye_ink(
                x,
                -2.0,
                if o.wild { 9.6 } else { 8.4 },
                if o.wild { 11.0 } else { 10.0 },
                look,
                if o.wild { 1.0 } else { blink(t, 4) },
                1.8,
            );
            if o.wild {
                p.path(
                    &[vec2(x + f * 9.0, -17.0), vec2(x - f * 6.0, -11.0)],
                    4.4,
                    INK,
                );
            }
        }
        if o.wild {
            // teeth on edge
            let m = p.sh1(GLOVE, 2.2, rr(-14.0, 11.0, 28.0, 10.0, 4.0));
            for x in [-7.0, 0.0, 7.0] {
                p.line(&[(x, 11.0), (x, 21.0)], 1.6, INK);
            }
            p.shade(GLOVE_S, &m, &rr(-14.0, 18.0, 30.0, 6.0, 0.0));
        } else {
            p.path(
                &spline(&[vec2(-10.0, 11.0), vec2(0.0, 17.0), vec2(10.0, 11.0)]),
                2.8,
                INK,
            );
        }
    });
}

/// A frame of timber against the wall, from the foot of it, `h` high.
pub fn frame(p: &mut Pen, h: f32, seed: u32) {
    let beam = |p: &mut Pen, a: Vec2, b: Vec2, w: f32| {
        p.path(&[a, b], w + 6.0, INK);
        p.path(&[a, b], w, TIMBER);
        let e = b - a;
        let side = vec2(-e.y, e.x).normalized() * w * 0.24;
        p.path(&[a + side, b + side], w * 0.4, TIMBER_S);
    };
    for f in [-1.0, 1.0] {
        beam(p, vec2(f * 40.0, 3.0), vec2(f * 36.0, 14.0 - h), 13.0);
        beam(p, vec2(f * 34.0, 44.0 - h), vec2(f * 17.0, 16.0 - h), 7.0);
    }
    beam(p, vec2(-56.0, 11.0 - h), vec2(56.0, 7.0 - h), 15.0);
    for (x, y) in [(-36.0, 11.0 - h), (36.0, 8.0 - h)] {
        p.sh1(STEEL, 1.4, ell(x, y, 3.4, 3.4));
    }
    // a lantern on it that burns still
    let sway = trig::sin(p.t * 1.9 + seed as f32) * 0.12;
    lantern(p, vec2(0.0, 20.0 - h), sway);
}

/// Bags nobody came back for.
pub fn luggage(p: &mut Pen, seed: u32) {
    p.shadow(0.0, 5.0, 46.0, 13.0);
    let case = |p: &mut Pen, at: Vec2, w: f32, h: f32, turn: f32, [main, shade]: [Color; 2]| {
        p.at(at.x, at.y, turn, 1.0, 1.0, |p| {
            p.path(
                &spline(&[
                    vec2(-9.0, -h),
                    vec2(-7.0, -h - 8.0),
                    vec2(7.0, -h - 8.0),
                    vec2(9.0, -h),
                ]),
                5.0,
                INK,
            );
            let b = p.sh1(main, 2.6, rr(-w, -h, w * 2.0, h, 6.0));
            p.shade(shade, &b, &rr(-w, -h * 0.34, w * 2.0, h, 0.0));
            for f in [-1.0, 1.0] {
                p.shade(CREAM, &b, &rr(f * w * 0.56 - 3.0, -h, 6.0, h, 0.0));
                p.sh1(GOLD, 1.4, rr(f * w * 0.56 - 4.0, -h * 0.62, 8.0, 7.0, 1.6));
            }
        });
    };
    let odd = seed.is_multiple_of(2);
    let (a, b) = if odd {
        ([BLUE, Color::hex(0x35619a)], [RED, RED_S])
    } else {
        ([TIMBER, TIMBER_S], [LEAF, FERN_S])
    };
    case(p, vec2(-7.0, 4.0), 37.0, 31.0, 0.0, a);
    case(p, vec2(6.0, -27.0), 27.0, 23.0, -0.05, b);
    // a hatbox, and an umbrella somebody will miss
    p.line(&[(46.0, 6.0), (37.0, -45.0)], 7.0, INK);
    p.line(&[(46.0, 6.0), (37.0, -45.0)], 3.0, Color::hex(0x8a5fa8));
    let hat = p.sh1(CREAM, 2.4, rr(20.0, -17.0, 29.0, 22.0, 5.0));
    p.shade(Color::hex(0xd8c49a), &hat, &rr(20.0, -5.0, 30.0, 12.0, 0.0));
    p.sh1(b[0], 2.0, rr(17.0, -21.0, 35.0, 8.0, 3.0));
    // the label on it
    p.at(-20.0, -10.0, 0.3, 1.0, 1.0, |p| {
        p.sh1(GLOVE, 1.4, rr(-6.0, -4.0, 12.0, 9.0, 1.4));
        p.line(&[(-3.0, 0.0), (3.0, 0.0)], 1.4, INK);
    });
}

/// Rings that go out over water from a drop now and then.
fn ripples(p: &mut Pen, r: Vec2, seed: u32) {
    for i in 0..2 {
        let q = (p.t * 0.4 + hash(seed, 64) + i as f32 * 0.5).fract();
        let at = vec2(
            (hash(seed + i, 65) - 0.5) * r.x * 0.7,
            (hash(seed + i, 66) - 0.5) * r.y * 0.5,
        );
        let k = 0.12 + q * 0.42;
        p.path(
            &closed(&ell(at.x, at.y, r.x * k, r.y * k)),
            2.6 * (1.0 - q),
            FOAM,
        );
    }
}

fn closed(line: &[Vec2]) -> Vec<Vec2> {
    let mut out = line.to_vec();
    out.extend(line.first());
    out
}

/// A pool one can walk through, flat on the floor.
pub fn pool(p: &mut Pen, seed: u32) {
    let k = |i: u32| 0.86 + hash(seed * 7 + i, 67) * 0.28;
    let edge: Vec<(f32, f32)> = (0..9)
        .map(|i| {
            let (s, c) = trig::sin_cos(i as f32 * TAU / 9.0);
            (c * 58.0 * k(i), s * 31.0 * k(i + 3))
        })
        .collect();
    let out = p.sh1(POOL_S, 3.0, blob(&edge, 0.16));
    p.shade(POOL, &out, &ell(-3.0, 6.0, 52.0, 25.0));
    p.shade(FOAM, &out, &ell_r(-26.0, -8.0, 13.0, 3.4, -0.2));
    ripples(p, vec2(52.0, 26.0), seed);
}

/// A tuft of fern, which likes it wet.
pub fn fern(p: &mut Pen, seed: u32) {
    p.shadow(0.0, 3.0, 26.0, 8.0);
    let sway = trig::sin(p.t * 1.1 + seed as f32) * 0.05;
    for i in [0, 4, 1, 3, 2] {
        let lean = (i as f32 - 2.0) * 0.52 + (hash(seed * 5 + i, 68) - 0.5) * 0.24 + sway;
        let long = 45.0 - (i as f32 - 2.0).abs() * 6.0;
        let (s, c) = trig::sin_cos(lean);
        let tip = vec2(s * long * 1.15, -c * long + lean.abs() * 11.0);
        let mid = vec2(s * long * 0.45, -long * 0.66);
        let line = spline(&spline(&[vec2(0.0, 1.0), mid, tip]));
        let half = |k: f32, w: f32| -> Vec<Vec2> {
            let n = line.len();
            let mut out = Vec::new();
            for side in [1.0, -1.0] {
                for j in 0..n {
                    let j = if side > 0.0 { j } else { n - 1 - j };
                    let u = j as f32 / (n - 1) as f32;
                    let e = line[(j + 1).min(n - 1)] - line[j.saturating_sub(1)];
                    let across = vec2(-e.y, e.x).normalized();
                    let wide = trig::sin((u * 0.92 + 0.06) * PI) * w;
                    // a saw's edge
                    let wide = wide * if j % 2 == 0 { 1.0 } else { k };
                    out.push(line[j] + across * side * wide);
                }
            }
            out
        };
        p.sh1(if i % 2 == 0 { FERN } else { FERN_S }, 2.2, half(0.74, 8.6));
        p.path(&line, 1.8, if i % 2 == 0 { FERN_S } else { FERN });
    }
}

/// A spout in the floor, and, once the cave is calm, only a small spring.
pub fn spout(p: &mut Pen, at: Spout, calm: bool) {
    let t = p.t;
    let ring = p.sh1(
        CLAY,
        2.8,
        blob(
            &[
                (-37.0, 0.0),
                (-26.0, -13.0),
                (0.0, -18.0),
                (26.0, -13.0),
                (37.0, 0.0),
                (26.0, 15.0),
                (0.0, 20.0),
                (-26.0, 15.0),
            ],
            0.16,
        ),
    );
    p.shade(CLAY_S, &ring, &ell(6.0, 14.0, 36.0, 10.0));
    let mouth = p.sh1(POOL_S, 2.2, ell(0.0, -1.0, 24.0, 11.0));
    p.shade(POOL, &mouth, &ell(-2.0, 2.0, 20.0, 7.6));
    if calm {
        ripples(p, vec2(22.0, 9.0), 3);
        return;
    }
    match at {
        Spout::Still(_) => {}
        Spout::Bubbles(u) => {
            // more and more of them, and a lid of water that swells
            let swell = p.sh1(POOL, 2.4, ell(0.0, -2.0 - u * 6.0, 22.0, 9.0 + u * 8.0));
            p.shade(FOAM, &swell, &ell(-8.0, -7.0 - u * 9.0, 6.0, 3.0));
            for i in 0..3 + (u * 5.0) as u32 {
                let q = (t * (1.3 + hash(i, 72)) + hash(i, 73)).fract();
                let x = (hash(i, 74) - 0.5) * 48.0;
                let r = (2.6 + hash(i, 75) * 4.0) * (0.6 + u * 0.6);
                p.sh1(FOAM, 1.8, ell(x, -6.0 - q * (16.0 + u * 26.0), r, r));
            }
        }
        Spout::Blows(u) => column(
            p,
            128.0 * trig::sin((u * 1.06).min(1.0) * PI).max(0.0).sqrt(),
            21.0,
        ),
    }
}

/// A column of water, `h` high.
fn column(p: &mut Pen, h: f32, w: f32) {
    let t = p.t;
    if h < 24.0 {
        for i in 0..3 {
            let x = (i as f32 - 1.0) * w * 0.6;
            p.sh1(FOAM, 1.8, ell(x, -h * 0.3, 8.0, 5.0 + h * 0.3));
        }
        return;
    }
    let shake = |k: f32| trig::sin(t * 31.0 + k * 5.0) * 2.4;
    let side = |f: f32| {
        [
            (f * (w + 6.0), 3.0),
            (f * (w * 0.82) + shake(1.0), -h * 0.35),
            (f * (w * 0.86) + shake(2.0), -h * 0.7),
            (f * (w * 1.4) + shake(3.0), -h * 0.92),
        ]
    };
    let mut out: Vec<(f32, f32)> = side(-1.0).to_vec();
    out.push((0.0, -h - 9.0 + shake(4.0)));
    out.extend(side(1.0).into_iter().rev());
    let body = p.sh1(POOL, 2.8, blob(&out, 0.14));
    p.shade(POOL_S, &body, &rr(w * 0.3, -h, w * 0.5, h, 0.0));
    p.shade(
        FOAM,
        &body,
        &rr(-w * 0.62, -h * 0.94, w * 0.34, h * 0.86, 0.0),
    );
    // it falls back in drops, and foams where it comes up
    for i in 0..7u32 {
        let q = (t * 1.9 + hash(i, 76)).fract();
        let f = if i % 2 == 0 { -1.0 } else { 1.0 };
        let far = w + q * (26.0 + hash(i, 77) * 26.0);
        let y = -h * 0.96 + q * q * h - trig::sin(q * PI) * 20.0;
        p.sh1(POOL, 1.8, ell(f * far, y, 4.0, 6.4));
    }
    for i in 0..5 {
        let x = (i as f32 - 2.0) * w * 0.55;
        p.sh1(FOAM, 1.8, ell(x, 3.0 + shake(x), 8.0, 6.0));
    }
}

/// The basin of the spring that the toad sits on, flat on the floor.
pub fn basin(p: &mut Pen) {
    let edge: Vec<(f32, f32)> = (0..12)
        .map(|i| {
            let (s, c) = trig::sin_cos(i as f32 * TAU / 12.0);
            let k = 0.94 + hash(i, 78) * 0.12;
            (c * 112.0 * k, 2.0 + s * 54.0 * k)
        })
        .collect();
    let ring = p.sh1(CLAY, 3.0, blob(&edge, 0.16));
    p.shade(CLAY_S, &ring, &ell(10.0, 44.0, 104.0, 24.0));
    let water = p.sh1(POOL_S, 2.6, ell(0.0, 0.0, 90.0, 40.0));
    p.shade(POOL, &water, &ell(-4.0, 6.0, 82.0, 33.0));
    p.shade(FOAM, &water, &ell_r(-46.0, -14.0, 18.0, 4.0, -0.2));
    ripples(p, vec2(84.0, 36.0), 9);
}

/// The spring let go: up out of its basin as high as it can. `on` is how far it has come.
pub fn spring(p: &mut Pen, on: f32) {
    let k = ease(on);
    let breath = 1.0 + trig::sin(p.t * 2.2) * 0.05;
    column(p, 92.0 * k * breath, 17.0);
    if k > 0.6 {
        // her duck, which she left after all
        let (s, c) = trig::sin_cos(p.t * 0.5);
        let at = vec2(c * 60.0, 13.0 + s * 9.0);
        let flip = if s > 0.0 { -1.0 } else { 1.0 };
        let bob = trig::sin(p.t * 3.0);
        p.at(
            at.x,
            at.y + bob,
            bob * 0.08,
            flip * 0.8,
            0.8,
            crate::boss_art::duck,
        );
    }
}

/// The bin by the rock where the cart tips its ore: how much is in it shows.
pub fn bin(p: &mut Pen, on: bool, since: f32) {
    p.shadow(0.0, 4.0, 44.0, 12.0);
    let hop = 1.0 - wobble(since / 0.5, 2.0) * 0.12;
    p.at(0.0, 0.0, 0.0, 1.0, hop, |p| {
        if on {
            for (i, ore) in Ore::BOONS.into_iter().enumerate() {
                let [color, shade, _] = ore.colors();
                let x = (i as f32 - 1.0) * 19.0;
                let out = p.sh1(color, 2.2, ell(x, -38.0 - (i % 2) as f32 * 5.0, 12.0, 11.0));
                p.shade(shade, &out, &ell(x + 5.0, -32.0, 9.0, 8.0));
            }
        }
        let b = p.sh1(
            TIMBER,
            2.8,
            poly(&[(-39.0, -36.0), (39.0, -36.0), (34.0, 5.0), (-34.0, 5.0)]),
        );
        p.shade(
            TIMBER_S,
            &b,
            &poly(&[(-50.0, -8.0), (50.0, -12.0), (50.0, 9.0), (-50.0, 9.0)]),
        );
        for y in [-23.0, -9.0] {
            p.line(&[(-35.0, y), (35.0, y)], 2.0, TIMBER_S);
        }
        for f in [-1.0, 1.0] {
            p.sh1(STEEL, 1.8, rr(f * 30.0 - 4.0, -39.0, 8.0, 46.0, 2.0));
        }
        // a wheel painted on it, like the one on the mole's cap
        p.sh1(CREAM, 2.0, ell(0.0, -16.0, 11.0, 11.0));
        p.fill(CAPS, &ell(0.0, -16.0, 5.0, 5.0));
        if !on {
            // shut, until there is something to put in it
            p.sh1(TIMBER, 2.4, rr(-43.0, -44.0, 86.0, 10.0, 4.0));
        }
    });
}

const CAPS: Color = Color::hex(0x3f5a8c);
