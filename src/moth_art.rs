//! What lives and stands in the old lamp works under Nightcap: Mothilda, whose wings are a
//! patchwork quilt, the young moths in their pajamas, dust bunnies, and the clockwork lamps.

use crate::boss_art::{snores, sweat};
use crate::bosses::{LANDS, LIFTS};
use crate::brood_art::dizzy;
use crate::later_art::Brutal;
use crate::pen::{pal::*, *};
use crate::pest_art::{Antic, Critter, crosses};
use crate::view::hash;
use crate::wicks::Wick;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

pub const FUZZ: Color = Color::hex(0xf3e7d2);
pub const FUZZ_S: Color = Color::hex(0xcdb9a6);
const LILAC: Color = Color::hex(0xb79ad6);
const LILAC_S: Color = Color::hex(0x8a6cb0);
const ROSE: Color = Color::hex(0xe79ab0);
const MINT: Color = Color::hex(0x8fcdb8);
const HONEY: Color = Color::hex(0xf2cf7e);
const SKY: Color = Color::hex(0x8fb4e0);
const MASK: Color = Color::hex(0x4b5fa8);
const MASK_S: Color = Color::hex(0x364783);
pub const DUST: Color = Color::hex(0xa9a7b8);
pub const DUST_S: Color = Color::hex(0x7d7b92);
const DUST_L: Color = Color::hex(0xd2d0de);
const IRON: Color = Color::hex(0x7f8fb4);
const IRON_S: Color = Color::hex(0x56648a);
const IRON_L: Color = Color::hex(0xb9c6e2);
const GLOW: Color = Color::hex(0xfff0b8);

// ---- the lamps and what else stands there ----

/// The plate a lamp is bolted to.
pub fn plate(p: &mut Pen) {
    p.sh1(IRON_S, 2.0, ell(0.0, 2.0, 40.0, 17.0));
    for i in 0..6 {
        let (s, c) = trig::sin_cos(i as f32 * TAU / 6.0 + 0.5);
        p.fill(IRON_L, &ell(c * 33.0, 2.0 + s * 12.6, 2.6, 2.0));
    }
}

/// A clockwork lamp on its post, with a key to wind it up by.
pub fn wick(p: &mut Pen, w: &Wick, seed: u32) {
    let (t, lit) = (p.t, w.lit());
    // it springs up as it is lit, and sags as it goes out
    let give = wobble(w.since / 0.5, 1.5) * if lit { -0.12 } else { 0.08 };
    let low = lit && w.left < 1.6;
    p.shadow(2.0, 2.0, 24.0, 7.0);
    p.at(0.0, 0.0, 0.0, 1.0 + give, 1.0 - give, |p| {
        let foot = p.sh1(
            IRON,
            2.4,
            blob(
                &[
                    (-17.0, 3.0),
                    (-13.0, -7.0),
                    (-5.0, -14.0),
                    (5.0, -14.0),
                    (13.0, -7.0),
                    (17.0, 3.0),
                    (0.0, 6.0),
                ],
                0.12,
            ),
        );
        p.shade(IRON_S, &foot, &ell(11.0, 0.0, 9.0, 12.0));
        p.path(&[vec2(0.0, -12.0), vec2(0.0, -50.0)], 10.0, INK);
        p.path(&[vec2(0.0, -12.0), vec2(0.0, -50.0)], 5.4, IRON);
        p.sh1(IRON_S, 1.8, rr(-7.0, -33.0, 14.0, 6.0, 2.4));
        // the case with the clockwork in it, and its key, which runs down with it
        let turn = if lit { t * (1.0 + w.left) } else { 0.6 };
        let wide = trig::cos(turn);
        p.path(&[vec2(9.0, -52.0), vec2(20.0, -52.0)], 4.6, INK);
        for f in [-1.0, 1.0] {
            let at = vec2(24.0, -52.0 + f * 5.6 * wide);
            p.sh1(GOLD, 1.9, ell(at.x, at.y, 4.6, 1.8 + 3.4 * wide.abs()));
        }
        let case = p.sh1(IRON, 2.4, rr(-12.0, -61.0, 24.0, 16.0, 5.0));
        p.shade(IRON_S, &case, &rr(3.0, -64.0, 12.0, 22.0, 0.0));
        p.fill(IRON_L, &ell(-7.0, -53.0, 2.0, 2.0));
        // the glass, and who lives in it
        let sway = trig::sin(t * 1.4 + seed as f32) * if lit { 0.03 } else { 0.012 };
        p.at(0.0, -60.0, sway, 1.0, 1.0, |p| {
            if lit {
                for i in 0..9 {
                    let way = Vec2::from_angle(PI * (1.0 + (i as f32 + 0.5) / 9.0));
                    let from = vec2(0.0, -20.0) + way * (30.0 + bounce(t + i as f32 * 0.1) * 1.8);
                    p.path(&[from, from + way * 8.0], 3.2, GOLD_L);
                }
            }
            let glass = if !lit {
                Color::hex(0x8390ad)
            } else if low && trig::sin(t * 33.0) < 0.0 {
                HONEY
            } else {
                GLOW
            };
            let globe = p.sh1(
                glass,
                2.6,
                blob(
                    &[
                        (-11.0, 1.0),
                        (-21.0, -14.0),
                        (-19.0, -31.0),
                        (0.0, -41.0),
                        (19.0, -31.0),
                        (21.0, -14.0),
                        (11.0, 1.0),
                    ],
                    0.17,
                ),
            );
            if lit {
                p.shade(HONEY, &globe, &ell(9.0, 2.0, 20.0, 9.0));
            } else {
                p.shade(Color::hex(0x64718f), &globe, &ell(12.0, -6.0, 13.0, 20.0));
                p.fill(Color::hex(0xb4c0d8), &ell_r(-11.0, -27.0, 3.0, 6.0, 0.5));
            }
            let open = if !lit {
                0.0
            } else if low {
                0.5
            } else {
                blink(t, seed + 4)
            };
            for x in [-7.0, 7.0] {
                p.eye_ink(x, -19.0, 4.8, 6.6, (0.0, 0.3), open, 1.5);
            }
            if low {
                p.oh(0.0, -7.6, 6.0, 3.0);
            } else if lit {
                p.smile(0.0, -9.0, 5.6, 3.2);
            } else {
                p.line(&[(-3.0, -8.0), (0.0, -7.0), (3.0, -8.0)], 2.0, INK);
            }
            let hood = p.sh1(
                TEAL,
                2.4,
                blob(
                    &[
                        (-24.0, -31.0),
                        (-15.0, -43.0),
                        (0.0, -48.0),
                        (15.0, -43.0),
                        (24.0, -31.0),
                        (0.0, -28.0),
                    ],
                    0.13,
                ),
            );
            p.shade(TEAL_S, &hood, &ell(12.0, -31.0, 17.0, 7.0));
            p.sh1(GOLD, 1.9, ell(0.0, -49.0, 4.6, 4.0));
        });
    });
    if !lit && w.since < 1.4 {
        // the last of the smoke
        let u = w.since / 1.4;
        for i in 0..2 {
            let q = (u * 1.3 - i as f32 * 0.25).clamp(0.0, 1.0);
            let r = trig::sin(q * PI) * 7.0;
            if r > 0.7 {
                let x = trig::sin(q * 6.0 + i as f32) * 7.0;
                p.sh1(CREAM, 1.6, ell(x, -112.0 - q * 30.0, r, r * 0.9));
            }
        }
    }
}

