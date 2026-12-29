//! Robots of parts at the cave's small ones: a jab, a jet of water, a lunge with the drill, a
//! hook on its hose thrown round somebody, a bonk with the can, and what a blow does to them.
//! All facing right, and every mix of parts the same way.

use crate::build_art::{self as build, Seat, Shape, arm, hook, oil_can, shell};
use crate::mender_art;
use crate::parts::{Body, Make, Mover};
use crate::pen::{pal::*, *};
use crate::robot_art::{Kind, Pose};
use crate::view::hash;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// What it is at, if it is at anybody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bout {
    None,
    /// At somebody with its tool.
    Strike,
    /// Knocked back.
    Hurt,
    /// Out of hearts, and sitting there.
    Down,
}

/// How a robot is down in the cave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brawl {
    pub bout: Bout,
    /// How far through it, 0 to 1.
    pub u: f32,
    /// Whom it is at, from its own foot and in its own pixels.
    pub aim: Vec2,
    /// How high it is, on a spring over what runs at it.
    pub high: f32,
    /// It has no hearts left and sees stars.
    pub dizzy: bool,
    /// How full its sack of ore is, 0 to 1.
    pub sack: f32,
}

impl Brawl {
    pub const NONE: Brawl = Brawl {
        bout: Bout::None,
        u: 0.0,
        aim: vec2(60.0, 0.0),
        high: 0.0,
        dizzy: false,
        sack: 0.0,
    };
}

/// How it holds itself: its lean, how tall it is, how low a balloon comes down, and how far
/// ahead of its foot it is and how high over it.
fn holds(kind: Kind, b: &Brawl) -> [f32; 5] {
    let u = b.u;
    match (b.bout, kind) {
        (Bout::Hurt, _) => keys(
            u,
            &[
                (0.0, [-0.62, 0.74, 0.0, -7.0, 0.0]),
                (0.25, [-0.5, 1.12, 0.0, -9.0, -9.0]),
                (0.6, [-0.2, 0.88, 0.2, -3.0, 0.0]),
                (1.0, [0.0, 1.0, 0.0, 0.0, 0.0]),
            ],
        ),
        (Bout::Down, _) => [-0.3, 0.9, 1.0, 0.0, 0.0],
        // draw back, and all of it goes into the jab
        (_, Kind::Picker) => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.3, 0.0, 0.0]),
                (0.3, [-0.34, 0.86, 0.5, -9.0, 0.0]),
                (0.46, [0.42, 1.1, 0.6, 17.0, -4.0]),
                (0.62, [0.36, 1.02, 0.6, 15.0, 0.0]),
                (1.0, [0.0, 1.0, 0.3, 0.0, 0.0]),
            ],
        ),
        // a deep breath, and out with it
        (_, Kind::Waterer) => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.0, 0.0, 0.0]),
                (0.34, [-0.3, 1.2, 0.0, -3.0, 0.0]),
                (0.44, [0.24, 0.84, 0.1, -5.0, 0.0]),
                (0.78, [0.2, 0.88, 0.1, -8.0, 0.0]),
                (1.0, [0.0, 1.0, 0.0, 0.0, 0.0]),
            ],
        ),
        // down behind it, then the drill pulls it along
        (_, Kind::Planter) => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.4, 0.0, 0.0]),
                (0.28, [-0.26, 0.8, 0.7, -10.0, 0.0]),
                (0.42, [0.5, 1.06, 0.9, 16.0, -3.0]),
                (0.8, [0.46, 1.0, 0.9, 20.0, 0.0]),
                (1.0, [0.0, 1.0, 0.4, 0.0, 0.0]),
            ],
        ),
        // back over its shoulder, and out it flies; then a good tug
        (_, Kind::Hauler) => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.2, 0.0, 0.0]),
                (0.3, [-0.42, 1.08, 0.2, -6.0, 0.0]),
                (0.5, [0.36, 0.94, 0.5, 9.0, 0.0]),
                (0.7, [-0.3, 0.92, 0.6, -5.0, 0.0]),
                (1.0, [0.0, 1.0, 0.2, 0.0, 0.0]),
            ],
        ),
        // a step in with the flame, and back from it
        (_, Kind::Mender) => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.3, 0.0, 0.0]),
                (0.24, [-0.2, 1.08, 0.4, -6.0, 0.0]),
                (0.4, [0.34, 0.94, 0.7, 12.0, 0.0]),
                (0.74, [0.3, 0.96, 0.7, 13.0, 0.0]),
                (1.0, [0.0, 1.0, 0.3, 0.0, 0.0]),
            ],
        ),
        (_, Kind::Oiler) => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.3, 0.0, 0.0]),
                (0.34, [-0.24, 1.14, 0.3, -4.0, -2.0]),
                (0.5, [0.5, 0.86, 0.8, 9.0, 0.0]),
                (0.7, [0.4, 0.94, 0.8, 8.0, 0.0]),
                (1.0, [0.0, 1.0, 0.3, 0.0, 0.0]),
            ],
        ),
    }
}

