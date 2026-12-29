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
    /// Never woken by the rocket: only the bench has oil cans, and torches.
    Oiler,
    /// The repair robot.
    Mender,
}

impl Kind {
    /// The four who wake as the rocket fills, in that order.
    pub const WOKEN: [Kind; 4] = [Kind::Waterer, Kind::Picker, Kind::Planter, Kind::Hauler];
    pub const ALL: [Kind; 6] = [
        Kind::Waterer,
        Kind::Picker,
        Kind::Planter,
        Kind::Hauler,
        Kind::Oiler,
        Kind::Mender,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Kind::Waterer => "Waterer",
            Kind::Picker => "Picker",
            Kind::Planter => "Planter",
            Kind::Hauler => "Hauler",
            Kind::Oiler => "Oiler",
            Kind::Mender => "Mender",
        }
    }
}

/// A robot's pose.
#[derive(Clone, Copy)]
pub struct Pose {
    pub phase: f32,
    pub moving: f32,
    /// How far it goes in a radian of its phase, as it is drawn: +x is ahead.
    pub stride: Vec2,
    /// How far through its job it is, 0 when it is not at one.
    pub work: f32,
    /// The job is at a pond, a crate or the rocket, not at a tile.
    pub away_job: bool,
    pub load: Option<(Crop, u32)>,
    /// How full the waterer's tank is, 0 to 1.
    pub full: f32,
    pub seed: u32,
    /// Its face is turned away.
    pub away: bool,
    /// It has nothing to do: it dozes.
    pub asleep: bool,
    /// It has no order yet and asks for one.
    pub asks: bool,
    /// Worn, from 0 to 1: its lids and its back sink.
    pub wear: f32,
    /// How far through its cheer at an order it is, from 0 to 1, or past it.
    pub glad: f32,
    /// How far through being oiled it is, the same way.
    pub oiled: f32,
    /// How it does down in the cave.
    pub brawl: crate::fight_art::Brawl,
}

impl Pose {
    pub const STILL: Pose = Pose {
        phase: 0.0,
        moving: 0.0,
        stride: vec2(10.1, 0.0),
        work: 0.0,
        away_job: false,
        load: None,
        full: 0.6,
        seed: 0,
        away: false,
        asleep: false,
        asks: false,
        wear: 0.0,
        glad: 1.0,
        oiled: 1.0,
        brawl: crate::fight_art::Brawl::NONE,
    };

    pub(crate) fn open(&self, t: f32) -> f32 {
        if self.asleep {
            0.0
        } else if self.oiled < 1.0 {
            1.12
        } else {
            blink(t, self.seed) * (1.0 - (self.wear - 0.4).max(0.0) * 0.75)
        }
    }

    /// The beat it bobs to: slower asleep, with a hitch in it when it is worn.
    pub(crate) fn beat(&self, t: f32) -> f32 {
        let t = t + self.seed as f32 * 0.21;
        if self.asleep {
            trig::sin(t * 2.4) * 1.3
        } else if self.wear > 0.55 {
            bounce(t * 0.7) * 0.7 + trig::sin(t * 37.0) * 0.35
        } else {
            bounce(t)
        }
    }

    /// Up in the air and stretched: a leap for an order, a shiver for oil.
    pub(crate) fn leap(&self) -> (f32, f32) {
        if self.glad < 1.0 {
            // down, up, down and a small one after
            let [y, tall] = keys(
                self.glad,
                &[
                    (0.0, [0.0, 1.0]),
                    (0.16, [0.0, 0.76]),
                    (0.4, [-21.0, 1.18]),
                    (0.6, [0.0, 0.8]),
                    (0.75, [-6.0, 1.06]),
                    (0.88, [0.0, 0.94]),
                    (1.0, [0.0, 1.0]),
                ],
            );
            (y, tall)
        } else if self.oiled < 1.0 {
            (0.0, 1.0 + wobble(self.oiled, 5.0) * 0.2)
        } else if self.asleep {
            (0.0, 0.93)
        } else {
            (0.0, 1.0 - self.wear * 0.05)
        }
    }
}