/// The furnace the lamps were made in, against the wall. It went out long ago, and is lit again
/// once the works are.
pub fn furnace(p: &mut Pen, warm: f32) {
    let t = p.t;
    let on = warm > 0.4;
    p.shadow(0.0, 0.0, 86.0, 12.0);
    // two pipes, up into the rock
    for (x, w) in [(-44.0, 20.0), (40.0, 26.0)] {
        p.path(&[vec2(x, -90.0), vec2(x, -168.0)], w, INK);
        p.path(&[vec2(x, -90.0), vec2(x, -168.0)], w - 5.4, IRON_S);
        p.sh1(IRON, 2.0, rr(x - w * 0.62, -138.0, w * 1.24, 9.0, 3.0));
    }
    let breath = if on { bounce(t * 0.9) * 0.018 } else { 0.0 };
    p.at(0.0, 0.0, 0.0, 1.0 - breath, 1.0 + breath, |p| {
        let body = p.sh1(
            IRON,
            3.2,
            blob(
                &[
                    (-76.0, 2.0),
                    (-82.0, -44.0),
                    (-66.0, -94.0),
                    (-30.0, -114.0),
                    (30.0, -114.0),
                    (66.0, -94.0),
                    (82.0, -44.0),
                    (76.0, 2.0),
                ],
                0.13,
            ),
        );
        p.shade(IRON_S, &body, &ell_r(72.0, -42.0, 28.0, 74.0, 0.1));
        for i in 0..9 {
            let a = PI * (1.06 + i as f32 * 0.11);
            let (s, c) = trig::sin_cos(a);
            p.fill(IRON_L, &ell(c * 68.0, -8.0 + s * 94.0, 3.2, 3.0));
        }
        for x in [-23.0, 23.0] {
            let open = if on { blink(t, 12) } else { 0.0 };
            p.eye_ink(x, -84.0, 11.0, 14.0, (0.0, 0.4), open, 2.4);
        }
        // its door is its mouth
        let mouth = p.sh1(
            if on { FLAME } else { Color::hex(0x20242f) },
            3.0,
            blob(
                &[
                    (-42.0, -20.0),
                    (-40.0, -50.0),
                    (0.0, -58.0),
                    (40.0, -50.0),
                    (42.0, -20.0),
                    (0.0, -12.0),
                ],
                0.15,
            ),
        );
        if on {
            for i in 0..4 {
                let x = -27.0 + i as f32 * 18.0;
                let h = 20.0 + trig::sin(t * 7.0 + i as f32 * 1.9) * 7.0;
                p.shade(GLOW, &mouth, &ell(x, -14.0, 8.0, h));
            }
        } else {
            p.shade(Color::hex(0x3b4254), &mouth, &ell(0.0, -12.0, 34.0, 10.0));
        }
        for i in 0..5 {
            let x = -28.0 + i as f32 * 14.0;
            p.path(&[vec2(x, -54.0), vec2(x, -16.0)], 5.6, INK);
            p.path(&[vec2(x, -54.0), vec2(x, -16.0)], 2.2, IRON_L);
        }
        p.sh1(IRON_S, 2.4, rr(-70.0, -8.0, 140.0, 12.0, 5.0));
    });
    if !on {
        // a cobweb, from it to its pipe
        let web = Color::hex(0xc9d0e4).with_alpha(120);
        for (a, b) in [
            ((-44.0, -112.0), (-78.0, -70.0)),
            ((-50.0, -130.0), (-84.0, -52.0)),
            ((-46.0, -120.0), (-66.0, -96.0)),
        ] {
            p.path(&[vec2(a.0, a.1), vec2(b.0, b.1)], 1.8, web);
        }
    }
}

