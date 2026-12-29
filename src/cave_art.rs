//! What is in the caves of the mines, drawn ahead and not in the game yet: ore, mushrooms,
//! stone teeth, eyes in the dark, the lamps you set up, and the way in. `cave.rs` puts them
//! in a cave.

use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// What an extractor can stand on. Each kind has a shape of its own as well as a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ore {
    /// Tall splinters of teal glass.
    Shard,
    /// Round stones, cracked, with fire in them.
    Ember,
    /// Pink stone that has curled up on itself.
    Curl,
    /// Lumps and cubes of blue iron.
    Metal,
}

impl Ore {
    pub const ALL: [Ore; 4] = [Ore::Shard, Ore::Ember, Ore::Curl, Ore::Metal];
    /// Those that do something for the farm just by being carried home.
    pub const BOONS: [Ore; 3] = [Ore::Shard, Ore::Ember, Ore::Curl];
    /// Its color, its shade and its shine.
    pub fn colors(self) -> [Color; 3] {
        match self {
            Ore::Shard => [
                Color::hex(0x5fd0d6),
                Color::hex(0x2f8fa3),
                Color::hex(0xc9f6f2),
            ],
            Ore::Ember => [
                Color::hex(0xf08a3c),
                Color::hex(0xb5482a),
                Color::hex(0xffd98a),
            ],
            Ore::Curl => [
                Color::hex(0xe98bc8),
                Color::hex(0xa8508f),
                Color::hex(0xfbd3ec),
            ],
            Ore::Metal => [
                Color::hex(0x9db4d6),
                Color::hex(0x5a709c),
                Color::hex(0xeef5ff),
            ],
        }
    }
    /// What enough of it does for the farm.
    pub fn does(self) -> &'static str {
        match self {
            Ore::Shard => "Crops stay wet longer",
            Ore::Ember => "Robots walk faster",
            Ore::Curl => "Robots work faster",
            Ore::Metal => "For the robot bench",
        }
    }
    /// And what a great deal more of it does.
    pub fn does_more(self) -> &'static str {
        match self {
            Ore::Shard => "Crops stay wet much longer",
            Ore::Ember => "Robots walk much faster",
            Ore::Curl => "Robots work much faster",
            Ore::Metal => "For the robot bench",
        }
    }
    /// What it becomes, for the news of it, and what it becomes after that.
    pub fn does_to(self, step: u32) -> &'static str {
        match (self, step) {
            (Ore::Shard, ..2) => "Glass beads",
            (Ore::Ember, ..2) => "Hot boilers",
            (Ore::Curl, ..2) => "New springs",
            (Ore::Shard, _) => "Bigger beads",
            (Ore::Ember, _) => "Hotter boilers",
            (Ore::Curl, _) => "Twin springs",
            (Ore::Metal, _) => "Metal",
        }
    }
    /// How many of it are told: "1 shard", "7 shards".
    pub fn count(self, n: u32) -> String {
        if self == Ore::Metal {
            return format!("{n} metal");
        }
        let name = self.name().to_lowercase();
        format!("{n} {name}{}", if n == 1 { "" } else { "s" })
    }
    pub fn name(self) -> &'static str {
        match self {
            Ore::Shard => "Shard",
            Ore::Ember => "Ember",
            Ore::Curl => "Curl",
            Ore::Metal => "Metal",
        }
    }
}

const STONE: Color = Color::hex(0x5d6a8c);
const STONE_S: Color = Color::hex(0x414b6b);
const STONE_L: Color = Color::hex(0x8c9abb);

/// A glint that comes round now and then, 0 to 1.
fn glint(t: f32, seed: u32) -> f32 {
    let u = (t * 0.5 + seed as f32 * 0.37).fract() * 5.0;
    if u < 1.0 { trig::sin(u * PI) } else { 0.0 }
}

fn twinkle(p: &mut Pen, x: f32, y: f32, r: f32) {
    if r > 0.8 {
        let star: Vec<Vec2> = (0..8)
            .map(|i| {
                vec2(x, y)
                    + Vec2::from_angle(i as f32 * PI / 4.0) * if i % 2 == 0 { r } else { r * 0.24 }
            })
            .collect();
        p.fill(GLOVE, &star);
    }
}

