//! The farmer: a white space suit under denim overalls, a straw hat on a glass helmet.

use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::PI;

const HAIR: Color = Color::hex(0x8a5230);
const HAIR_S: Color = Color::hex(0x6b3d22);
const BOOT: Color = Color::hex(0x6b4a3a);
const BOOT_S: Color = Color::hex(0x4c3327);

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Front,
    Back,
    /// Facing right; mirror it for left.
    Side,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    None,
    /// Bent to a chore.
    Work,
    Wave,
    /// Holding a load over the head.
    Carry,
    /// At a steering wheel.
    Drive,
}

pub struct Farmer {
    pub view: View,
    /// The walk's phase, in radians, and how much of a walk it is, 0 to 1.
    pub phase: f32,
    pub moving: f32,
    pub act: Act,
}

fn shoe(p: &mut Pen, x: f32, y: f32, side: bool, front: bool, rot: f32) {
    p.at(x, y, rot, 1.0, 1.0, |p| {
        if side {
            p.sh(
                BOOT,
                2.0,
                &[
                    ell(6.0, -4.4, 8.0, 5.2),
                    ell(-2.0, -5.0, 6.0, 5.4),
                    rr(-7.4, -4.6, 21.0, 4.6, 2.0),
                ],
            );
            p.fill(BOOT_S, &rr(-7.4, -2.4, 21.0, 2.4, 1.2));
            p.fill(CREAM, &ell_r(8.0, -7.0, 2.6, 1.3, 0.2));
        } else {
            let out = p.sh1(BOOT, 2.0, ell(0.0, -4.6, 7.6, 5.6));
            p.shade(BOOT_S, &out, &rr(-10.0, -2.4, 24.0, 6.0, 0.0));
            if front {
                p.fill(CREAM, &ell(-1.8, -7.0, 2.4, 1.3));
            }
        }
    });
}

