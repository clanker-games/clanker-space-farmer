//! The young ones of the caves under Roundabout and Biscuit: a mole's pupil in a pot of a
//! helmet, and a small toad.

use crate::pen::{pal::*, *};
use crate::pest_art::{Antic, Critter, crosses};
use crate::view::hash;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

pub const MOLE: Color = Color::hex(0xa07a6a);
pub const MOLE_S: Color = Color::hex(0x745347);
pub const TOAD: Color = Color::hex(0x9ccb5c);
pub const TOAD_S: Color = Color::hex(0x679a42);
const TOAD_L: Color = Color::hex(0xcfeb96);
const NOSE: Color = Color::hex(0xf2a2a0);
const NOSE_S: Color = Color::hex(0xd07a80);
const DIRT: Color = Color::hex(0x8a6655);
const DIRT_S: Color = Color::hex(0x63463c);
const DIRT_L: Color = Color::hex(0xb08a70);

/// Three stars that go round over a head.
pub(crate) fn dizzy(p: &mut Pen, at: Vec2, wide: f32, size: f32, seed: f32) {
    for i in 0..3 {
        let a = p.t * 5.0 + i as f32 * TAU / 3.0 + seed;
        let (s, c) = trig::sin_cos(a);
        let q = at + vec2(c * wide, s * wide * 0.26);
        let star: Vec<Vec2> = (0..10)
            .map(|j| {
                q + Vec2::from_angle(j as f32 * PI / 5.0 + a)
                    * if j % 2 == 0 { size } else { size * 0.44 }
            })
            .collect();
        p.sh1(GOLD_L, 1.5, star);
    }
}

/// A heap of earth that something is under, or has just come out of: `w` to either side and `h`
/// high. `stir` is how much its clods jump.
pub(crate) fn mound(p: &mut Pen, w: f32, h: f32, stir: f32, seed: u32) {
    let t = p.t;
    p.shadow(0.0, 2.0, w * 1.12, w * 0.27);
    let heap = p.sh1(
        DIRT,
        2.6,
        blob(
            &[
                (-w, 1.0),
                (-w * 0.74, -h * 0.55),
                (-w * 0.3, -h * 0.96),
                (w * 0.24, -h),
                (w * 0.7, -h * 0.6),
                (w, 1.0),
                (w * 0.5, w * 0.2),
                (-w * 0.5, w * 0.2),
            ],
            0.15,
        ),
    );
    p.shade(
        DIRT_S,
        &heap,
        &ell_r(w * 0.5, w * 0.06, w * 0.86, h * 0.42, -0.2),
    );
    p.fill(
        DIRT_L,
        &ell_r(-w * 0.34, -h * 0.66, w * 0.2, h * 0.11, -0.4),
    );
    // clods round its foot, and off it
    for i in 0..6 {
        let (s, c) = trig::sin_cos(i as f32 * 1.05 + 0.5);
        let r = (2.8 + hash(i + seed, 81) * 3.2) * (w / 34.0).sqrt();
        let jump = (trig::sin(t * 21.0 + i as f32 * 2.3) * stir).max(0.0) * w * 0.5;
        let at = vec2(c * w * 1.04, s * w * 0.27 - jump);
        p.sh1(DIRT, 1.8, ell(at.x, at.y, r * 1.2, r));
    }
}

/// Cracks that open in the ground where something is about to come up.
pub(crate) fn cracks(p: &mut Pen, r: Vec2, open: f32) {
    let k = ease(open);
    for i in 0..9 {
        let a = i as f32 * TAU / 9.0 + 0.2;
        let (s, c) = trig::sin_cos(a);
        let at = |far: f32, off: f32| vec2((c * far - s * off) * r.x, (s * far + c * off) * r.y);
        let far = 0.45 + 0.55 * k * (0.75 + hash(i, 83) * 0.25);
        p.path(
            &[
                at(0.4, 0.0),
                at(0.4 + (far - 0.4) * 0.5, 0.07),
                at(far, -0.03),
            ],
            1.6 + k * 2.4,
            INK.with_alpha(170),
        );
    }
}