/// A place where ore comes up. An extractor would stand in the ring of stones round it.
pub fn ore(p: &mut Pen, kind: Ore, seed: u32) {
    let t = p.t;
    let [color, dark, shine] = kind.colors();
    p.fill(mix(dark, INK, 0.35), &ell(0.0, 1.0, 34.0, 12.0));
    // the ring, its back half
    let stones = |p: &mut Pen, front: bool| {
        for i in 0..9 {
            let (s, c) = trig::sin_cos(i as f32 * TAU / 9.0 + 0.2 + seed as f32);
            if (s > 0.0) == front {
                p.sh1(STONE, 1.8, ell(c * 35.0, 1.0 + s * 12.0, 6.4, 4.8));
                p.fill(STONE_L, &ell(c * 35.0 - 1.4, -0.8 + s * 12.0, 2.6, 1.4));
            }
        }
    };
    stones(p, false);
    let swell = 1.0 + bounce(t * 0.5 + seed as f32 * 0.3) * 0.025;
    p.at(0.0, 3.0, 0.0, 2.0 - swell, swell, |p| match kind {
        Ore::Shard => {
            for (x, lean, h, w) in [
                (-15.0, -0.42, 34.0, 7.0),
                (16.0, 0.46, 31.0, 6.6),
                (-5.0, -0.12, 58.0, 9.0),
                (8.0, 0.2, 45.0, 7.6),
            ] {
                p.at(x, 0.0, lean, 1.0, 1.0, |p| {
                    let out = p.sh1(
                        color,
                        2.0,
                        poly(&[
                            (-w, 2.0),
                            (-w, -h * 0.72),
                            (-w * 0.1, -h),
                            (w, -h * 0.66),
                            (w, 2.0),
                            (0.0, 5.0),
                        ]),
                    );
                    p.shade(dark, &out, &rr(w * 0.24, -h, w, h * 1.2, 0.0));
                    p.path(
                        &[vec2(-w * 0.52, -h * 0.2), vec2(-w * 0.52, -h * 0.62)],
                        2.6,
                        shine,
                    );
                });
            }
            twinkle(p, -10.0, -50.0, glint(t, seed) * 11.0);
        }
        Ore::Ember => {
            for (i, (x, y, r)) in [
                (-15.0, -9.0, 13.0),
                (15.0, -8.0, 12.0),
                (0.0, -27.0, 14.0),
                (1.0, -5.0, 11.0),
            ]
            .into_iter()
            .enumerate()
            {
                let out = p.sh1(dark, 2.0, ell(x, y, r, r * 0.92));
                p.shade(
                    mix(dark, INK, 0.3),
                    &out,
                    &ell(x + r * 0.4, y + r * 0.7, r, r * 0.6),
                );
                // the fire in the cracks breathes
                let glow = 0.5 + 0.5 * trig::sin(t * 3.0 + i as f32 * 1.4 + seed as f32);
                let k = r / 13.0;
                p.line(
                    &[
                        (x - 7.0 * k, y - 5.0 * k),
                        (x - 1.0 * k, y - 2.0 * k),
                        (x + 1.0 * k, y + 4.0 * k),
                        (x + 7.0 * k, y + 5.0 * k),
                    ],
                    3.8,
                    mix(color, shine, glow),
                );
                p.line(
                    &[(x - 1.0 * k, y - 2.0 * k), (x + 4.0 * k, y - 7.0 * k)],
                    3.0,
                    mix(color, shine, glow),
                );
            }
            for i in 0..3 {
                // sparks go up
                let u = (t * 0.5 + i as f32 / 3.0 + seed as f32 * 0.2).fract();
                let r = 2.6 * (1.0 - u);
                p.fill(
                    shine,
                    &ell(
                        trig::sin(u * 7.0 + i as f32 * 2.0) * 9.0,
                        -34.0 - u * 34.0,
                        r,
                        r,
                    ),
                );
            }
        }
        Ore::Curl => {
            for (x, r, flip) in [(-14.0, 13.0, 1.0), (15.0, 11.0, -1.0), (0.0, 17.0, 1.0)] {
                let y = -r - if x == 0.0 { 14.0 } else { 2.0 };
                p.path(&[vec2(x * 0.6, 3.0), vec2(x, y)], r * 1.1, INK);
                p.path(&[vec2(x * 0.6, 3.0), vec2(x, y)], r * 1.1 - 4.0, dark);
                p.sh1(color, 2.0, ell(x, y, r, r));
                let curl: Vec<Vec2> = (0..13)
                    .map(|i| {
                        let (s, c) = trig::sin_cos((i as f32 * 0.62 + 0.5) * flip);
                        vec2(
                            x + c * r * (0.86 - i as f32 * 0.066),
                            y + s * r * (0.86 - i as f32 * 0.066),
                        )
                    })
                    .collect();
                p.path(&curl, 2.6, dark);
                p.fill(
                    shine,
                    &ell_r(x - r * 0.46, y - r * 0.52, r * 0.26, r * 0.15, -0.7),
                );
            }
            twinkle(p, 9.0, -40.0, glint(t, seed) * 11.0);
        }
        Ore::Metal => {
            // cubes grown into each other, the way iron does it
            for (x, y, r, turn) in [
                (-17.0, -9.0, 11.0, -0.24),
                (17.0, -8.0, 10.0, 0.3),
                (1.0, -13.0, 14.0, 0.06),
                (-6.0, -34.0, 10.0, -0.42),
                (12.0, -30.0, 7.6, 0.5),
            ] {
                p.at(x, y, turn, 1.0, 1.0, |p| {
                    // its front, its top and its side
                    let k = r * 0.5;
                    let out = p.sh1(
                        color,
                        2.0,
                        poly(&[
                            (-r, -r + k * 0.4),
                            (-r + k, -r - k * 0.6),
                            (r + k * 0.6, -r - k * 0.6),
                            (r + k * 0.6, r - k * 1.1),
                            (r, r),
                            (-r, r),
                        ]),
                    );
                    p.shade(
                        dark,
                        &out,
                        &poly(&[(r, -r + k * 0.4), (r + k, -r - k), (r + k, r), (r, r + k)]),
                    );
                    p.shade(
                        shine,
                        &out,
                        &poly(&[
                            (-r - k, -r + k * 0.4),
                            (r, -r + k * 0.4),
                            (r + k, -r - k),
                            (-r, -r - k),
                        ]),
                    );
                    p.path(&[vec2(-r * 0.6, r * 0.6), vec2(-r * 0.6, 0.0)], 2.2, shine);
                });
            }
            twinkle(p, -9.0, -44.0, glint(t, seed) * 11.0);
            twinkle(p, 17.0, -18.0, glint(t + 1.1, seed) * 7.0);
        }
    });
    stones(p, true);
}

