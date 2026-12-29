//! The crops, two to a planet and five stages each. Drawn here are the first planet's, after two
//! old pixel crops of the owner's own: a ringed gold melon, and a berry that droops from a curled
//! stem. `later_art` draws the second's. A ripe one wakes up, so its eyes say
//! "pick me".

use crate::lab::Quirks;
use crate::lab_art::{self, Face as Mug};
use crate::later_art::{self, Later, PINK, SKY};
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// The last stage: ripe.
pub const RIPE: u8 = 4;

/// How many crops there are, all planets together.
pub const CROPS: usize = 10;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Crop {
    Melon,
    Berry,
    /// It grows back after a picking, a few times, and drinks as any crop does.
    Vine,
    /// It never needs water, and is slow.
    Root,
    /// Two hang on each, and it drinks for two.
    Stalk,
    /// It glows, and grows by its own light after dark.
    Cloud,
    /// It keeps water in itself: a watering lasts it more than twice as long.
    Bulb,
    /// It dries fast, and creeps fast too: a ripe one soon seeds the tile beside it.
    Tip,
    /// It grows as long as a lamp is on it, and nearly twice as fast under two.
    Blue,
    /// It soaks up light, and goes on growing by it for a while.
    Leek,
}

impl Crop {
    /// What grows on each planet.
    pub const PAIRS: [[Crop; 2]; crate::WILD] = [
        [Crop::Melon, Crop::Berry],
        [Crop::Vine, Crop::Root],
        [Crop::Stalk, Crop::Cloud],
        [Crop::Bulb, Crop::Tip],
        [Crop::Blue, Crop::Leek],
    ];
    pub const ALL: [Crop; CROPS] = [
        Crop::Melon,
        Crop::Berry,
        Crop::Vine,
        Crop::Root,
        Crop::Stalk,
        Crop::Cloud,
        Crop::Bulb,
        Crop::Tip,
        Crop::Blue,
        Crop::Leek,
    ];
    /// What grows on a planet: its two, or on the farmer's own every one there is.
    pub fn of(planet: u32) -> &'static [Crop] {
        Crop::PAIRS
            .get(planet as usize)
            .map_or(&Crop::ALL, |pair| pair)
    }
    /// The two a planet is known for. The farmer's own has none, so it is given the first two.
    pub fn pair(planet: u32) -> [Crop; 2] {
        Crop::PAIRS
            .get(planet as usize)
            .copied()
            .unwrap_or(Crop::PAIRS[0])
    }
    /// Whether it grows on a planet.
    pub fn grows_on(self, planet: u32) -> bool {
        Crop::of(planet).contains(&self)
    }
    /// Its place in its planet's pair.
    pub fn index(self) -> usize {
        self as usize % 2
    }
    pub fn planet(self) -> usize {
        self as usize / 2
    }
    pub fn drinks(self) -> bool {
        self != Crop::Root
    }
    pub fn regrows(self) -> bool {
        self == Crop::Vine
    }
    pub fn plural(self) -> &'static str {
        match self {
            Crop::Melon => "gold melons",
            Crop::Berry => "droopberries",
            Crop::Vine => "bellvines",
            Crop::Root => "pinkroots",
            Crop::Stalk => "limestalks",
            Crop::Cloud => "cloudberries",
            Crop::Bulb => "tealbulbs",
            Crop::Tip => "rusttips",
            Crop::Blue => "bluetips",
            Crop::Leek => "moonleeks",
        }
    }
    /// Grown from seed off the biology table.
    pub fn quirky(self) -> &'static str {
        match self {
            Crop::Melon => "quirky gold melons",
            Crop::Berry => "quirky droopberries",
            Crop::Vine => "quirky bellvines",
            Crop::Root => "quirky pinkroots",
            Crop::Stalk => "quirky limestalks",
            Crop::Cloud => "quirky cloudberries",
            Crop::Bulb => "quirky tealbulbs",
            Crop::Tip => "quirky rusttips",
            Crop::Blue => "quirky bluetips",
            Crop::Leek => "quirky moonleeks",
        }
    }
    /// A single one.
    pub fn one(self) -> &'static str {
        match self {
            Crop::Melon => "gold melon",
            Crop::Berry => "droopberry",
            Crop::Vine => "bellvine",
            Crop::Root => "pinkroot",
            Crop::Stalk => "limestalk",
            Crop::Cloud => "cloudberry",
            Crop::Bulb => "tealbulb",
            Crop::Tip => "rusttip",
            Crop::Blue => "bluetip",
            Crop::Leek => "moonleek",
        }
    }
    pub fn other(self) -> Crop {
        Crop::PAIRS[self.planet()][1 - self.index()]
    }
    /// Its color where a crop is only a dot or a bar.
    pub fn color(self) -> Color {
        match self {
            Crop::Melon => GOLD,
            Crop::Berry => BERRY,
            Crop::Vine => SKY,
            Crop::Root => PINK,
            Crop::Stalk => later_art::LIME,
            Crop::Cloud => PINK,
            Crop::Bulb => TEAL,
            Crop::Tip => later_art::RUSTY,
            Crop::Blue => BLUE,
            Crop::Leek => later_art::PALE,
        }
    }
}

