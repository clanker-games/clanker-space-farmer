//! The tractor, side on and facing right, and the plow it tows.

use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

fn wheel(p: &mut Pen, x: f32, r: f32, lugs: u32, roll: f32, metal: bool) {
    let [tire, lug] = crate::irons_art::tire(metal);
    p.at(x, -r, roll * 30.0 / r, 1.0, 1.0, |p| {
        if metal {
            // cleats all round it
            for i in 0..lugs {
                let (s, c) = trig::sin_cos((i as f32 + 0.5) * TAU / lugs as f32);
                let a = vec2(c, s) * (r * 0.9);
                let b = vec2(c, s) * (r * 1.09);
                p.path(&[a, b], r * 0.3 + 4.4, INK);
                p.path(&[a, b], r * 0.3, lug);
            }
        }
        p.sh1(tire, 2.4, ell(0.0, 0.0, r, r));
        for i in 0..lugs {
            let a = i as f32 * TAU / lugs as f32;
            let ((s, c), (s2, c2)) = (trig::sin_cos(a), trig::sin_cos(a + 0.14));
            p.line(
                &[(r * 0.74 * c, r * 0.74 * s), (r * 0.94 * c2, r * 0.94 * s2)],
                r * 0.13,
                lug,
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
    /// How much it is under way, 0 to 1.
    pub run: f32,
    /// How far its nose is up, as it pulls off, or down, as it stops.
    pub nose: f32,
    /// How far through its joy at a fresh weld it is, from 0 to 1, or past it.
    pub glad: f32,
    /// The plow is in the ground.
    pub down: bool,
    /// Its wheels are of metal.
    pub metal: bool,
}

/// `rider` draws whoever sits in it, about the seat.
pub fn tractor(p: &mut Pen, o: &Pose, rider: impl FnOnce(&mut Pen)) {
    let t = p.t;
    // broken it wheezes, and every three seconds it coughs
    let cough = (t % 3.0) / 0.7;
    let coughs = o.broken && cough < 1.0;
    let [leap, joy] = keys(
        o.glad,
        &[
            (0.0, [0.0, 0.8]),
            (0.15, [-20.0, 1.16]),
            (0.32, [0.0, 0.84]),
            (0.45, [-9.0, 1.08]),
            (0.6, [0.0, 0.93]),
            (0.8, [0.0, 1.0]),
        ],
    );
    let leap = if o.glad < 1.0 { leap } else { 0.0 };
    let beat = if o.broken {
        1.0 - if coughs {
            wobble(cough, 2.0) * 0.12
        } else {
            trig::sin(t * 31.0) * 0.004
        }
    } else {
        // the engine turns over on the farm's beat, and quicker under way
        (1.0 + bounce(t * (1.0 + o.run)) * 0.03 + trig::sin(t * 26.0) * 0.008 * o.run)
            * if o.glad < 1.0 { joy } else { 1.0 }
    };
    let gallop = trig::sin(o.roll * 2.2) * o.run;
    p.shadow(4.0, 0.0, 72.0 + leap * 0.8, 10.0 + leap * 0.15);
    let hitch = -21.0 + gallop * 1.2;
    p.path(&[vec2(-52.0, -22.0), vec2(-68.0, hitch)], 7.0, INK);
    p.path(&[vec2(-52.0, -22.0), vec2(-68.0, hitch)], 2.6, STEEL);
    p.at(
        0.0,
        leap * 0.7 - gallop.max(0.0) * 1.6,
        0.0,
        1.0,
        1.0,
        |p| wheel(p, -30.0, 30.0, 11, o.roll, o.metal),
    );
    // the body rocks about the back axle
    p.at(
        -30.0,
        -26.0 + leap,
        -o.nose + gallop * 0.012 + if o.broken { 0.035 } else { 0.0 },
        2.0 - beat,
        beat,
        |p| {
            p.at(30.0, 26.0, 0.0, 1.0, 1.0, |p| {
                body(p, o, t, if coughs { cough } else { 1.0 }, gallop, rider)
            });
        },
    );
    p.at(
        0.0,
        leap * 0.8 - (-gallop).max(0.0) * 1.8,
        0.0,
        1.0,
        1.0,
        |p| wheel(p, 46.0, 17.0, 8, o.roll, o.metal),
    );
    exhaust(p, o, t, if coughs { cough } else { 1.0 }, leap);
}

fn exhaust(p: &mut Pen, o: &Pose, t: f32, cough: f32, leap: f32) {
    let grey = Color::hex(0x8a8078);
    // round puffs that swell and then shrink away: nothing see-through, which would show the rims
    let ball = |p: &mut Pen, x: f32, y: f32, u: f32, big: f32, color: Color| {
        let s = (3.0 + ease(u * 1.7) * big) * (1.0 - ease(u * 2.2 - 1.2));
        if s > 0.6 {
            p.sh(
                color,
                1.7,
                &[
                    ell(x, y, s, s * 0.92),
                    ell(x + s * 0.8, y + s * 0.4, s * 0.7, s * 0.64),
                ],
            );
        }
    };
    if o.broken {
        if cough < 1.0 {
            // one black cloud, coughed out and hanging there
            let q = ease(cough);
            for i in 0..3 {
                let d = i as f32 - 1.0;
                ball(
                    p,
                    34.0 + d * 15.0 * q,
                    -98.0 - q * (22.0 + (1.0 - d.abs()) * 12.0),
                    cough,
                    12.0,
                    Color::hex(0x5a514b),
                );
            }
        } else {
            let q = (t * 0.55).fract();
            ball(p, 34.0 - q * 10.0, -98.0 - q * 24.0, q, 5.0, grey);
        }
        return;
    }
    // puffs that trail behind it as it goes
    for i in 0..3 {
        let q = (t * (0.9 + o.run * 1.1) + i as f32 / 3.0).fract();
        ball(
            p,
            34.0 - q * (14.0 + 44.0 * o.run),
            -99.0 + leap - q * (34.0 + 12.0 * o.run),
            q,
            7.0,
            CREAM,
        );
    }
}

fn body(p: &mut Pen, o: &Pose, t: f32, cough: f32, gallop: f32, rider: impl FnOnce(&mut Pen)) {
    p.path(&[vec2(34.0, -66.0), vec2(34.0, -88.0)], 10.0, INK);
    p.path(&[vec2(34.0, -66.0), vec2(34.0, -88.0)], 5.4, STEEL);
    // the cap on the pipe claps with each puff
    let clap = if o.broken {
        if cough < 1.0 {
            (1.0 - cough) * 1.2
        } else {
            0.05
        }
    } else {
        trig::sin(t * TAU * (0.9 + o.run * 1.1) * 3.0).max(0.0) * 0.6
    };
    p.at(29.0, -90.0, -clap, 1.0, 1.0, |p| {
        p.sh1(STEEL, 1.8, rr(-0.4, -3.0, 11.0, 5.0, 2.0));
    });
    p.sh1(
        BROWN,
        2.2,
        blob(
            &[
                (-50.0, -84.0),
                (-43.0, -86.0),
                (-39.0, -70.0),
                (-22.0, -68.0),
                (-22.0, -60.0),
                (-47.0, -59.0),
            ],
            0.12,
        ),
    );
    p.at(
        -30.0,
        -43.0 + gallop.max(0.0) * -2.4,
        o.nose * 0.6,
        0.8,
        0.8,
        rider,
    );
    // the handlebars, swept back to the hands
    let bars = [(9.0, -58.0), (11.0, -72.0), (4.0, -80.0), (-8.0, -75.0)];
    p.line(&bars, 6.4, INK);
    p.line(&bars, 2.6, STEEL);
    p.path(&[vec2(-15.0, -72.4), vec2(-7.0, -75.6)], 7.4, INK);
    p.path(&[vec2(-15.0, -72.4), vec2(-7.0, -75.6)], 3.6, BROWN);
    let hood = p.sh1(
        RED,
        2.6,
        blob(
            &[
                (-14.0, -54.0),
                (4.0, -61.0),
                (30.0, -67.0),
                (54.0, -65.0),
                (68.0, -54.0),
                (69.0, -36.0),
                (60.0, -24.0),
                (20.0, -20.0),
                (-14.0, -22.0),
                (-22.0, -38.0),
            ],
            0.14,
        ),
    );
    p.shade(RED_S, &hood, &rr(-30.0, -32.0, 110.0, 20.0, 0.0));
    p.line(&[(2.0, -56.0), (16.0, -60.0), (32.0, -61.5)], 3.4, RED_L);
    // the long cowl over the back wheel, swept up to a tail
    let whip = gallop * 1.5;
    let cowl = blob(
        &[
            (12.0, -31.0),
            (8.0, -48.0),
            (-5.0, -62.0),
            (-30.0, -72.0),
            (-52.0, -70.0),
            (-74.0, -74.0 + whip),
            (-90.0, -86.0 + whip * 2.0),
            (-84.0, -66.0 + whip * 1.4),
            (-71.0, -50.0),
            (-66.0, -35.0),
            (-59.0, -37.0),
            (-51.0, -54.0),
            (-30.0, -62.0),
            (-10.0, -54.0),
            (1.0, -42.0),
            (4.0, -31.0),
        ],
        0.13,
    );
    p.sh1(RED, 2.6, cowl);
    p.line(
        &[
            (-22.0, -67.6),
            (-44.0, -66.6),
            (-66.0, -67.6 + whip),
            (-80.0, -75.0 + whip * 2.0),
        ],
        2.8,
        RED_L,
    );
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
        p.path(&crack, 4.4 + (1.0 - cough) * 2.0, INK);
        p.path(&[vec2(18.0, -52.0), vec2(26.0, -50.0)], 2.6, INK);
        p.path(&[vec2(22.0, -38.0), vec2(31.0, -41.0)], 2.6, INK);
    } else if o.welded {
        // the new seam glows, then cools
        let hot = (1.0 - o.glad * 0.6).max(0.0);
        p.line(&crack, 6.4, STEEL_S);
        for (x, y) in crack {
            p.fill(STEEL, &ell(x, y + 1.0, 2.0, 1.5));
        }
        if o.glad < 1.6 {
            let line: Vec<Vec2> = crack.iter().map(|&(x, y)| vec2(x, y)).collect();
            p.path(&line, 5.0, FLAME.with_alpha((hot.min(1.0) * 255.0) as u8));
        }
    }
    p.sh1(STEEL, 2.2, rr(63.0, -47.0, 9.0, 21.0, 4.0));
    if o.broken {
        let shut = if (0.0..0.6).contains(&cough) {
            0.0
        } else {
            0.62
        };
        p.eye(42.0, -60.0, 8.0, 10.5, (0.2, 0.4), shut);
        p.eye(58.0, -59.0, 7.0, 10.0, (0.2, 0.4), shut);
        p.path(&[vec2(33.0, -70.0), vec2(48.0, -76.0)], 3.0, INK);
        p.path(&[vec2(53.0, -74.0), vec2(67.0, -66.0)], 3.0, INK);
        if cough < 0.6 {
            p.oh(50.0, -45.0, 9.0, 3.4)
        } else {
            p.smile(50.0, -43.0, 8.0, -4.0)
        }
    } else {
        let wide = if o.glad < 1.0 { 1.15 } else { blink(t, 5) };
        let look = (0.5, if o.down { 0.5 } else { -o.nose * 6.0 });
        p.eye(42.0, -62.0, 8.0, 11.0, look, wide);
        p.eye(58.0, -61.0, 7.0, 10.5, look, wide);
        // it sets its teeth to plow
        if o.down {
            p.oh(50.0, -45.0, 11.0, 2.4)
        } else {
            p.grin(50.0, -45.0, 10.0, 3.2)
        }
    }
}

/// Towed behind, its hitch to the right of the origin. `sows`: it has a seed hopper on it.
pub fn plow(p: &mut Pen, down: bool, roll: f32, run: f32, sows: bool) {
    p.shadow(-8.0, 0.0, 30.0, 6.0);
    let y = if down { 0.0 } else { -7.0 };
    let jolt = trig::sin(roll * 5.0) * run;
    if down {
        // a wave of soil turns over behind the blades
        for i in 0..3 {
            let q = (roll * 0.9 + i as f32 / 3.0).fract();
            let (x, up) = (-24.0 - q * 20.0, trig::sin(q * PI) * 15.0);
            p.sh1(
                SOIL,
                1.6,
                ell_r(x, -up, 6.4 - q * 3.0, 4.8 - q * 2.0, q * 3.0),
            );
        }
    }
    p.path(
        &[vec2(24.0, -20.0), vec2(-24.0, -20.0 + y * 0.6 + jolt)],
        8.0,
        INK,
    );
    p.path(
        &[vec2(24.0, -20.0), vec2(-24.0, -20.0 + y * 0.6 + jolt)],
        3.6,
        TEAL,
    );
    for (i, x) in [-22.0, -6.0, 10.0].into_iter().enumerate() {
        let y = y + trig::sin(roll * 5.0 + i as f32 * 1.7) * run * 1.3;
        p.path(&[vec2(x, -20.0 + y), vec2(x - 2.0, -8.0 + y)], 5.0, INK);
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
    if sows {
        hopper(p, down, roll, y * 0.6 + jolt);
    }
}

/// A funnel of seed over the plow, with a spout behind the blades.
fn hopper(p: &mut Pen, down: bool, roll: f32, y: f32) {
    let steel = Color::hex(0xb7c1d6);
    let shade = Color::hex(0x8c97b2);
    p.at(-14.0, -22.0 + y, 0.0, 1.0, 1.0, |p| {
        for i in 0..5 {
            let jump = trig::sin(roll * 5.0 + i as f32 * 2.0).max(0.0) * 1.6;
            let color = if i % 2 == 0 { SEED } else { SEED_S };
            let at = vec2(-11.0 + i as f32 * 5.6, -28.0 - (i % 2) as f32 * 2.0 - jump);
            p.sh1(color, 1.2, ell_r(at.x, at.y, 4.0, 3.0, i as f32));
        }
        p.path(&[vec2(-6.0, -6.0), vec2(-19.0, 9.0)], 9.0, INK);
        p.path(&[vec2(-6.0, -6.0), vec2(-19.0, 9.0)], 4.8, shade);
        let cone = p.sh1(
            steel,
            2.2,
            poly(&[(-20.0, -28.0), (20.0, -28.0), (7.0, -4.0), (-7.0, -4.0)]),
        );
        p.shade(
            shade,
            &cone,
            &poly(&[(6.0, -30.0), (24.0, -30.0), (12.0, 0.0), (3.0, 0.0)]),
        );
        p.sh1(GOLD, 1.8, rr(-22.0, -31.0, 44.0, 5.4, 2.4));
        if down {
            let q = (roll * 1.3).fract();
            p.sh1(SEED, 1.1, ell(-20.0 - q * 3.0, 10.0 + q * 10.0, 2.6, 2.0));
        }
    });
}