pub(crate) fn fights(p: &mut Pen, make: &Make, kind: Kind, s: &Shape, o: &Pose) {
    let b = o.brawl;
    let [lean, tall, low, ahead, up] = holds(kind, &b);
    let down = b.bout == Bout::Down;
    // it feels its feet, and slumps a little to each breath
    let lean = lean
        + if down {
            trig::sin(p.t * 2.2 + o.seed as f32) * 0.05
        } else {
            0.0
        };
    let seat = Seat {
        at: Vec2::ZERO,
        turn: lean,
        sx: 1.0 + (1.0 - tall) * 0.65,
        sy: tall,
    };
    let o = Pose {
        moving: 0.0,
        work: 0.0,
        glad: 1.0,
        oiled: 1.0,
        load: None,
        asleep: down,
        ..*o
    };
    let hop = up - b.high;
    let seat = match make.mover {
        Mover::Legs if down => sits(p, make, s, seat),
        Mover::Legs => build::on_legs(p, make, s, &o, seat, hop),
        Mover::Wheel => build::on_a_wheel(p, make, s, &o, seat, hop),
        Mover::Spring => build::on_a_spring(p, make, s, &o, seat, hop),
        Mover::Balloon => build::on_a_balloon(p, make, s, &o, seat, hop, low, build::hat(kind)),
    };
    // the feet stay, and the rest goes with it
    let seat = Seat {
        at: seat.at + vec2(ahead, 0.0),
        ..seat
    };
    arms(p, kind, s, seat, &b, true);
    p.at(seat.at.x, seat.at.y, seat.turn, seat.sx, seat.sy, |p| {
        match kind {
            Kind::Waterer => spout(p, s),
            Kind::Planter => funnel(p, s),
            Kind::Mender => mender_art::bottle(p, s),
            _ => {}
        }
        shell(p, make, s);
        face(p, s, &o, kind);
        if kind == Kind::Mender {
            let down = if b.bout == Bout::Strike { 1.0 } else { 0.0 };
            mender_art::mask(p, s, down, down > 0.0 && (0.36..0.78).contains(&b.u));
        }
    });
    if kind == Kind::Waterer && b.bout == Bout::Strike {
        jet(p, seat.on(s.w + 15.0, -s.h * 0.8), &b);
    }
    arms(p, kind, s, seat, &b, false);
    if make.irons[2] > 0.0 {
        crate::irons_art::joint(p, seat.on(s.w + 1.0, -s.h * 0.4), b.u * 9.0);
    }
    if b.dizzy {
        stars(p, seat.on(0.0, -s.h - 12.0), s.w + 6.0, o.seed);
    }
}