/// A digger's hand: broad, pale, and all claws.
fn paddle(p: &mut Pen, at: Vec2, turn: f32, size: f32) {
    p.at(at.x, at.y, turn, size, size, |p| {
        for i in 0..4 {
            let a = (i as f32 - 1.5) * 0.36;
            p.at(0.0, 0.0, a, 1.0, 1.0, |p| {
                p.sh1(
                    GLOVE,
                    1.6,
                    blob(&[(-2.6, -5.0), (0.0, -14.0), (2.6, -5.0), (0.0, 0.0)], 0.1),
                );
            });
        }
        let palm = p.sh1(NOSE, 1.8, ell(0.0, -1.0, 7.6, 6.8));
        p.shade(NOSE_S, &palm, &ell(2.4, 3.0, 7.0, 3.6));
    });
}

/// Its head and shoulders, its foot at 0: what comes out of the ground.
fn head(p: &mut Pen, o: &Critter, upset: bool, gape: f32) {
    let t = p.t + o.seed as f32 * 0.4;
    let body = p.sh1(
        MOLE,
        2.4,
        blob(
            &[
                (-19.0, 4.0),
                (-20.0, -14.0),
                (-12.0, -31.0),
                (0.0, -36.0),
                (12.0, -31.0),
                (20.0, -14.0),
                (19.0, 4.0),
            ],
            0.15,
        ),
    );
    p.shade(MOLE_S, &body, &ell_r(15.0, -8.0, 9.0, 24.0, 0.2));
    p.shade(CREAM, &body, &ell(0.0, 3.0, 11.0, 12.0));
    // eyes that see next to nothing
    for f in [-1.0, 1.0] {
        let x = f * 8.4;
        if upset {
            crosses(p, x, -23.0, 2.8);
        } else {
            p.path(
                &spline(&[vec2(x - 3.6, -22.0), vec2(x, -24.6), vec2(x + 3.6, -22.0)]),
                2.6,
                INK,
            );
            p.path(
                &[vec2(x + f * 5.0, -29.6), vec2(x - f * 3.4, -26.6)],
                2.6,
                INK,
            );
        }
    }
    if gape > 0.0 {
        let m = p.sh1(MOUTH, 1.6, ell(0.0, -7.4, 6.0, 2.0 + gape * 3.4));
        p.shade(GLOVE, &m, &rr(-3.0, -13.0, 6.0, 5.0, 0.6));
    } else {
        p.line(&[(-5.0, -8.0), (0.0, -6.0), (5.0, -8.0)], 2.0, INK);
        p.sh1(GLOVE, 1.2, rr(-2.6, -7.4, 5.2, 4.6, 0.8));
    }
    // the nose, which does all the looking
    let sniff = trig::sin(t * 9.0) * if upset { 0.0 } else { 0.9 };
    let nose = p.sh1(NOSE, 2.0, ell(o.way.x * 3.0, -15.0 + sniff, 7.6, 6.0));
    p.shade(
        NOSE_S,
        &nose,
        &ell(o.way.x * 3.0 + 2.0, -11.6 + sniff, 6.6, 3.0),
    );
    p.fill(GLOVE, &ell(o.way.x * 3.0 - 2.4, -17.4 + sniff, 1.8, 1.3));
    pot(p, vec2(0.0, -31.0), if upset { 0.34 } else { 0.05 });
}