/// Mushrooms that glow, and lean together in time.
pub fn mushrooms(p: &mut Pen, seed: u32) {
    let t = p.t;
    let (cap, dark, spot) = if seed.is_multiple_of(2) {
        (
            Color::hex(0x7fe0c4),
            Color::hex(0x3d9c8e),
            Color::hex(0xeafff2),
        )
    } else {
        (
            Color::hex(0xb59cf0),
            Color::hex(0x7259b8),
            Color::hex(0xf1e8ff),
        )
    };
    p.shadow(0.0, 0.0, 26.0, 7.0);
    for (i, (x, h, r)) in [(-14.0, 24.0, 11.0), (15.0, 19.0, 9.6), (1.0, 40.0, 16.0)]
        .into_iter()
        .enumerate()
    {
        let beat = bounce(t * 0.5 + seed as f32 * 0.17 - i as f32 * 0.05);
        let top = vec2(x * 1.25 + beat * 2.6, -h);
        let stalk = [(x * 0.7, 1.0), (x * 0.8 - 2.0, -h * 0.5), (top.x, top.y)];
        p.line(&stalk, 9.0, INK);
        p.line(&stalk, 5.4, CREAM);
        p.at(
            top.x,
            top.y,
            beat * 0.09,
            1.0 + beat * 0.05,
            1.0 - beat * 0.05,
            |p| {
                p.sh1(dark, 1.8, ell(0.0, 1.0, r * 0.86, r * 0.28));
                let out = p.sh1(
                    cap,
                    2.0,
                    blob(
                        &[
                            (-r, 0.6),
                            (-r * 0.86, -r * 0.62),
                            (0.0, -r * 1.06),
                            (r * 0.86, -r * 0.62),
                            (r, 0.6),
                            (0.0, 2.4),
                        ],
                        0.18,
                    ),
                );
                p.shade(
                    dark,
                    &out,
                    &ell_r(r * 0.84, -r * 0.2, r * 0.3, r * 0.9, 0.2),
                );
                for (sx, sy, sr) in [(-0.4, -0.58, 0.2), (0.24, -0.76, 0.16), (0.1, -0.3, 0.14)] {
                    p.fill(spot, &ell(r * sx, r * sy, r * sr * 1.2, r * sr));
                }
                if i == 2 {
                    // the tall one is awake, just
                    let open = blink(t, seed + 3) * 0.62;
                    p.eye_ink(
                        -4.0,
                        8.0,
                        3.2,
                        4.4,
                        (trig::sin(t * 0.7 + seed as f32), 0.2),
                        open,
                        1.3,
                    );
                    p.eye_ink(
                        4.0,
                        8.0,
                        3.2,
                        4.4,
                        (trig::sin(t * 0.7 + seed as f32), 0.2),
                        open,
                        1.3,
                    );
                }
            },
        );
    }
    // spores
    for i in 0..3 {
        let u = (t * 0.22 + i as f32 / 3.0 + seed as f32 * 0.13).fract();
        let r = 2.3 * trig::sin(u * PI);
        p.fill(
            cap,
            &ell(
                (i as f32 - 1.0) * 16.0 + trig::sin(u * 8.0 + i as f32) * 6.0,
                -30.0 - u * 44.0,
                r,
                r,
            ),
        );
    }
}