/// Its legs out before it, and its shoes in the air.
fn sits(p: &mut Pen, make: &Make, s: &Shape, seat: Seat) -> Seat {
    p.shadow(0.0, 0.0, s.w * 1.4, 6.5);
    let k = 0.86 + s.w * 0.01;
    for (f, long) in [(-1.0, 15.0), (1.0, 18.0)] {
        let wag = trig::sin(p.t * 3.0 + f) * 1.6;
        let at = vec2(s.w + long, -3.0 + f * 2.6);
        p.hose(
            (s.w * 0.3, -4.0 + f),
            (at.x - 2.0, at.y - 3.0),
            24.0,
            -1.0,
            5.4 * k,
            None,
        );
        p.at(at.x, at.y, -1.0 + wag * 0.08, k, k, |p| {
            p.sh(
                crate::irons_art::shoe(make),
                1.6,
                &[ell(3.6, -3.4, 6.0, 3.9), rr(-5.4, -6.4, 9.0, 6.4, 2.6)],
            );
        });
    }
    Seat {
        at: vec2(0.0, -1.0),
        ..seat
    }
}

/// Stars round whoever has had too much.
pub(crate) fn stars(p: &mut Pen, at: Vec2, wide: f32, seed: u32) {
    for i in 0..3 {
        let a = p.t * 5.0 + i as f32 * TAU / 3.0 + seed as f32;
        let (s, c) = trig::sin_cos(a);
        p.sh1(
            GOLD_L,
            1.4,
            crate::decor_sets::star(at.x + c * wide, at.y + s * wide * 0.28, 5.4, 5, a),
        );
    }
}

fn spout(p: &mut Pen, s: &Shape) {
    let handle = [
        (-s.w + 2.0, -s.h * 0.86),
        (-s.w - 9.0, -s.h * 0.72),
        (-s.w - 8.0, -s.h * 0.3),
        (-s.w + 2.0, -s.h * 0.18),
    ];
    p.line(&handle, 6.8, INK);
    p.line(&handle, 2.8, STEEL);
    let nose = [
        (s.w - 3.0, -s.h * 0.28),
        (s.w + 6.0, -s.h * 0.46),
        (s.w + 13.0, -s.h * 0.78),
    ];
    p.line(&nose, 8.0, INK);
    p.line(&nose, 4.0, STEEL);
    p.sh1(GOLD, 1.9, ell_r(s.w + 14.0, -s.h * 0.82, 3.2, 6.6, 0.55));
}

fn funnel(p: &mut Pen, s: &Shape) {
    let k = s.w * 0.8;
    p.sh1(
        STEEL,
        2.0,
        poly(&[
            (-k - 3.0, -s.h - 11.0),
            (k + 3.0, -s.h - 11.0),
            (k * 0.4, -s.h + 1.0),
            (-k * 0.4, -s.h + 1.0),
        ]),
    );
}

fn face(p: &mut Pen, s: &Shape, o: &Pose, kind: Kind) {
    let b = &o.brawl;
    let k = 0.72 + s.w * 0.019;
    let y = -s.h * 0.6;
    let (a, c) = (-3.4 * k, 5.8 * k);
    let (mx, my, mw) = (1.4 * k, y + 9.8 * k, 5.6 * k);
    match b.bout {
        Bout::Hurt => {
            // screwed shut: > and <
            for (x, f) in [(a, 1.0), (c, -1.0)] {
                let r = 3.6 * k;
                let e = [
                    vec2(x - f * r * 0.8, y - r),
                    vec2(x + f * r * 0.8, y),
                    vec2(x - f * r * 0.8, y + r),
                ];
                p.path(&e, 2.4, INK);
            }
            p.oh(mx, my + 1.0, mw * 1.2, mw * 0.9);
        }
        Bout::Down => {
            // its eyes go round
            for (x, f) in [(a, 1.0), (c, -1.0)] {
                p.sh1(GLOVE, 1.5, ell(x, y, 5.0 * k, 6.4 * k));
                let turn = p.t * 5.0 * f;
                let curl: Vec<Vec2> = (0..12)
                    .map(|i| {
                        let i = i as f32;
                        vec2(x, y) + Vec2::from_angle(i * 0.95 + turn) * (i * 0.34 * k)
                    })
                    .collect();
                p.path(&curl, 1.3, INK);
            }
            p.line(
                &[
                    (mx - mw * 0.8, my + 1.0),
                    (mx - mw * 0.2, my - 0.8),
                    (mx + mw * 0.3, my + 1.4),
                    (mx + mw * 0.9, my),
                ],
                1.9,
                INK,
            );
        }
        _ => {
            let look = (0.9, 0.05);
            p.eye(a, y, 4.6 * k, 6.4 * k, look, 1.0);
            p.eye(c, y, 4.2 * k, 6.2 * k, look, 1.0);
            // brows down to it
            for (x, f) in [(a, 1.0), (c, -1.0)] {
                p.path(
                    &[
                        vec2(x - f * 4.8 * k, y - 8.6 * k),
                        vec2(x + f * 4.0 * k, y - 5.6 * k),
                    ],
                    2.8,
                    INK,
                );
            }
            if kind == Kind::Waterer && b.u < 0.4 {
                // cheeks full
                p.oh(mx, my, mw * 0.5, 1.4);
            } else if b.u > 0.4 && b.u < 0.8 {
                p.grin(mx, my - 1.0, mw * 1.1, 3.4 * k);
            } else {
                p.smile(mx, my + 1.4, mw * 0.7, -1.4);
            }
        }
    }
}

