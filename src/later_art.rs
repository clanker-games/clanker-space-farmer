//! Eight crops for the later planets, and what waits in the caves of the mines. The crops grow
//! two to a planet, on Cushion, Roundabout, Biscuit and Nightcap. `sheet:later` and
//! `sheet:mines` show them.

use crate::crop_art::{Plant, growing, leaf};
use crate::pen::{pal::*, *};
use crate::{Crop, RIPE};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Later {
    Bellvine,
    Pinkroot,
    Cloudberry,
    Bluetip,
    Rusttip,
    Limestalk,
    Tealbulb,
    Moonleek,
}

impl Later {
    pub const ALL: [Later; 8] = [
        Later::Bellvine,
        Later::Pinkroot,
        Later::Cloudberry,
        Later::Bluetip,
        Later::Rusttip,
        Later::Limestalk,
        Later::Tealbulb,
        Later::Moonleek,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Later::Bellvine => "Bellvine",
            Later::Pinkroot => "Pinkroot",
            Later::Cloudberry => "Cloudberry",
            Later::Bluetip => "Bluetip",
            Later::Rusttip => "Rusttip",
            Later::Limestalk => "Limestalk",
            Later::Tealbulb => "Tealbulb",
            Later::Moonleek => "Moonleek",
        }
    }
    fn seeds(self) -> Color {
        match self {
            Later::Bellvine | Later::Bluetip => SKY,
            Later::Pinkroot | Later::Cloudberry => PINK,
            Later::Rusttip => FLAX,
            Later::Limestalk => LIME,
            Later::Tealbulb => TEAL_L,
            Later::Moonleek => PALE,
        }
    }
}

pub const SKY: Color = Color::hex(0x67b7e8);
const SKY_S: Color = Color::hex(0x3a86c2);
const PINE: Color = Color::hex(0x3f7358);
const PINE_S: Color = Color::hex(0x2c5542);
pub const PINK: Color = Color::hex(0xe98bc8);
const PINK_L: Color = Color::hex(0xf8c3e4);
const PINK_S: Color = Color::hex(0xbb5a9c);
const DUSK: Color = Color::hex(0x7d6796);
const DUSK_S: Color = Color::hex(0x5d4b75);
const FLAX: Color = Color::hex(0xcd8a4a);
/// A rusttip's own color, where it is only a dot or a bar.
pub const RUSTY: Color = FLAX;
const FLAX_S: Color = Color::hex(0x95572d);
pub const LIME: Color = Color::hex(0xb7d93c);
const LIME_S: Color = Color::hex(0x7fa522);
const WINE: Color = Color::hex(0xa9536a);
const SHOOT: Color = Color::hex(0xc9cf6a);
pub const PALE: Color = Color::hex(0xdfeadb);
const PALE_S: Color = Color::hex(0xb0c8b4);
const DEEP: Color = Color::hex(0x2f6d5c);
/// Fruit that is not ripe is duller than its own color, so that only a ripe one shines out of a
/// field: a bellvine, a pinkroot, a tealbulb and a moonleek, and the shade on each.
const RAW_SKY: [Color; 2] = [Color::hex(0xa3bfa0), Color::hex(0x7d9c7d)];
const RAW_PINK: [Color; 2] = [Color::hex(0xb98aa0), Color::hex(0x946579)];
const RAW_TEAL: [Color; 2] = [Color::hex(0x8a9f74), Color::hex(0x687f58)];
const RAW_PALE: [Color; 2] = [Color::hex(0x9dbb7c), Color::hex(0x7b9a5e)];

/// A long leaf out of the ground at `x` that leans, and curls over at its end by `curl`.
fn blade(p: &mut Pen, x: f32, lean: f32, h: f32, w: f32, curl: f32, color: Color) {
    p.sh1(color, 1.7, bladed(x, lean, h, w, curl));
}

/// Its outline.
fn bladed(x: f32, lean: f32, h: f32, w: f32, curl: f32) -> Out {
    let (s, c) = trig::sin_cos(lean);
    let out = blob(
        &[
            (-w * 0.7, 0.0),
            (-w + curl * h * 0.1, -h * 0.45),
            (curl * h * 0.42 - w * 0.4, -h * 0.86),
            (curl * h * 0.7, -h),
            (curl * h * 0.42 + w * 0.6, -h * 0.74),
            (w + curl * h * 0.1, -h * 0.4),
            (w * 0.7, 0.0),
        ],
        0.17,
    );
    out.into_iter()
        .map(|q| vec2(x + q.x * c - q.y * s, 1.0 + q.x * s + q.y * c))
        .collect()
}

/// A pair of eyes, open once it is ripe.
fn eyes(p: &mut Pen, o: &Plant, x: f32, y: f32, apart: f32, r: f32) {
    let open = match o.since {
        _ if o.stage < RIPE => return,
        _ if o.asleep => 0.0,
        s if s < 0.12 => 0.0,
        s if s < 0.6 => 1.15,
        _ => blink(p.t, o.seed),
    };
    p.eye_ink(x - apart, y, r, r * 1.4, o.look, open, 1.3);
    p.eye_ink(x + apart, y, r, r * 1.4, o.look, open, 1.3);
}

/// A crop of a later planet, standing at the origin. Of the plant's `kind` nothing is read.
pub fn crop(p: &mut Pen, kind: Later, o: &Plant) {
    let stage = (o.stage.min(RIPE)) as usize;
    let k = [0.0, 0.38, 0.66, 0.86, 1.0][stage];
    growing(p, o, kind.seeds(), |p, b| match kind {
        Later::Bellvine => bellvine(p, o, stage, k, b),
        Later::Pinkroot => pinkroot(p, o, stage, k, b),
        Later::Cloudberry => cloudberry(p, o, stage, k, b),
        Later::Bluetip => tipgrass(p, o, stage, k, b, [PINE, PINE_S, SKY_S]),
        Later::Rusttip => tipgrass(p, o, stage, k, b, [FLAX, FLAX_S, GOLD]),
        Later::Limestalk => limestalk(p, o, stage, k, b),
        Later::Tealbulb => tealbulb(p, o, stage, k, b),
        Later::Moonleek => moonleek(p, o, stage, k, b),
    });
}

/// A vine that climbs a pole, and hangs blue bells from it.
fn bellvine(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32) {
    p.path(&[vec2(3.0, 2.0), vec2(3.0, -54.0)], 5.4, INK);
    p.path(&[vec2(3.0, 2.0), vec2(3.0, -54.0)], 2.2, STEEL);
    let top = -50.0 * k;
    let turns = 9;
    let vine: Vec<Vec2> = (0..=turns)
        .map(|i| {
            let u = i as f32 / turns as f32;
            vec2(3.0 + trig::sin(u * 3.2 * PI) * 6.5, 2.0 + top * u)
        })
        .collect();
    let vine = spline(&vine);
    p.path(&vine, 6.2, INK);
    p.path(&vine, 3.0, PINE);
    for (i, (u, side)) in [(0.16, -1.0), (0.36, 1.0), (0.58, -1.0), (0.8, 1.0)]
        .into_iter()
        .enumerate()
    {
        if i <= stage {
            let flap = b * 0.08 * side;
            p.at(3.0 + side * 5.0, top * u, 0.0, 1.0, 1.0, |p| {
                leaf(
                    p,
                    0.0,
                    side * (1.35 + flap),
                    9.0 + 8.0 * k,
                    4.8,
                    PINE,
                    false,
                )
            });
        }
    }
    if stage < 3 {
        return;
    }
    // each bell swings a little after the one over it
    let big = if stage == 3 { 0.6 } else { 1.0 };
    let [skin, dark] = if stage == 4 { [SKY, SKY_S] } else { RAW_SKY };
    for (i, (x, y, s)) in [(12.0, 0.5, 0.86), (-11.0, 0.78, 0.8), (1.0, 1.06, 1.25)]
        .into_iter()
        .enumerate()
    {
        let swing =
            trig::sin(p.t * TAU * 1.6 - i as f32 * 0.8) * if stage == 4 { 0.16 } else { 0.05 };
        p.at(3.0 + x, top * y - 4.0, swing, big * s, big * s, |p| {
            let bell = p.sh1(
                skin,
                1.9,
                blob(
                    &[
                        (0.0, -8.0),
                        (6.0, -5.0),
                        (8.0, 4.0),
                        (11.0, 11.0),
                        (5.0, 9.6),
                        (0.0, 12.0),
                        (-5.0, 9.6),
                        (-11.0, 11.0),
                        (-8.0, 4.0),
                        (-6.0, -5.0),
                    ],
                    0.15,
                ),
            );
            p.shade(dark, &bell, &ell_r(8.0, 3.0, 4.6, 12.0, -0.2));
            p.sh1(
                PINE,
                1.5,
                blob(
                    &[(-5.0, -6.0), (0.0, -10.0), (5.0, -6.0), (0.0, -4.0)],
                    0.18,
                ),
            );
            if i == 2 {
                eyes(p, o, 0.0, 2.6, 3.7, 3.4);
                crate::lab_art::face(p, o, &crate::lab_art::Face::at(0.0, 2.0, 8.4));
            }
        });
    }
}