pub fn farmer(p: &mut Pen, f: &Farmer) {
    let t = p.t;
    let (side, back) = (f.view == View::Side, f.view == View::Back);
    let (ph, a) = (f.phase, f.moving);
    let (s, c) = trig::sin_cos(ph);
    let sg = bounce(t) * (1.0 - a);
    let driving = f.act == Act::Drive;
    if !driving {
        p.shadow(0.0, 0.0, 21.0, 6.5);
    }
    let stoop = if f.act == Act::Work { 5.0 } else { 0.0 };
    let bob = -s.abs() * 5.0 * a + sg * 1.1 + stoop;
    let sq = 1.0 + (s.abs() - 0.5) * 0.07 * a - sg * 0.02;
    let lift = |v: f32| -v.max(0.0) * 11.0 * a;
    let feet = if side {
        [
            (c * 15.0 * a - 1.0 - (1.0 - a) * 5.0, lift(s)),
            (-c * 15.0 * a - 1.0 + (1.0 - a) * 6.0, lift(-s)),
        ]
    } else {
        [(-8.5, lift(s)), (8.5, lift(-s))]
    };
    let hip = -25.0 + bob;
    let sho = -49.0 * sq + bob;
    let leg = |p: &mut Pen, i: usize| {
        let (fx, fy) = feet[i];
        let sign = if i == 1 { 1.0 } else { -1.0 };
        let hx = if side { 1.5 * sign } else { 6.0 * sign };
        p.hose(
            (hx, hip),
            (fx, fy - 7.0),
            25.0,
            if side { 1.0 } else { sign * 0.8 },
            7.4,
            Some(SUIT),
        );
        let up = if i == 0 { s } else { -s };
        shoe(
            p,
            fx,
            fy,
            side,
            !back,
            if side { -up.max(0.0) * 0.5 * a } else { 0.0 },
        );
    };
    let arm = |p: &mut Pen, i: usize| {
        let out = if i == 1 { 1.0 } else { -1.0 };
        let swing = if i == 1 { c } else { -c };
        let rise = if i == 0 { s } else { -s };
        let sx = if side { 0.0 } else { 12.0 * out };
        let (mut hx, mut hy, mut an, mut hand) = if side {
            (
                swing * 19.0 * a + 6.0,
                sho + 23.0 - c.abs() * 7.0 * a + sg,
                1.0 - swing * 0.8 * a,
                Hand::Open,
            )
        } else {
            (
                out * (22.0 + s * 2.0 * a),
                sho + 23.0 - rise * 9.0 * a + sg,
                PI / 2.0 - out * 0.35,
                Hand::Open,
            )
        };
        let mut bend = if side { -1.0 } else { -out };
        match f.act {
            Act::Wave if i == 1 => {
                (hx, hy, an) = (
                    if side { 20.0 } else { 25.0 },
                    sho - 24.0,
                    -PI / 2.0 + trig::sin(t * 12.0) * 0.4,
                );
            }
            Act::Work => {
                (hx, hy, an, hand) = (
                    if side { 24.0 } else { out * 10.0 },
                    sho + 25.0,
                    if side { 0.9 } else { PI / 2.0 },
                    Hand::Hold,
                );
            }
            Act::Carry => {
                (hx, hy, an, hand) = (
                    if side { 4.0 + out * 9.0 } else { out * 19.0 },
                    sho - 50.0,
                    -PI / 2.0,
                    Hand::Hold,
                );
                bend = out;
            }
            Act::Drive => {
                (hx, hy, an, hand) = (
                    if side { 21.0 } else { out * 9.0 },
                    sho + 13.0,
                    0.2,
                    Hand::Fist,
                );
            }
            _ => {}
        }
        let length = if f.act == Act::Carry { 56.0 } else { 27.0 };
        p.hose((sx, sho + 1.0), (hx, hy), length, bend, 6.8, Some(SUIT));
        p.glove(hx, hy, an, 1.0, out < 0.0 || side, hand, RED);
    };
    if side {
        arm(p, 0);
    } else if back {
        arm(p, 0);
        arm(p, 1);
    }
    if !driving {
        leg(p, 0);
        leg(p, 1);
    }
    let lean = if side {
        0.05 * a + stoop * 0.02
    } else {
        s * 0.06 * a
    };
    let thin = 1.0 / sq.sqrt();
    p.at(0.0, bob, lean, thin, sq, |p| {
        if side {
            p.sh1(TEAL, 2.2, rr(-19.0, -50.0, 11.0, 21.0, 5.0));
        }
        let body = p.sh1(
            DENIM,
            2.4,
            blob(
                &[
                    (-13.0, -52.0),
                    (0.0, -54.0),
                    (13.0, -52.0),
                    (15.0, -34.0),
                    (12.0, -23.0),
                    (0.0, -21.0),
                    (-12.0, -23.0),
                    (-15.0, -34.0),
                ],
                0.17,
            ),
        );
        p.shade(
            SUIT,
            &body,
            &rr(-20.0, -60.0, 40.0, if back { 13.0 } else { 17.0 }, 0.0),
        );
        if side {
            p.fill(DENIM, &rr(-4.0, -52.0, 5.4, 12.0, 0.0));
        } else if !back {
            p.fill(DENIM, &rr(-8.0, -47.0, 16.0, 12.0, 2.0));
            p.fill(DENIM, &rr(-10.0, -52.4, 4.6, 12.0, 0.0));
            p.fill(DENIM, &rr(5.4, -52.4, 4.6, 12.0, 0.0));
        }
        p.shade(DENIM_S, &body, &ell_r(17.0, -27.0, 8.0, 16.0, 0.15));
        if side {
            p.fill(GOLD, &ell(-1.3, -43.0, 1.9, 1.9));
        } else if back {
            for x in [-11.0, 1.0] {
                p.sh1(TEAL, 2.2, rr(x, -52.0, 10.0, 23.0, 5.0));
                p.fill(CREAM, &rr(x + 2.4, -48.0, 2.4, 10.0, 1.2));
            }
        } else {
            p.fill(GOLD, &ell(-7.6, -44.5, 1.9, 1.9));
            p.fill(GOLD, &ell(7.6, -44.5, 1.9, 1.9));
            p.sh1(STEEL, 1.5, rr(-6.0, -42.0, 12.0, 8.6, 2.0));
            p.fill(RED, &ell(-3.0, -37.7, 1.5, 1.5));
            p.fill(GOLD, &ell(0.4, -37.7, 1.5, 1.5));
            p.fill(LEAF, &ell(3.6, -37.7, 1.3, 1.3));
        }
    });
    let hx = if side { 2.0 + stoop * 0.8 } else { s * 1.5 * a };
    p.at(
        hx,
        bob * 1.25 - (sq - 1.0) * 50.0,
        if side { 0.04 * a } else { s * 0.05 * a },
        1.0,
        1.0,
        |p| {
            const Y: f32 = -70.0;
            p.sh1(GOLD, 2.1, ell(0.0, -52.0, 13.0, 4.0)); // the neck ring
            let glass = p.sh1(GLASS, 2.4, ell(0.0, Y, 22.5, 21.0));
            if back {
                p.fill(HAIR, &ell(0.0, Y + 3.0, 13.5, 14.0));
                p.fill(HAIR_S, &ell(6.5, Y + 6.0, 6.5, 10.5));
            } else {
                let hair = if side {
                    ell(-5.0, Y + 1.0, 12.0, 14.0)
                } else {
                    ell(0.0, Y - 1.0, 16.4, 14.0)
                };
                p.shade(HAIR, &glass, &hair);
                let face = if side {
                    blob(
                        &[
                            (-5.0, Y - 9.0),
                            (8.0, Y - 11.0),
                            (17.0, Y - 3.0),
                            (17.0, Y + 8.0),
                            (8.0, Y + 15.0),
                            (-4.0, Y + 13.0),
                            (-8.0, Y + 3.0),
                        ],
                        0.17,
                    )
                } else {
                    blob(
                        &[
                            (-14.0, Y - 4.0),
                            (0.0, Y - 10.0),
                            (14.0, Y - 4.0),
                            (14.0, Y + 8.0),
                            (7.0, Y + 15.0),
                            (-7.0, Y + 15.0),
                            (-14.0, Y + 8.0),
                        ],
                        0.17,
                    )
                };
                p.fill(SKIN, &face);
                let open = blink(t, 1);
                let ly = if f.act == Act::Work { 0.7 } else { 0.0 };
                if side {
                    p.eye(3.4, Y + 0.4, 4.2, 6.8, (0.5, ly), open);
                    p.eye(11.6, Y + 0.4, 3.5, 6.4, (0.5, ly), open);
                    p.grin(8.0, Y + 9.4, 4.6, 1.5);
                    p.sh1(TONGUE, 1.5, ell(15.6, Y + 6.2, 3.4, 2.7));
                } else {
                    p.eye(-5.4, Y + 0.6, 5.0, 7.0, (0.0, ly), open);
                    p.eye(5.4, Y + 0.6, 5.0, 7.0, (0.0, ly), open);
                    p.grin(0.0, Y + 9.4, 6.6, 1.5);
                    p.sh1(TONGUE, 1.5, ell(0.0, Y + 6.2, 3.4, 2.7));
                }
            }
            p.line(
                &[(-18.0, Y + 6.0), (-19.0, Y - 1.0), (-17.0, Y - 8.0)],
                2.8,
                GLOVE,
            );
            let hop = Y - 17.0 + sg * 0.3 - s.abs() * 1.6 * a;
            p.at(
                if side { -1.0 } else { 0.0 },
                hop,
                if side { -0.07 } else { -0.05 },
                1.0,
                1.0,
                |p| {
                    let brim = p.sh1(
                        STRAW,
                        2.3,
                        blob(
                            &[
                                (-28.0, 1.5),
                                (-15.0, -3.0),
                                (15.0, -3.0),
                                (28.0, 1.5),
                                (15.0, 5.0),
                                (-15.0, 5.0),
                            ],
                            0.17,
                        ),
                    );
                    p.shade(STRAW_S, &brim, &ell(4.0, 6.6, 28.0, 3.6));
                    let crown = p.sh1(
                        STRAW,
                        2.3,
                        blob(
                            &[
                                (-14.0, 0.0),
                                (-13.0, -13.0),
                                (-6.0, -18.5),
                                (0.0, -16.5),
                                (6.0, -18.5),
                                (13.0, -13.0),
                                (14.0, 0.0),
                                (0.0, 3.0),
                            ],
                            0.15,
                        ),
                    );
                    p.shade(STRAW_S, &crown, &ell_r(13.0, -9.0, 5.5, 13.0, 0.1));
                    let band = clipped(&crown, &rr(-17.0, -6.0, 34.0, 12.0, 0.0));
                    p.fill(RED, &band);
                },
            );
        },
    );
    if side {
        arm(p, 1);
    } else if !back {
        arm(p, 0);
        arm(p, 1);
    }
}