/// An anvil, with a hammer somebody left on it.
pub fn anvil(p: &mut Pen, seed: u32) {
    p.shadow(0.0, 1.0, 32.0, 8.0);
    let block = p.sh1(WOOD_S, 2.4, rr(-18.0, -20.0, 36.0, 23.0, 5.0));
    p.shade(BROWN_S, &block, &rr(5.0, -24.0, 20.0, 30.0, 0.0));
    let iron = p.sh1(
        IRON,
        2.6,
        blob(
            &[
                (-36.0, -42.0),
                (-12.0, -46.0),
                (22.0, -46.0),
                (26.0, -36.0),
                (10.0, -30.0),
                (13.0, -19.0),
                (-14.0, -19.0),
                (-10.0, -30.0),
                (-22.0, -34.0),
            ],
            0.1,
        ),
    );
    p.shade(IRON_S, &iron, &rr(-40.0, -31.0, 70.0, 16.0, 0.0));
    p.path(&[vec2(-24.0, -42.0), vec2(18.0, -43.0)], 2.6, IRON_L);
    let f = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    p.at(2.0, -49.0, f * 0.16, f, 1.0, |p| {
        p.path(&[vec2(-14.0, 0.0), vec2(20.0, 0.0)], 6.0, INK);
        p.path(&[vec2(-14.0, 0.0), vec2(20.0, 0.0)], 2.8, WOOD);
        p.sh1(STEEL, 2.0, rr(-22.0, -9.0, 12.0, 17.0, 3.0));
    });
}

/// A heap of what was never put together: hoods, bulbs and cogs.
pub fn scraps(p: &mut Pen, seed: u32) {
    p.shadow(0.0, 1.0, 34.0, 8.0);
    for (i, (x, y)) in [
        (-18.0, -6.0),
        (18.0, -6.0),
        (0.0, -8.0),
        (-7.0, -22.0),
        (11.0, -20.0),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = (hash(seed + i as u32, 71) - 0.5) * 1.6;
        p.at(x, y, turn, 1.0, 1.0, |p| match (i as u32 + seed) % 3 {
            0 => crate::folk_art::cog(p, 0.0, 0.0, 0.4, 1.0),
            1 => {
                p.sh1(Color::hex(0x9aa7c2), 2.0, ell(0.0, 0.0, 9.0, 10.0));
                p.sh1(STEEL_S, 1.8, rr(-5.0, 7.0, 10.0, 7.0, 2.0));
                p.fill(GLOVE, &ell_r(-3.0, -4.0, 1.8, 3.4, 0.5));
            }
            _ => {
                let hood = p.sh1(
                    TEAL,
                    2.0,
                    blob(
                        &[
                            (-14.0, 6.0),
                            (-9.0, -5.0),
                            (0.0, -9.0),
                            (9.0, -5.0),
                            (14.0, 6.0),
                        ],
                        0.13,
                    ),
                );
                p.shade(TEAL_S, &hood, &ell(7.0, 5.0, 12.0, 4.0));
            }
        });
    }
}

// ---- the small ones ----

/// Feathery feelers from the top of a head at the origin.
fn feelers(p: &mut Pen, k: f32, droop: f32, color: Color) {
    for f in [-1.0, 1.0] {
        let sway = trig::sin(p.t * 3.0 + f) * 1.6 * k;
        let stem = spline(&[
            vec2(f * 4.0 * k, 0.0),
            vec2(f * 9.0 * k, -10.0 * k + droop * 0.4),
            vec2(f * (19.0 * k) + sway, -17.0 * k + droop),
        ]);
        p.path(&stem, 3.4 * k.sqrt(), INK);
        for (i, u) in [0.45f32, 0.7, 0.95].into_iter().enumerate() {
            let at = stem[((stem.len() - 1) as f32 * u) as usize];
            let long = (7.0 - i as f32) * k;
            for d in [-1.0, 1.0] {
                p.path(
                    &[at, at + vec2(f * 2.4 * k + d * 1.2, d * long)],
                    2.8 * k.sqrt(),
                    INK,
                );
                p.path(
                    &[at, at + vec2(f * 2.2 * k + d, d * long * 0.86)],
                    1.3 * k.sqrt(),
                    color,
                );
            }
        }
    }
}

/// A small wing, from its root at the origin, out to the right.
fn small_wing(p: &mut Pen, y: f32, color: Color, stripe: Color) {
    let out = p.sh1(
        color,
        2.3,
        blob(
            &[
                (-3.0, -3.0),
                (12.0, y * 0.8 - 11.0),
                (29.0, y - 9.0),
                (34.0, y * 0.8 + 4.0),
                (22.0, y * 0.4 + 12.0),
                (6.0, 9.0),
            ],
            0.15,
        ),
    );
    for i in 0..3 {
        // pajama stripes
        let x = 8.0 + i as f32 * 9.0;
        p.shade(
            stripe,
            &out,
            &poly(&[
                (x, -40.0),
                (x + 4.4, -40.0),
                (x + 7.4, 30.0),
                (x + 3.0, 30.0),
            ]),
        );
    }
}

/// A young moth in pajamas.
pub fn young(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.29;
    let dizzy_ = o.act == Antic::Flat;
    let flap = match o.act {
        Antic::Dash => 0.8 - trig::sin(o.u * PI) * 0.4,
        Antic::Crouch => trig::sin(t * 36.0) * 0.3 + 0.7,
        Antic::Off => trig::sin(t * 30.0) * 0.3 - 0.4,
        Antic::Flat => -0.7 + trig::sin(t * 9.0) * 0.12,
        _ => trig::sin(t * 17.0),
    };
    let turn = match o.act {
        Antic::Dash => o.way.x * 0.45,
        Antic::Off => o.u * 11.0 * if o.way.x < 0.0 { -1.0 } else { 1.0 },
        Antic::Flat => trig::sin(t * 4.0) * 0.16,
        _ => o.way.x * 0.12 + trig::sin(t * 2.6) * 0.07,
    };
    let bob = if o.act == Antic::Dash {
        0.0
    } else {
        -flap * 4.0
    };
    p.at(0.0, -o.high - 18.0 - bob, turn, 1.0, 1.0, |p| {
        moth_at(
            p,
            t,
            flap,
            o.seed,
            dizzy_ || o.act == Antic::Off,
            (o.way.x * 0.8, 0.3 + o.way.y * 0.5),
            o.act == Antic::Crouch,
            false,
        );
    });
    if dizzy_ {
        dizzy(p, vec2(0.0, -o.high - 46.0), 19.0, 5.6, o.seed as f32);
    }
}