/// One bell off the vine, standing on its rim.
pub fn picked_bell(p: &mut Pen) {
    let bell = p.sh1(
        SKY,
        2.0,
        blob(
            &[
                (0.0, -26.0),
                (8.0, -21.0),
                (10.0, -9.0),
                (15.0, 0.0),
                (6.0, -1.4),
                (0.0, 1.0),
                (-6.0, -1.4),
                (-15.0, 0.0),
                (-10.0, -9.0),
                (-8.0, -21.0),
            ],
            0.15,
        ),
    );
    p.shade(SKY_S, &bell, &ell_r(10.0, -10.0, 5.6, 15.0, -0.2));
    p.sh1(
        PINE,
        1.7,
        blob(
            &[(-7.0, -23.0), (0.0, -31.0), (7.0, -23.0), (0.0, -20.0)],
            0.18,
        ),
    );
}

/// A pulled root, with its leaves.
pub fn picked_root(p: &mut Pen) {
    for (x, lean) in [(-3.0, -0.6), (3.0, 0.6), (0.0, 0.0)] {
        p.at(x, -21.0, 0.0, 1.0, 1.0, |p| {
            leaf(p, 0.0, lean, 14.0, 4.6, PINE, false)
        });
    }
    let root = p.sh1(
        PINK,
        2.0,
        blob(
            &[
                (-8.0, -21.0),
                (0.0, -24.0),
                (8.0, -21.0),
                (12.0, -12.0),
                (6.0, -3.0),
                (0.0, 2.0),
                (-6.0, -3.0),
                (-12.0, -12.0),
            ],
            0.17,
        ),
    );
    p.shade(PINK_S, &root, &ell_r(10.0, -9.0, 5.0, 14.0, 0.3));
    p.line(&[(-7.0, -12.0), (-2.0, -10.8)], 1.3, INK);
}

/// A picked crop of a later planet, standing at the origin as `crop_art::picked` has it.
pub fn picked(p: &mut Pen, kind: Later) {
    match kind {
        Later::Bellvine => picked_bell(p),
        Later::Pinkroot => picked_root(p),
        Later::Cloudberry => {
            // a cluster on a leaf
            for side in [-1.0, 1.0] {
                p.at(0.0, -2.0, 0.0, 1.0, 1.0, |p| {
                    leaf(p, side * 3.0, side * 1.25, 17.0, 5.4, DUSK, false)
                });
            }
            for (x, y, r) in [(-7.6, -8.0, 7.4), (7.6, -8.0, 7.4), (0.0, -19.0, 7.6)] {
                p.sh1(PINK, 2.0, ell(x, y, r, r));
                p.fill(
                    PINK_L,
                    &ell_r(x - r * 0.36, y - r * 0.42, r * 0.34, r * 0.22, -0.6),
                );
            }
        }
        Later::Bluetip => picked_tip(p, [PINE, SKY_S, SKY]),
        Later::Rusttip => picked_tip(p, [FLAX, GOLD, SKY]),
        Later::Limestalk => {
            for side in [-1.0, 1.0] {
                p.at(0.0, -23.0, 0.0, 1.0, 1.0, |p| {
                    leaf(p, side, side * 1.0, 14.0, 4.6, WINE, false)
                });
            }
            let fruit = p.sh1(LIME, 2.1, ell(0.0, -11.0, 13.0, 12.4));
            p.shade(LIME_S, &fruit, &ell(5.0, -3.0, 13.0, 7.0));
            p.fill(Color::hex(0xe4f29a), &ell_r(-5.0, -17.0, 3.8, 2.4, -0.6));
        }
        Later::Tealbulb => {
            for (lean, h) in [(-0.6, 15.0), (0.6, 15.0), (0.0, 19.0)] {
                p.at(0.0, -20.0, 0.0, 1.0, 1.0, |p| {
                    leaf(p, lean * 5.0, lean, h, 3.8, SHOOT, false)
                });
            }
            let bulb = p.sh1(
                TEAL,
                2.1,
                blob(
                    &[
                        (-14.0, -9.0),
                        (-9.0, -20.0),
                        (0.0, -24.0),
                        (9.0, -20.0),
                        (14.0, -9.0),
                        (8.0, 0.0),
                        (0.0, 1.6),
                        (-8.0, 0.0),
                    ],
                    0.17,
                ),
            );
            p.shade(TEAL_S, &bulb, &ell(4.0, -1.0, 14.0, 6.0));
            for x in [-1.0, 1.0] {
                p.line(
                    &[(x * 3.0, -22.0), (x * 7.6, -12.0), (x * 5.0, -2.0)],
                    1.4,
                    TEAL_S,
                );
            }
        }
        Later::Moonleek => {
            // one leek, leaning
            p.at(-3.0, 0.0, 0.2, 1.0, 1.0, |p| {
                for (lean, h, color) in [(-0.4, 17.0, DEEP), (0.42, 17.0, DEEP), (0.0, 20.0, TEAL)]
                {
                    p.at(0.0, -18.0, 0.0, 1.0, 1.0, |p| {
                        leaf(p, lean * 5.0, lean, h, 4.4, color, false)
                    });
                }
                let stalk = p.sh1(PALE, 2.1, rr(-6.4, -21.0, 12.8, 22.0, 5.0));
                p.shade(PALE_S, &stalk, &rr(2.0, -30.0, 10.0, 40.0, 0.0));
                for x in [-3.0, 0.0, 3.0] {
                    p.line(&[(x, 1.0), (x * 1.4, 4.6)], 1.8, INK);
                }
            });
        }
    }
}

/// One head off the grass, on a bit of its stalk.
fn picked_tip(p: &mut Pen, [stalk, bead, eye]: [Color; 3]) {
    p.at(2.0, -7.0, 0.3, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, 7.0), vec2(0.0, -2.0)], 5.6, INK);
        p.path(&[vec2(0.0, 7.0), vec2(0.0, -2.0)], 2.4, stalk);
        for (j, r) in [(3, 3.2), (2, 4.2), (1, 5.0)] {
            for x in [-1.0, 1.0] {
                p.sh1(
                    bead,
                    1.6,
                    ell_r(
                        x * r * 0.75,
                        -(j as f32) * 7.0 - 3.0,
                        r * 0.8,
                        r * 1.2,
                        x * 0.5,
                    ),
                );
            }
        }
        p.sh1(eye, 1.8, ell(0.0, -3.0, 7.6, 7.6));
    });
}

