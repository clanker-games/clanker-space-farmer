//! The two crops, five stages each, after two old pixel crops of the owner's own: a ringed gold
//! melon, and a berry that droops from a curled stem. A ripe one wakes up, so its eyes say
//! "pick me".

use crate::pen::{pal::*, *};
use engine::prelude::*;

/// The last stage: ripe.
pub const RIPE: u8 = 4;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Crop {
    Melon,
    Berry,
}

impl Crop {
    pub const ALL: [Crop; 2] = [Crop::Melon, Crop::Berry];
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn plural(self) -> &'static str {
        match self {
            Crop::Melon => "gold melons",
            Crop::Berry => "droopberries",
        }
    }
    pub fn other(self) -> Crop {
        match self {
            Crop::Melon => Crop::Berry,
            Crop::Berry => Crop::Melon,
        }
    }
    /// Its color where a crop is only a dot or a bar.
    pub fn color(self) -> Color {
        match self {
            Crop::Melon => GOLD,
            Crop::Berry => BERRY,
        }
    }
}

const RUST: Color = Color::hex(0xd97a3a);
const STEM: Color = Color::hex(0x5b9fb5);
const STEM_S: Color = Color::hex(0x3a7489);
const BERRY: Color = Color::hex(0xa35cc0);
const BERRY_S: Color = Color::hex(0x7c3f99);
const BERRY_L: Color = Color::hex(0xd59be6);

/// A leaf from the ground, leaning.
fn leaf(p: &mut Pen, x: f32, lean: f32, h: f32, w: f32, color: Color) {
    p.at(x, 0.0, lean, 1.0, 1.0, |p| {
        p.sh1(
            color,
            1.7,
            blob(&[(0.0, 2.0), (-w, -h * 0.5), (0.0, -h), (w, -h * 0.5)], 0.2),
        );
        p.line(&[(0.0, -h * 0.15), (0.0, -h * 0.62)], 1.3, INK);
    });
}

fn stem(p: &mut Pen, points: &[(f32, f32)], w: f32) {
    p.line(points, w + 3.4, INK);
    p.line(points, w, STEM);
}

/// The melon itself, standing on the origin, `r` wide either side.
fn melon(p: &mut Pen, r: f32, green: bool) {
    let (skin, dark) = if green {
        (Color::hex(0xb9c06a), Color::hex(0x8f9a48))
    } else {
        (GOLD_L, GOLD)
    };
    let y = -r * 0.82;
    let ball = p.sh1(skin, 2.2, ell(0.0, y, r, r * 0.86));
    // its rings
    for x in [-0.62, 0.0, 0.62] {
        let ring = ell_r(x * r * 1.05, y, r * 0.15, r * 0.95, x * 0.42);
        p.shade(dark, &ball, &ring);
    }
    if !green {
        p.shade(GOLD_S, &ball, &ell(r * 0.35, r * 0.08, r * 0.95, r * 0.34));
    }
}

/// The berry, hung from the origin.
fn berry(p: &mut Pen, s: f32, ripe: bool) {
    p.at(0.0, 0.0, 0.0, s, s, |p| {
        let (skin, dark) = if ripe {
            (BERRY, BERRY_S)
        } else {
            (Color::hex(0x86b8a8), STEM_S)
        };
        let out = p.sh1(
            skin,
            2.2 / s,
            blob(
                &[
                    (0.0, 1.0),
                    (10.5, 6.0),
                    (11.0, 16.0),
                    (0.0, 26.0),
                    (-11.0, 16.0),
                    (-10.5, 6.0),
                ],
                0.17,
            ),
        );
        p.shade(dark, &out, &ell_r(9.0, 17.0, 6.0, 12.0, 0.3));
        if ripe {
            p.fill(BERRY_L, &ell_r(-6.4, 7.5, 1.9, 3.0, 0.5));
        }
        p.sh1(
            STEM_S,
            1.7 / s,
            blob(
                &[
                    (-9.0, 5.0),
                    (-5.0, -1.0),
                    (0.0, -3.0),
                    (5.0, -1.0),
                    (9.0, 5.0),
                    (4.0, 3.4),
                    (0.0, 6.0),
                    (-4.0, 3.4),
                ],
                0.12,
            ),
        );
    });
}