/// A stone tooth out of the floor, with rings round it.
pub fn stalagmite(p: &mut Pen, seed: u32, h: f32) {
    let w = 11.0 + h * 0.13;
    let bow = if seed.is_multiple_of(2) { 3.0 } else { -3.0 };
    p.shadow(3.0, 0.0, w * 1.5, 6.0);
    let out = p.sh1(
        STONE,
        2.2,
        blob(
            &[
                (-w, 1.0),
                (-w * 0.62, -h * 0.36),
                (bow - 4.0, -h * 0.94),
                (bow + 3.0, -h),
                (w * 0.6, -h * 0.34),
                (w, 1.0),
                (0.0, 5.0),
            ],
            0.14,
        ),
    );
    p.shade(
        STONE_S,
        &out,
        &ell_r(w * 0.8, -h * 0.3, w * 0.62, h * 0.7, -0.1),
    );
    for u in [0.24, 0.48, 0.7] {
        let x = w * (1.0 - u) * 0.62;
        p.line(
            &[
                (-x + bow * u, -h * u),
                (bow * u, -h * u + 2.6),
                (x + bow * u, -h * u),
            ],
            1.7,
            INK,
        );
    }
    p.line(
        &[(-w * 0.56, -h * 0.14), (-w * 0.36, -h * 0.4)],
        2.6,
        STONE_L,
    );
    // a small one at its foot
    p.sh1(
        STONE,
        1.9,
        blob(
            &[
                (w * 0.5, 3.0),
                (w * 0.95, -h * 0.26),
                (w * 1.5, 3.0),
                (w, 5.0),
            ],
            0.12,
        ),
    );
}