/// One about its middle. `lamp` hangs the light under it that they carry up on the farm.
#[allow(clippy::too_many_arguments)]
pub fn moth_at(
    p: &mut Pen,
    t: f32,
    flap: f32,
    seed: u32,
    upset: bool,
    look: (f32, f32),
    cross: bool,
    lamp: bool,
) {
    let (cloth, stripe) = [(SKY, GLOVE), (ROSE, GLOVE), (MINT, GLOVE)][seed as usize % 3];
    for f in [-1.0, 1.0] {
        p.at(f * 8.0, -2.0, 0.0, f, 1.0, |p| {
            small_wing(p, -flap * 19.0, cloth, stripe);
        });
    }
    if lamp {
        // a lamp by its handle, held in both feet
        let sway = trig::sin(t * 2.2 + seed as f32) * 0.16;
        p.at(0.0, 14.0, sway, 1.0, 1.0, |p| {
            p.path(&[vec2(-5.0, 0.0), vec2(0.0, 6.0), vec2(5.0, 0.0)], 3.4, INK);
            p.sh1(GLOW, 2.0, ell(0.0, 16.0, 9.0, 10.0));
            p.fill(GLOVE, &ell(-2.6, 13.0, 2.4, 3.4));
            p.sh1(TEAL, 1.9, rr(-8.0, 4.0, 16.0, 5.0, 2.4));
        });
    }
    // a fluffy body in the same cloth, and slippers under it
    for f in [-1.0, 1.0] {
        let kick = if upset {
            trig::sin(t * 14.0 + f) * 3.0
        } else {
            0.0
        };
        p.sh1(BROWN, 1.6, ell(f * 5.0 + kick, 14.6, 4.6, 3.2));
    }
    let body = p.sh1(cloth, 2.3, ell(0.0, 4.0, 11.0, 11.6));
    for x in [-5.0, 3.0] {
        p.shade(stripe, &body, &rr(x, -10.0, 3.4, 30.0, 0.0));
    }
    // the ruff
    for i in 0..7 {
        let a = PI * (0.02 + i as f32 / 6.0 * 0.96);
        let (s, c) = trig::sin_cos(a);
        p.sh1(FUZZ, 1.8, ell(c * 11.0, -5.0 + s * 5.0, 5.0, 4.6));
    }
    let head = p.sh1(FUZZ, 2.3, ell(0.0, -13.0, 13.0, 11.6));
    p.shade(FUZZ_S, &head, &ell(4.0, -4.0, 12.0, 4.6));
    p.at(0.0, -22.0, 0.0, 1.0, 1.0, |p| {
        feelers(p, 0.86, if upset { 9.0 } else { 0.0 }, FUZZ_S)
    });
    for f in [-1.0, 1.0] {
        if upset {
            crosses(p, f * 5.4, -14.0, 3.0);
        } else {
            p.eye_ink(f * 5.6, -14.0, 5.0, 6.4, look, blink(t, seed + 7), 1.6);
            if cross {
                p.path(&[vec2(f * 10.0, -23.0), vec2(f * 2.6, -19.6)], 2.6, INK);
            }
        }
    }
    if upset {
        p.oh(0.0, -6.4, 6.0, 3.0);
    } else if cross {
        p.smile(0.0, -5.6, 4.4, -2.0);
    } else {
        p.smile(0.0, -7.0, 4.4, 2.0);
    }
}

/// One of them up on the farm, over the crops it lights: `to` is the way it has still to go.
pub fn lamplighter(p: &mut Pen, seed: u32, to: Vec2) {
    let t = p.t + seed as f32 * 0.7;
    let goes = (to.length() / 40.0).min(1.0);
    let way = if to.length() > 1.0 {
        to.normalized()
    } else {
        Vec2::ZERO
    };
    let flap = trig::sin(t * (10.0 + goes * 7.0));
    let ride = trig::sin(t * 1.9) * 5.0 * (1.0 - goes);
    p.shadow(0.0, 0.0, 17.0, 5.0);
    let lean = way.x * goes * 0.3 + trig::sin(t * 1.3) * 0.05;
    p.at(0.0, -70.0 + ride - flap * 3.0, lean, 1.0, 1.0, |p| {
        let look = (way.x * goes, 0.8 - goes * 0.4);
        moth_at(p, t, flap, seed, false, look, false, true);
    });
}