/// A bush of dark leaves with a pink root under it, which rises out of the ground.
fn pinkroot(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32) {
    let up = [0.0, 0.0, 3.0, 9.0, 21.0][stage] + if stage == 4 { b * 1.4 } else { 0.0 };
    // the leaves are its hair, and shake after it
    let shake = trig::sin(p.t * TAU * 1.6 - 1.0) * if stage == 4 { 0.09 } else { 0.03 };
    let bush = |p: &mut Pen, y: f32| {
        for (x, lean, h) in [
            (-4.0f32, -1.1f32, 24.0),
            (4.0, 1.1, 24.0),
            (-3.0, -0.62, 31.0),
            (3.0, 0.62, 31.0),
            (0.0, 0.0, 34.0),
        ] {
            if stage < 2 && lean.abs() > 1.0 {
                continue;
            }
            p.at(x, y, 0.0, 1.0, 1.0, |p| {
                let h = h * (0.3 + k * 0.7);
                let lean = lean + shake * (1.0 + lean.abs());
                p.at(0.0, 0.0, lean, 1.0, 1.0, |p| {
                    p.path(&[vec2(0.0, 0.0), vec2(0.0, -h * 0.7)], 4.4, INK);
                    p.path(&[vec2(0.0, 0.0), vec2(0.0, -h * 0.7)], 1.6, PINE);
                    for (u, side) in [(0.4, -1.0), (0.5, 1.0)] {
                        p.at(0.0, -h * u, 0.0, 1.0, 1.0, |p| {
                            leaf(p, 0.0, side * 0.95, h * 0.4, h * 0.13, PINE_S, false)
                        });
                    }
                    p.at(0.0, -h * 0.6, 0.0, 1.0, 1.0, |p| {
                        leaf(p, 0.0, 0.0, h * 0.44, h * 0.14, PINE, false)
                    });
                });
            });
        }
    };
    let [skin, dark] = if stage == 4 { [PINK, PINK_S] } else { RAW_PINK };
    if stage < 2 {
        bush(p, -1.0);
        // the top of its root shows from the first, or it would be any green shoot
        p.sh1(skin, 1.7, ell(0.0, 1.0, 8.0, 4.6));
        p.fill(SOIL_WET, &ell(0.0, 5.4, 11.0, 2.6));
        return;
    }
    let r = 9.0 + 6.5 * k;
    let root = blob(
        &[
            (-r * 0.6, -up - 4.0),
            (0.0, -up - 6.5),
            (r * 0.6, -up - 4.0),
            (r, -up * 0.5 + 0.5),
            (r * 0.78, 4.0),
            (0.0, 6.0),
            (-r * 0.78, 4.0),
            (-r, -up * 0.5 + 0.5),
        ],
        0.17,
    );
    bush(p, -up - 3.0);
    let root = p.sh1(skin, 2.0, root);
    p.shade(dark, &root, &ell_r(r * 0.9, -up * 0.3, r * 0.4, 17.0, 0.1));
    p.line(&[(-r * 0.7, 0.6), (-r * 0.2, 1.8)], 1.3, INK);
    eyes(p, o, -1.0, -up * 0.5 - 1.5, 4.6, 4.2);
    crate::lab_art::face(p, o, &crate::lab_art::Face::at(-1.0, -up * 0.5, r * 0.94));
    // the earth it stands in
    p.fill(SOIL_WET, &ell(0.0, 5.4, r + 3.0, 3.2));
}

/// A dusky cushion with pink berries that glow out of it.
fn cloudberry(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32) {
    let r = 20.0 * k;
    for x in [-1.0, 1.0] {
        leaf(p, x * r * 0.5, x * 1.15, 9.0 + 9.0 * k, 5.0, DUSK_S, false);
    }
    let q = 1.0 + b * 0.04;
    p.at(0.0, 3.0, 0.0, 2.0 - q, q, |p| {
        let bush = p.sh1(
            DUSK,
            2.1,
            blob(
                &[
                    (-r, -r * 0.2),
                    (-r * 0.95, -r * 0.85),
                    (-r * 0.45, -r * 1.35),
                    (0.0, -r * 1.55),
                    (r * 0.45, -r * 1.35),
                    (r * 0.95, -r * 0.85),
                    (r, -r * 0.2),
                    (0.0, 0.0),
                ],
                0.2,
            ),
        );
        p.shade(DUSK_S, &bush, &ell(r * 0.25, -r * 0.05, r * 1.1, r * 0.42));
        if stage < 2 {
            return;
        }
        let ripe = stage == 4;
        let size = [0.0, 0.0, 0.32, 0.6, 1.0][stage];
        let color = if ripe { PINK } else { Color::hex(0xb79ac0) };
        for (i, (x, y, s)) in [
            (-0.62, -0.62, 0.8),
            (0.66, -0.6, 0.82),
            (-0.42, -1.42, 0.8),
            (0.5, -1.36, 0.74),
            (0.02, -0.84, 1.66),
        ]
        .into_iter()
        .enumerate()
        {
            // they swell in turn, like a round of a song
            let beat = if ripe {
                trig::sin(p.t * TAU * 1.6 - i as f32 * 1.2) * 0.07
            } else {
                0.0
            };
            let s = 6.4 * size * s * (1.0 + beat);
            let (x, y) = (x * r, y * r);
            p.sh1(color, 1.7, ell(x, y, s, s));
            if ripe {
                p.fill(
                    PINK_L,
                    &ell_r(x - s * 0.36, y - s * 0.42, s * 0.34, s * 0.22, -0.6),
                );
            }
            if i == 4 {
                eyes(p, o, x, y + 0.4, 3.9, 3.5);
                crate::lab_art::face(p, o, &crate::lab_art::Face::at(x, y, s));
            }
        }
    });
}

/// Grass in a fan, with two heads of beads that nod over it. A field of it is a lot of
/// beads, so those of a head are one shape, with ink between them.
fn tipgrass(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32, colors: [Color; 3]) {
    let [color, dark, bead] = colors;
    let nod = trig::sin(p.t * TAU * 1.6 - 0.8) * if stage == 4 { 1.0 } else { 0.3 };
    let blades = [
        (-1.0, 28.0),
        (1.0, 28.0),
        (-0.48, 35.0),
        (0.44, 36.0),
        (0.0, 38.0),
    ];
    let n = [0, 3, 5, 5, 5][stage];
    for (i, (lean, h)) in blades.into_iter().rev().take(n).enumerate() {
        let c = if i % 2 == 0 { dark } else { color };
        blade(
            p,
            lean * 5.0,
            lean + b * 0.03 * lean,
            h * (0.25 + k * 0.72),
            4.6,
            lean * 0.3,
            c,
        );
    }
    if stage < 3 {
        return;
    }
    for (side, h) in [(-1.0, 41.0), (1.0, 47.0)] {
        let h = h * k;
        let tip = vec2(side * 12.0 + nod * 1.6, -h);
        // the blades hide the lower half of it
        let stalk = [
            (side * 3.0, -h * 0.5),
            (side * 8.0 + nod, -h * 0.9),
            (tip.x, tip.y),
        ];
        p.line(&stalk, 5.0, INK);
        p.line(&stalk, 2.0, color);
        p.at(tip.x, tip.y, side * 0.62 + nod * 0.09, 1.0, 1.0, |p| {
            // the head: beads in pairs up to a point
            let s = if stage == 3 { 0.55 } else { 1.24 };
            p.sh1(if stage == 3 { TEAL_L } else { bead }, 1.4, ear(s));
            p.line(&[(0.0, -20.0 * s), (0.0, -6.0 * s)], 1.3, INK);
            for y in [-11.6, -17.6] {
                let (w, y) = (if y < -12.0 { 4.6 } else { 6.0 }, y * s - 0.6);
                p.path(
                    &[vec2(-w * s, y), vec2(0.0, y + 2.2 * s), vec2(w * s, y)],
                    1.3,
                    INK,
                );
            }
            p.sh1(
                if stage == 3 { TEAL_L } else { SKY },
                1.6,
                ell(0.0, -2.0, 6.6 * s, 7.0 * s),
            );
            if stage == 4 {
                p.at(0.0, -2.0, -side * 0.62, 1.0, 1.0, |p| {
                    eyes(p, o, 0.0, 0.0, 3.5, 3.2);
                    // one of the two does all that quirks do
                    if side > 0.0 {
                        crate::lab_art::face(p, o, &crate::lab_art::Face::at(0.0, 0.0, 9.6));
                    }
                });
            }
        });
    }
}

/// The outline of one head of such grass: three pairs of beads up to a point.
fn ear(s: f32) -> Out {
    // out and in along the right side, from the foot up
    let side = [
        (5.4, -4.0),
        (7.6, -8.6),
        (7.0, -12.4),
        (4.9, -13.6),
        (6.4, -16.6),
        (5.5, -20.0),
        (3.6, -20.8),
        (4.6, -23.6),
        (2.6, -26.4),
    ];
    let left = side.iter().rev().map(|&(x, y)| (-x, y));
    let mut out: Vec<(f32, f32)> = side.to_vec();
    out.push((0.0, -24.6));
    out.extend(left);
    out.iter().map(|&(x, y)| vec2(x * s, y * s)).collect()
}