/// The water, in a bow from its nose to whom it is at.
fn jet(p: &mut Pen, from: Vec2, b: &Brawl) {
    // its head runs ahead of its tail
    let head = ((b.u - 0.36) / 0.14).clamp(0.0, 1.0);
    let tail = ((b.u - 0.66) / 0.2).clamp(0.0, 1.0);
    if head <= tail || b.u < 0.36 {
        return;
    }
    let to = b.aim + vec2(0.0, -16.0);
    let far = (to - from).length();
    let at = |q: f32| {
        let e = from + (to - from) * q;
        vec2(e.x, e.y - trig::sin(q * PI) * far * 0.16)
    };
    let line: Vec<Vec2> = (0..=10)
        .map(|i| {
            let q = tail + (head - tail) * i as f32 / 10.0;
            at(q) + vec2(0.0, trig::sin(q * 14.0 - p.t * 40.0) * 1.6)
        })
        .collect();
    p.path(&line, 12.4, INK);
    p.path(&line, 7.6, WATER);
    p.path(&line, 2.4, GLOVE);
    for i in 0..5 {
        let q = tail + (head - tail) * ((p.t * 3.0 + i as f32 * 0.2).fract());
        let off = hash(i, 71) * 18.0 - 9.0;
        let at = at(q) + vec2(0.0, off + 5.0);
        p.sh1(WATER, 1.1, ell(at.x, at.y, 2.4, 2.0));
    }
}