/// A dust bunny: a ball of fluff with ears and a grudge.
pub fn fluff(p: &mut Pen, o: &Critter) {
    let t = p.t + o.seed as f32 * 0.41;
    let upset = matches!(o.act, Antic::Flat | Antic::Off);
    let q = o.walked.fract();
    // it goes by short hops
    let hop = if o.act == Antic::Roam && o.stride.length() > 5.0 {
        trig::sin(q * PI).abs() * 9.0
    } else {
        0.0
    };
    let [wide, tall, ears] = match o.act {
        Antic::Crouch => keys(
            o.u,
            &[
                (0.0, [1.0, 1.0, 0.0]),
                (0.35, [1.22, 0.72, 0.9]),
                (1.0, [1.28, 0.66, 1.1]),
            ],
        ),
        Antic::Dash => [0.92, 1.1, 0.8],
        Antic::Flat => [1.3, 0.62 + trig::sin(t * 5.0) * 0.02, 1.5],
        _ => [1.0 - hop * 0.008, 1.0 + hop * 0.012, 0.25],
    };
    let turn = match o.act {
        Antic::Off => o.u * 12.0 * if o.way.x < 0.0 { -1.0 } else { 1.0 },
        Antic::Dash => o.way.x * 0.2,
        _ => 0.0,
    };
    p.at(0.0, -o.high - hop, turn, 1.0, 1.0, |p| {
        p.at(0.0, 0.0, 0.0, wide, tall, |p| {
            // ears, which lie down as it does
            for f in [-1.0, 1.0] {
                let lean = f * (0.14 + ears * 0.62) + trig::sin(t * 4.0 + f) * 0.05;
                p.at(f * 7.0, -32.0, lean, 1.0, 1.0, |p| {
                    let ear = p.sh1(DUST, 2.2, ell(0.0, -11.0, 5.4, 14.0));
                    p.shade(ROSE, &ear, &ell(0.0, -9.0, 2.4, 9.0));
                });
            }
            // a ball of tufts, which breathe one after the other
            let n = 9;
            let mut ball = vec![ell(0.0, -20.0, 17.0, 15.6)];
            for i in 0..n {
                let a = (i as f32 + 0.3) * TAU / n as f32;
                let (s, c) = trig::sin_cos(a);
                let own = trig::sin(t * 4.0 + i as f32 * 2.1) * 0.7;
                let r = 8.2 + own * 0.5;
                ball.push(ell(c * (15.0 + own), -20.0 + s * (13.4 + own), r, r * 0.94));
            }
            p.sh(DUST, 2.4, &ball);
            let out = ell(0.0, -20.0, 21.4, 19.6);
            p.shade(DUST_S, &out, &ell(9.0, -4.0, 24.0, 11.0));
            // swirls of what it is made of
            for (x, y, r) in [(-12.0, -29.0, 5.0), (13.0, -24.0, 4.0)] {
                let curl: Vec<Vec2> = (0..8)
                    .map(|k| {
                        vec2(x, y)
                            + Vec2::from_angle(k as f32 * 0.7 + x) * (r * (1.0 - k as f32 / 9.0))
                    })
                    .collect();
                p.path(&curl, 2.2, DUST_L);
            }
            // a button and a pin it picked up somewhere
            p.sh1(ROSE, 1.5, ell(-14.0, -10.0, 4.2, 4.0));
            for x in [-15.4, -12.6] {
                p.fill(INK, &ell(x, -10.0, 0.9, 0.9));
            }
            for f in [-1.0, 1.0] {
                let x = f * 6.6 + 2.0;
                if upset {
                    crosses(p, x, -21.0, 3.2);
                    continue;
                }
                p.eye_ink(
                    x,
                    -21.0,
                    5.2,
                    6.8,
                    (o.way.x * 0.8, 0.3 + o.way.y * 0.5),
                    blink(t, o.seed + 6),
                    1.6,
                );
                p.path(
                    &[vec2(x + f * 6.0, -31.0), vec2(x - f * 3.4, -27.0)],
                    2.8,
                    INK,
                );
            }
            if upset {
                p.oh(2.0, -10.6, 6.0, 3.0);
            } else {
                // two teeth
                p.line(&[(-4.0, -12.0), (2.0, -10.6), (8.0, -12.0)], 2.2, INK);
                for x in [-0.6, 3.0] {
                    p.sh1(GLOVE, 1.1, rr(x, -11.0, 3.2, 4.6, 0.8));
                }
            }
        });
        // bits of it come off as it goes
        if matches!(o.act, Antic::Roam | Antic::Dash | Antic::Off) {
            for i in 0..3 {
                let u = (t * 1.3 + i as f32 / 3.0).fract();
                let r = 3.4 * (1.0 - u);
                p.fill(
                    DUST_L,
                    &ell(
                        -o.way.x * (20.0 + u * 22.0),
                        -10.0 - i as f32 * 8.0 - u * 9.0,
                        r,
                        r,
                    ),
                );
            }
        }
    });
    if o.act == Antic::Flat {
        dizzy(p, vec2(0.0, -48.0), 20.0, 5.6, o.seed as f32);
    }
}

// ---- Mothilda ----

pub struct Aunt {
    pub act: Brutal,
    pub u: f32,
    /// It is her wings this time.
    pub gusts: bool,
    pub high: f32,
    /// Which way she looks: 1 to the right.
    pub way: f32,
    /// How fast she goes to the side.
    pub drift: f32,
}

/// Patches on whatever is cut out of the quilt, and the stitches between them.
fn quilt(p: &mut Pen, out: &[Vec2], from: Vec2, cells: (i32, i32), size: f32, shift: i32) {
    const CLOTH: [Color; 6] = [ROSE, SKY, HONEY, MINT, LILAC, FUZZ];
    for i in 0..cells.0 {
        for j in 0..cells.1 {
            let c = CLOTH[(i * 2 + j * 3 + shift).rem_euclid(6) as usize];
            // the ground they lie on is one of them
            if c != LILAC {
                let at = from + vec2(i as f32, j as f32) * size;
                p.shade(c, out, &rr(at.x, at.y, size, size, 0.0));
            }
        }
    }
    let ink = LILAC_S;
    for i in 1..cells.0 {
        let x = from.x + i as f32 * size;
        let low = from.y + cells.1 as f32 * size;
        p.shade(ink, out, &rr(x - 0.9, from.y, 1.8, low - from.y, 0.0));
    }
    for j in 1..cells.1 {
        let y = from.y + j as f32 * size;
        p.shade(
            ink,
            out,
            &rr(from.x, y - 0.9, cells.0 as f32 * size, 1.8, 0.0),
        );
    }
}

/// A button for an eye spot.
fn button(p: &mut Pen, at: Vec2, r: f32, color: Color) {
    p.sh1(color, 2.0, ell(at.x, at.y, r, r));
    for (x, y) in [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
        p.fill(INK, &ell(at.x + x * r, at.y + y * r, r * 0.13, r * 0.13));
    }
}