/// The pot it wears, with a candle end on top.
fn pot(p: &mut Pen, at: Vec2, turn: f32) {
    let t = p.t;
    p.at(at.x, at.y, turn, 1.0, 1.0, |p| {
        p.path(&[vec2(14.0, 0.0), vec2(26.0, 2.0)], 6.4, INK);
        p.path(&[vec2(14.0, 0.0), vec2(26.0, 2.0)], 3.0, STEEL_S);
        let pan = p.sh1(
            STEEL,
            2.2,
            blob(
                &[
                    (-17.0, 3.0),
                    (-16.0, -9.0),
                    (-8.0, -14.0),
                    (8.0, -14.0),
                    (16.0, -9.0),
                    (17.0, 3.0),
                    (0.0, 5.0),
                ],
                0.12,
            ),
        );
        p.shade(STEEL_S, &pan, &ell_r(12.0, -3.0, 7.0, 14.0, 0.2));
        p.fill(GLOVE, &ell_r(-9.0, -8.0, 3.0, 1.7, -0.6));
        p.sh1(CREAM, 1.5, rr(-3.4, -22.0, 6.8, 9.0, 1.6));
        let lick = trig::sin(t * 11.0) * 1.2;
        p.sh1(
            FLAME,
            1.4,
            blob(
                &[
                    (0.0, -33.0 + lick),
                    (3.8, -26.0),
                    (0.0, -21.6),
                    (-3.8, -26.0),
                ],
                0.14,
            ),
        );
        p.fill(FLAME_L, &ell(0.0, -25.0, 1.6, 2.4));
    });
}

pub fn digger(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.4;
    match o.act {
        Antic::Out | Antic::Off => {
            // all of it, feet and all
            let turn = if o.act == Antic::Off {
                o.u * 12.0 * if o.way.x < 0.0 { -1.0 } else { 1.0 }
            } else {
                trig::sin(o.u * PI) * 0.4
            };
            p.at(0.0, -o.high - 18.0, turn, 1.0, 1.0, |p| {
                for f in [-1.0, 1.0] {
                    p.sh1(NOSE, 1.8, ell(f * 9.0, 20.0, 7.0, 4.0));
                    paddle(p, vec2(f * 23.0, 2.0), f * 1.1, 0.8);
                }
                p.at(0.0, 16.0, 0.0, 1.0, 1.0, |p| {
                    head(p, o, o.act == Antic::Off, 0.6);
                });
            });
        }
        Antic::Roam => {
            // a heap that goes along, with the pot on it, and what it threw up behind
            let way = if o.stride.length() > 1.0 {
                o.stride.normalized()
            } else {
                Vec2::ZERO
            };
            for i in 1..4 {
                let back = way * (-(i as f32) * 19.0 - (o.walked.fract()) * 10.0);
                let r = 9.0 - i as f32 * 2.0;
                p.sh1(DIRT_S, 1.6, ell(back.x, back.y * 0.8, r * 1.4, r * 0.7));
            }
            let jog = trig::sin(o.walked * TAU).abs() * 2.6;
            p.at(0.0, 0.0, 0.0, 1.0, 1.0, |p| {
                pot(p, vec2(0.0, -15.0 - jog), trig::sin(o.walked * TAU) * 0.14);
                mound(p, 25.0, 17.0 + jog, 0.35, o.seed);
            });
        }
        Antic::Crouch => {
            cracks(p, vec2(50.0, 31.0), o.u * 1.2);
            let shake = trig::sin(t * 50.0) * 2.2 * o.u;
            p.at(shake, 0.0, 0.0, 1.0, 1.0, |p| {
                mound(p, 24.0 + o.u * 6.0, 13.0 + o.u * 9.0, 0.4 + o.u, o.seed);
            });
        }
        Antic::Dash | Antic::Flat => {
            let upset = o.act == Antic::Flat;
            // up like a cork, and later down again
            let up = if upset {
                1.0 - ease((o.u - 0.88) / 0.12)
            } else {
                pop(o.u * 2.2)
            };
            let sway = if upset {
                trig::sin(t * 5.0) * 0.16
            } else {
                0.0
            };
            for k in 0..5 {
                if upset {
                    break;
                }
                // clods all over
                let (s, c) = trig::sin_cos(k as f32 * 1.26 + 0.4);
                let at = vec2(
                    c * (18.0 + o.u * 46.0),
                    -trig::sin(o.u * PI) * 46.0 + s * 14.0,
                );
                p.sh1(DIRT, 1.7, ell(at.x, at.y, 5.0, 4.0));
            }
            p.at(0.0, -28.0, sway, 1.0, 1.0, |p| {
                let (wave, high) = if upset {
                    (trig::sin(t * 8.0) * 4.0, 3.0)
                } else {
                    (0.0, -26.0)
                };
                p.at(0.0, 30.0, 0.0, 1.0, up.max(0.1), |p| {
                    for f in [-1.0, 1.0] {
                        let hand = vec2(f * 27.0, -10.0 + high + wave * f);
                        let arm = spline(&[vec2(f * 13.0, -8.0), vec2(f * 25.0, -4.0), hand]);
                        p.path(&arm, 10.0, INK);
                        p.path(&arm, 5.8, MOLE);
                        paddle(p, hand, f * if upset { 1.2 } else { 0.3 }, 0.92);
                    }
                    head(p, o, upset, if upset { 0.5 } else { 1.0 });
                });
            });
            // the edge of its hole, before it
            let rim = [
                (-31.0, 0.0),
                (-20.0, -5.0),
                (0.0, 0.0),
                (20.0, -5.0),
                (31.0, 0.0),
                (18.0, 10.0),
                (-18.0, 10.0),
            ];
            let rim = p.sh1(DIRT, 2.4, blob(&rim, 0.15));
            p.shade(DIRT_S, &rim, &ell(6.0, 9.0, 26.0, 4.6));
            if upset {
                dizzy(p, vec2(0.0, -66.0 * up), 20.0, 5.2, o.seed as f32);
            }
        }
    }
}

