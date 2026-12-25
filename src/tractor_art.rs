//! The tractor, side on and facing right, and the plow it tows.

use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

fn wheel(p: &mut Pen, x: f32, r: f32, lugs: u32, roll: f32) {
    p.at(x, -r, roll * 30.0 / r, 1.0, 1.0, |p| {
        p.sh1(TIRE, 2.4, ell(0.0, 0.0, r, r));
        for i in 0..lugs {
            let a = i as f32 * TAU / lugs as f32;
            let ((s, c), (s2, c2)) = (trig::sin_cos(a), trig::sin_cos(a + 0.14));
            p.line(
                &[(r * 0.74 * c, r * 0.74 * s), (r * 0.94 * c2, r * 0.94 * s2)],
                r * 0.13,
                LUG,
            );
        }
        p.sh1(GOLD, 2.0, ell(0.0, 0.0, r * 0.52, r * 0.52));
        for i in 0..4 {
            let (s, c) = trig::sin_cos(i as f32 * PI / 2.0 + 0.4);
            p.fill(GOLD_S, &ell(r * 0.3 * c, r * 0.3 * s, r * 0.09, r * 0.09));
        }
        p.fill(INK, &ell(0.0, 0.0, r * 0.13, r * 0.13));
    });
}

pub struct Pose {
    pub broken: bool,
    /// It has been welded before: the seam shows.
    pub welded: bool,
    pub roll: f32,
    pub moving: bool,
}