/// A stone tooth that hangs, its root at the origin, and drips. `fall` is how far below it
/// the floor is.
pub fn stalactite(p: &mut Pen, seed: u32, h: f32, fall: f32) {
    let t = p.t;
    let w = 8.0 + h * 0.16;
    let u = (t * 0.42 + seed as f32 * 0.29).fract();
    // the drop swells at the tip, lets go, falls and rings
    if u > 0.45 {
        let v = (u - 0.45) / 0.22;
        if v < 1.0 {
            let y = h + (fall - h) * v * v;
            p.sh1(WATER, 1.2, ell(0.0, y, 2.4, 3.4 + v * 3.0));
        } else {
            let r = (u - 0.67) / 0.33;
            let ring = ell(0.0, fall, 5.0 + r * 15.0, 2.0 + r * 5.6);
            let mut line = ring.clone();
            line.push(ring[0]);
            p.path(&line, 2.4 * (1.0 - r), WATER);
        }
    }
    let out = p.sh1(
        STONE,
        2.2,
        blob(
            &[
                (-w, -4.0),
                (0.0, -7.0),
                (w, -4.0),
                (w * 0.52, h * 0.5),
                (1.0, h),
                (-w * 0.5, h * 0.46),
            ],
            0.13,
        ),
    );
    p.shade(
        STONE_S,
        &out,
        &ell_r(w * 0.7, h * 0.3, w * 0.5, h * 0.7, 0.12),
    );
    for q in [0.3, 0.58] {
        let x = w * (1.0 - q) * 0.72;
        p.line(&[(-x, h * q), (0.0, h * q + 2.4), (x, h * q)], 1.6, INK);
    }
    if u <= 0.45 {
        let r = 2.8 * ease(u / 0.4);
        if r > 0.6 {
            p.sh1(WATER, 1.1, ell(0.0, h + r * 0.6, r, r * 1.2));
        }
    }
}

/// A hole in the wall with somebody in it. `look` is the way to whoever they watch; they are
/// shy, and shut their eyes when that is `near`.
pub fn peepers(p: &mut Pen, seed: u32, look: (f32, f32), near: bool) {
    let t = p.t + seed as f32 * 1.7;
    p.fill(
        Color::hex(0x0d1018),
        &blob(
            &[
                (-19.0, 3.0),
                (-15.0, -10.0),
                (0.0, -15.0),
                (15.0, -10.0),
                (19.0, 3.0),
                (10.0, 12.0),
                (-10.0, 12.0),
            ],
            0.18,
        ),
    );
    // up for a while, then a while away
    let u = (t * 0.19).fract();
    let up = ease(u * 14.0) * (1.0 - ease((u - 0.72) * 14.0));
    if up < 0.05 || near {
        return;
    }
    let y = 11.0 - up * 12.0;
    let open = if blink(t, seed) > 0.0 { up } else { 0.0 };
    let (r, apart) = [(5.4, 6.4), (4.2, 5.4), (6.2, 7.4)][(seed % 3) as usize];
    if open < 0.3 {
        p.line(
            &[(-apart - 3.4, y), (-apart, y + 1.4), (-apart + 3.4, y)],
            2.0,
            GOLD_L,
        );
        p.line(
            &[(apart - 3.4, y), (apart, y + 1.4), (apart + 3.4, y)],
            2.0,
            GOLD_L,
        );
        return;
    }
    let color = [GOLD_L, Color::hex(0xb8f0d8), Color::hex(0xf6c7b6)][(seed % 3) as usize];
    for x in [-apart, apart] {
        // seed 1 has three of them
        let white = ell(x, y, r, r * 1.16 * open);
        p.fill(color, &white);
        p.shade(
            INK,
            &white,
            &ell(
                x + look.0 * r * 0.42,
                y + look.1 * r * 0.42,
                r * 0.46,
                r * 0.6,
            ),
        );
    }
    if seed % 3 == 1 {
        let white = ell(0.0, y - 7.4, r * 0.8, r * 0.92 * open);
        p.fill(color, &white);
        p.shade(
            INK,
            &white,
            &ell(look.0 * 1.6, y - 7.4 + look.1 * 1.6, r * 0.38, r * 0.48),
        );
    }
}