/// A tall pale stalk with wine red leaves, and limes that hang off it.
fn limestalk(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32) {
    let sway = b * if stage == 4 { 1.6 } else { 0.7 };
    let h = 53.0 * k;
    let stalk = [
        (0.0, 3.0),
        (-1.5, -h * 0.4),
        (1.0 + sway * 0.6, -h * 0.75),
        (sway, -h),
    ];
    p.line(&stalk, 9.4, INK);
    p.line(&stalk, 5.8, Color::hex(0xa9b8b4));
    // rings on it, like a cane
    for u in [0.3, 0.55, 0.8] {
        p.line(
            &[
                (-2.6 + sway * u * 0.6, -h * u),
                (2.6 + sway * u * 0.6, -h * u),
            ],
            1.3,
            STEEL_S,
        );
    }
    for (i, (u, side)) in [
        (0.98, -1.0),
        (0.96, 1.0),
        (0.62, 1.0),
        (0.56, -1.0),
        (0.1, -1.0),
        (0.12, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        if i < 2 + stage {
            p.at(sway * u, -h * u, 0.0, 1.0, 1.0, |p| {
                leaf(
                    p,
                    side * 1.5,
                    side * (1.2 - b * 0.07),
                    8.0 + 11.0 * k,
                    4.6,
                    WINE,
                    false,
                )
            });
        }
    }
    if stage < 3 {
        return;
    }
    let s = if stage == 3 { 0.55 } else { 1.0 };
    let color = if stage == 3 { LIME_S } else { LIME };
    for (i, (x, u, r)) in [
        (-11.0, 0.3, 7.0),
        (11.5, 0.46, 7.4),
        (-12.0, 0.7, 7.6),
        (1.0, 1.02, 12.0),
    ]
    .into_iter()
    .enumerate()
    {
        // they bounce on their stems, each in its own time
        let bob = trig::sin(p.t * TAU * 1.6 - i as f32 * 1.1) * if stage == 4 { 1.5 } else { 0.3 };
        let (x, y, r) = (x + sway * u, -h * u + bob, r * s);
        let fruit = p.sh1(color, 1.9, ell(x, y, r, r * 0.96));
        p.shade(LIME_S, &fruit, &ell(x + r * 0.5, y + r * 0.7, r, r * 0.55));
        p.fill(
            Color::hex(0xe4f29a),
            &ell_r(x - r * 0.4, y - r * 0.48, r * 0.3, r * 0.18, -0.6),
        );
        if i == 3 {
            eyes(p, o, x, y + 0.6, 4.5, 4.0);
            crate::lab_art::face(p, o, &crate::lab_art::Face::at(x, y, r));
        }
    }
}

/// A round teal bulb that sits on the soil, with yellow shoots for hair.
fn tealbulb(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32) {
    let r = 6.0 + 12.0 * k;
    let q = 1.0 + b * if stage == 4 { 0.06 } else { 0.02 };
    p.at(0.0, 5.0, 0.0, 2.0 - q, q, |p| {
        let after = trig::sin(p.t * TAU * 1.6 - 1.1) * if stage == 4 { 0.07 } else { 0.02 };
        let shoots = [
            (-0.75, 27.0),
            (0.75, 26.0),
            (-0.36, 35.0),
            (0.4, 38.0),
            (0.0, 32.0),
        ];
        for (i, (lean, h)) in shoots
            .into_iter()
            .enumerate()
            .skip(if stage < 2 { 2 } else { 0 })
        {
            let c = if i % 2 == 0 {
                SHOOT
            } else {
                Color::hex(0xa3ad4d)
            };
            p.at(0.0, -r * 1.12, 0.0, 1.0, 1.0, |p| {
                blade(
                    p,
                    lean * 5.0,
                    lean + after * (1.0 + lean),
                    h * (0.3 + k * 0.7),
                    3.8,
                    lean * 0.4,
                    c,
                )
            });
        }
        let [skin, dark] = if stage == 4 { [TEAL, TEAL_S] } else { RAW_TEAL };
        let bulb = p.sh1(
            skin,
            2.1,
            blob(
                &[
                    (-r, -r * 0.5),
                    (-r * 0.74, -r * 1.06),
                    (0.0, -r * 1.36),
                    (r * 0.74, -r * 1.06),
                    (r, -r * 0.5),
                    (r * 0.7, 0.0),
                    (0.0, r * 0.12),
                    (-r * 0.7, 0.0),
                ],
                0.17,
            ),
        );
        p.shade(dark, &bulb, &ell(r * 0.3, 0.0, r * 1.0, r * 0.34));
        for x in [-0.55, 0.55] {
            p.line(
                &[
                    (x * r * 0.5, -r * 1.2),
                    (x * r * 1.2, -r * 0.7),
                    (x * r * 0.95, -r * 0.14),
                ],
                1.3,
                dark,
            );
        }
        eyes(p, o, 0.0, -r * 0.62, 5.2, 4.7);
        crate::lab_art::face(p, o, &crate::lab_art::Face::at(0.0, -r * 0.62, r));
    });
    // its own small roots grip the soil
    for x in [-0.55, 0.0, 0.55] {
        p.line(&[(x * r, 5.0), (x * r * 1.3, 8.4)], 2.0, INK);
    }
}

/// Two fat pale stalks side by side, with dark leaves that part at the top.
fn moonleek(p: &mut Pen, o: &Plant, stage: usize, k: f32, b: f32) {
    let h = 33.0 * k;
    let w = 3.6 + 4.6 * k;
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        // the two sway against each other
        let sway = side * b * if stage == 4 { 0.05 } else { 0.015 };
        p.at(side * (w + 0.8), 4.0, side * 0.05 + sway, 1.0, 1.0, |p| {
            let after = trig::sin(p.t * TAU * 1.6 - 1.0 - i as f32 * 0.6)
                * if stage == 4 { 0.06 } else { 0.02 };
            // a field of it is a lot of leaves, so there are two to a stalk
            for (lean, l, c) in [(side * 0.3, 29.0, DEEP), (side * -0.08, 34.0, TEAL)] {
                p.at(0.0, -h * 0.86, 0.0, 1.0, 1.0, |p| {
                    blade(
                        p,
                        lean * 6.0,
                        lean + side * 0.14 + after,
                        l * k,
                        w * 0.74,
                        (lean + side * 0.2) * 0.9,
                        c,
                    )
                });
            }
            let [skin, dark] = if stage == 4 { [PALE, PALE_S] } else { RAW_PALE };
            let stalk = p.sh1(
                skin,
                2.0,
                blob(
                    &[
                        (-w, -1.0),
                        (-w * 0.92, -h * 0.5),
                        (-w * 0.86, -h),
                        (0.0, -h * 1.1),
                        (w * 0.86, -h),
                        (w * 0.92, -h * 0.5),
                        (w, -1.0),
                        (0.0, 2.0),
                    ],
                    0.12,
                ),
            );
            p.shade(dark, &stalk, &rr(w * 0.3, -h * 1.2, w * 2.0, h * 1.6, 0.0));
            eyes(p, o, 0.0, -h * 0.52, 3.9, 3.6);
            // one of the two does all that quirks do
            if i == 1 {
                let face = crate::lab_art::Face::at(0.0, -h * 0.5, w * 1.1);
                crate::lab_art::face(p, o, &face);
            }
        });
    }
}

// ---- the mines ----

const HIDE: Color = Color::hex(0x35345a);
const HIDE_S: Color = Color::hex(0x24233f);
const CORAL: Color = Color::hex(0xf0664e);
const MASK: Color = Color::hex(0xb9bac4);
const MASK_S: Color = Color::hex(0x8d8fa0);

/// What the cave's brute is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Brutal {
    Idle,
    /// Asleep, sat against his own arms.
    Doze,
    Stomp,
    /// A wind-up it can be seen coming by, then the swipe.
    Swipe,
    Roar,
    /// Its claws stick in the ground, and it is out of breath.
    Winded,
    /// It is hit.
    Reel,
    /// It has had enough, and sits down seeing stars.
    Beaten,
    /// It stomps off, and is sorry for itself.
    Sulk,
}

/// The clawed thing that lives in the caves, facing you. `u` is how far through the act.
pub fn brute(p: &mut Pen, act: Brutal, u: f32) {
    walking(p, act, u, Vec2::ZERO);
}