/// Her two wings on the right, from their root.
fn wings(p: &mut Pen, lift: f32, spread: f32, flat: bool) {
    let sy = if flat { 0.55 } else { 1.0 };
    p.at(0.0, 0.0, 0.5 + lift * 0.34, spread, sy, |p| {
        let low = p.sh1(
            LILAC,
            2.8,
            blob(
                &[
                    (-4.0, 0.0),
                    (28.0, -4.0),
                    (66.0, 6.0),
                    (80.0, 34.0),
                    (58.0, 58.0),
                    (26.0, 48.0),
                    (4.0, 22.0),
                ],
                0.16,
            ),
        );
        quilt(p, &low, vec2(-4.0, -10.0), (4, 3), 24.0, 2);
        button(p, vec2(54.0, 34.0), 7.0, GOLD);
    });
    p.at(0.0, 0.0, -lift * 0.62, spread, sy, |p| {
        let high = p.sh1(
            LILAC,
            3.0,
            blob(
                &[
                    (-6.0, 4.0),
                    (18.0, -40.0),
                    (62.0, -72.0),
                    (108.0, -70.0),
                    (116.0, -36.0),
                    (84.0, -2.0),
                    (34.0, 14.0),
                ],
                0.16,
            ),
        );
        quilt(p, &high, vec2(-8.0, -80.0), (5, 4), 26.0, 0);
        button(p, vec2(82.0, -42.0), 11.0, RED);
    });
}

/// A slipper with a pompom.
fn slipper(p: &mut Pen, at: Vec2, turn: f32) {
    p.at(at.x, at.y, turn, 1.0, 1.0, |p| {
        let shoe = p.sh1(
            ROSE,
            2.2,
            blob(
                &[
                    (-12.0, 4.0),
                    (-11.0, -5.0),
                    (0.0, -8.0),
                    (13.0, -4.0),
                    (15.0, 4.0),
                    (0.0, 7.0),
                ],
                0.15,
            ),
        );
        p.shade(RED_L, &shoe, &ell(2.0, 6.0, 15.0, 4.0));
        p.sh1(GLOVE, 1.8, ell(7.0, -6.0, 5.6, 5.2));
    });
}

pub fn aunt(p: &mut Pen, o: &Aunt) {
    let t = p.t;
    let (act, u) = (o.act, o.u);
    let dives = act == Brutal::Swipe && !o.gusts;
    let gusts = act == Brutal::Swipe && o.gusts;
    let flat = dives && u > LANDS || act == Brutal::Winded && u < 0.9;
    let small = (1.0 - o.high / 330.0).clamp(0.45, 1.0);
    p.shadow(0.0, 2.0, 70.0 * small, 17.0 * small);
    if act == Brutal::Doze {
        return wrapped(p);
    }
    // how far her wings are up, -1 to 1, how far out, how she leans, and her stretch
    let beat = trig::sin(u * TAU);
    let [lift, spread, lean, tall] = match act {
        // out of her blanket, up on her toes, and a yawn
        Brutal::Roar => keys(
            u,
            &[
                (0.0, [-0.7, 0.35, 0.0, 0.92]),
                (0.22, [-0.5, 0.7, 0.0, 0.9]),
                (0.42, [0.9, 1.08, 0.0, 1.1]),
                (0.8, [1.0, 1.1, 0.0, 1.12]),
                (1.0, [0.1, 1.0, 0.0, 1.0]),
            ],
        ),
        Brutal::Stomp | Brutal::Sulk => [
            beat,
            1.0 - beat.abs() * 0.12,
            (o.drift / 500.0).clamp(-0.3, 0.3),
            1.0,
        ],
        Brutal::Swipe if gusts => keys(
            u,
            &[
                (0.0, [0.0, 1.0, 0.0, 1.0]),
                (LANDS * 0.75, [1.25, 0.72, 0.0, 0.94]),
                (LANDS, [-0.3, 1.24, 0.0, 1.06]),
                (LANDS + 0.14, [0.9, 1.0, 0.0, 1.0]),
                (LANDS + 0.26, [-0.4, 1.2, 0.0, 1.04]),
                (1.0, [0.2, 1.0, 0.0, 1.0]),
            ],
        ),
        Brutal::Swipe => keys(
            u,
            &[
                (0.0, [0.3, 1.0, 0.0, 1.0]),
                (LIFTS * 0.8, [1.1, 0.9, o.way * -0.16, 0.94]),
                (LIFTS + 0.06, [1.4, 0.6, o.way * 0.16, 1.12]),
                (LANDS - 0.02, [1.3, 0.56, 0.0, 1.16]),
                (LANDS + 0.05, [-0.52, 1.2, 0.0, 0.62]),
                (1.0, [-0.5, 1.14, 0.0, 0.7]),
            ],
        ),
        Brutal::Winded => {
            let up = ease((u - 0.86) / 0.14);
            [
                -0.5 + up * 0.8 + trig::sin(t * 7.0) * 0.04,
                1.14 - up * 0.14,
                0.0,
                0.7 + up * 0.3,
            ]
        }
        Brutal::Reel => [
            trig::sin(t * 26.0) * 0.5,
            0.9,
            trig::sin(u * PI * 4.0) * 0.16,
            1.0,
        ],
        Brutal::Beaten => [-0.62, 0.66, trig::sin(t * 2.4) * 0.05, 0.92],
        _ => [trig::sin(t * 5.0) * 0.5, 1.0, 0.0, 1.0],
    };
    let sits = act == Brutal::Beaten;
    // the middle of her chest
    let y = if flat { -26.0 } else { -56.0 };
    if gusts && (LANDS - 0.02..LANDS + 0.34).contains(&u) {
        // the wind of it, out to both sides
        let k = (u - LANDS + 0.02) / 0.36;
        for f in [-1.0, 1.0] {
            for i in 0..4 {
                let from = 70.0 + k * 120.0 + i as f32 * 12.0;
                let y = -80.0 + i as f32 * 24.0 - o.high;
                let gust = spline(&spline(&[
                    vec2(f * from, y),
                    vec2(f * (from + 34.0), y - 9.0),
                    vec2(f * (from + 62.0), y + 4.0),
                    vec2(f * (from + 52.0), y + 12.0),
                ]));
                p.path(&gust, 5.0 * (1.0 - k) + 1.0, GLOVE);
            }
        }
    }
    p.at(0.0, -o.high, lean, 1.0, 1.0, |p| {
        for f in [-1.0, 1.0] {
            p.at(f * 12.0, y - 4.0, 0.0, f, 1.0, |p| {
                wings(p, lift, spread, flat)
            });
        }
        // her feet, which she comes down with
        for f in [-1.0, 1.0] {
            let swing = trig::sin(t * 3.0 + f) * 2.0;
            let (hip, foot, turn) = if flat {
                (vec2(f * 12.0, -12.0), vec2(f * 40.0, 4.0), f * 0.7)
            } else if sits {
                (vec2(f * 12.0, -18.0), vec2(f * 26.0, 1.0), f * 0.3)
            } else if dives && u > LIFTS {
                (vec2(f * 11.0, -22.0), vec2(f * 15.0, 12.0), 0.0)
            } else {
                (
                    vec2(f * 11.0, -24.0),
                    vec2(f * 15.0 + swing - o.drift * 0.03, -1.0 + swing * 0.5),
                    0.4 * f + swing * 0.04,
                )
            };
            p.hose((hip.x, hip.y), (foot.x, foot.y - 4.0), 20.0, f, 6.0, None);
            slipper(p, foot, turn);
        }
        p.at(
            0.0,
            if flat { -8.0 } else { -14.0 },
            0.0,
            2.0 - tall,
            tall,
            |p| {
                chest(p, o, flat);
            },
        );
    });
    match act {
        Brutal::Winded if u < 0.86 => {
            sweat(p, vec2(0.0, -86.0), 44.0);
            dizzy(p, vec2(0.0, -96.0), 36.0, 8.0, 0.0);
        }
        Brutal::Beaten | Brutal::Reel => {
            dizzy(p, vec2(0.0, -142.0 - o.high), 38.0, 8.0, 0.0);
        }
        _ => {}
    }
}