/// The arms and what is in them: those behind the body, and those before it.
fn arms(p: &mut Pen, kind: Kind, s: &Shape, seat: Seat, b: &Brawl, behind: bool) {
    let from = if behind {
        seat.on(-s.w + 1.0, -s.h * 0.44)
    } else {
        seat.on(s.w - 1.0, -s.h * 0.44)
    };
    let side = if behind { -1.0 } else { 1.0 };
    let (u, t) = (b.u, p.t);
    if b.bout != Bout::Strike {
        // flung up by the blow, or hanging down
        let hand = if b.bout == Bout::Hurt {
            let up = 1.0 - ease(u);
            from + vec2(side * 13.0 + 5.0 * up, 6.0 - 22.0 * up)
        } else {
            from + vec2(side * 9.0, 12.0)
        };
        let hand = vec2(hand.x, hand.y.min(-3.0));
        match kind {
            Kind::Waterer => {}
            Kind::Hauler => {
                p.hose((from.x, from.y), (hand.x, hand.y), 19.0, -side, 5.0, None);
                hook(p, hand, side * 0.4);
            }
            Kind::Planter if !behind => {
                p.hose((from.x, from.y), (hand.x, hand.y), 19.0, -1.0, 5.0, None);
                drill(
                    p,
                    hand,
                    if b.bout == Bout::Hurt { -1.4 } else { 0.3 },
                    1.0,
                    0.4,
                );
            }
            Kind::Mender if !behind => {
                let turn = if b.bout == Bout::Hurt { -0.9 } else { 0.7 };
                mender_art::held(p, from, hand, turn, false);
            }
            Kind::Oiler if !behind => {
                p.hose((from.x, from.y), (hand.x, hand.y), 19.0, -1.0, 5.0, None);
                oil_can(p, hand, if b.bout == Bout::Hurt { -0.9 } else { 0.5 }, 0.86);
            }
            _ => {
                p.hose((from.x, from.y), (hand.x, hand.y), 18.0, -side, 5.0, None);
                p.glove(
                    hand.x,
                    hand.y,
                    if b.bout == Bout::Hurt { -PI * 0.5 } else { 1.6 },
                    0.72,
                    behind,
                    Hand::Open,
                    GLOVE,
                );
            }
        }
        return;
    }
    let far = arm(s);
    match kind {
        Kind::Waterer => {}
        Kind::Picker if behind => {
            // the other one guards, and swings back as the first goes out
            let [x, y] = keys(
                u,
                &[
                    (0.0, [9.0, -9.0]),
                    (0.3, [16.0, -12.0]),
                    (0.48, [-15.0, -6.0]),
                    (1.0, [9.0, -9.0]),
                ],
            );
            let at = from + vec2(x, y);
            p.hose((from.x, from.y), (at.x, at.y), 19.0, 1.0, 5.2, None);
            p.glove(at.x, at.y, 0.0, 0.95, true, Hand::Fist, RED);
        }
        Kind::Picker => {
            let aim = vec2(
                b.aim.x.clamp(far + 12.0, far + 46.0),
                (b.aim.y - 20.0).clamp(-52.0, -12.0),
            );
            let [q, big, back] = keys(
                u,
                &[
                    (0.0, [0.0, 0.95, 0.0]),
                    (0.3, [0.0, 1.05, 1.0]),
                    (0.44, [1.0, 1.5, 0.0]),
                    (0.6, [0.96, 1.4, 0.0]),
                    (1.0, [0.0, 0.95, 0.0]),
                ],
            );
            let rest = from + vec2(11.0 - back * 22.0, -7.0 - back * 3.0);
            let at = rest + (aim - rest) * q;
            if (0.34..0.5).contains(&u) {
                // the way it went, in lines
                for y in [-8.0, 0.0, 8.0] {
                    p.path(
                        &[at + vec2(-40.0, y * 1.3), at + vec2(-16.0, y)],
                        2.2,
                        GLOVE,
                    );
                }
            }
            let long = (at - from).length().max(19.0) * 1.04;
            p.hose((from.x, from.y), (at.x, at.y), long, -1.0, 5.4, None);
            p.glove(at.x, at.y, 0.0, big, false, Hand::Fist, RED);
            if (0.44..0.62).contains(&u) {
                bang(p, at + vec2(15.0 * big, 0.0), 1.0);
            }
        }
        Kind::Planter if behind => {
            // both hands on it
            let at = seat.on(s.w * 0.6, -s.h * 0.3);
            p.hose((from.x, from.y), (at.x, at.y), 24.0, 1.0, 5.0, None);
        }
        Kind::Planter => {
            let [q, up] = keys(
                u,
                &[
                    (0.0, [0.0, 0.0]),
                    (0.28, [-0.3, -6.0]),
                    (0.42, [1.0, 0.0]),
                    (0.8, [1.06, 0.0]),
                    (1.0, [0.0, 0.0]),
                ],
            );
            let shake = if (0.4..0.82).contains(&u) {
                vec2(trig::sin(t * 70.0) * 1.4, trig::sin(t * 53.0) * 1.0)
            } else {
                Vec2::ZERO
            };
            let rest = from + vec2(8.0, 2.0 + up);
            let to = vec2(
                b.aim.x.clamp(far + 2.0, far + 30.0) - 14.0,
                (b.aim.y - 18.0).clamp(-40.0, -12.0),
            );
            let at = rest + (to - rest) * q + shake;
            let long = (at - from).length().max(17.0) * 1.05;
            p.hose((from.x, from.y), (at.x, at.y), long, -1.0, 5.4, None);
            let turn = -PI * 0.5 + (1.0 - q.clamp(0.0, 1.0)) * 0.5;
            drill(p, at, turn, 1.5, if u > 0.1 { t * 40.0 } else { 0.4 });
            if (0.42..0.8).contains(&u) {
                for i in 0..4 {
                    let a = hash(i, (t * 12.0) as u32 % 7) * 2.4 - 1.9;
                    let e = Vec2::from_angle(a);
                    let tip = at + vec2(20.0, 0.0);
                    p.path(&[tip + e * 6.0, tip + e * 15.0], 4.4, INK);
                    p.path(&[tip + e * 7.0, tip + e * 14.0], 2.0, GOLD_L);
                }
            }
        }
        Kind::Hauler if behind => {
            let at = from + vec2(-6.0, 8.0);
            p.hose((from.x, from.y), (at.x, at.y), 19.0, 1.0, 5.0, None);
            hook(p, at, 0.2);
        }
        Kind::Hauler => {
            let to = vec2(
                b.aim.x.clamp(far + 14.0, far + 90.0),
                (b.aim.y - 18.0).clamp(-60.0, -8.0),
            );
            let back = from + vec2(-s.w * 2.0 - 12.0, -s.h * 0.7);
            let rest = from + vec2(5.0, 11.0);
            let [q, w] = keys(
                u,
                &[
                    (0.0, [0.0, 0.0]),
                    (0.3, [0.0, 1.0]),
                    (0.5, [1.0, 0.0]),
                    (0.62, [0.96, 0.0]),
                    (0.8, [0.5, 0.0]),
                    (1.0, [0.0, 0.0]),
                ],
            );
            let home = rest + (back - rest) * w;
            let at = home + (to - home) * q - vec2(0.0, trig::sin(q.clamp(0.0, 1.0) * PI) * 16.0);
            let long = (at - from).length().max(19.0) * if u > 0.6 { 1.0 } else { 1.12 };
            p.hose((from.x, from.y), (at.x, at.y), long, 1.0, 5.0, None);
            p.at(at.x, at.y, -1.1 - w * 1.4, 1.5, 1.5, |p| {
                hook(p, Vec2::ZERO, 0.0)
            });
        }
        Kind::Mender if behind => {
            // an arm out for balance
            let at = from + vec2(-10.0, -5.0);
            p.hose((from.x, from.y), (at.x, at.y), 18.0, 1.0, 5.0, None);
            p.glove(at.x, at.y, PI + 0.4, 0.7, true, Hand::Open, GLOVE);
        }
        Kind::Mender => {
            let [x, y, turn] = keys(
                u,
                &[
                    (0.0, [7.0, 4.0, 0.2]),
                    (0.24, [-4.0, -10.0, -0.5]),
                    (0.4, [far - s.w - 2.0, 2.0, 0.25]),
                    (0.74, [far - s.w + 4.0, 0.0, 0.1]),
                    (1.0, [7.0, 4.0, 0.2]),
                ],
            );
            let hand = from + vec2(x, y);
            let lit = (0.36..0.78).contains(&u);
            mender_art::held(p, from, hand, turn, lit);
            if lit {
                // turned right up: a tongue of flame as far as whom it is at
                let long = (b.aim.x - hand.x - 14.0).clamp(18.0, 46.0) * pop_out(u);
                p.at(hand.x, hand.y, turn, 1.0, 1.0, |p| {
                    let q = 1.0 + trig::sin(t * 43.0) * 0.12;
                    let tongue = |w: f32, l: f32| {
                        blob(
                            &[
                                (16.0, -w * 0.5),
                                (16.0 + l * 0.5, -w * q),
                                (16.0 + l, 0.0),
                                (16.0 + l * 0.5, w / q),
                                (16.0, w * 0.5),
                            ],
                            0.16,
                        )
                    };
                    p.sh1(FLAME, 2.0, tongue(8.0, long));
                    p.fill(FLAME_L, &tongue(4.0, long * 0.6));
                });
                let end = hand + Vec2::from_angle(turn) * (16.0 + long);
                mender_art::sparks(p, end, o_seed(b));
            }
        }
        Kind::Oiler if behind => {
            let at = from + vec2(-9.0, -9.0);
            p.hose((from.x, from.y), (at.x, at.y), 18.0, 1.0, 5.0, None);
            p.glove(at.x, at.y, -PI * 0.6, 0.7, true, Hand::Open, GLOVE);
        }
        Kind::Oiler => {
            let [x, y, turn] = keys(
                u,
                &[
                    (0.0, [7.0, 4.0, -0.2]),
                    (0.34, [-6.0, -24.0, -1.8]),
                    (0.5, [far - s.w + 10.0, 6.0, 1.0]),
                    (0.7, [far - s.w + 8.0, 4.0, 0.9]),
                    (1.0, [7.0, 4.0, -0.2]),
                ],
            );
            let at = from + vec2(x, y);
            let long = (at - from).length().max(18.0);
            p.hose((from.x, from.y), (at.x, at.y), long, -1.0, 5.0, None);
            oil_can(p, at, turn, 1.1);
            if (0.48..0.66).contains(&u) {
                bang(p, at + vec2(12.0, 2.0), 0.7);
            }
        }
    }
}