pub fn hopper(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.33;
    let b = bounce(t * 0.8);
    let flat = o.act == Antic::Flat;
    let upset = flat || o.act == Antic::Off;
    // off the ground its legs trail
    let air = match o.act {
        Antic::Dash => 1.0,
        Antic::Off => 0.8,
        _ => ease(o.high / 18.0),
    };
    let (wide, tall, down) = match o.act {
        Antic::Crouch => {
            let [w, h, d] = keys(
                o.u,
                &[
                    (0.0, [1.0, 1.0, 0.0]),
                    (0.5, [1.22, 0.7, 2.0]),
                    (0.85, [1.26, 0.64, 3.0]),
                    (1.0, [0.9, 1.15, 0.0]),
                ],
            );
            (w, h, d)
        }
        Antic::Dash => (0.88, 1.16, 0.0),
        Antic::Flat => {
            let k = ease(o.u * 7.0) - ease((o.u - 0.86) / 0.14);
            (1.0 + 0.36 * k, 1.0 - 0.5 * k, 3.0 * k)
        }
        _ => (
            1.0 - air * 0.08,
            1.0 + air * 0.1 + b * 0.03 * (1.0 - air),
            0.0,
        ),
    };
    let turn = match o.act {
        Antic::Off => o.u * 12.0 * if o.way.x < 0.0 { -1.0 } else { 1.0 },
        Antic::Dash => o.way.x * (0.5 - o.u) * 0.9,
        _ => 0.0,
    };
    p.at(0.0, -o.high - 16.0, turn, 1.0, 1.0, |p| {
        // the long legs, folded or trailing; the ground is 16 under it
        for f in [-1.0, 1.0] {
            let hip = vec2(f * 13.0, 6.0 + down);
            let knee = vec2(f * (27.0 - air * 8.0), 0.0 + down + air * 14.0);
            let foot = if flat {
                let kick = trig::sin(t * 12.0 + f) * 2.0;
                vec2(f * 38.0, 14.0 + kick)
            } else {
                vec2(f * (21.0 - air * 4.0), 15.0 + air * 15.0)
            };
            let leg = spline(&spline(&[hip, knee, foot]));
            p.path(&leg, 11.0, INK);
            p.path(&leg, 6.6, TOAD_S);
            for i in [-1.0, 0.0, 1.0] {
                let toe = foot + vec2(f * 3.0 + i * 5.0, 2.0 + air * 3.0);
                p.sh1(TOAD, 1.5, ell(toe.x, toe.y, 3.4, 2.8));
            }
        }
        for f in [-1.0, 1.0] {
            // short arms before it, or thrown up
            let hand = if air > 0.5 {
                vec2(f * 25.0, -10.0)
            } else {
                vec2(f * 10.0, 15.0)
            };
            let arm = [vec2(f * 13.0, 3.0 + down), hand];
            p.path(&arm, 8.0, INK);
            p.path(&arm, 4.2, TOAD);
        }
        p.at(0.0, 13.0, 0.0, wide, tall, |p| {
            // its eyes stand on top
            for f in [-1.0, 1.0] {
                let lid = p.sh1(TOAD, 2.2, ell(f * 10.6, -35.0, 8.6, 8.6));
                p.shade(TOAD_S, &lid, &ell(f * 10.6 + 4.0, -31.0, 6.0, 7.0));
            }
            let body = p.sh1(
                TOAD,
                2.5,
                blob(
                    &[
                        (-21.0, -2.0),
                        (-22.0, -20.0),
                        (-12.0, -31.0),
                        (12.0, -31.0),
                        (22.0, -20.0),
                        (21.0, -2.0),
                        (0.0, 3.0),
                    ],
                    0.16,
                ),
            );
            p.shade(TOAD_S, &body, &ell_r(17.0, -8.0, 9.0, 18.0, 0.2));
            p.shade(CREAM, &body, &ell(0.0, 0.0, 14.0, 11.0));
            for (x, y) in [(-14.0, -23.0), (15.0, -25.0), (-17.0, -14.0)] {
                p.fill(TOAD_L, &ell(x, y, 2.4, 1.9));
            }
            for f in [-1.0, 1.0] {
                let x = f * 10.6;
                if upset {
                    p.sh1(GLOVE, 1.6, ell(x, -36.0, 6.0, 6.0));
                    crosses(p, x, -36.0, 2.6);
                    continue;
                }
                let big = if o.act == Antic::Crouch { 1.16 } else { 1.0 };
                p.eye_ink(
                    x,
                    -36.0,
                    6.0 * big,
                    6.4 * big,
                    (o.way.x * 0.8, 0.2 + o.way.y * 0.5),
                    blink(t, o.seed + 9),
                    1.6,
                );
            }
            if flat {
                p.line(&[(-10.0, -16.0), (0.0, -13.0), (10.0, -16.0)], 2.2, INK);
                p.sh1(TONGUE, 1.6, ell(5.0, -9.6, 4.0, 5.4));
            } else if matches!(o.act, Antic::Dash | Antic::Off) {
                let m = p.sh1(MOUTH, 1.8, ell(0.0, -16.0, 11.0, 6.4));
                p.shade(TONGUE, &m, &ell(0.0, -11.6, 7.0, 3.6));
            } else {
                // a mouth right across, and a throat that never rests
                p.path(
                    &spline(&[vec2(-14.0, -19.0), vec2(0.0, -14.6), vec2(14.0, -19.0)]),
                    2.4,
                    INK,
                );
                let r = 5.0
                    + (trig::sin(t * 8.0) * 1.4).max(0.0)
                    + if o.act == Antic::Crouch {
                        o.u * 3.0
                    } else {
                        0.0
                    };
                p.fill(GLOVE_S, &ell(0.0, -8.0, r * 1.2, r * 0.7));
            }
        });
    });
    if flat {
        dizzy(p, vec2(0.0, -48.0), 20.0, 5.2, o.seed as f32);
    }
}