/// Her body and her head, about the bottom of it.
fn chest(p: &mut Pen, o: &Aunt, flat: bool) {
    let t = p.t;
    let (act, u) = (o.act, o.u);
    let yawns = act == Brutal::Roar && (0.3..0.86).contains(&u);
    let upset = flat || matches!(act, Brutal::Beaten | Brutal::Reel);
    let body = p.sh1(
        LILAC,
        2.8,
        blob(
            &[
                (-22.0, 2.0),
                (-28.0, -20.0),
                (-20.0, -46.0),
                (20.0, -46.0),
                (28.0, -20.0),
                (22.0, 2.0),
                (0.0, 8.0),
            ],
            0.16,
        ),
    );
    p.shade(LILAC_S, &body, &ell_r(22.0, -16.0, 10.0, 28.0, 0.1));
    for y in [-6.0, -18.0] {
        p.shade(FUZZ, &body, &rr(-30.0, y, 60.0, 4.4, 0.0));
    }
    // the ruff
    for i in 0..9 {
        let a = PI * (0.0 + i as f32 / 8.0);
        let (s, c) = trig::sin_cos(a);
        let own = trig::sin(t * 2.0 + i as f32) * 0.6;
        p.sh1(FUZZ, 2.2, ell(c * 27.0, -42.0 + s * 12.0 + own, 10.6, 9.6));
    }
    p.fill(FUZZ, &ell(0.0, -44.0, 24.0, 11.0));
    // small arms: with a pillow, or a white flag of a hanky
    let sulks = act == Brutal::Sulk;
    p.at(0.0, -60.0, if upset { 0.08 } else { 0.0 }, 1.0, 1.0, |p| {
        head(p, o, upset, yawns);
    });
    if sulks {
        p.at(0.0, -20.0, 0.08, 1.0, 1.0, |p| {
            let pillow = p.sh1(
                GLOVE,
                2.4,
                blob(
                    &[
                        (-27.0, -14.0),
                        (0.0, -11.0),
                        (27.0, -14.0),
                        (24.0, 0.0),
                        (27.0, 15.0),
                        (0.0, 11.0),
                        (-27.0, 15.0),
                        (-24.0, 0.0),
                    ],
                    0.14,
                ),
            );
            p.shade(GLOVE_S, &pillow, &ell(6.0, 13.0, 26.0, 7.0));
        });
        for f in [-1.0, 1.0] {
            p.glove(
                f * 20.0,
                -20.0,
                PI + f * 0.5,
                0.72,
                f < 0.0,
                Hand::Open,
                FUZZ,
            );
        }
    } else if act == Brutal::Beaten {
        let wave = trig::sin(t * 6.0) * 0.4;
        p.hose((22.0, -34.0), (44.0, -58.0), 32.0, 1.0, 6.0, None);
        p.at(44.0, -60.0, wave, 1.0, 1.0, |p| {
            p.sh1(
                GLOVE,
                2.0,
                blob(
                    &[
                        (-2.0, 0.0),
                        (6.0, -20.0),
                        (24.0, -26.0),
                        (28.0, -10.0),
                        (14.0, 0.0),
                    ],
                    0.14,
                ),
            );
        });
        p.glove(44.0, -60.0, 0.2, 0.72, false, Hand::Fist, FUZZ);
    }
}