/// Somebody small on a thread from the roof, who goes up and down it.
pub fn spider(p: &mut Pen, seed: u32) {
    let t = p.t + seed as f32;
    let u = (t * 0.11).fract();
    let down = ease(u * 5.0) * (1.0 - ease((u - 0.75) * 5.0));
    let y = 12.0 + down * 44.0 + bounce(t * 0.8) * 2.4 * down;
    let x = trig::sin(t * 1.1) * 3.0 * down;
    p.path(&[vec2(0.0, -4.0), vec2(x, y)], 1.6, CREAM);
    let climbs = u < 0.2 || u > 0.75 && u < 0.95;
    p.at(x, y + 8.0, trig::sin(t * 1.1) * 0.12, 1.0, 1.0, |p| {
        for f in [-1.0, 1.0] {
            for i in 0..3 {
                let k = i as f32 - 1.0;
                let step = if climbs {
                    trig::sin(t * 16.0 + k * 2.0 + f) * 2.4
                } else {
                    trig::sin(t * 2.4 + k) * 0.8
                };
                let foot = vec2(f * (16.0 - k.abs() * 2.0), 5.0 + k * 7.0 + step);
                p.path(
                    &[
                        vec2(f * 5.0, k * 3.0),
                        vec2(f * 13.0, k * 6.0 - 5.0 + step),
                        foot,
                    ],
                    2.8,
                    INK,
                );
                p.sh1(GLOVE, 1.2, ell(foot.x, foot.y, 2.6, 2.0));
            }
        }
        let body = p.sh1(Color::hex(0x8f6bb8), 1.8, ell(0.0, 0.0, 9.6, 9.0));
        p.shade(Color::hex(0x6a4b92), &body, &ell(5.0, 5.0, 8.0, 6.0));
        let open = blink(t, seed);
        p.eye_ink(-3.4, -1.0, 3.2, 4.0, (0.0, 0.4), open, 1.2);
        p.eye_ink(3.4, -1.0, 3.2, 4.0, (0.0, 0.4), open, 1.2);
        p.smile(0.0, 4.4, 2.6, 1.4);
    });
}

/// A lamp you set up: `on` from 0, folded up and dark, to 1, and past it as it pops open.
pub fn lamp(p: &mut Pen, on: f32, seed: u32) {
    p.shadow(0.0, 0.0, 19.0, 5.6);
    lamp_alone(p, on, seed, 0.0);
}

/// The same with no shadow under it, and bent down as far as `bow`, 0 to 1.
pub fn lamp_alone(p: &mut Pen, on: f32, seed: u32, bow: f32) {
    let sway = trig::sin(p.t * 1.5 + seed as f32) * 0.05;
    for (w, color) in [(5.4, INK), (2.0, STEEL)] {
        for x in [-13.0, 13.0, 0.0] {
            let foot = vec2(x, if x == 0.0 { 3.0 } else { -1.0 });
            p.path(&[vec2(0.0, -20.0), foot], w, color);
        }
    }
    let h = 40.0 + 36.0 * on.max(0.2);
    let hook = vec2(15.0 + bow * 5.0, (-h + 4.0) * (1.0 - bow) - 31.0 * bow);
    p.hose((0.0, -18.0), (hook.x, hook.y), 74.0, -0.8, 6.4, None);
    let turn = sway - (1.0 - on.min(1.0)) * 0.5;
    p.at(hook.x, hook.y, turn, 1.0, 1.0, |p| bulb(p, on > 0.5, seed));
}

/// The lamp itself, hung from the origin: a bulb with a face, under its hood.
pub fn bulb(p: &mut Pen, lit: bool, seed: u32) {
    let t = p.t;
    let glass = if lit { Color::hex(0xfff0b8) } else { STEEL_S };
    if lit {
        for i in 0..7 {
            let way = Vec2::from_angle(PI * (0.08 + 0.14 * i as f32));
            let from = vec2(0.0, 17.0) + way * (17.0 + bounce(t + i as f32 * 0.1) * 1.2);
            p.path(&[from, from + way * 6.0], 2.6, GOLD_L);
        }
    }
    p.sh1(glass, 2.0, ell(0.0, 16.0, 11.0, 12.0));
    let open = if lit { blink(t, seed + 9) } else { 0.0 };
    p.eye_ink(-4.0, 16.0, 2.9, 4.0, (0.0, 0.3), open, 1.2);
    p.eye_ink(4.0, 16.0, 2.9, 4.0, (0.0, 0.3), open, 1.2);
    if lit {
        p.smile(0.0, 21.6, 3.4, 2.0);
    }
    let hood = p.sh1(
        RED,
        2.2,
        blob(
            &[
                (-17.0, 9.0),
                (-11.0, -1.0),
                (0.0, -6.0),
                (11.0, -1.0),
                (17.0, 9.0),
                (0.0, 11.0),
            ],
            0.15,
        ),
    );
    p.shade(RED_S, &hood, &ell(8.0, 9.0, 14.0, 4.4));
    p.sh1(GOLD, 1.8, ell(0.0, -6.0, 4.0, 3.4));
}