pub const RUST: Color = Color::hex(0xd97a3a);
const STEM: Color = Color::hex(0x5b9fb5);
const STEM_S: Color = Color::hex(0x3a7489);
pub const BERRY: Color = Color::hex(0xa35cc0);
const BERRY_S: Color = Color::hex(0x7c3f99);
const BERRY_L: Color = Color::hex(0xd59be6);

/// A leaf from the ground, leaning.
pub fn leaf(p: &mut Pen, x: f32, lean: f32, h: f32, w: f32, color: Color, vein: bool) {
    p.at(x, 0.0, lean, 1.0, 1.0, |p| {
        p.sh1(
            color,
            1.7,
            blob(&[(0.0, 2.0), (-w, -h * 0.5), (0.0, -h), (w, -h * 0.5)], 0.2),
        );
        if vein {
            p.path(&[vec2(0.0, -h * 0.15), vec2(0.0, -h * 0.62)], 1.3, INK);
        }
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
    // its rings, narrow enough to lie inside it
    for x in [-0.6, 0.0, 0.6] {
        let long = if x == 0.0 { 0.8 } else { 0.66 };
        p.fill(dark, &ell_r(x * r, y, r * 0.14, r * long, x * 0.36));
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

/// A growing crop, as it is this moment.
pub struct Plant {
    pub kind: Crop,
    pub stage: u8,
    /// How far through this stage it is, 0 to 1.
    pub into: f32,
    /// Seconds in this stage; for a ripe one, since it last dropped a seed.
    pub since: f32,
    /// It has had no water for a while.
    pub dry: bool,
    /// It has no light, and its eyes are shut.
    pub asleep: bool,
    pub seed: u32,
    /// Where its eyes go.
    pub look: (f32, f32),
    pub quirks: Quirks,
    /// Seconds since it last sang a note, and how much there is in a thrifty one's glass.
    pub sang: f32,
    pub full: f32,
}

impl Plant {
    pub fn ripe(kind: Crop, seed: u32) -> Plant {
        Plant {
            kind,
            stage: RIPE,
            into: 0.0,
            since: 5.0,
            dry: false,
            asleep: false,
            seed,
            look: (0.0, 0.0),
            quirks: Quirks::NONE,
            sang: crate::looks::LONG,
            full: 1.0,
        }
    }
}

/// A crop standing on the ground at the origin.
pub fn crop(p: &mut Pen, o: &Plant) {
    if o.quirks.is_none() || o.stage == 0 {
        return any(p, o);
    }
    lab_art::under(p, o);
    let k = lab_art::grown_by(o);
    p.at(0.0, 0.0, 0.0, k, k, |p| any(p, o));
    lab_art::beside(p, o);
}

fn any(p: &mut Pen, o: &Plant) {
    match o.kind {
        Crop::Melon => growing(p, o, SEED, |p, b| grown(p, o, b)),
        Crop::Berry => growing(p, o, BERRY_L, |p, b| grown(p, o, b)),
        Crop::Vine => later_art::crop(p, Later::Bellvine, o),
        Crop::Root => later_art::crop(p, Later::Pinkroot, o),
        Crop::Stalk => later_art::crop(p, Later::Limestalk, o),
        Crop::Bulb => later_art::crop(p, Later::Tealbulb, o),
        Crop::Tip => later_art::crop(p, Later::Rusttip, o),
        Crop::Blue => later_art::crop(p, Later::Bluetip, o),
        Crop::Leek => later_art::crop(p, Later::Moonleek, o),
        Crop::Cloud => {
            if o.stage >= 3 {
                let r = if o.stage >= RIPE { 30.0 } else { 20.0 };
                lab_art::glow(p, 0.0, -18.0, r + trig::sin(p.t * 1.7 + o.seed as f32));
            }
            later_art::crop(p, Later::Cloudberry, o)
        }
    }
}

/// What every crop does, whatever it looks like: its seeds drop in, and it swells and leaps
/// from stage to stage. `draw` is given the beat it bobs to.
pub fn growing(p: &mut Pen, o: &Plant, seeds: Color, draw: impl FnOnce(&mut Pen, f32)) {
    let t = p.t;
    let (ripe, seed) = (o.stage >= RIPE, o.seed);
    let b = if ripe {
        bounce(t + seed as f32 * 0.013)
    } else {
        trig::sin(t * 2.0 + seed as f32) * 0.4
    };
    if o.stage == 0 {
        for (i, (x, y, r)) in [(-7.0, 0.0, 0.5), (6.0, 2.0, -0.6), (0.0, -6.0, 0.1)]
            .into_iter()
            .enumerate()
        {
            // they drop in one after another, and bounce once
            let u = (o.since - i as f32 * 0.05) / 0.3;
            let [up] = keys(
                u,
                &[(0.0, [24.0]), (0.45, [0.0]), (0.7, [5.0]), (1.0, [0.0])],
            );
            p.sh1(
                seeds,
                1.2,
                ell_r(x * (1.0 - up * 0.02), y - up, 2.8, 2.1, r + up * 0.2),
            );
        }
        return;
    }
    // it leaps from one stage into the next, and swells through each
    let [y, tall] = if ripe {
        keys(
            o.since,
            &[
                (0.0, [0.0, 0.72]),
                (0.14, [-13.0, 1.3]),
                (0.3, [0.0, 0.8]),
                (0.42, [-4.0, 1.1]),
                (0.55, [0.0, 0.94]),
                (0.7, [0.0, 1.0]),
            ],
        )
    } else {
        let quiver = if o.into > 0.95 {
            trig::sin(t * 60.0) * 0.05
        } else {
            0.0
        };
        let [tall] = keys(
            o.since,
            &[
                (0.0, [0.62]),
                (0.12, [1.34]),
                (0.26, [0.84]),
                (0.4, [1.08]),
                (0.55, [1.0]),
            ],
        );
        [0.0, tall * (0.92 + o.into * 0.14) + quiver]
    };
    let tall = if o.dry { tall * 0.86 } else { tall };
    let wide = 1.0 + (1.0 - tall) * 0.7 + o.into * if ripe { 0.0 } else { 0.05 };
    p.at(
        0.0,
        y,
        if o.dry { 0.15 + b * 0.05 } else { 0.0 },
        wide,
        tall,
        |p| draw(p, b),
    );
    if ripe && (0.05..0.5).contains(&o.since) {
        // a burst of short lines: it is ready
        let u = (o.since - 0.05) / 0.45;
        for i in 0..5 {
            let way = Vec2::from_angle(-PI * (0.1 + 0.2 * i as f32));
            let from = vec2(0.0, -20.0) + way * (26.0 + 12.0 * u);
            p.path(
                &[from, from + way * (9.0 * (1.0 - u))],
                4.6 * (1.0 - u),
                INK,
            );
            p.path(
                &[from, from + way * (9.0 * (1.0 - u))],
                2.0 * (1.0 - u),
                GOLD_L,
            );
        }
    }
}

fn grown(p: &mut Pen, o: &Plant, b: f32) {
    let (stage, ripe) = (o.stage, o.stage >= RIPE);
    // the eyes come open with the leap
    let open = if ripe && o.since < 0.12 {
        0.0
    } else if ripe && o.since < 0.6 {
        1.15
    } else {
        blink(p.t, o.seed)
    };
    match o.kind {
        // round rusty leaves low on the ground, then the melon among them
        Crop::Melon => match stage {
            1 => {
                for x in [-1.0, 1.0] {
                    leaf(p, x, x * 0.95 + b * 0.04, 13.0, 5.0, RUST, false);
                }
            }
            2 => {
                for (x, lean) in [(-7.0, -1.1), (7.0, 1.1), (-3.0, -0.4), (3.0, 0.45)] {
                    leaf(p, x, lean + b * 0.04, 19.0, 6.0, RUST, x.abs() < 5.0);
                }
            }
            _ => {
                let r = if ripe { 17.5 } else { 11.0 };
                for x in [-1.0, 1.0] {
                    // the leaves flap against the beat
                    leaf(
                        p,
                        x * r * 0.55,
                        x * (0.95 - b * if ripe { 0.14 } else { 0.05 }),
                        18.0,
                        6.0,
                        RUST,
                        false,
                    );
                }
                let q = if ripe { b * 0.06 } else { 0.0 };
                p.at(0.0, 5.0, 0.0, 1.0 - q, 1.0 + q, |p| {
                    // the tendril curls up from its top
                    let y = -r * 1.62;
                    let bob = if ripe {
                        trig::sin(p.t * TAU * 1.6 - 1.1) * 1.6
                    } else {
                        0.0
                    };
                    let curl = [
                        (0.0, y),
                        (2.0, y - 7.0),
                        (8.0 + bob, y - 9.0 - bob),
                        (9.0 + bob, y - 3.5),
                        (5.0 + bob, y - 3.6),
                    ];
                    p.line(&curl, 5.2, INK);
                    p.line(&curl, 2.0, RUST);
                    melon(p, r, !ripe);
                    if ripe {
                        p.eye_ink(-4.4, -15.5, 3.9, 5.4, o.look, open, 1.4);
                        p.eye_ink(4.4, -15.5, 3.9, 5.4, o.look, open, 1.4);
                    }
                    lab_art::face(p, o, &Mug::at(0.0, -r * 0.82, r));
                });
            }
        },
        // one curled hose of a stem, and at its end the berry
        _ => {
            let h = [0.0, 15.0, 30.0, 40.0, 44.0][stage.min(4) as usize];
            if stage >= 2 {
                for (x, lean) in [(-3.0, -1.15), (4.0, 1.15)] {
                    leaf(p, x, lean, 11.0 + h * 0.12, 4.6, STEM_S, false);
                }
            }
            let sway = b * if ripe { 1.8 } else { 0.8 };
            if stage <= 2 {
                // a fiddlehead, which unwinds as it grows
                let k = h / 30.0 * (1.0 - o.into * 0.12);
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
            // the berry nods on the stem, a little after it
            let nod = if ripe {
                trig::sin(p.t * TAU * 1.6 - 0.9 + o.seed as f32 * 0.13)
            } else {
                b
            };
            let end = (
                -9.0 + sway * 1.8,
                -h + 11.0 + nod * if ripe { 2.2 } else { 0.5 },
            );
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
            p.at(end.0, end.1, nod * 0.11, 1.0, 1.0, |p| {
                berry(p, if ripe { 1.12 } else { 0.62 + o.into * 0.1 }, ripe);
                if ripe {
                    p.eye_ink(-3.6, 15.0, 3.5, 4.9, o.look, open, 1.3);
                    p.eye_ink(3.8, 15.0, 3.5, 4.9, o.look, open, 1.3);
                }
                lab_art::face(p, o, &Mug::at(0.0, 13.0, if ripe { 12.6 } else { 7.4 }));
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
        Crop::Vine => later_art::picked_bell(p),
        Crop::Root => later_art::picked_root(p),
        Crop::Stalk => later_art::picked(p, Later::Limestalk),
        Crop::Cloud => later_art::picked(p, Later::Cloudberry),
        Crop::Bulb => later_art::picked(p, Later::Tealbulb),
        Crop::Tip => later_art::picked(p, Later::Rusttip),
        Crop::Blue => later_art::picked(p, Later::Bluetip),
        Crop::Leek => later_art::picked(p, Later::Moonleek),
    }
}