/// The same on his way somewhere: `stride` is how far he goes in one turn of his stomp, as he is
/// drawn. A foot on the ground stays where it is, and the one in the air goes ahead.
pub fn walking(p: &mut Pen, act: Brutal, u: f32, stride: Vec2) {
    let t = p.t;
    let b = bounce(t * 0.6);
    let (s, c) = trig::sin_cos(u * TAU);
    // how the body holds itself: down, tall, lean, and each hand from its shoulder
    let rest = [0.0, 1.0, 0.0, 26.0, 66.0, -26.0, 66.0];
    let [down, tall, lean, rx, ry, lx, ly] = match act {
        Brutal::Idle => [
            b * 1.5,
            1.0 + b * 0.02,
            0.0,
            26.0 + b,
            66.0 + b * 2.0,
            -26.0 - b,
            66.0 + b * 2.0,
        ],
        Brutal::Doze => {
            let breath = trig::sin(t * 1.7);
            [
                25.0 - breath * 1.6,
                0.9 + breath * 0.045,
                0.07,
                34.0,
                40.0,
                -38.0,
                40.0,
            ]
        }
        Brutal::Stomp => [
            -s.abs() * 7.0,
            1.0 + (s.abs() - 0.5) * 0.1,
            s * 0.1,
            26.0 + c * 6.0,
            62.0 + s.min(0.0) * 16.0,
            -26.0 + c * 6.0,
            62.0 - s.max(0.0) * 16.0,
        ],
        Brutal::Sulk => [
            4.0 - s.abs() * 5.0,
            0.95 + (s.abs() - 0.5) * 0.08,
            s * 0.08,
            20.0 + c * 7.0,
            74.0 + s.min(0.0) * 6.0,
            -20.0 + c * 7.0,
            74.0 - s.max(0.0) * 6.0,
        ],
        Brutal::Swipe => keys(
            u,
            &[
                (0.0, rest),
                (0.35, [6.0, 0.93, 0.2, 52.0, -46.0, -30.0, 60.0]),
                (0.5, [7.0, 0.92, 0.23, 56.0, -50.0, -30.0, 60.0]),
                (0.62, [3.0, 1.04, -0.26, -46.0, 52.0, -44.0, 44.0]),
                (0.76, [5.0, 0.95, -0.22, -52.0, 60.0, -42.0, 48.0]),
                (1.0, rest),
            ],
        ),
        Brutal::Roar => keys(
            u,
            &[
                (0.0, rest),
                (0.25, [10.0, 0.86, 0.0, 14.0, 44.0, -14.0, 44.0]),
                (0.42, [-7.0, 1.14, 0.0, 52.0, -20.0, -52.0, -20.0]),
                (0.8, [-5.0, 1.1, 0.0, 54.0, -16.0, -54.0, -16.0]),
                (1.0, rest),
            ],
        ),
        Brutal::Reel => keys(
            u,
            &[
                (0.0, rest),
                (0.15, [4.0, 0.84, -0.2, 50.0, 10.0, -30.0, 14.0]),
                (0.4, [0.0, 1.08, 0.12, 38.0, 40.0, -44.0, 34.0]),
                (0.7, [2.0, 0.97, -0.05, 28.0, 62.0, -30.0, 60.0]),
                (1.0, rest),
            ],
        ),
        // bent over the arm that struck, and puffing
        Brutal::Winded => {
            let puff = if u < 0.82 { trig::sin(t * 9.0) } else { 0.0 };
            let [down, tall, lean, rx, ry, lx, ly] = keys(
                u,
                &[
                    (0.0, [5.0, 0.95, -0.22, -52.0, 60.0, -42.0, 48.0]),
                    (0.12, [15.0, 0.84, -0.2, -44.0, 66.0, -30.0, 62.0]),
                    (0.82, [15.0, 0.84, -0.2, -44.0, 66.0, -30.0, 62.0]),
                    (0.92, [2.0, 1.08, 0.06, 20.0, 44.0, -30.0, 58.0]),
                    (1.0, rest),
                ],
            );
            [
                down + puff,
                tall + puff * 0.025,
                lean,
                rx,
                ry - puff,
                lx,
                ly - puff,
            ]
        }
        Brutal::Beaten => [
            27.0 + b,
            0.9,
            trig::sin(t * 2.6) * 0.06,
            40.0,
            38.0,
            -40.0,
            38.0,
        ],
    };
    let roar = act == Brutal::Roar && (0.36..0.85).contains(&u);
    let shake = if roar { trig::sin(t * 60.0) * 1.4 } else { 0.0 };
    let struck = act == Brutal::Swipe && (0.56..0.7).contains(&u);
    let beaten = act == Brutal::Beaten;
    p.shadow(0.0, 0.0, 52.0, 11.0);
    // short legs, with three toes each
    for f in [-1.0, 1.0] {
        let (x, y) = match act {
            Brutal::Stomp | Brutal::Sulk => {
                // the right foot is up in the first half of a turn, the left one in the second
                let q = (u + if f > 0.0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
                let ahead = if q < 0.5 {
                    ease(q * 2.0) * 0.5 - 0.25
                } else {
                    0.25 - (q - 0.5)
                };
                (
                    f * 23.0 + stride.x * ahead,
                    stride.y * ahead - (f * s).max(0.0) * 15.0,
                )
            }
            Brutal::Beaten | Brutal::Doze => (f * 36.0, 0.0),
            Brutal::Winded => (f * 29.0, 0.0),
            _ => (f * 23.0, 0.0),
        };
        let hip = (f * 18.0 + shake, -40.0 + down);
        p.hose(hip, (x, y - 10.0), 34.0, f, 18.0, Some(HIDE));
        // a pale plate at the knee
        let knee = vec2((hip.0 + x) * 0.5 + f * 4.0, (hip.1 + y - 10.0) * 0.5 + 1.0);
        let plate = [(0.0, -6.4), (4.4, 0.0), (0.0, 6.4), (-4.4, 0.0)];
        p.sh1(
            MASK,
            1.7,
            plate.iter().map(|&(x, y)| knee + vec2(x, y)).collect(),
        );
        for i in [-1.0, 0.0, 1.0] {
            p.sh1(
                GLOVE,
                1.8,
                blob(
                    &[
                        (x + i * 8.0 - 3.4, y - 6.0),
                        (x + i * 8.0 + 3.4, y - 6.0),
                        (x + i * 9.6, y + 4.6),
                    ],
                    0.14,
                ),
            );
        }
        p.sh1(
            HIDE,
            2.2,
            blob(
                &[
                    (x - 14.0, y - 5.0),
                    (x - 9.0, y - 14.0),
                    (x + 9.0, y - 14.0),
                    (x + 14.0, y - 5.0),
                    (x, y - 1.0),
                ],
                0.17,
            ),
        );
    }
    let shoulder = |f: f32| {
        let (sin, cos) = trig::sin_cos(lean);
        let (x, y) = (f * 42.0, -66.0 * tall);
        (x * cos - y * sin + shake, -38.0 + down + x * sin + y * cos)
    };
    let arm = |p: &mut Pen, f: f32| {
        let (sx, sy) = shoulder(f);
        let (dx, dy) = if f > 0.0 { (rx, ry) } else { (lx, ly) };
        let hand = vec2(sx + dx, sy + dy);
        // the elbow bows outward and trails the hand
        let e = hand - vec2(sx, sy);
        let far = e.length().max(1.0);
        let sag = (86.0 * 86.0 - far * far).max(0.0).sqrt() * 0.42;
        let out = vec2(-e.y, e.x) / far * -f;
        let elbow = vec2(sx, sy) + e * 0.5 + out * sag;
        let line = [vec2(sx, sy), elbow, hand];
        let line = spline(&spline(&line));
        p.path(&line, 25.0, INK);
        p.path(&line, 20.0, HIDE);
        // the coral stripe that winds down it
        let stripe: Vec<Vec2> = line
            .iter()
            .enumerate()
            .map(|(i, &q)| {
                let u = i as f32 / (line.len() - 1) as f32;
                q + out * (trig::sin(u * 7.0 + 0.6) * 6.4)
            })
            .collect();
        p.path(&stripe, 6.0, CORAL);
        claws(p, hand, e.angle(), f, struck && f > 0.0 || roar);
    };
    // the far arm goes behind, except the one that strikes
    arm(p, -1.0);
    let over = act == Brutal::Swipe || act == Brutal::Winded && u < 0.88;
    if !over {
        arm(p, 1.0);
    }
    p.at(
        shake,
        -38.0 + down,
        lean,
        1.0 + (1.0 - tall) * 0.8,
        tall,
        |p| {
            // spikes out of the shoulders and the crest
            for (x, y, turn, long) in [
                (-44.0, -78.0, -0.62, 24.0),
                (44.0, -78.0, 0.62, 24.0),
                (-30.0, -84.0, -0.28, 17.0),
                (30.0, -84.0, 0.28, 17.0),
            ] {
                p.at(x, y, turn, 1.0, 1.0, |p| {
                    let spike = p.sh1(
                        MASK_S,
                        2.0,
                        blob(
                            &[
                                (-8.0, 6.0),
                                (-4.0, -long * 0.4),
                                (0.0, -long),
                                (5.0, -long * 0.4),
                                (8.0, 6.0),
                            ],
                            0.1,
                        ),
                    );
                    p.shade(MASK, &spike, &rr(-12.0, -long, 11.0, long * 2.0, 0.0));
                });
            }
            let body = p.sh1(
                HIDE,
                2.8,
                blob(
                    &[
                        (0.0, -96.0),
                        (28.0, -90.0),
                        (52.0, -78.0),
                        (56.0, -56.0),
                        (44.0, -26.0),
                        (30.0, 2.0),
                        (0.0, 9.0),
                        (-30.0, 2.0),
                        (-44.0, -26.0),
                        (-56.0, -56.0),
                        (-52.0, -78.0),
                        (-28.0, -90.0),
                    ],
                    0.17,
                ),
            );
            p.shade(HIDE_S, &body, &ell_r(44.0, -20.0, 20.0, 62.0, 0.42));
            // coral bands over each shoulder
            for f in [-1.0, 1.0] {
                p.line(
                    &[(f * 26.0, -82.0), (f * 40.0, -72.0), (f * 53.0, -66.0)],
                    7.4,
                    CORAL,
                );
                p.line(
                    &[(f * 37.0, -56.0), (f * 46.0, -50.0), (f * 52.0, -46.0)],
                    6.0,
                    CORAL,
                );
            }
            face(p, act, u, t, roar, beaten);
        },
    );
    if act == Brutal::Winded && u < 0.82 {
        // sweat flies off him
        for i in 0..3 {
            let q = (t * 1.7 + i as f32 / 3.0).fract();
            let way = [-1.0, 0.7, -0.3][i];
            p.sh1(
                WATER,
                1.6,
                ell_r(
                    way * (30.0 + q * 26.0),
                    -128.0 - trig::sin(q * PI) * 20.0 + q * 16.0,
                    3.0,
                    4.8,
                    way * 0.6,
                ),
            );
        }
    }
    if over {
        arm(p, 1.0);
        if struck {
            // three cuts in the air, where the claws went
            for i in 0..3 {
                let d = i as f32 * 11.0;
                let cut = [
                    (58.0 + d * 0.6, -112.0 + d),
                    (30.0 + d * 0.8, -52.0 + d),
                    (-34.0 + d, -20.0 + d * 0.7),
                ];
                let cut: Vec<Vec2> = cut.iter().map(|&(x, y)| vec2(x, y)).collect();
                let cut = spline(&spline(&cut));
                p.path(&cut, 7.0 - i as f32, INK);
                p.path(&cut, 3.4 - i as f32 * 0.4, CREAM);
            }
        }
    }
    if act == Brutal::Doze {
        // a bubble at his nose, and what he says in his sleep
        let breath = trig::sin(t * 1.7);
        let r = 5.0 + breath * 3.0;
        let bubble = p.sh1(GLASS, 1.6, ell(10.0 + r, -51.0 - r * 0.4, r, r));
        p.shade(
            GLOVE,
            &bubble,
            &ell(8.0 + r, -53.0 - r * 0.6, r * 0.36, r * 0.3),
        );
        for i in 0..3 {
            let q = (t * 0.27 + i as f32 / 3.0).fract();
            let at = vec2(
                40.0 + q * 34.0 + trig::sin(q * 9.0) * 5.0,
                -108.0 - q * 52.0,
            );
            let k = (0.35 + q * 0.65) * 11.0 * (1.0 - ease((q - 0.85) / 0.15));
            let z = [vec2(-k, -k), vec2(k, -k), vec2(-k, k), vec2(k, k)].map(|e| at + e * 0.8);
            p.path(&z, 7.0, INK);
            p.path(&z, 3.4, CREAM);
        }
    }
    if beaten {
        for i in 0..3 {
            let a = t * 3.4 + i as f32 * TAU / 3.0;
            let (s, c) = trig::sin_cos(a);
            let q = vec2(c * 34.0, -122.0 + s * 8.0);
            let star: Vec<Vec2> = (0..10)
                .map(|j| {
                    q + Vec2::from_angle(j as f32 * PI / 5.0 + a)
                        * if j % 2 == 0 { 7.4 } else { 3.2 }
                })
                .collect();
            p.sh1(GOLD_L, 1.8, star);
        }
    }
}

/// A great paw with four white claws.
fn claws(p: &mut Pen, at: Vec2, angle: f32, side: f32, spread: bool) {
    let fan = if spread { 0.42 } else { 0.25 };
    p.at(at.x, at.y, angle, 1.0, side, |p| {
        for i in 0..4 {
            let a = (i as f32 - 1.5) * fan;
            p.at(3.0, (i as f32 - 1.5) * 6.0, a, 1.0, 1.0, |p| {
                p.sh1(
                    GLOVE,
                    2.0,
                    blob(
                        &[
                            (6.0, -4.4),
                            (18.0, -4.6),
                            (31.0, 3.4),
                            (18.0, 3.4),
                            (6.0, 4.4),
                        ],
                        0.13,
                    ),
                );
            });
        }
        p.sh1(HIDE, 2.4, ell(2.0, 0.0, 14.0, 15.5));
        for i in 0..3 {
            let y = (i as f32 - 1.0) * 7.6;
            p.line(&[(2.0, y * 0.7), (12.0, y)], 3.4, CORAL);
        }
    });
}

fn face(p: &mut Pen, act: Brutal, u: f32, t: f32, roar: bool, beaten: bool) {
    // the pale mask: wide at the brow, drawn in to a snout
    let jaw = if roar { 9.0 } else { 0.0 };
    let mask = p.sh1(
        MASK,
        2.2,
        blob(
            &[
                (-31.0, -72.0),
                (-12.0, -66.0),
                (0.0, -70.0),
                (12.0, -66.0),
                (31.0, -72.0),
                (29.0, -48.0),
                (17.0, -30.0),
                (0.0, -24.0),
                (-17.0, -30.0),
                (-29.0, -48.0),
            ],
            0.14,
        ),
    );
    p.shade(MASK_S, &mask, &ell(8.0, -24.0, 30.0, 11.0));
    if roar || act == Brutal::Swipe && (0.5..0.8).contains(&u) {
        // all teeth
        let mouth = p.sh1(
            HIDE_S,
            2.2,
            ell(0.0, -36.0 + jaw * 0.4, 16.0 + jaw * 0.3, 8.0 + jaw),
        );
        p.shade(RED, &mouth, &ell(0.0, -26.0 + jaw * 1.2, 10.0, 7.0));
        for x in [-9.0f32, -3.0, 3.0, 9.0] {
            let top = -43.0 - jaw * 0.6 + x.abs() * 0.2;
            p.fill(
                GLOVE,
                &poly(&[(x - 3.0, top), (x + 3.0, top), (x, top + 7.0)]),
            );
        }
    } else if act == Brutal::Winded && u < 0.82 {
        // out of breath, his tongue out
        let puff = bounce(t * 0.9);
        let mouth = p.sh1(HIDE_S, 2.2, ell(0.0, -35.0, 12.0, 6.6 + puff * 1.4));
        p.shade(RED, &mouth, &ell(0.0, -29.0, 9.0, 6.0));
        p.sh1(TONGUE, 1.8, ell(3.0, -27.0 + puff, 5.0, 6.4));
    } else if act == Brutal::Doze {
        let breath = 1.0 + trig::sin(t * 1.7) * 0.4;
        let mouth = p.sh1(HIDE_S, 2.2, ell(-2.0, -35.0, 8.0, 3.4 + breath * 2.2));
        p.shade(RED, &mouth, &ell(-2.0, -30.0, 6.0, 4.0));
        for x in [-6.0, 2.0] {
            let top = -38.0 - breath * 1.6;
            p.fill(
                GLOVE,
                &poly(&[(x - 2.6, top), (x + 2.6, top), (x, top + 5.4)]),
            );
        }
    } else if act == Brutal::Sulk {
        // the corners of it down, and a lip that shakes
        let lip = trig::sin(t * 15.0) * 0.7;
        p.line(
            &[
                (-10.0, -32.0),
                (-4.0, -37.6 + lip),
                (4.0, -37.6 - lip),
                (10.0, -32.0),
            ],
            2.8,
            INK,
        );
    } else if beaten || act == Brutal::Reel {
        p.line(
            &[
                (-10.0, -35.0),
                (-5.0, -38.0),
                (0.0, -34.0),
                (5.0, -38.0),
                (10.0, -35.0),
            ],
            2.6,
            INK,
        );
    } else {
        // a grin with a tooth out at either end
        p.line(
            &[
                (-14.0, -40.0),
                (-7.0, -34.6),
                (0.0, -33.4),
                (7.0, -34.6),
                (14.0, -40.0),
            ],
            2.8,
            INK,
        );
        for x in [-9.5, 9.5] {
            p.sh1(
                GLOVE,
                1.3,
                poly(&[(x - 2.8, -36.6), (x + 2.8, -36.6), (x, -42.6)]),
            );
        }
    }
    for f in [-1.0, 1.0] {
        let x = f * 13.0;
        if beaten || act == Brutal::Reel && u < 0.5 {
            for d in [-1.0, 1.0] {
                p.path(
                    &[
                        vec2(x - 5.0, -55.0 - 5.0 * d),
                        vec2(x + 5.0, -55.0 + 5.0 * d),
                    ],
                    3.2,
                    INK,
                );
            }
            continue;
        }
        if act == Brutal::Doze {
            let lid = p.sh1(MASK_S, 2.0, ell(x, -54.0, 8.4, 6.6));
            p.shade(MASK, &lid, &ell(x, -58.0, 8.4, 5.0));
            p.line(&[(x - 8.0, -53.6), (x, -49.6), (x + 8.0, -53.6)], 2.6, INK);
            p.path(
                &[vec2(x - f * 9.0, -65.0), vec2(x + f * 10.0, -66.0)],
                6.4,
                INK,
            );
            p.path(
                &[vec2(x - f * 8.4, -65.0), vec2(x + f * 9.4, -66.0)],
                2.6,
                CORAL,
            );
            continue;
        }
        let open = if roar {
            1.1
        } else if act == Brutal::Winded && u < 0.82 || act == Brutal::Sulk {
            0.6
        } else {
            blink(t, 9)
        };
        let white = p.sh1(GLOVE, 2.0, ell(x, -55.0, 8.4, 9.6 * open.max(0.16)));
        if open > 0.3 {
            let look = if act == Brutal::Swipe && u < 0.55 {
                2.4
            } else {
                0.0
            };
            p.shade(CORAL, &white, &ell(x + look, -53.4, 5.2, 6.0));
            p.shade(INK, &white, &ell(x + look, -53.4, 2.6, 3.6));
        }
        // a heavy brow, and lower for a blow
        let mad = if roar || act == Brutal::Swipe {
            3.0
        } else {
            0.0
        };
        // sorry for itself, they go up in the middle
        if act == Brutal::Sulk {
            p.path(
                &[vec2(x - f * 10.0, -70.0), vec2(x + f * 11.0, -62.0)],
                7.0,
                INK,
            );
            p.path(
                &[vec2(x - f * 9.4, -69.6), vec2(x + f * 10.0, -62.4)],
                2.8,
                CORAL,
            );
            continue;
        }
        p.path(
            &[vec2(x - f * 11.0, -59.0 + mad), vec2(x + f * 11.0, -68.0)],
            7.0,
            INK,
        );
        p.path(
            &[vec2(x - f * 10.0, -59.6 + mad), vec2(x + f * 10.0, -67.6)],
            2.8,
            CORAL,
        );
    }
}

/// What an extractor draws up, unless it stands on something else.
pub const GOO: Color = Color::hex(0x64d3c0);

/// What an extractor is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extractor {
    /// It is set up and running.
    pub on: bool,
    /// How full its glass is, 0 to 1.
    pub full: f32,
    /// The color of what it draws up.
    pub ore: Color,
}

