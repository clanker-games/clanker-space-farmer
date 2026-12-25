//! The four small robots, all facing right: mirror them for left.

use crate::crop_art::{Crop, picked};
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::PI;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Waterer,
    Picker,
    Planter,
    Hauler,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Waterer, Kind::Picker, Kind::Planter, Kind::Hauler];
    pub fn name(self) -> &'static str {
        match self {
            Kind::Waterer => "Waterer",
            Kind::Picker => "Picker",
            Kind::Planter => "Planter",
            Kind::Hauler => "Hauler",
        }
    }
}

/// A robot's pose.
#[derive(Clone, Copy)]
pub struct Pose {
    pub phase: f32,
    pub moving: f32,
    /// How far through its job it is, 0 when it is not at one.
    pub work: f32,
    pub load: Option<(Crop, u32)>,
    pub seed: u32,
    /// Its face is turned away.
    pub away: bool,
    /// It has no order, or nothing to do: it dozes.
    pub asleep: bool,
}

impl Pose {
    pub const STILL: Pose = Pose {
        phase: 0.0,
        moving: 0.0,
        work: 0.0,
        load: None,
        seed: 0,
        away: false,
        asleep: false,
    };
    fn open(&self, t: f32) -> f32 {
        if self.asleep {
            0.0
        } else {
            blink(t, self.seed)
        }
    }
}

pub fn robot(p: &mut Pen, kind: Kind, o: &Pose) {
    match kind {
        Kind::Waterer => waterer(p, o),
        Kind::Picker => picker(p, o),
        Kind::Planter => planter(p, o),
        Kind::Hauler => hauler(p, o),
    }
}

/// A walking watering can.
fn waterer(p: &mut Pen, o: &Pose) {
    let (t, a) = (p.t, o.moving);
    let s = trig::sin(o.phase);
    p.shadow(0.0, 0.0, 18.0, 5.5);
    let bob = -s.abs() * 4.0 * a + bounce(t + o.seed as f32) * (1.0 - a);
    let tilt = if o.work > 0.0 {
        0.3 + trig::sin(t * 14.0) * 0.03
    } else {
        s * 0.06 * a
    };
    for i in [0.0, 1.0] {
        let (fs, fc) = trig::sin_cos(o.phase + i * PI);
        let hx = i * 12.0 - 6.0;
        let (fx, fy) = (hx + fc * 8.0 * a, -fs.max(0.0) * 8.0 * a);
        p.hose((hx, -19.0 + bob), (fx, fy - 5.0), 17.0, 1.0, 5.6, None);
        p.sh(
            RED,
            1.6,
            &[
                ell(fx + 3.6, fy - 3.4, 6.0, 3.9),
                rr(fx - 5.4, fy - 6.4, 9.0, 6.4, 2.6),
            ],
        );
    }
    let open = o.open(t);
    p.at(0.0, -18.0 + bob, tilt, 1.0, 1.0, |p| {
        let handle = [
            (-14.0, -36.0),
            (-26.0, -30.0),
            (-25.0, -12.0),
            (-13.0, -6.0),
        ];
        p.line(&handle, 7.4, INK);
        p.line(&handle, 3.2, GOLD);
        let spout = [(12.0, -8.0), (22.0, -14.0), (29.0, -27.0)];
        p.line(&spout, 8.6, INK);
        p.line(&spout, 4.4, TEAL);
        p.sh1(GOLD, 2.0, ell_r(30.0, -29.0, 3.4, 7.4, 0.55));
        let tank = p.sh1(
            TEAL,
            2.4,
            blob(
                &[
                    (-15.0, -38.0),
                    (0.0, -41.0),
                    (15.0, -38.0),
                    (17.0, -20.0),
                    (16.0, -2.0),
                    (0.0, 1.0),
                    (-16.0, -2.0),
                    (-17.0, -20.0),
                ],
                0.13,
            ),
        );
        p.shade(TEAL_S, &tank, &ell_r(16.0, -14.0, 7.0, 30.0, 0.1));
        p.fill(TEAL_L, &ell_r(-11.0, -26.0, 2.0, 9.0, 0.1));
        p.sh1(
            GOLD,
            2.0,
            blob(
                &[
                    (-12.0, -41.0),
                    (0.0, -44.0),
                    (12.0, -41.0),
                    (10.0, -37.0),
                    (0.0, -36.0),
                    (-10.0, -37.0),
                ],
                0.17,
            ),
        );
        if !o.away {
            let ly = if o.work > 0.0 { 0.5 } else { 0.0 };
            p.eye(-3.0, -25.0, 4.6, 6.8, (0.5, ly), open);
            p.eye(6.2, -25.0, 4.2, 6.6, (0.5, ly), open);
            if o.work > 0.0 {
                p.oh(2.0, -14.5, 6.0, 1.6)
            } else {
                p.grin(2.0, -14.5, 6.0, 1.6)
            }
        }
        p.line(&[(-16.0, -7.0), (0.0, -4.5), (16.0, -7.0)], 1.4, INK);
    });
    if o.work > 0.0 {
        for i in 0..8 {
            let q = (t * 1.9 + i as f32 / 8.0).fract();
            let (x, y) = (
                33.0 + q * 13.0 + (i % 3) as f32 * 3.4,
                -36.0 + bob + q * q * 38.0,
            );
            p.sh1(WATER, 1.1, ell_r(x, y, 1.9, 2.9, -0.3));
        }
    }
}