/// Her head, about her chin.
fn head(p: &mut Pen, o: &Aunt, upset: bool, yawns: bool) {
    let t = p.t;
    p.at(0.0, -44.0, 0.0, 1.0, 1.0, |p| {
        feelers(p, 1.7, if upset { 20.0 } else { 0.0 }, HONEY)
    });
    // curls of fluff behind it
    for f in [-1.0, 1.0] {
        p.sh1(FUZZ, 2.4, ell(f * 27.0, -14.0, 10.0, 11.0));
    }
    let out = p.sh1(
        FUZZ,
        2.8,
        blob(
            &[
                (-28.0, -12.0),
                (-26.0, -34.0),
                (0.0, -47.0),
                (26.0, -34.0),
                (28.0, -12.0),
                (15.0, 2.0),
                (-15.0, 2.0),
            ],
            0.16,
        ),
    );
    p.shade(FUZZ_S, &out, &ell(8.0, 2.0, 26.0, 8.0));
    for f in [-1.0, 1.0] {
        p.fill(ROSE, &ell(f * 19.0, -10.0, 5.0, 3.4));
    }
    let look = (o.way * 0.7, if o.high > 40.0 { 0.8 } else { 0.3 });
    for f in [-1.0, 1.0] {
        let x = f * 11.4;
        if upset {
            crosses(p, x, -21.0, 5.6);
            continue;
        }
        if yawns {
            p.path(
                &spline(&[vec2(x - 8.0, -19.0), vec2(x, -24.0), vec2(x + 8.0, -19.0)]),
                3.2,
                INK,
            );
            continue;
        }
        let wide = o.act == Brutal::Swipe;
        p.eye_ink(
            x,
            -21.0,
            9.4,
            if wide { 12.4 } else { 11.0 },
            look,
            if wide { 1.0 } else { blink(t, 19) },
            2.2,
        );
        if !wide {
            // she is hardly awake
            let lid = clipped(
                &ell(x, -21.0, 10.6, 12.2),
                &rr(x - 14.0, -36.0, 28.0, 11.0, 0.0),
            );
            p.fill(LILAC, &lid);
            p.path(&[vec2(x - 10.0, -25.0), vec2(x + 10.0, -25.0)], 2.6, INK);
        }
        for k in [0.0, 1.0] {
            let from = vec2(x + f * (8.6 + k), -27.0 + k * 5.0);
            p.path(&[from, from + vec2(f * 6.0, -4.4 + k * 2.4)], 2.4, INK);
        }
    }
    if yawns {
        let m = p.sh1(MOUTH, 2.6, ell(0.0, -5.0, 9.6, 11.0));
        p.shade(TONGUE, &m, &ell(0.0, 3.0, 7.0, 5.0));
    } else if upset {
        p.oh(0.0, -5.0, 9.0, 4.4);
    } else if o.act == Brutal::Swipe {
        p.smile(0.0, -4.0, 7.0, -3.4);
    } else {
        p.line(&[(-5.0, -5.0), (0.0, -6.6), (5.0, -5.0)], 2.6, INK);
    }
    // the mask, up on her forehead
    let slip = if upset { 0.3 } else { 0.0 };
    p.at(slip * 14.0, -38.0, slip, 1.0, 1.0, mask);
}

/// A sleep mask, with eyes stitched on that are shut for good.
fn mask(p: &mut Pen) {
    let cloth = p.sh1(
        MASK,
        2.4,
        blob(
            &[
                (-25.0, -5.0),
                (-12.0, -9.0),
                (0.0, -7.0),
                (12.0, -9.0),
                (25.0, -5.0),
                (22.0, 6.0),
                (10.0, 9.0),
                (0.0, 4.0),
                (-10.0, 9.0),
                (-22.0, 6.0),
            ],
            0.16,
        ),
    );
    p.shade(MASK_S, &cloth, &ell(6.0, 9.0, 24.0, 5.0));
    for f in [-1.0, 1.0] {
        p.line(
            &[
                (f * 12.0 - 6.0, -1.0),
                (f * 12.0, 2.6),
                (f * 12.0 + 6.0, -1.0),
            ],
            2.0,
            GLOVE,
        );
    }
}

/// Asleep, with her wings round her for a blanket and the mask where it belongs.
fn wrapped(p: &mut Pen) {
    let t = p.t;
    let breath = trig::sin(t * 1.3) * 0.02;
    p.at(0.0, 0.0, 0.0, 1.0 - breath, 1.0 + breath, |p| {
        for f in [-1.0, 1.0] {
            slipper(p, vec2(f * 15.0, 1.0), f * 0.2);
        }
        let roll = p.sh1(
            LILAC,
            3.0,
            blob(
                &[
                    (-26.0, 0.0),
                    (-42.0, -26.0),
                    (-40.0, -58.0),
                    (-22.0, -78.0),
                    (22.0, -78.0),
                    (40.0, -58.0),
                    (42.0, -26.0),
                    (26.0, 0.0),
                ],
                0.16,
            ),
        );
        quilt(p, &roll, vec2(-52.0, -82.0), (4, 4), 26.0, 0);
        p.shade(LILAC_S, &roll, &ell_r(40.0, -30.0, 8.0, 36.0, 0.1));
        // one wing over the other
        p.path(
            &spline(&spline(&[
                vec2(6.0, -78.0),
                vec2(-6.0, -48.0),
                vec2(8.0, -18.0),
                vec2(4.0, 1.0),
            ])),
            3.0,
            INK,
        );
        button(p, vec2(-19.0, -36.0), 9.0, RED);
        for i in 0..7 {
            let x = (i as f32 - 3.0) * 9.6;
            p.sh1(FUZZ, 2.2, ell(x, -76.0 + (x * x) * 0.006, 9.4, 8.6));
        }
        p.at(0.0, -82.0, 0.08, 1.0, 1.0, |p| {
            p.at(0.0, -44.0, 0.0, 1.0, 1.0, |p| feelers(p, 1.7, 14.0, HONEY));
            for f in [-1.0, 1.0] {
                p.sh1(FUZZ, 2.4, ell(f * 27.0, -14.0, 10.0, 11.0));
            }
            let out = p.sh1(
                FUZZ,
                2.8,
                blob(
                    &[
                        (-28.0, -12.0),
                        (-26.0, -34.0),
                        (0.0, -47.0),
                        (26.0, -34.0),
                        (28.0, -12.0),
                        (15.0, 2.0),
                        (-15.0, 2.0),
                    ],
                    0.16,
                ),
            );
            p.shade(FUZZ_S, &out, &ell(8.0, 2.0, 26.0, 8.0));
            p.at(0.0, -21.0, 0.0, 1.12, 1.2, mask);
            let puff = (trig::sin(t * 1.3) * 0.5 + 0.5) * 2.4;
            p.oh(0.0, -5.0, 4.0 + puff, 2.4 + puff * 0.6);
        });
    });
    snores(p, vec2(36.0, -128.0));
}