/// A grin while it is fresh, a flat line as it wears, and a small open one asleep.
pub(crate) fn mouth(p: &mut Pen, o: &Pose, x: f32, y: f32, w: f32, h: f32) {
    if o.asleep {
        p.oh(
            x,
            y + 1.0,
            w * 0.4,
            0.6 + trig::sin(p.t * 2.4 + o.seed as f32 * 0.5).max(0.0) * 0.7,
        )
    } else if o.wear > 0.55 {
        p.smile(x, y + 1.5, w * 0.8, -1.6 * o.wear)
    } else {
        p.grin(x, y, w, h)
    }
}

pub fn robot(p: &mut Pen, kind: Kind, o: &Pose) {
    match kind {
        Kind::Waterer => waterer(p, o),
        Kind::Picker => picker(p, o),
        Kind::Planter => planter(p, o),
        Kind::Hauler => hauler(p, o),
        // there is none that is not built
        Kind::Oiler | Kind::Mender => {}
    }
}

/// The share of the waterer's walk that a foot stands: it scurries.
pub(crate) const SCURRY: f32 = 0.36;

/// A walking watering can.
fn waterer(p: &mut Pen, o: &Pose) {
    let (t, a, w) = (p.t, o.moving, o.work);
    let s = trig::sin(o.phase);
    let (hop, tall) = o.leap();
    let (fills, pours) = (w > 0.0 && o.away_job, w > 0.0 && !o.away_job);
    p.shadow(0.0, 0.0, 18.0 + hop * 0.3, 5.5 + hop * 0.1);
    // pour: lean back for it, tip, then shake the last drops off. Fill: bow to the pond and drink
    let [tilt, duck, belly] = if pours {
        keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.18, [-0.26, -3.0, 1.05]),
                (0.38, [0.46, 1.5, 0.95]),
                (0.76, [0.42, 1.0, 0.95]),
                (0.88, [-0.12, -2.0, 1.04]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        )
    } else if fills {
        keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.25, [0.95, 5.0, 0.94]),
                (0.8, [0.9, 5.0, 1.1]),
                (0.92, [-0.14, -3.0, 1.12]),
                (1.0, [0.0, 0.0, 1.05]),
            ],
        )
    } else {
        // it waddles, and what is in it slops the other way
        [
            s * 0.1 * a + trig::sin(o.phase - 0.9) * 0.05 * a + o.wear * 0.06,
            0.0,
            1.0 + o.full * 0.04,
        ]
    };
    let gulp = if fills && (0.25..0.8).contains(&w) {
        trig::sin(t * 26.0) * 0.03
    } else {
        0.0
    };
    let up = trig::sin(o.phase - 0.6).abs();
    let bob = -(up - 0.3) * 5.0 * a + o.beat(t) * (1.0 - a) + duck + hop;
    let sq = tall * (1.0 + (up - 0.5) * 0.1 * a);
    for i in [0.0, 1.0] {
        let foot = step(o.phase + i * PI, SCURRY);
        let hx = i * 12.0 - 6.0;
        let tip = trig::sin(foot.roll.abs()) * if foot.roll > 0.0 { 8.0 } else { 4.0 };
        let (fx, fy) = (
            hx + foot.ahead * o.stride.x * a,
            (foot.ahead * o.stride.y - foot.lift * 8.0 - tip) * a + hop * 0.75,
        );
        p.hose((hx, -19.0 + bob), (fx, fy - 5.0), 19.0, -1.0, 5.6, None);
        // the shoes flap
        p.at(fx, fy, foot.roll * a - hop * 0.02, 1.0, 1.0, |p| {
            p.sh(
                RED,
                1.6,
                &[ell(3.6, -3.4, 6.0, 3.9), rr(-5.4, -6.4, 9.0, 6.4, 2.6)],
            );
        });
    }
    let open = o.open(t);
    let wide = belly + gulp + (1.0 - sq) * 0.6;
    p.at(0.0, -18.0 + bob, tilt, wide, sq, |p| {
        // the handle trails as it goes
        let lag = trig::sin(o.phase * 2.0 - 1.0) * 1.8 * a - hop * 0.15;
        let handle = [
            (-14.0, -36.0),
            (-26.0, -30.0 + lag),
            (-25.0, -12.0 + lag),
            (-13.0, -6.0),
        ];
        p.line(&handle, 7.4, INK);
        p.line(&handle, 3.2, GOLD);
        let nose = -tilt * 4.0 + lag * 0.7;
        let spout = [
            (12.0, -8.0),
            (22.0, -14.0 + nose * 0.4),
            (29.0, -27.0 + nose),
        ];
        p.line(&spout, 8.6, INK);
        p.line(&spout, 4.4, TEAL);
        p.sh1(GOLD, 2.0, ell_r(30.0, -29.0 + nose, 3.4, 7.4, 0.55));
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
        // the lid hops off its rim on a landing
        let lid = trig::sin(o.phase * 2.0 + 1.45).max(0.0) * 2.0 * a
            + (-hop * 0.12)
            + if o.oiled < 1.0 {
                wobble(o.oiled, 4.0).abs() * 9.0
            } else {
                0.0
            };
        p.sh1(
            GOLD,
            2.0,
            blob(
                &[
                    (-12.0, -41.0 - lid),
                    (0.0, -44.0 - lid),
                    (12.0, -41.0 - lid),
                    (10.0, -37.0 - lid),
                    (0.0, -36.0 - lid),
                    (-10.0, -37.0 - lid),
                ],
                0.17,
            ),
        );
        if !o.away {
            let look = if w > 0.0 {
                (0.5, 0.6)
            } else if o.asks {
                (0.1, -0.6)
            } else {
                (0.5, 0.0)
            };
            p.eye(-3.0, -25.0, 4.6, 6.8, look, open);
            p.eye(6.2, -25.0, 4.2, 6.6, look, open);
            if pours || o.oiled < 1.0 {
                p.oh(2.0, -14.5, 6.0, 1.6)
            } else if fills || o.asleep {
                p.smile(2.0, -13.6, 3.4, if fills { -1.0 } else { 1.2 })
            } else {
                mouth(p, o, 2.0, -14.5, 6.0, 1.6)
            }
        }
        p.line(&[(-16.0, -7.0), (0.0, -4.5), (16.0, -7.0)], 1.4, INK);
    });
    if pours && (0.3..0.92).contains(&w) {
        let thin = if w > 0.76 { 3 } else { 7 };
        for i in 0..thin {
            let q = (t * 2.3 + i as f32 / thin as f32).fract();
            let d = (i % 3) as f32 - 1.0;
            let (x, y) = (35.0 + q * (7.0 + d * 5.0), -28.0 + q * q * 30.0);
            // each drop stretches as it falls
            p.sh1(
                WATER,
                1.1,
                ell_r(x, y, 1.9 - q * 0.4, 2.4 + q * 1.6, -0.3 * (1.0 - q)),
            );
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
    let (leap, tall) = o.leap();
    let up = h * 25.0 - leap;
    // squashed on the ground, long in the air, and the body comes down after the drill
    let squash = if still {
        o.beat(t) * 0.05 + if o.asleep { 0.22 } else { 0.0 } + (1.0 - tall) + o.wear * 0.08
    } else if h < 0.34 {
        (0.34 - h) * 1.25
    } else {
        -(h - 0.34) * 0.2
    };
    let rise = trig::cos(hop * PI) * if still { 0.0 } else { 1.0 };
    p.shadow(0.0, 0.0, 14.0 - up * 0.2, 4.8 - up * 0.06);
    // the drill turns in as it lands
    let spin = if o.work > 0.0 {
        t * 40.0
    } else {
        o.phase * 5.0
    };
    p.at(0.0, -up, o.moving * 0.17 * rise, 1.0, 1.0, |p| {
        let top = -25.0 * (1.0 - squash * 1.3);
        p.line(&[(0.0, top), (0.0, -4.0)], 3.0, INK);
        let coil: Vec<Vec2> = (0..=8)
            .map(|i| {
                vec2(
                    if i % 2 == 1 { 6.0 } else { -6.0 } * (1.0 + squash * 0.5),
                    top + 2.0 + (-8.0 - top) * i as f32 / 8.0,
                )
            })
            .collect();
        p.path(&coil, 4.6, INK);
        p.path(&coil, 1.6, STEEL);
        p.sh1(STEEL, 2.0, poly(&[(-5.5, -8.0), (5.5, -8.0), (0.0, 1.5)]));
        let groove = trig::sin(spin) * 2.6;
        p.path(
            &[vec2(groove - 1.2, -7.0), vec2(groove * 0.4 + 0.8, -2.8)],
            1.3,
            INK,
        );
        p.at(
            0.0,
            top,
            -o.moving * rise * 0.12,
            1.0 + squash * 0.55,
            1.0 - squash * 0.6,
            |p| {
                // the arms are thrown up on the way down
                let ay = if o.asleep {
                    1.0
                } else if o.asks {
                    -26.0
                } else {
                    -16.0 + rise * 11.0 - (leap * 0.6).abs()
                };
                let reach = if o.asks {
                    21.0
                } else if o.asleep {
                    17.0
                } else {
                    25.0
                };
                p.hose(
                    (-14.0, -18.0),
                    (-reach, if o.asks { -10.0 } else { ay }),
                    17.0,
                    1.0,
                    4.6,
                    None,
                );
                p.glove(
                    -reach,
                    if o.asks { -10.0 } else { ay },
                    if o.asleep { 1.8 } else { PI + 0.8 + rise * 0.7 },
                    0.72,
                    true,
                    Hand::Open,
                    GLOVE,
                );
                p.hose((14.0, -18.0), (reach, ay), 19.0, -1.0, 4.6, None);
                p.glove(
                    reach,
                    ay,
                    if o.asleep { 1.3 } else { -0.8 - rise * 0.7 },
                    0.72,
                    false,
                    Hand::Open,
                    GLOVE,
                );
                p.fill(BROWN_S, &ell(0.0, -31.0, 17.0, 5.0));
                for i in 0..5 {
                    // the seeds jump in the hopper as it turns over at the top
                    let jump = ((-rise - i as f32 * 0.12).max(0.0) * (1.0 - h) * 14.0).min(6.0)
                        + if o.oiled < 1.0 {
                            wobble(o.oiled, 6.0).abs() * 8.0
                        } else {
                            0.0
                        };
                    let color = if i % 2 == 0 { SEED_S } else { SEED };
                    p.sh1(
                        color,
                        1.1,
                        ell_r(
                            -11.0 + i as f32 * 5.5,
                            -33.0 - (i % 3) as f32 * 1.6 - jump,
                            3.1,
                            2.4,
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
                    let look = if o.asks {
                        (0.1, -0.6)
                    } else {
                        (
                            0.5,
                            if rise < 0.0 || o.work > 0.0 {
                                0.6
                            } else {
                                -0.2
                            },
                        )
                    };
                    p.eye(-2.6, -19.0, 4.4, 6.2, look, o.open(t));
                    p.eye(6.0, -19.0, 4.0, 6.0, look, o.open(t));
                    if h > 0.6 || o.oiled < 1.0 {
                        p.oh(2.0, -10.0, 4.6, 1.3)
                    } else {
                        mouth(p, o, 2.0, -10.0, 4.6, 1.3)
                    }
                }
            },
        );
    });
    if !still && h < 0.3 {
        // earth thrown up round the drill
        for x in [-1.0, 1.0] {
            p.fill(
                SOIL_HI,
                &ell(
                    x * (7.0 + h * 26.0),
                    -2.0 - h * 14.0,
                    2.6 - h * 4.0,
                    2.2 - h * 4.0,
                ),
            );
        }
    }
}

/// How big the picker's wheel is.
pub const WHEEL: f32 = 10.0;

/// Long arms, one wheel, a basket for a hat.
fn picker(p: &mut Pen, o: &Pose) {
    let (t, w) = (p.t, o.work);
    let (hop, tall) = o.leap();
    let (tips, picks) = (w > 0.0 && o.away_job, w > 0.0 && !o.away_job);
    let beat = o.beat(t);
    // pick: reach, take hold, lean back on it, and it comes with a jerk. Tip: bow to the crate
    let [hx, hy, turn, lean, stretch] = if picks {
        keys(
            w,
            &[
                (0.0, [21.0, -10.0, 1.0, 0.05, 1.0]),
                (0.2, [29.0, 6.0, 1.2, 0.2, 0.92]),
                (0.34, [29.0, 8.0, 1.2, 0.1, 0.9]),
                (0.5, [26.0, 4.0, 1.0, -0.24, 1.08]),
                (0.62, [24.0, -36.0, -0.6, -0.16, 1.16]),
                (0.82, [6.0, -57.0, -1.6, 0.0, 0.94]),
                (1.0, [21.0, -10.0, 1.2, 0.05, 1.0]),
            ],
        )
    } else if tips {
        keys(
            w,
            &[
                (0.0, [21.0, -10.0, 1.2, 0.0, 1.0]),
                (0.2, [17.0, -44.0, -0.6, -0.2, 1.08]),
                (0.45, [22.0, -38.0, 0.0, 0.62, 0.95]),
                (0.75, [22.0, -38.0, 0.0, 0.6, 0.97]),
                (1.0, [21.0, -10.0, 1.2, 0.0, 1.0]),
            ],
        )
    } else if o.asks {
        [16.0, -50.0 + beat * 2.0, -1.5 + beat * 0.2, 0.0, 1.0]
    } else {
        // the arms hang and swing against the wheel
        let sway = trig::sin(o.phase * 0.45) * o.moving;
        [
            21.0 - o.moving * 5.0 - sway * 5.0,
            -9.0 + beat - o.moving * 3.0,
            1.4 + sway * 0.5,
            0.0,
            1.0,
        ]
    };
    let balance = trig::sin(t * 7.0 + o.seed as f32) * if o.asleep { 0.015 } else { 0.045 }
        + o.moving * 0.13
        + o.wear * 0.08;
    let sq = tall * stretch * (1.0 + beat * 0.025);
    p.shadow(0.0, 0.0, 15.0 + hop * 0.25, 5.0 + hop * 0.1);
    let wheel = 1.0 + (1.0 - sq) * 0.35;
    p.at(0.0, hop, 0.0, wheel, 1.0 / wheel, |p| {
        p.sh1(TIRE, 2.0, ell(0.0, -WHEEL, WHEEL, WHEEL));
        p.at(0.0, -10.0, o.phase, 1.0, 1.0, |p| {
            for i in 0..3 {
                let (s, c) = trig::sin_cos(i as f32 * 1.05);
                p.line(&[(-7.0 * c, -7.0 * s), (7.0 * c, 7.0 * s)], 1.6, LUG);
            }
        });
        p.sh1(GOLD, 1.6, ell(0.0, -10.0, 3.6, 3.6));
    });
    p.at(
        0.0,
        -10.0 + hop,
        lean + balance,
        1.0 + (1.0 - sq) * 0.7,
        1.0,
        |p| {
            // everything above the wheel rides on two hoses that stretch
            let y = |v: f32| v * sq;
            let (bx, by, bt) = if picks {
                (-20.0, y(-30.0), -1.6)
            } else if tips {
                (-19.0, y(-46.0), -1.2)
            } else {
                (-21.0 + o.moving * 3.0, -9.0 - beat, 1.7)
            };
            p.hose((-10.0, y(-22.0)), (bx, by), 24.0, 1.0, 5.4, None);
            p.glove(bx, by, bt, 0.8, true, Hand::Open, GLOVE);
            for x in [-5.0, 5.0] {
                p.line(&[(x, 0.0), (x, y(-13.0))], 4.0, INK);
            }
            let body = p.sh1(RED, 2.4, rr(-16.0, y(-34.0), 32.0, 24.0 * sq, 9.0));
            p.shade(RED_S, &body, &rr(9.0, y(-40.0), 12.0, 44.0, 0.0));
            p.fill(RED_L, &ell(-12.0, y(-24.0), 1.7, 6.0));
            if !o.away {
                // it watches the hand
                let look = if picks {
                    (
                        ((hx - 5.0) / 30.0).clamp(0.0, 0.6),
                        ((hy + 24.0) / 30.0).clamp(-0.8, 0.7),
                    )
                } else if tips {
                    (0.5, 0.6)
                } else if o.asks {
                    (0.1, -0.6)
                } else {
                    (0.5, 0.0)
                };
                p.eye(-6.0, y(-25.0), 4.4, 6.0, look, o.open(t));
                p.eye(2.8, y(-25.0), 4.0, 5.8, look, o.open(t));
                if picks && (0.3..0.62).contains(&w) {
                    // teeth set
                    p.smile(-1.6, y(-15.0), 4.0, -1.4);
                } else if o.oiled < 1.0 || picks && w > 0.6 {
                    p.oh(-1.6, y(-16.6), 5.0, 1.4);
                } else {
                    mouth(p, o, -1.6, y(-16.4), 5.0, 1.3);
                }
            }
            // the basket sits loose: it tips with the bow and jumps with the jerk
            let slip = if tips {
                keys(
                    w,
                    &[(0.0, [0.0]), (0.45, [0.35]), (0.75, [0.35]), (1.0, [0.0])],
                )[0]
            } else {
                -lean * 0.4 + trig::sin(o.phase * 0.45 - 0.8) * 0.05 * o.moving
            };
            let jump = if picks {
                keys(
                    w,
                    &[(0.5, [0.0]), (0.62, [5.0]), (0.8, [-1.5]), (1.0, [0.0])],
                )[0]
            } else {
                -hop * 0.2
            };
            p.at(0.0, y(-34.0) - jump, slip, 1.0, 1.0, |p| {
                if let Some((crop, n)) = o.load {
                    // the one in its hand is not in yet
                    let held = u32::from(picks && (0.5..0.84).contains(&w));
                    for i in 0..(n - held).min(4) {
                        let x = -11.0 + i as f32 * 7.4;
                        p.at(
                            x,
                            -10.0 - jump * 0.8 - (i % 2) as f32 * 3.0,
                            ((i % 3) as f32 - 1.0) * 0.45,
                            0.62,
                            0.62,
                            |p| picked(p, crop),
                        );
                    }
                }
                p.sh1(
                    WOOD,
                    2.2,
                    poly(&[(-19.0, -13.0), (19.0, -13.0), (15.0, 0.0), (-15.0, 0.0)]),
                );
                for i in 0..4 {
                    let x = -12.0 + i as f32 * 8.0;
                    p.line(&[(x, -12.0), (x * 0.82, -1.0)], 1.3, WOOD_S);
                }
                p.line(&[(-19.0, -13.0), (19.0, -13.0)], 5.0, INK);
                p.line(&[(-19.0, -13.0), (19.0, -13.0)], 2.0, GOLD_L);
            });
            let reach = vec2(hx - 14.0, hy - y(-20.0)).length();
            p.hose(
                (14.0, y(-20.0)),
                (hx, hy),
                f32::max(24.0, reach),
                if w >= 0.55 || o.asks { 1.0 } else { -1.0 },
                5.4,
                None,
            );
            if picks
                && (0.5..0.84).contains(&w)
                && let Some((crop, _)) = o.load
            {
                // pulled long, then round again
                let long = keys(
                    w,
                    &[(0.5, [1.35]), (0.62, [1.2]), (0.74, [0.9]), (0.84, [1.0])],
                )[0];
                p.at(
                    hx + 2.0,
                    hy + 6.0,
                    turn * 0.2,
                    0.62 / long,
                    0.62 * long,
                    |p| picked(p, crop),
                );
            }
            let hand = if picks && (0.12..0.86).contains(&w) || tips {
                Hand::Hold
            } else {
                Hand::Open
            };
            p.glove(hx, hy, turn, 0.8, false, hand, GLOVE);
        },
    );
}

/// A patched hot air balloon with hose arms, which floats crates to the rocket.
fn hauler(p: &mut Pen, o: &Pose) {
    let (t, seed, w) = (p.t, o.seed as f32, o.work);
    let loaded = o.load.is_some();
    let (hop, tall) = o.leap();
    let ride = trig::sin(t * 2.6 + seed) * if o.asleep { 0.6 } else { 1.0 };
    // it sinks onto its work, breathes in, and is lifted by the breath
    let [dip, breath, reach] = if w > 0.0 {
        keys(
            w,
            &[
                (0.0, [0.0, 1.0, 0.0]),
                (0.35, [13.0, 0.92, 6.0]),
                (0.6, [15.0, 1.12, 9.0]),
                (0.85, [-5.0, 1.08, 2.0]),
                (1.0, [0.0, 1.0, 0.0]),
            ],
        )
    } else {
        [if o.asleep { 9.0 } else { 0.0 } + o.wear * 5.0, 1.0, 0.0]
    };
    let y = -62.0 + ride * 2.8 - if loaded { 12.0 } else { 0.0 } + dip + hop * 0.6;
    // the bag leads and the crate swings after
    let sway = trig::sin(t * 2.6 + seed + 0.8) * 0.06 + o.moving * 0.15 + o.wear * 0.07;
    p.shadow(0.0, 0.0, if loaded { 18.0 } else { 13.0 } + dip * 0.2, 4.6);
    p.at(0.0, y, sway, 1.0, 1.0, |p| {
        let puff = if w > 0.35 {
            1.0
        } else {
            trig::sin(t * if o.moving > 0.5 { 8.0 } else { 5.0 } + seed).max(0.0)
        };
        let puff = if o.asleep { 0.0 } else { puff };
        let q = (1.0 + puff * 0.04) * breath * tall * if o.asleep { 0.94 } else { 1.0 };
        let lag = -o.moving * 8.0 - trig::sin(t * 2.6 + seed - 0.6) * 2.4;
        let (gx, gy) = if loaded {
            (14.0, 45.0)
        } else {
            (12.0, 34.0 + reach)
        };
        if let Some((crop, n)) = o.load {
            p.at(lag, 60.0, -sway * 1.5, 0.92, 0.92, |p| {
                crate_of(p, Some(crop), n, WOOD)
            });
        }
        for f in [-1.0, 1.0] {
            let (mut hx, mut hy, mut an) = (
                f * gx + lag,
                gy + if loaded {
                    0.0
                } else {
                    trig::sin(t * 4.0 + f) * 2.0
                },
                PI / 2.0 + lag * 0.04,
            );
            if o.asks && f > 0.0 || o.glad < 1.0 {
                (hx, hy, an) = (
                    f * 27.0,
                    -14.0 + ride * 3.0 + hop * 0.4,
                    -PI / 2.0 + f * 0.4,
                );
            }
            let long = vec2(hx - f * 9.0, hy - 13.0)
                .length()
                .max(if loaded { 34.0 } else { 24.0 });
            p.hose((f * 9.0, 13.0), (hx, hy), long, -f, 4.8, None);
            p.glove(
                hx,
                hy,
                an,
                0.7,
                f < 0.0,
                if loaded || w > 0.4 {
                    Hand::Hold
                } else {
                    Hand::Open
                },
                GLOVE,
            );
        }
        if puff > 0.15 {
            let h = (10.0 + trig::sin(t * 50.0) * 2.0) * puff;
            p.sh1(
                FLAME,
                1.4,
                blob(
                    &[(-3.6, 24.0), (0.0, 24.0 - h), (3.6, 24.0), (0.0, 26.5)],
                    0.16,
                ),
            );
        }
        p.line(&[(-5.0, 14.0), (-4.4, 26.0)], 2.2, INK);
        p.line(&[(5.0, 14.0), (4.4, 26.0)], 2.2, INK);
        p.sh1(STEEL, 2.0, rr(-7.0, 25.0, 14.0, 7.0, 2.4)); // the burner
        p.at(0.0, 14.0, o.moving * 0.05, 2.0 - q, q, |p| {
            let slack = if o.asleep { 3.0 } else { 0.0 };
            let bag = p.sh1(
                PLUM,
                2.4,
                blob(
                    &[
                        (0.0, -46.0 + slack * 2.0),
                        (15.0, -41.0 + slack),
                        (22.0 + slack * 0.6, -26.0),
                        (17.0, -10.0),
                        (7.0, 1.0),
                        (-7.0, 1.0),
                        (-17.0, -10.0),
                        (-22.0 - slack * 0.6, -26.0),
                        (-15.0, -41.0 + slack),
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
            p.sh1(GOLD, 1.4, rr(-15.5, -39.5 + slack * 2.2, 8.0, 7.0, 1.6)); // a patch
            p.line(&[(-10.0, -3.4), (0.0, -1.0), (10.0, -3.4)], 1.5, INK);
            if !o.away {
                let look = if w > 0.0 {
                    (0.2, 0.7)
                } else if o.asks {
                    (0.1, 0.4)
                } else {
                    (0.5, if loaded { 0.4 } else { 0.0 })
                };
                p.eye(-2.4, -23.0, 4.6, 6.6, look, o.open(t));
                p.eye(6.8, -23.0, 4.2, 6.4, look, o.open(t));
                if w > 0.35 && w < 0.7 {
                    // cheeks out
                    p.oh(2.4, -13.4, 3.6, 1.2)
                } else {
                    mouth(p, o, 2.4, -13.4, 5.2, 1.4)
                }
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