/// A seed hopper on a pogo spring. Its phase is the hop, 0 to 1.
fn planter(p: &mut Pen, o: &Pose) {
    let t = p.t;
    let hop = if o.moving > 0.0 || o.work > 0.0 {
        o.phase.fract()
    } else {
        0.0
    };
    let still = hop == 0.0;
    let h = if still { 0.0 } else { trig::sin(hop * PI) };
    let squash = if still {
        bounce(t + o.seed as f32) * 0.03
    } else if h < 0.28 {
        (0.28 - h) * 0.8
    } else {
        -0.04
    };
    p.shadow(0.0, 0.0, 13.0 - h * 4.0, 4.5 - h);
    p.at(
        0.0,
        -h * 24.0,
        o.moving * 0.12 * trig::cos(hop * PI),
        1.0,
        1.0,
        |p| {
            let top = -25.0 * (1.0 - squash * 1.3);
            p.line(&[(0.0, top), (0.0, -4.0)], 3.0, INK);
            let coil: Vec<Vec2> = (0..=8)
                .map(|i| {
                    vec2(
                        if i % 2 == 1 { 6.0 } else { -6.0 },
                        top + 2.0 + (-8.0 - top) * i as f32 / 8.0,
                    )
                })
                .collect();
            p.path(&coil, 4.6, INK);
            p.path(&coil, 1.6, STEEL);
            p.sh1(STEEL, 2.0, poly(&[(-5.5, -8.0), (5.5, -8.0), (0.0, 1.5)]));
            p.at(0.0, top, 0.0, 1.0 + squash * 0.5, 1.0 - squash * 0.6, |p| {
                let ay = if o.asleep { -4.0 } else { -14.0 - h * 12.0 };
                p.hose((-14.0, -18.0), (-24.0, ay), 17.0, 1.0, 4.6, None);
                p.glove(-24.0, ay, PI + 0.8 - h, 0.72, true, Hand::Open, GLOVE);
                p.hose((14.0, -18.0), (25.0, ay), 17.0, -1.0, 4.6, None);
                p.glove(25.0, ay, -0.8 + h, 0.72, false, Hand::Open, GLOVE);
                p.fill(BROWN_S, &ell(0.0, -31.0, 17.0, 5.0));
                for i in 0..7 {
                    let color = if i % 2 == 0 { SEED_S } else { SEED };
                    p.sh1(
                        color,
                        1.1,
                        ell_r(
                            -12.0 + i as f32 * 4.0,
                            -33.0 - (i % 3) as f32 * 1.8,
                            2.7,
                            2.1,
                            i as f32,
                        ),
                    );
                }
                let bin = p.sh1(
                    GOLD,
                    2.4,
                    blob(
                        &[
                            (-19.0, -31.0),
                            (0.0, -28.0),
                            (19.0, -31.0),
                            (15.0, -14.0),
                            (6.0, 0.0),
                            (-6.0, 0.0),
                            (-15.0, -14.0),
                        ],
                        0.1,
                    ),
                );
                p.shade(GOLD_S, &bin, &ell_r(16.0, -14.0, 7.0, 24.0, 0.35));
                p.fill(GOLD_L, &ell_r(-13.0, -20.0, 1.8, 6.0, -0.25));
                if !o.away {
                    let ly = if h > 0.5 { 0.5 } else { 0.0 };
                    p.eye(-2.6, -19.0, 4.4, 6.2, (0.5, ly), o.open(t));
                    p.eye(6.0, -19.0, 4.0, 6.0, (0.5, ly), o.open(t));
                    if h > 0.6 {
                        p.oh(2.0, -10.0, 4.6, 1.3)
                    } else {
                        p.grin(2.0, -10.0, 4.6, 1.3)
                    }
                }
            });
        },
    );
}