/// How an extractor looks for what it was told.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Told {
    /// It takes its time, and has a glass three times as large.
    pub slow: bool,
    /// The balloon tied to it, by how full of air that is.
    pub balloon: Option<f32>,
}

/// The machine you leave in a cave once it is clear: a drill on three hose legs, with a glass
/// belly that fills.
pub fn extractor(p: &mut Pen, o: &Extractor, told: Told) {
    let t = p.t;
    // how wide its glass is, and how high, beside the usual one
    let (wide, high) = if told.slow { (1.3, 1.75) } else { (1.0, 1.0) };
    let top_of = |y: f32| -32.0 + (y + 32.0) * high;
    let done = o.full >= 1.0;
    let works = o.on && !done;
    // it stamps: up slowly, down hard
    let beat = (t * if told.slow { 0.8 } else { 1.6 }).fract();
    let [lift] = if works {
        keys(
            beat,
            &[
                (0.0, [0.0]),
                (0.55, [12.0]),
                (0.72, [-5.0]),
                (0.86, [2.0]),
                (1.0, [0.0]),
            ],
        )
    } else {
        [if o.on { bounce(t) } else { -7.0 }]
    };
    let sq = 1.0 + if works { (lift - 3.0) * 0.009 } else { 0.0 } - if o.on { 0.0 } else { 0.05 };
    let shiver = if works {
        trig::sin(t * 47.0) * 0.8
    } else {
        0.0
    };
    p.shadow(0.0, 0.0, 44.0, 9.0);
    // earth heaped round the hole
    p.sh1(
        SOIL,
        2.2,
        blob(
            &[
                (-22.0, 1.0),
                (-13.0, -8.0),
                (0.0, -5.0),
                (13.0, -8.0),
                (22.0, 1.0),
                (0.0, 6.0),
            ],
            0.17,
        ),
    );
    p.fill(INK, &ell(0.0, -2.6, 10.0, 3.4));
    let y = -46.0 - lift;
    for (x, foot, bend) in [(-20.0, (-39.0, -3.0), 1.0), (20.0, (39.0, -3.0), -1.0)] {
        p.hose((x + shiver, y + 4.0), foot, 52.0, bend, 8.0, None);
        p.sh1(
            RED,
            2.0,
            blob(
                &[
                    (foot.0 - 9.0, 1.0),
                    (foot.0 - 6.0, -6.0),
                    (foot.0 + 6.0, -6.0),
                    (foot.0 + 9.0, 1.0),
                ],
                0.15,
            ),
        );
    }
    // the drill turns
    let spin = if works { t * 26.0 } else { 0.0 };
    p.path(&[vec2(shiver, y), vec2(shiver, -20.0)], 9.0, INK);
    p.path(&[vec2(shiver, y), vec2(shiver, -20.0)], 5.0, STEEL_S);
    p.at(shiver, y + 26.0, 0.0, 1.0, 1.0, |p| {
        let bit = p.sh1(
            STEEL,
            2.2,
            poly(&[(-13.0, -6.0), (13.0, -6.0), (0.0, 26.0)]),
        );
        for i in 0..3 {
            let q = (i as f32 / 3.0 + spin / TAU).fract();
            let (yy, w) = (-6.0 + q * 30.0, 13.0 * (1.0 - q));
            let groove = poly(&[
                (-w - 3.0, yy),
                (w + 3.0, yy - 5.0),
                (w + 3.0, yy - 1.6),
                (-w - 3.0, yy + 3.4),
            ]);
            p.shade(STEEL_S, &bit, &groove);
        }
    });
    p.at(shiver, y + 8.0, 0.0, 2.0 - sq, sq, |p| {
        // hose arms: they hold on as it stamps, and go up when it is full
        for f in [-1.0, 1.0] {
            let (hx, hy, turn) = if done {
                (
                    f * 40.0,
                    -62.0 + trig::sin(t * 9.0 + f) * 4.0,
                    -PI / 2.0 + f * 0.3,
                )
            } else if o.on {
                (f * 38.0, -12.0 + lift * 0.7, PI / 2.0 - f * 0.4)
            } else {
                (f * 32.0, 14.0, PI / 2.0)
            };
            p.hose((f * 25.0, -26.0), (hx, hy), 36.0, -f, 5.8, None);
            p.glove(
                hx,
                hy,
                turn,
                0.9,
                f < 0.0,
                if o.on { Hand::Open } else { Hand::Hold },
                GLOVE,
            );
        }
        // the glass, and what is in it
        let glass = p.sh1(
            GLASS,
            2.4,
            blob(
                &[
                    (-22.0 * wide, top_of(-34.0)),
                    (-20.0 * wide, top_of(-58.0)),
                    (0.0, top_of(-66.0)),
                    (20.0 * wide, top_of(-58.0)),
                    (22.0 * wide, top_of(-34.0)),
                    (0.0, -30.0),
                ],
                0.17,
            ),
        );
        if o.full > 0.02 {
            let top = -32.0 - o.full * 29.0 * high;
            let slop = trig::sin(t * 10.0) * if works { 2.2 } else { 0.6 };
            p.shade(
                o.ore,
                &glass,
                &poly(&[
                    (-40.0, top + slop),
                    (40.0, top - slop),
                    (40.0, 0.0),
                    (-40.0, 0.0),
                ]),
            );
            for i in 0..3 {
                let q = (t * 0.9 + i as f32 / 3.0).fract();
                let r = 2.6 * (1.0 - q * 0.4);
                let by = -34.0 - q * (o.full * 27.0 * high);
                if works && by > top + 3.0 {
                    p.fill(
                        mix(o.ore, GLOVE, 0.6),
                        &ell(-10.0 + i as f32 * 10.0 + trig::sin(q * 9.0) * 2.0, by, r, r),
                    );
                }
            }
        }
        p.line(
            &[
                (-15.0 * wide, top_of(-40.0)),
                (-15.0 * wide, top_of(-52.0)),
                (-11.0 * wide, top_of(-57.0)),
            ],
            3.0,
            GLOVE,
        );
        p.sh1(GOLD, 2.2, rr(-14.0, top_of(-66.0) - 5.0, 28.0, 8.0, 3.5));
        if let Some(air) = told.balloon {
            let sway = trig::sin(t * 1.7) * 5.0;
            balloon(p, vec2(0.0, top_of(-66.0) - 4.0), sway, air);
        }
        let body = p.sh1(
            GOLD,
            2.6,
            blob(
                &[
                    (-29.0, -36.0),
                    (0.0, -33.0),
                    (29.0, -36.0),
                    (27.0, -6.0),
                    (14.0, 4.0),
                    (-14.0, 4.0),
                    (-27.0, -6.0),
                ],
                0.15,
            ),
        );
        p.shade(GOLD_S, &body, &ell_r(26.0, -12.0, 10.0, 30.0, 0.2));
        p.fill(GOLD_L, &ell_r(-22.0, -20.0, 2.2, 8.0, -0.1));
        let open = if !o.on {
            0.0
        } else if works && beat > 0.6 && beat < 0.8 {
            0.3
        } else {
            blink(t, 4)
        };
        let look = if done { (0.0, -0.4) } else { (0.0, 0.7) };
        p.eye(-7.0, -19.0, 6.0, 8.4, look, open);
        p.eye(7.0, -19.0, 6.0, 8.4, look, open);
        if works {
            // teeth set on the way down
            if beat > 0.55 && beat < 0.85 {
                p.oh(0.0, -5.6, 5.0, 1.4)
            } else {
                p.smile(0.0, -6.0, 7.0, 2.0)
            }
        } else if done {
            p.grin(0.0, -6.0, 9.0, 2.6)
        } else {
            p.oh(0.0, -6.0, 2.6, 1.0)
        }
    });
    if works {
        // chips fly as it lands
        let q = (beat - 0.7).rem_euclid(1.0) / 0.5;
        if q < 1.0 {
            for i in 0..6 {
                let d = i as f32 - 2.5;
                let r = 3.4 * (1.1 - q);
                p.sh1(
                    if i % 2 == 0 { ROCK } else { SOIL },
                    1.2,
                    ell_r(
                        d * (6.0 + q * 11.0),
                        -5.0 - trig::sin(q * PI) * (20.0 - d.abs() * 3.0),
                        r,
                        r * 0.8,
                        q * 6.0,
                    ),
                );
            }
        }
    }
}