/// How a way into a cave looks from the planet.
#[derive(Clone, Copy, Debug)]
pub struct WayIn {
    /// It is cleared: a lamp hangs in it, and it smiles in its sleep.
    pub cleared: bool,
    /// Where the eyes inside look.
    pub look: (f32, f32),
    /// 1 to 0 as it breathes in whoever goes in.
    pub gulp: f32,
    /// Which side its sign stands on, -1 or 1.
    pub sign: f32,
}

/// How large the way in stands on the planet, so that the farmer fits its mouth.
pub const WAY_IN: f32 = 1.75;

/// A mound with a mouth: the way into a cave. It is asleep, and it snores.
pub fn way_in(p: &mut Pen, o: &WayIn) {
    let t = p.t;
    let breath = trig::sin(t * 1.5);
    let gape = 1.0 + breath * 0.05 + trig::sin(o.gulp * PI) * 0.22;
    p.shadow(6.0, 0.0, 104.0, 15.0);
    let q = 1.0 + breath * 0.016;
    p.at(0.0, 0.0, 0.0, 2.0 - q, q, |p| {
        let mound = p.sh1(
            ROCK,
            3.0,
            blob(
                &[
                    (-100.0, 2.0),
                    (-96.0, -48.0),
                    (-74.0, -92.0),
                    (-34.0, -112.0),
                    (-6.0, -106.0),
                    (30.0, -124.0),
                    (68.0, -100.0),
                    (92.0, -56.0),
                    (99.0, 0.0),
                    (52.0, 9.0),
                    (-48.0, 9.0),
                ],
                0.16,
            ),
        );
        p.shade(ROCK_S, &mound, &ell_r(82.0, -34.0, 34.0, 92.0, -0.2));
        p.shade(
            Color::hex(0xa9c1cc),
            &mound,
            &ell_r(-58.0, -92.0, 20.0, 8.0, -0.6),
        );
        for (x, y, r, d) in [(-74.0, -40.0, 14.0, 1.0f32), (72.0, -66.0, 13.0, -1.0)] {
            let curl: Vec<Vec2> = (0..12)
                .map(|i| {
                    let (s, c) = trig::sin_cos(2.4 + i as f32 * 0.55 * d);
                    let q = r * (1.0 - i as f32 / 14.0);
                    vec2(x + c * q, y + s * q)
                })
                .collect();
            p.path(&curl, 2.8, INK);
        }
        // the mouth, with stone teeth and the dark behind them
        let (w, h) = (42.0 * gape, 66.0 * gape);
        let mouth = p.sh1(
            Color::hex(0x141826),
            3.0,
            blob(
                &[
                    (-w, 5.0),
                    (-w * 1.02, -h * 0.5),
                    (-w * 0.5, -h * 0.96),
                    (0.0, -h * 1.02),
                    (w * 0.5, -h * 0.96),
                    (w * 1.02, -h * 0.5),
                    (w, 5.0),
                    (0.0, 9.0),
                ],
                0.16,
            ),
        );
        p.shade(Color::hex(0x2b3350), &mouth, &ell(0.0, 8.0, w * 0.9, 13.0));
        if o.cleared {
            p.shade(Color::hex(0x7a6547), &mouth, &ell(0.0, 4.0, w * 0.9, 30.0));
            p.shade(Color::hex(0xd9bd86), &mouth, &ell(0.0, 8.0, w * 0.7, 15.0));
            p.path(&[vec2(0.0, -h), vec2(0.0, -h + 13.0)], 2.6, STEEL);
            p.sh1(Color::hex(0xfff0b8), 1.8, ell(0.0, -h + 20.0, 6.6, 7.4));
            p.sh1(
                RED,
                1.8,
                blob(
                    &[
                        (-10.0, -h + 17.0),
                        (0.0, -h + 8.0),
                        (10.0, -h + 17.0),
                        (0.0, -h + 18.0),
                    ],
                    0.14,
                ),
            );
        } else {
            let open = blink(t, 2);
            for (x, y, r) in [
                (-15.0, -31.0, 5.4),
                (-2.0, -31.0, 5.4),
                (17.0, -19.0, 3.8),
                (26.0, -19.0, 3.8),
            ] {
                let white = ell(x, y, r, r * 1.2 * open.max(0.14));
                p.fill(GOLD_L, &white);
                p.shade(
                    INK,
                    &white,
                    &ell(
                        x + o.look.0 * r * 0.4,
                        y + o.look.1 * r * 0.4,
                        r * 0.46,
                        r * 0.62,
                    ),
                );
            }
        }
        for (x, l) in [(-27.0, 13.0), (-12.0, 19.0), (5.0, 14.0), (22.0, 18.0)] {
            let y = -h * (1.0 - (x / w) * (x / w) * 0.24);
            p.sh1(
                CREAM,
                2.0,
                poly(&[(x - 7.0, y - 1.0), (x + 7.0, y - 1.0), (x + 1.0, y + l)]),
            );
        }
        for (x, l) in [(-31.0, 10.0), (30.0, 12.0)] {
            p.sh1(
                CREAM,
                2.0,
                poly(&[(x - 7.0, 6.0), (x + 7.0, 6.0), (x, 6.0 - l)]),
            );
        }
        // it sleeps, one brow up
        for f in [-1.0, 1.0] {
            let x = 3.0 + f * 27.0;
            let y = -86.0;
            p.line(&[(x - 13.0, y), (x, y + 6.0), (x + 13.0, y)], 4.0, INK);
            p.line(
                &[
                    (x - 11.0, y - 12.0 - f * 2.0),
                    (x, y - 16.0 - f * 4.0),
                    (x + 12.0, y - 13.0 - f * 2.0),
                ],
                4.4,
                INK,
            );
        }
        // three claws have been along here
        if !o.cleared {
            for i in 0..3 {
                let x = 58.0 + i as f32 * 9.0;
                p.line(
                    &[
                        (x, -45.0 + i as f32 * 2.0),
                        (x - 4.0, -30.0),
                        (x - 11.0, -14.0 + i as f32 * 2.0),
                    ],
                    4.4,
                    INK,
                );
            }
        }
    });
    // a sign nobody can say they missed
    p.at(o.sign * 116.0, 6.0, o.sign * 0.09, 0.62, 0.62, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -40.0)], 9.0, INK);
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -40.0)], 5.0, WOOD_S);
        p.sh1(
            WOOD,
            2.2,
            blob(
                &[
                    (-25.0, -62.0),
                    (24.0, -65.0),
                    (29.0, -50.0),
                    (24.0, -35.0),
                    (-25.0, -33.0),
                ],
                0.06,
            ),
        );
        if o.cleared {
            p.sh1(LEAF, 1.8, ell(0.0, -49.0, 9.0, 9.0));
            p.path(
                &[vec2(-4.0, -49.0), vec2(-1.0, -45.6), vec2(4.6, -52.6)],
                2.8,
                GLOVE,
            );
        } else {
            for i in 0..4 {
                let a = (i as f32 - 1.5) * 0.42;
                p.at(0.0, -43.0, a, 1.0, 1.0, |p| {
                    p.fill(INK, &blob(&[(-2.4, -6.0), (0.0, -16.0), (2.4, -6.0)], 0.1))
                });
            }
            p.fill(INK, &ell(0.0, -43.0, 6.4, 5.0));
        }
    });
    // snores
    for i in 0..2 {
        let u = (t * 0.24 + i as f32 * 0.5).fract();
        let r = (3.0 + ease(u * 2.0) * 7.0) * (1.0 - ease(u * 2.0 - 1.0));
        if r > 1.0 {
            p.sh1(
                CREAM,
                1.7,
                ell(66.0 + u * 34.0, -104.0 - u * 40.0, r, r * 0.9),
            );
        }
    }
}