/// Long arms, one wheel, a basket for a hat.
fn picker(p: &mut Pen, o: &Pose) {
    let t = p.t;
    p.shadow(0.0, 0.0, 15.0, 5.0);
    p.sh1(TIRE, 2.0, ell(0.0, -10.0, 10.0, 10.0));
    p.at(0.0, -10.0, o.phase, 1.0, 1.0, |p| {
        for i in 0..3 {
            let (s, c) = trig::sin_cos(i as f32 * 1.05);
            p.line(&[(-7.0 * c, -7.0 * s), (7.0 * c, 7.0 * s)], 1.6, LUG);
        }
    });
    p.sh1(GOLD, 1.6, ell(0.0, -10.0, 3.6, 3.6));
    let bob = bounce(t + o.seed as f32) * 0.8;
    let lean = trig::sin(t * 7.0 + o.seed as f32) * 0.035 + o.moving * 0.09;
    p.at(0.0, -10.0, lean, 1.0, 1.0, |p| {
        let w = o.work;
        let busy = w > 0.0;
        let r = if w < 0.5 { w * 2.0 } else { 2.0 - w * 2.0 };
        let (hx, hy) = if !busy {
            (21.0, -10.0 + bob)
        } else if w < 0.5 {
            (22.0 + r * 8.0, -18.0 + r * 26.0)
        } else {
            (8.0 + (1.0 - w) * 44.0, -44.0 + (1.0 - w) * 78.0)
        };
        let (bx, by) = if busy {
            (-20.0, -30.0)
        } else {
            (-21.0, -10.0 + bob)
        };
        p.hose((-10.0, -22.0 + bob), (bx, by), 24.0, 1.0, 5.4, None);
        p.glove(
            bx,
            by,
            if busy { -1.6 } else { 1.7 },
            0.8,
            true,
            Hand::Open,
            GLOVE,
        );
        for x in [-5.0, 5.0] {
            p.line(&[(x, 0.0), (x, -12.0)], 4.0, INK);
        }
        let body = p.sh1(RED, 2.4, rr(-16.0, -34.0 + bob, 32.0, 24.0, 9.0));
        p.shade(RED_S, &body, &rr(9.0, -40.0, 12.0, 40.0, 0.0));
        p.fill(RED_L, &ell(-12.0, -24.0 + bob, 1.7, 6.0));
        if !o.away {
            let ly = if busy { 0.6 } else { 0.0 };
            p.eye(-6.0, -25.0 + bob, 4.4, 6.0, (0.5, ly), o.open(t));
            p.eye(2.8, -25.0 + bob, 4.0, 5.8, (0.5, ly), o.open(t));
            p.grin(-1.6, -16.4 + bob, 5.0, 1.3);
        }
        if let Some((crop, n)) = o.load {
            for i in 0..n.min(6) {
                let x = -10.0 + (i as f32 * 6.4) % 21.0;
                let y = -45.0 + bob - if i > 3 { 4.0 } else { 0.0 };
                p.at(x, y, ((i % 3) as f32 - 1.0) * 0.5, 0.62, 0.62, |p| {
                    picked(p, crop)
                });
            }
        }
        let basket = p.sh1(
            WOOD,
            2.2,
            poly(&[
                (-19.0, -47.0 + bob),
                (19.0, -47.0 + bob),
                (15.0, -34.0 + bob),
                (-15.0, -34.0 + bob),
            ]),
        );
        let _ = basket;
        for i in 0..5 {
            let x = -14.0 + i as f32 * 7.0;
            p.line(&[(x, -46.0 + bob), (x * 0.82, -35.0 + bob)], 1.3, WOOD_S);
        }
        p.line(&[(-19.0, -47.0 + bob), (19.0, -47.0 + bob)], 5.0, INK);
        p.line(&[(-19.0, -47.0 + bob), (19.0, -47.0 + bob)], 2.0, GOLD_L);
        p.hose(
            (14.0, -20.0 + bob),
            (hx, hy),
            24.0,
            if w >= 0.5 { 1.0 } else { -1.0 },
            5.4,
            None,
        );
        if w >= 0.5
            && let Some((crop, _)) = o.load
        {
            p.at(hx + 2.0, hy + 4.0, 0.3, 0.62, 0.62, |p| picked(p, crop));
        }
        let (an, hand) = if !busy {
            (1.4, Hand::Open)
        } else if w < 0.5 {
            (1.2, Hand::Hold)
        } else {
            (-0.6, Hand::Hold)
        };
        p.glove(hx, hy, an, 0.8, false, hand, GLOVE);
    });
}