/// A crop standing on the ground at the origin.
pub fn crop(p: &mut Pen, kind: Crop, stage: u8, seed: u32) {
    let t = p.t;
    let ripe = stage >= RIPE;
    let b = if ripe {
        bounce(t + seed as f32 * 0.013)
    } else {
        trig::sin(t * 2.0 + seed as f32) * 0.4
    };
    if stage == 0 {
        let color = if kind == Crop::Melon { SEED } else { BERRY_L };
        for (x, y, r) in [(-7.0, 0.0, 0.5), (6.0, 2.0, -0.6), (0.0, -6.0, 0.1)] {
            p.sh1(color, 1.2, ell_r(x, y, 2.8, 2.1, r));
        }
        return;
    }
    match kind {
        // round rusty leaves low on the ground, then the melon among them
        Crop::Melon => match stage {
            1 => {
                for x in [-1.0, 1.0] {
                    leaf(p, x, x * 0.95 + b * 0.04, 13.0, 5.0, RUST);
                }
            }
            2 => {
                for (x, lean) in [(-7.0, -1.1), (7.0, 1.1), (-3.0, -0.4), (3.0, 0.45)] {
                    leaf(p, x, lean + b * 0.04, 19.0, 6.0, RUST);
                }
            }
            _ => {
                let r = if ripe { 17.5 } else { 11.0 };
                for x in [-1.0, 1.0] {
                    leaf(p, x * r * 0.55, x * 0.95 + b * 0.04, 18.0, 6.0, RUST);
                }
                let q = if ripe { b * 0.05 } else { 0.0 };
                p.at(0.0, 5.0, 0.0, 1.0 - q, 1.0 + q, |p| {
                    // the tendril curls up from its top
                    let y = -r * 1.62;
                    let curl = [
                        (0.0, y),
                        (2.0, y - 7.0),
                        (8.0, y - 9.0),
                        (9.0, y - 3.5),
                        (5.0, y - 3.6),
                    ];
                    p.line(&curl, 5.2, INK);
                    p.line(&curl, 2.0, RUST);
                    melon(p, r, !ripe);
                    if ripe {
                        let open = blink(t, seed);
                        p.eye_ink(-4.4, -15.5, 3.9, 5.4, (0.0, 0.0), open, 1.4);
                        p.eye_ink(4.4, -15.5, 3.9, 5.4, (0.0, 0.0), open, 1.4);
                    }
                });
            }
        },
        // one curled hose of a stem, and at its end the berry
        Crop::Berry => {
            let h = [0.0, 15.0, 30.0, 40.0, 44.0][stage.min(4) as usize];
            if stage >= 2 {
                for (x, lean) in [(-3.0, -1.15), (4.0, 1.15)] {
                    leaf(p, x, lean, 11.0 + h * 0.12, 4.6, STEM_S);
                }
            }
            let sway = b * if ripe { 1.6 } else { 0.8 };
            if stage <= 2 {
                // a fiddlehead, still wound up
                let k = h / 30.0;
                let top = -h + 6.0 * k;
                stem(
                    p,
                    &[
                        (3.0, 3.0),
                        (5.0, top * 0.5),
                        (3.0 + sway, top),
                        (-4.0 * k + sway, top - 5.0 * k),
                        (-8.0 * k + sway, top + 1.0),
                        (-4.0 * k + sway, top + 5.0 * k),
                        (-k + sway, top + 2.0 * k),
                    ],
                    3.0 + 1.2 * k,
                );
                return;
            }
            let end = (-9.0 + sway * 1.8, -h + 11.0);
            stem(
                p,
                &[
                    (3.0, 3.0),
                    (9.0, -h * 0.35),
                    (10.0 + sway, -h * 0.72),
                    (3.0 + sway, -h - 1.0),
                    (-6.0 + sway, -h + 2.0),
                    end,
                ],
                4.4,
            );
            p.at(end.0, end.1, sway * 0.07, 1.0, 1.0, |p| {
                berry(p, if ripe { 1.12 } else { 0.62 }, ripe);
                if ripe {
                    let open = blink(t, seed);
                    p.eye_ink(-3.6, 15.0, 3.5, 4.9, (0.0, 0.0), open, 1.3);
                    p.eye_ink(3.8, 15.0, 3.5, 4.9, (0.0, 0.0), open, 1.3);
                }
            });
        }
    }
}

/// A picked crop, as it lies in a basket or a crate or flies through the air.
pub fn picked(p: &mut Pen, kind: Crop) {
    match kind {
        Crop::Melon => {
            p.line(&[(0.0, -23.0), (2.0, -29.0), (7.0, -28.0)], 5.4, INK);
            p.line(&[(0.0, -23.0), (2.0, -29.0), (7.0, -28.0)], 2.2, RUST);
            melon(p, 14.5, false);
        }
        Crop::Berry => {
            stem(p, &[(0.0, -25.0), (2.0, -33.0), (9.0, -33.0)], 3.0);
            p.at(0.0, -27.0, 0.0, 1.0, 1.0, |p| berry(p, 1.1, true));
        }
    }
}