/// A toy balloon on a string from `from`, by how full of air it is: limp at first, and then up.
pub fn balloon(p: &mut Pen, from: Vec2, sway: f32, air: f32) {
    let air = air.clamp(0.0, 1.0);
    let r = 7.0 + 10.0 * air;
    // without air it hangs over the side
    let neck = from
        + vec2(
            sway * air + 24.0 * (1.0 - air),
            -34.0 * air + 12.0 * (1.0 - air),
        );
    let bend = from + (neck - from) * 0.5 + vec2(4.0 - sway * 0.4, -6.0 * (1.0 - air));
    p.path(&[from, bend, neck], 2.0, INK);
    let lean = sway * 0.03 + (1.0 - air) * 2.4;
    p.at(neck.x, neck.y, lean, 1.0, 1.0, |p| {
        p.sh1(RED_S, 1.8, poly(&[(-4.0, 3.0), (4.0, 3.0), (0.0, -4.0)]));
        let bag = p.sh1(
            RED,
            2.4,
            blob(
                &[
                    (0.0, -1.0),
                    (r * 0.86, -r * 0.95),
                    (r * 0.78, -r * 1.85),
                    (0.0, -r * 2.35),
                    (-r * 0.78, -r * 1.85),
                    (-r * 0.86, -r * 0.95),
                ],
                0.18,
            ),
        );
        p.shade(RED_S, &bag, &ell(r * 0.75, -r * 0.9, r * 0.6, r * 1.1));
        p.fill(RED_L, &ell_r(-r * 0.36, -r * 1.6, r * 0.16, r * 0.34, 0.3));
    });
}