/// A patched hot air balloon with hose arms, which floats crates to the rocket.
fn hauler(p: &mut Pen, o: &Pose) {
    let (t, seed) = (p.t, o.seed as f32);
    let loaded = o.load.is_some();
    let ride = trig::sin(t * 2.6 + seed);
    let y = -62.0 + ride * 2.6 - if loaded { 12.0 } else { 0.0 };
    let sway = trig::sin(t * 2.6 + seed + 0.8) * 0.05 + o.moving * 0.1;
    p.shadow(0.0, 0.0, if loaded { 18.0 } else { 13.0 }, 4.6);
    p.at(0.0, y, sway, 1.0, 1.0, |p| {
        let puff = trig::sin(t * 5.0 + seed).max(0.0);
        let q = 1.0 + puff * 0.03;
        let lag = -o.moving * 5.0 - ride * 1.4;
        let (gx, gy) = if loaded { (14.0, 45.0) } else { (12.0, 34.0) };
        if let Some((crop, n)) = o.load {
            p.at(lag, 60.0, -sway, 0.92, 0.92, |p| {
                crate_of(p, Some(crop), n, WOOD)
            });
        }
        for f in [-1.0, 1.0] {
            let hy = gy
                + if loaded {
                    0.0
                } else {
                    trig::sin(t * 4.0 + f) * 1.5
                };
            p.hose(
                (f * 9.0, 13.0),
                (f * gx + lag, hy),
                if loaded { 34.0 } else { 24.0 },
                -f,
                4.8,
                None,
            );
            p.glove(
                f * gx + lag,
                hy,
                PI / 2.0,
                0.7,
                f < 0.0,
                if loaded { Hand::Hold } else { Hand::Open },
                GLOVE,
            );
        }
        if puff > 0.15 {
            p.sh1(
                FLAME,
                1.4,
                blob(
                    &[
                        (-3.4, 24.0),
                        (0.0, 24.0 - 9.0 * puff),
                        (3.4, 24.0),
                        (0.0, 26.5),
                    ],
                    0.16,
                ),
            );
        }
        p.line(&[(-5.0, 14.0), (-4.4, 26.0)], 2.2, INK);
        p.line(&[(5.0, 14.0), (4.4, 26.0)], 2.2, INK);
        p.sh1(STEEL, 2.0, rr(-7.0, 25.0, 14.0, 7.0, 2.4)); // the burner
        p.at(0.0, 14.0, 0.0, 1.0 / q, q, |p| {
            let bag = p.sh1(
                PLUM,
                2.4,
                blob(
                    &[
                        (0.0, -46.0),
                        (15.0, -41.0),
                        (22.0, -26.0),
                        (17.0, -10.0),
                        (7.0, 1.0),
                        (-7.0, 1.0),
                        (-17.0, -10.0),
                        (-22.0, -26.0),
                        (-15.0, -41.0),
                    ],
                    0.165,
                ),
            );
            for x in [-15.5, 0.0, 15.5] {
                let gore = poly(&[
                    (x, -48.0),
                    (x * 1.16 + 3.6, -38.0),
                    (x * 1.22 + 4.6, -24.0),
                    (x * 0.9 + 3.6, -10.0),
                    (x * 0.42 + 1.6, 3.0),
                    (x * 0.42 - 1.6, 3.0),
                    (x * 0.9 - 3.6, -10.0),
                    (x * 1.22 - 4.6, -24.0),
                    (x * 1.16 - 3.6, -38.0),
                ]);
                p.shade(CREAM, &bag, &gore);
            }
            let dim = clipped(&bag, &ell_r(19.0, -18.0, 9.0, 30.0, 0.22));
            p.fill_a(INK, 0.24, &dim);
            p.sh1(GOLD, 1.4, rr(-15.5, -39.5, 8.0, 7.0, 1.6)); // a patch
            p.line(&[(-10.0, -3.4), (0.0, -1.0), (10.0, -3.4)], 1.5, INK);
            if !o.away {
                let ly = if loaded { 0.4 } else { 0.0 };
                p.eye(-2.4, -23.0, 4.6, 6.6, (0.5, ly), o.open(t));
                p.eye(6.8, -23.0, 4.2, 6.4, (0.5, ly), o.open(t));
                p.grin(2.4, -13.4, 5.2, 1.4);
            }
        });
    });
}

/// A crate on the ground, with up to three of what is in it showing.
pub fn crate_of(p: &mut Pen, crop: Option<Crop>, n: u32, wood: Color) {
    if let Some(crop) = crop {
        let show = n.min(3);
        for i in 0..show {
            let x = (i as f32 - (show as f32 - 1.0) / 2.0) * 8.0;
            p.at(x, -14.0, x * 0.045, 0.6, 0.6, |p| picked(p, crop));
        }
    }
    p.sh1(wood, 2.2, rr(-15.0, -17.0, 30.0, 17.0, 2.0));
    p.line(&[(-14.0, -8.5), (14.0, -8.5)], 1.6, WOOD_S);
    p.fill_a(INK, 0.16, &rr(-15.0, -17.0, 4.0, 17.0, 0.0));
    p.fill_a(INK, 0.16, &rr(11.0, -17.0, 4.0, 17.0, 0.0));
}