/// How far a flame is out, over the time it burns.
fn pop_out(u: f32) -> f32 {
    ((u - 0.36) / 0.08).clamp(0.0, 1.0) * ((0.78 - u) / 0.08).clamp(0.2, 1.0)
}

/// Something that differs from one blow to the next.
fn o_seed(b: &Brawl) -> u32 {
    (b.aim.x.abs() + b.aim.y.abs()) as u32 % 17
}

/// The burst where a blow lands.
fn bang(p: &mut Pen, at: Vec2, k: f32) {
    let r = 15.0 * k;
    p.sh1(
        GOLD_L,
        2.0,
        crate::decor_sets::star(at.x, at.y, r, 7, p.t * 3.0),
    );
    p.fill(
        GLOVE,
        &crate::decor_sets::star(at.x, at.y, r * 0.55, 7, p.t * 3.0),
    );
}

/// The seed drill, point down along `turn`.
fn drill(p: &mut Pen, at: Vec2, turn: f32, k: f32, spin: f32) {
    p.at(at.x, at.y, turn, k, k, |p| {
        p.sh1(STEEL, 1.9, poly(&[(-5.4, 0.0), (5.4, 0.0), (0.0, 13.0)]));
        let groove = trig::sin(spin) * 2.4;
        p.path(
            &[vec2(groove - 1.4, 2.4), vec2(groove * 0.5 + 0.8, 7.4)],
            1.3,
            INK,
        );
        p.sh1(GOLD, 1.7, rr(-6.4, -4.4, 12.8, 5.4, 2.4));
    });
}

/// A sack with ore in it on its back, about the middle of its body's back.
pub(crate) fn sack(p: &mut Pen, at: Vec2, full: f32, swing: f32) {
    let r = 9.0 + full * 6.0;
    p.at(at.x - r * 0.5, at.y, swing, 1.0, 1.0, |p| {
        let out = p.sh1(
            WOOD,
            2.2,
            blob(
                &[
                    (0.0, -r * 1.15),
                    (r * 0.5, -r * 0.7),
                    (r * 1.05, r * 0.2),
                    (r * 0.5, r * 0.95),
                    (-r * 0.6, r * 0.95),
                    (-r * 1.1, r * 0.2),
                    (-r * 0.5, -r * 0.7),
                ],
                0.15,
            ),
        );
        p.shade(WOOD_S, &out, &ell(r * 0.8, r * 0.7, r * 0.9, r * 0.8));
        p.path(
            &[vec2(-r * 0.45, -r * 0.78), vec2(r * 0.45, -r * 0.78)],
            2.2,
            INK,
        );
    });
}

/// How high a body stands over its foot down there, for what is written over it.
pub fn over(make: &Make) -> f32 {
    build::tall(make)
        + match make.body {
            Body::Thimble => 8.0,
            _ => 10.0,
        }
}