/// The balloon on its way with a sack of ore, `at` the bottom of the sack. A bit of what is in
/// it falls out every now and then.
pub fn flown_sack(p: &mut Pen, at: Vec2, ore: Color, drips: bool) {
    let t = p.t;
    let sway = trig::sin(t * 1.9) * 4.0;
    if drips {
        for i in 0..3 {
            let q = (t * 0.8 + i as f32 / 3.0).fract();
            let x = at.x + (i as f32 - 1.0) * 7.0 + sway * 0.4;
            p.sh1(ore, 1.4, ell(x, at.y + 4.0 + q * q * 58.0, 3.4, 3.0));
        }
    }
    p.at(at.x, at.y, sway * 0.02, 1.0, 1.0, |p| {
        balloon(p, vec2(0.0, -30.0), sway, 1.0);
        let sack = p.sh1(
            SACK,
            2.4,
            blob(
                &[
                    (-5.0, -28.0),
                    (5.0, -28.0),
                    (15.0, -12.0),
                    (11.0, 0.0),
                    (-11.0, 0.0),
                    (-15.0, -12.0),
                ],
                0.17,
            ),
        );
        p.shade(SACK_S, &sack, &ell(12.0, -6.0, 8.0, 14.0));
        // what is in it shows over the brim
        for (x, y) in [(-5.0, -29.0), (1.0, -32.0), (6.0, -28.0)] {
            p.sh1(ore, 1.6, ell(x, y, 4.6, 4.0));
        }
        p.line(&[(-7.0, -25.0), (0.0, -23.0), (7.0, -25.0)], 3.0, BROWN);
    });
}

const SACK: Color = Color::hex(0xd9b37c);
const SACK_S: Color = Color::hex(0xb58a55);

/// Stands in for a later crop's plant, ripe.
pub fn ripe(seed: u32) -> Plant {
    Plant::ripe(Crop::Melon, seed)
}