/// `rider` draws whoever sits in it, about the seat.
pub fn tractor(p: &mut Pen, o: &Pose, rider: impl FnOnce(&mut Pen)) {
    let t = p.t;
    let shake = if o.broken {
        trig::sin(t * 31.0) * if trig::sin(t * 3.0) > 0.0 { 0.8 } else { 0.16 }
    } else {
        bounce(t) * 1.4
    };
    let j = shake
        + if o.moving {
            trig::sin(t * 26.0) * 0.7
        } else {
            0.0
        };
    p.shadow(4.0, 0.0, 72.0, 10.0);
    p.line(&[(-52.0, -22.0), (-68.0, -20.0)], 7.0, INK); // the hitch
    p.line(&[(-52.0, -22.0), (-68.0, -20.0)], 2.6, STEEL);
    wheel(p, -30.0, 30.0, 11, o.roll);
    p.at(0.0, j, if o.broken { 0.03 } else { 0.0 }, 1.0, 1.0, |p| {
        p.line(&[(34.0, -66.0), (34.0, -88.0)], 10.0, INK);
        p.line(&[(34.0, -66.0), (34.0, -88.0)], 5.4, STEEL);
        p.sh1(STEEL, 1.8, rr(28.6, -93.0, 11.0, 5.0, 2.0));
        p.sh1(
            BROWN,
            2.2,
            blob(
                &[
                    (-50.0, -80.0),
                    (-42.0, -82.0),
                    (-38.0, -60.0),
                    (-20.0, -58.0),
                    (-20.0, -51.0),
                    (-46.0, -50.0),
                ],
                0.12,
            ),
        );
        p.at(-30.0, -32.0, 0.0, 0.8, 0.8, rider);
        p.line(&[(-2.0, -56.0), (-9.0, -78.0)], 4.4, INK);
        p.line(&[(-18.0, -76.0), (-2.0, -82.0)], 6.0, INK);
        p.line(&[(-18.0, -76.0), (-2.0, -82.0)], 2.0, STEEL_S);
        let hood = p.sh1(
            RED,
            2.6,
            blob(
                &[
                    (-14.0, -56.0),
                    (6.0, -64.0),
                    (48.0, -66.0),
                    (64.0, -60.0),
                    (68.0, -40.0),
                    (62.0, -24.0),
                    (20.0, -20.0),
                    (-14.0, -22.0),
                    (-22.0, -38.0),
                ],
                0.13,
            ),
        );
        p.shade(RED_S, &hood, &rr(-30.0, -32.0, 110.0, 20.0, 0.0));
        p.fill(RED_L, &rr(8.0, -61.0, 28.0, 3.4, 1.7));
        let mut fender = Vec::new();
        for i in 0..=10 {
            let (s, c) = trig::sin_cos(PI + i as f32 / 10.0 * PI);
            fender.push(vec2(-31.0 + c * 37.0, -33.0 + s * 33.0));
        }
        for i in (0..=10).rev() {
            let (s, c) = trig::sin_cos(PI + i as f32 / 10.0 * PI);
            fender.push(vec2(-30.0 + c * 26.0, -29.0 + s * 25.0));
        }
        p.sh1(RED, 2.6, fender);
        let crack = [
            (12.0, -61.0),
            (18.0, -52.0),
            (13.0, -45.0),
            (22.0, -38.0),
            (18.0, -28.0),
            (25.0, -23.0),
        ];
        if o.broken {
            let crack: Vec<Vec2> = crack.iter().map(|&(x, y)| vec2(x, y)).collect();
            p.path(&crack, 4.4, INK);
            p.line(&[(18.0, -52.0), (26.0, -50.0)], 2.6, INK);
            p.line(&[(22.0, -38.0), (31.0, -41.0)], 2.6, INK);
        } else if o.welded {
            p.line(&crack, 6.4, STEEL_S);
            for (x, y) in crack {
                p.fill(STEEL, &ell(x, y + 1.0, 2.0, 1.5));
            }
        }
        p.sh1(STEEL, 2.2, rr(61.0, -48.0, 9.0, 22.0, 4.0));
        if o.broken {
            p.eye(42.0, -60.0, 8.0, 10.5, (0.2, 0.4), 0.62);
            p.eye(58.0, -59.0, 7.0, 10.0, (0.2, 0.4), 0.62);
            p.line(&[(33.0, -70.0), (48.0, -76.0)], 3.0, INK);
            p.line(&[(53.0, -74.0), (67.0, -66.0)], 3.0, INK);
            p.smile(50.0, -43.0, 8.0, -4.0);
        } else {
            p.eye(42.0, -62.0, 8.0, 11.0, (0.5, 0.0), blink(t, 5));
            p.eye(58.0, -61.0, 7.0, 10.5, (0.5, 0.0), blink(t, 5));
            p.grin(50.0, -45.0, 10.0, 3.2);
        }
    });
    wheel(p, 46.0, 17.0, 8, o.roll);
    for i in 0..3 {
        let q = (t * if o.broken { 0.55 } else { 0.9 } + i as f32 / 3.0).fract();
        let s = 4.0 + q * 9.0;
        let (x, y) = (34.0 - q * 16.0, -98.0 - q * 34.0);
        let color = if o.broken {
            Color::hex(0x8a8078)
        } else {
            CREAM
        };
        let a = 1.0 - q;
        for (dx, dy, k) in [(0.0, 0.0, 1.0), (s * 0.8, 3.0, 0.7)] {
            p.fill_a(
                INK,
                a * 0.8,
                &ell(x + dx, y + dy, s * k + 1.5, s * k * 0.92 + 1.5),
            );
        }
        for (dx, dy, k) in [(0.0, 0.0, 1.0), (s * 0.8, 3.0, 0.7)] {
            p.fill_a(color, a, &ell(x + dx, y + dy, s * k, s * k * 0.92));
        }
    }
}

/// Towed behind, its hitch to the right of the origin.
pub fn plow(p: &mut Pen, down: bool) {
    p.shadow(-8.0, 0.0, 30.0, 6.0);
    let y = if down { 0.0 } else { -7.0 };
    p.line(&[(24.0, -20.0), (-24.0, -20.0 + y * 0.6)], 8.0, INK);
    p.line(&[(24.0, -20.0), (-24.0, -20.0 + y * 0.6)], 3.6, TEAL);
    for x in [-22.0, -6.0, 10.0] {
        p.line(&[(x, -20.0 + y), (x - 2.0, -8.0 + y)], 5.0, INK);
        p.sh1(
            STEEL,
            2.0,
            blob(
                &[
                    (x - 9.0, -10.0 + y),
                    (x + 4.0, -12.0 + y),
                    (x + 5.0, -2.0 + y),
                    (x - 4.0, 2.0 + y),
                ],
                0.15,
            ),
        );
    }
}
