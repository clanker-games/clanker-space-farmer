//! What stands in town: two shops, the post office, two houses, and the small things of a
//! street. Each is drawn about the middle of its foot, facing you.

use crate::crop_art::{BERRY, Crop, picked};
use crate::letters::{self, Face};
use crate::mark_art;
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum House {
    Pies,
    Tools,
    Post,
    Boiler,
    Melon,
    /// A stop of the mail on the next planet, with a hatch to buy from Burr's book.
    Stop,
    /// The farmer's own, one on each planet.
    Home,
}

impl House {
    pub const ALL: [House; 7] = [
        House::Pies,
        House::Tools,
        House::Post,
        House::Boiler,
        House::Melon,
        House::Stop,
        House::Home,
    ];
    /// Half as wide as its foot, and as deep: what nobody walks through.
    pub fn foot(self) -> Vec2 {
        match self {
            House::Pies => vec2(88.0, 26.0),
            House::Tools => vec2(92.0, 26.0),
            House::Post => vec2(76.0, 24.0),
            House::Boiler => vec2(98.0, 26.0),
            House::Melon => vec2(84.0, 26.0),
            House::Stop => vec2(52.0, 20.0),
            House::Home => vec2(84.0, 25.0),
        }
    }
    /// How its door is named.
    pub fn whose(self) -> &'static str {
        match self {
            House::Pies => "the pie shop",
            House::Tools => "Burr's workshop",
            House::Post => "the post office",
            House::Boiler => "Gasket's boiler",
            House::Melon => "Blip's melon",
            House::Stop => "the mail stop",
            House::Home => "your own house",
        }
    }
    /// Its color where it is only a dot.
    pub fn color(self) -> Color {
        match self {
            House::Pies => CRUST,
            House::Tools => RED,
            House::Post | House::Stop => BLUE,
            House::Boiler => COPPER,
            House::Melon => GOLD_L,
            House::Home => STRAW,
        }
    }
}

pub(crate) const CRUST: Color = Color::hex(0xdb9a55);
pub(crate) const CRUST_S: Color = Color::hex(0xb5723a);
pub(crate) const CRUST_L: Color = Color::hex(0xf0c88b);
pub(crate) const COPPER: Color = Color::hex(0xcf8358);
pub(crate) const COPPER_S: Color = Color::hex(0xa8623f);
pub(crate) const COPPER_L: Color = Color::hex(0xe9aa82);
pub(crate) const BLUE_S: Color = Color::hex(0x3a7ba6);
pub(crate) const BLUE_L: Color = Color::hex(0x8fc8e8);
pub(crate) const ROOM: Color = Color::hex(0x3d2b2a);
/// Both of these are as bright by night: see `Pen`.
pub(crate) const GLOW: Color = Color::hex(0xf6d58a);
const LAMP: Color = Color::hex(0xffe3a1);

pub(crate) fn sign(p: &mut Pen, x: f32, y: f32, size: f32, color: Color, words: &str) {
    for out in letters::outlines(Face::Loud, x, y, size, words) {
        p.fill(color, &out);
    }
}

pub(crate) fn arch(x: f32, y: f32, w: f32, h: f32) -> Out {
    // straight sides, and a round top
    let r = w / 2.0;
    let mut out = vec![vec2(x - r, y)];
    let n = if w > 60.0 { 26 } else { 12 };
    for i in 0..=n {
        let (s, c) = trig::sin_cos(PI + i as f32 / n as f32 * PI);
        out.push(vec2(x + c * r, y - h + r + s * r));
    }
    out.push(vec2(x + r, y));
    out
}

fn door(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Color, dark: Color) {
    let out = p.sh1(color, 2.6, arch(x, y, w, h));
    p.shade(dark, &out, &rr(x + w * 0.22, y - h, w, h, 0.0));
    p.path(&[vec2(x, y - h + 3.0), vec2(x, y - 1.0)], 1.8, INK);
    p.sh1(GOLD, 1.4, ell(x + w * 0.3, y - h * 0.42, 2.6, 2.6));
}

/// A round window with a cross in it, lit from inside.
pub(crate) fn porthole(p: &mut Pen, x: f32, y: f32, r: f32, frame: Color) {
    p.sh1(frame, 2.4, ell(x, y, r + 4.0, r + 4.0));
    p.sh1(GLOW, 1.8, ell(x, y, r, r));
    p.path(&[vec2(x - r, y), vec2(x + r, y)], 2.2, INK);
    p.path(&[vec2(x, y - r), vec2(x, y + r)], 2.2, INK);
}

/// Striped cloth over a shop's front, its hem in scallops that stir.
pub(crate) fn awning(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    let n = (w / 15.0).round() as i32;
    let wide = w / n as f32;
    let hem = |i: i32| {
        let x = x - w / 2.0 + (i as f32 + 0.5) * wide * 1.06 - w * 0.03;
        let y = y + h;
        ell(x, y, wide * 0.55, 6.0)
    };
    let top = [vec2(x - w / 2.0 + 7.0, y), vec2(x + w / 2.0 - 7.0, y)];
    let low = [
        vec2(x + w / 2.0 + 4.0, y + h),
        vec2(x - w / 2.0 - 4.0, y + h),
    ];
    for i in 0..n {
        p.fill(INK, &grown(&hem(i), 2.2));
    }
    p.fill(INK, &grown(&[top[0], top[1], low[0], low[1]], 2.4));
    for i in 0..n {
        let color = if i % 2 == 0 { a } else { b };
        let (u, v) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let at = |l: Vec2, r: Vec2, u: f32| l + (r - l) * u;
        p.fill(
            color,
            &[
                at(top[0], top[1], u),
                at(top[0], top[1], v),
                at(low[1], low[0], v),
                at(low[1], low[0], u),
            ],
        );
        p.fill(color, &hem(i));
    }
}

/// Smoke or steam in round puffs from `x, y`, `n` of them on their way at once.
pub(crate) fn puffs(p: &mut Pen, x: f32, y: f32, n: u32, size: f32, high: f32) {
    let t = p.t;
    for i in 0..n {
        let u = (t * 0.32 + i as f32 / n as f32).fract();
        let r = size * (0.5 + u * 0.9) * (1.0 - ease(u * 2.4 - 1.4));
        if r > 0.6 {
            p.sh1(
                CREAM,
                1.8,
                ell(
                    x + trig::sin(u * 6.0 + i as f32) * 5.0 + u * 8.0,
                    y - u * high,
                    r,
                    r * 0.9,
                ),
            );
        }
    }
}

/// How a house stands this moment: it breathes, and gives when somebody comes to its door.
#[derive(Clone, Copy)]
pub struct Stand {
    /// The post has mail for you: its flag is up. 0 to 1.
    pub flag: f32,
    /// A droopberry of its own grows in the child's pot.
    pub potted: bool,
    pub seed: u32,
}

pub fn house(p: &mut Pen, what: House, o: &Stand) {
    let breath = 1.0 + bounce(p.t * 0.5 + o.seed as f32 * 0.17) * 0.007;
    let foot = what.foot();
    p.shadow(5.0, 2.0, foot.x + 16.0, 15.0);
    p.at(0.0, 0.0, 0.0, 2.0 - breath, breath, |p| match what {
        House::Pies => pies(p),
        House::Tools => tools(p),
        House::Post => post(p, o),
        House::Boiler => boiler(p),
        House::Melon => melon(p, o),
        House::Stop => stop(p, o),
        House::Home => crate::mark_art::home(p),
    });
}

/// The bakery is a pie: a fluted tin below, a lattice of crust above.
fn pies(p: &mut Pen) {
    puffs(p, 4.0, -158.0, 3, 10.0, 46.0);
    let dome = p.sh1(
        BERRY,
        3.0,
        blob(
            &[
                (-88.0, -72.0),
                (-80.0, -112.0),
                (-48.0, -142.0),
                (0.0, -154.0),
                (48.0, -142.0),
                (80.0, -112.0),
                (88.0, -72.0),
                (0.0, -66.0),
            ],
            0.17,
        ),
    );
    // the filling shows between the strips
    for (lean, xs) in [
        (0.52f32, [-93.0, -46.5, 0.0, 46.5]),
        (-0.52, [-46.5, 0.0, 46.5, 93.0]),
    ] {
        for x in xs {
            let (s, c) = trig::sin_cos(lean);
            let along = vec2(s, -c) * 120.0;
            let across = vec2(c, s) * 9.6;
            let foot = vec2(x - s * 34.0, -78.0);
            let strip = |k: f32| {
                [
                    foot - across * k,
                    foot + across * k,
                    foot + along + across * k,
                    foot + along - across * k,
                ]
            };
            p.shade(INK, &strip(1.24), &dome);
            p.shade(CRUST, &strip(1.0), &dome);
            let lit = foot - across * 0.55;
            p.shade(
                CRUST_L,
                &[
                    lit - across * 0.16,
                    lit + across * 0.16,
                    lit + along + across * 0.16,
                    lit + along - across * 0.16,
                ],
                &dome,
            );
        }
    }
    // a steam hole with a star cut in it
    p.sh1(CRUST, 2.4, ell(0.0, -146.0, 17.0, 12.0));
    let star: Vec<Vec2> = (0..10)
        .map(|i| {
            let (s, c) = trig::sin_cos(i as f32 * PI / 5.0 - PI / 2.0);
            let r = if i % 2 == 1 { 3.4 } else { 7.6 };
            vec2(c * r, -146.0 + s * r * 0.8)
        })
        .collect();
    p.fill(ROOM, &star);
    let tin = p.sh1(
        CREAM,
        3.0,
        blob(
            &[
                (-90.0, -72.0),
                (90.0, -72.0),
                (78.0, -2.0),
                (0.0, 3.0),
                (-78.0, -2.0),
            ],
            0.05,
        ),
    );
    for i in 0..12 {
        let x = -82.5 + i as f32 * 15.0;
        p.shade(
            GLOVE_S,
            &poly(&[
                (x, -74.0),
                (x + 6.0, -74.0),
                (x * 0.88 + 5.0, 6.0),
                (x * 0.88, 6.0),
            ]),
            &tin,
        );
    }
    p.shade(GOLD_S, &tin, &rr(-100.0, -10.0, 200.0, 16.0, 0.0));
    // the crimped edge
    let rim: Vec<Out> = (0..11)
        .map(|i| {
            let x = -90.0 + i as f32 * 18.0;
            ell(x, -73.0 - (1.0 - (x / 90.0) * (x / 90.0)) * -3.0, 11.0, 9.0)
        })
        .collect();
    p.sh(CRUST, 2.6, &rim);
    for i in 0..11 {
        let x = -90.0 + i as f32 * 18.0;
        p.path(&[vec2(x - 4.0, -77.0), vec2(x + 3.0, -79.0)], 2.2, CRUST_L);
        p.path(&[vec2(x + 6.0, -68.0), vec2(x + 9.0, -73.0)], 2.2, CRUST_S);
    }
    door(p, 0.0, 0.0, 42.0, 60.0, TEAL, TEAL_S);
    for x in [-51.0, 51.0] {
        // a pie cools in each window
        let glass = p.sh1(GLOW, 2.4, rr(x - 19.0, -54.0, 38.0, 28.0, 8.0));
        p.shade(CRUST_S, &glass, &ell(x, -28.0, 14.0, 9.0));
        p.shade(CRUST_L, &glass, &ell(x, -31.0, 9.0, 3.4));
        p.sh1(RED_L, 2.0, rr(x - 22.0, -27.0, 44.0, 6.0, 2.5));
    }
    awning(p, 0.0, -78.0, 62.0, 13.0, RED, CREAM);
    // the board over the door
    let swing = trig::sin(p.t * 1.3) * 0.02;
    p.at(0.0, -104.0, swing, 1.0, 1.0, |p| {
        p.sh1(WOOD, 2.6, rr(-38.0, -15.0, 76.0, 30.0, 9.0));
        p.fill(CREAM, &rr(-33.0, -10.6, 66.0, 21.2, 6.0));
        sign(p, 0.0, 7.0, 21.0, RED, "PIES");
    });
}

/// The tool shop is a toolbox: a lid with a handle, two latches, and a hatch to buy from.
fn tools(p: &mut Pen) {
    // the handle
    let grip = [
        (-40.0, -134.0),
        (-38.0, -154.0),
        (0.0, -160.0),
        (38.0, -154.0),
        (40.0, -134.0),
    ];
    p.line(&grip, 15.0, INK);
    p.line(&grip, 9.0, STEEL);
    p.line(&[(-22.0, -158.6), (0.0, -161.0), (22.0, -158.6)], 4.0, TIRE);
    // a gear turns behind the lid
    p.at(66.0, -134.0, p.t * 0.5, 1.0, 1.0, |p| {
        let teeth: Vec<Vec2> = (0..32)
            .map(|i| {
                let r = if i % 4 < 2 { 31.0 } else { 23.0 };
                Vec2::from_angle((i as f32 + 0.5) * TAU / 32.0) * r
            })
            .collect();
        p.sh1(GOLD, 2.8, teeth);
        p.sh1(GOLD_S, 2.0, ell(0.0, 0.0, 12.0, 12.0));
        p.fill(INK, &ell(0.0, 0.0, 5.0, 5.0));
    });
    let lid = p.sh1(
        RED,
        3.0,
        blob(
            &[
                (-92.0, -92.0),
                (-80.0, -128.0),
                (-60.0, -137.0),
                (60.0, -137.0),
                (80.0, -128.0),
                (92.0, -92.0),
            ],
            0.06,
        ),
    );
    p.shade(RED_S, &lid, &rr(-100.0, -103.0, 200.0, 14.0, 0.0));
    p.line(
        &[(-74.0, -118.0), (-66.0, -128.0), (-44.0, -130.0)],
        3.4,
        RED_L,
    );
    let bin = p.sh1(RED, 3.0, rr(-90.0, -92.0, 180.0, 94.0, 9.0));
    p.shade(RED_S, &bin, &rr(-100.0, -12.0, 200.0, 20.0, 0.0));
    p.shade(RED_S, &bin, &rr(72.0, -100.0, 30.0, 110.0, 0.0));
    for x in [-66.0, 66.0] {
        let latch = p.sh1(STEEL, 2.2, rr(x - 9.0, -104.0, 18.0, 24.0, 4.0));
        p.shade(STEEL_S, &latch, &rr(x + 2.0, -110.0, 10.0, 34.0, 0.0));
        p.fill(INK, &ell(x, -86.0, 2.2, 2.2));
    }
    // the hatch, with what is for sale on its shelf
    let hatch = p.sh1(ROOM, 2.6, rr(-74.0, -66.0, 84.0, 40.0, 4.0));
    p.shade(GLOW, &hatch, &ell(-32.0, -70.0, 50.0, 14.0));
    p.at(-58.0, -30.0, 0.0, 1.0, 1.0, |p| wrench(p, 0.9));
    p.at(-34.0, -28.0, 0.0, 0.9, 0.9, boot);
    p.at(-8.0, -29.0, 0.0, 0.9, 0.9, grease);
    p.sh1(WOOD, 2.4, rr(-80.0, -30.0, 96.0, 9.0, 3.0));
    p.fill(WOOD_S, &rr(-78.0, -25.0, 92.0, 3.4, 1.4));
    awning(p, -32.0, -76.0, 96.0, 15.0, TEAL, CREAM);
    door(p, 45.0, 0.0, 40.0, 62.0, STEEL, STEEL_S);
    p.sh1(GLOW, 1.8, ell(45.0, -44.0, 8.0, 8.0));
    p.at(-12.0, -114.0, trig::sin(p.t * 1.1) * 0.014, 1.0, 1.0, |p| {
        p.sh1(STEEL, 2.4, rr(-47.0, -13.0, 94.0, 26.0, 5.0));
        p.fill(NIGHT, &rr(-42.0, -9.0, 84.0, 18.0, 3.0));
        for x in [-44.4, 44.4] {
            p.fill(INK, &ell(x, 0.0, 1.3, 1.3));
        }
        sign(p, 0.0, 5.4, 15.5, GOLD, "TOOLS");
    });
}

/// A pair of boots on springs.
pub fn boot(p: &mut Pen) {
    for i in 0..3 {
        let y = -1.5 - i as f32 * 3.0;
        p.path(&[vec2(-5.0, y), vec2(7.0, y - 1.6)], 2.6, INK);
    }
    p.sh(
        TEAL,
        1.8,
        &[rr(-6.0, -26.0, 10.0, 15.0, 3.0), ell(3.0, -13.0, 9.0, 4.6)],
    );
    p.fill(GOLD, &rr(-6.0, -26.0, 10.0, 3.6, 1.6));
}

/// A tin of grease with a drop on its label.
pub fn grease(p: &mut Pen) {
    let tin = p.sh1(GOLD, 1.8, rr(-9.0, -19.0, 18.0, 19.0, 3.0));
    p.shade(GOLD_S, &tin, &rr(3.0, -22.0, 10.0, 26.0, 0.0));
    p.sh1(STEEL, 1.6, rr(-10.0, -23.0, 20.0, 5.0, 2.0));
    p.fill(
        INK,
        &blob(
            &[(0.0, -15.0), (4.0, -7.6), (0.0, -3.6), (-4.0, -7.6)],
            0.18,
        ),
    );
}

/// A tall wrench, standing.
pub fn wrench(p: &mut Pen, s: f32) {
    p.at(0.0, 0.0, 0.14, s, s, |p| {
        p.line(&[(0.0, -2.0), (0.0, -22.0)], 8.0, INK);
        p.sh(
            STEEL,
            1.8,
            &[blob(
                &[
                    (-3.0, -20.0),
                    (-8.0, -27.0),
                    (-6.0, -34.0),
                    (-2.4, -33.0),
                    (-2.6, -27.0),
                    (2.6, -27.0),
                    (2.4, -33.0),
                    (6.0, -34.0),
                    (8.0, -27.0),
                    (3.0, -20.0),
                ],
                0.1,
            )],
        );
        p.line(&[(0.0, -3.0), (0.0, -22.0)], 4.4, STEEL);
    });
}

/// A roll of welding rod.
pub fn rods(p: &mut Pen) {
    for (x, lean) in [(-5.0, -0.22), (0.0, 0.0), (5.0, 0.22)] {
        p.at(x, -4.0, lean, 1.0, 1.0, |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -24.0)], 6.0, INK);
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -24.0)], 2.8, STEEL);
            p.path(&[vec2(0.0, -20.0), vec2(0.0, -24.0)], 2.8, FLAME);
        });
    }
    p.sh1(RED, 1.8, rr(-10.0, -13.0, 20.0, 9.0, 3.0));
}

/// Boards that make a crate deeper.
pub fn boards(p: &mut Pen) {
    for i in 0..3 {
        let y = -8.0 - i as f32 * 8.0;
        let plank = p.sh1(
            WOOD,
            1.7,
            rr(-14.0 + i as f32, y, 28.0 - i as f32 * 2.0, 7.0, 1.6),
        );
        p.shade(WOOD_S, &plank, &rr(-16.0, y + 4.4, 34.0, 4.0, 0.0));
        for x in [-9.0, 9.0] {
            p.fill(INK, &ell(x, y + 3.4, 1.1, 1.1));
        }
    }
}

/// A ribbon for a hat.
pub fn ribbon(p: &mut Pen, color: Color) {
    let bow = |x: f32| {
        blob(
            &[
                (0.0, -13.0),
                (x * 6.0, -21.0),
                (x * 14.0, -19.0),
                (x * 14.0, -8.0),
                (x * 6.0, -6.0),
            ],
            0.16,
        )
    };
    p.sh(
        color,
        1.8,
        &[
            poly(&[(-2.0, -12.0), (-9.0, 0.0), (-4.0, -1.0), (0.0, -9.0)]),
            poly(&[(2.0, -12.0), (9.0, 0.0), (4.0, -1.0), (0.0, -9.0)]),
            bow(-1.0),
            bow(1.0),
        ],
    );
    p.sh1(color, 1.8, ell(0.0, -13.0, 4.0, 4.6));
}

/// The post office is a mailbox, its flag up when there is something for you.
fn post(p: &mut Pen, o: &Stand) {
    // the flag, on the box's side
    let up = PI / 2.0 * (1.0 - ease(o.flag));
    p.at(74.0, -82.0, up, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -56.0)], 9.0, INK);
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -56.0)], 4.6, RED);
        let f = trig::sin(p.t * 3.0) * 2.0 * o.flag;
        let flag = p.sh1(
            RED,
            2.4,
            blob(
                &[
                    (-2.0, -60.0),
                    (16.0, -61.0 + f),
                    (30.0, -58.0 - f),
                    (30.0, -40.0 - f),
                    (16.0, -41.0 + f),
                    (-2.0, -38.0),
                ],
                0.1,
            ),
        );
        p.shade(RED_S, &flag, &rr(-6.0, -46.0, 44.0, 12.0, 0.0));
    });
    let step = p.sh1(STEEL, 2.6, rr(-80.0, -14.0, 160.0, 16.0, 5.0));
    p.shade(STEEL_S, &step, &rr(-90.0, -5.0, 180.0, 12.0, 0.0));
    let tin = p.sh1(BLUE, 3.0, arch(0.0, -13.0, 144.0, 140.0));
    p.shade(BLUE_S, &tin, &ell_r(66.0, -60.0, 26.0, 84.0, 0.04));
    p.line(
        &[(-58.0, -78.0), (-52.0, -108.0), (-34.0, -130.0)],
        4.6,
        BLUE_L,
    );
    // the round front is its lid, with a slot, and a letter always half in
    let lid = p.sh1(BLUE_L, 2.4, arch(0.0, -84.0, 104.0, 58.0));
    p.shade(BLUE, &lid, &rr(-60.0, -92.0, 120.0, 12.0, 0.0));
    let poke = trig::sin(p.t * 0.9).max(0.0) * 3.0;
    p.at(9.0, -112.0 + poke, -0.1, 1.5, 1.5, |p| {
        crate::folk_art::letter(p, 0.0, 0.0, 0.0, 1.0)
    });
    p.sh1(NIGHT, 2.0, rr(-30.0, -108.0, 60.0, 8.0, 4.0));
    p.fill(BLUE_L, &rr(-32.0, -100.0, 64.0, 6.0, 0.0));
    p.fill(BLUE, &rr(-40.0, -92.0, 80.0, 2.0, 0.0));
    door(p, 0.0, -13.0, 42.0, 60.0, WOOD, WOOD_S);
    for x in [-47.0, 47.0] {
        porthole(p, x, -46.0, 11.0, GOLD);
    }
    // a scale and a stack of parcels by the door
    parcel(p, 50.0, 4.0, 1.0);
    p.at(0.0, -79.0, trig::sin(p.t * 1.2) * 0.012, 1.0, 1.0, |p| {
        p.sh1(CREAM, 2.4, rr(-37.0, -12.0, 74.0, 23.0, 7.0));
        sign(p, 0.0, 6.0, 18.0, RED, "MAIL");
    });
}

pub fn parcel(p: &mut Pen, x: f32, y: f32, s: f32) {
    p.at(x, y, 0.0, s, s, |p| {
        let low = p.sh1(CRUST_L, 2.0, rr(-14.0, -17.0, 28.0, 18.0, 2.0));
        p.shade(CRUST, &low, &rr(5.0, -20.0, 12.0, 24.0, 0.0));
        p.path(&[vec2(0.0, -16.0), vec2(0.0, 0.0)], 2.2, RED);
        p.at(-2.0, -18.0, 0.06, 1.0, 1.0, |p| {
            p.sh1(CRUST_L, 2.0, rr(-10.0, -13.0, 20.0, 13.0, 2.0));
            p.path(&[vec2(-9.0, -6.5), vec2(9.0, -6.5)], 2.2, TEAL);
            p.path(&[vec2(0.0, -12.0), vec2(0.0, -1.0)], 2.2, TEAL);
        });
    });
}

/// An old boiler laid on its side, with a porch: where a robot retires to.
fn boiler(p: &mut Pen) {
    // the stovepipe, bent where something once hit it
    let pipe = [
        (48.0, -96.0),
        (48.0, -118.0),
        (56.0, -130.0),
        (56.0, -146.0),
    ];
    p.line(&pipe, 19.0, INK);
    p.line(&pipe, 13.0, STEEL_S);
    p.sh1(
        STEEL,
        2.4,
        poly(&[(40.0, -148.0), (72.0, -148.0), (56.0, -162.0)]),
    );
    puffs(p, 58.0, -166.0, 3, 9.0, 40.0);
    for x in [-58.0, 58.0] {
        p.sh1(ROCK_S, 2.4, rr(x - 14.0, -26.0, 28.0, 27.0, 4.0));
    }
    let tank = p.sh1(COPPER, 3.0, rr(-96.0, -116.0, 192.0, 96.0, 40.0));
    p.shade(COPPER_S, &tank, &rr(-100.0, -42.0, 200.0, 30.0, 0.0));
    p.line(
        &[(-70.0, -100.0), (-30.0, -106.0), (24.0, -106.0)],
        4.6,
        COPPER_L,
    );
    for x in [-60.0, 62.0] {
        p.shade(COPPER_S, &tank, &rr(x - 5.0, -120.0, 10.0, 110.0, 0.0));
        for i in 0..5 {
            p.fill(INK, &ell(x, -106.0 + i as f32 * 18.0, 1.7, 1.7));
        }
    }
    // a wheel somebody still turns now and then
    p.at(-84.0, -70.0, 0.0, 0.5, 1.0, |p| {
        p.at(0.0, 0.0, trig::sin(p.t * 0.4) * 0.8, 1.0, 1.0, |p| {
            let ring: Vec<Vec2> = (0..=20)
                .map(|i| Vec2::from_angle(i as f32 * TAU / 20.0) * 17.0)
                .collect();
            let spokes: Vec<Vec2> = (0..3)
                .map(|i| Vec2::from_angle(i as f32 * PI / 3.0) * 16.0)
                .collect();
            for (rim, spoke, color) in [(10.0, 7.0, INK), (5.0, 3.0, RED)] {
                p.path(&ring, rim, color);
                for &a in &spokes {
                    p.path(&[a, a * -1.0], spoke, color);
                }
            }
        });
    });
    let deck = p.sh1(WOOD, 2.8, rr(-104.0, -16.0, 208.0, 17.0, 3.0));
    p.shade(WOOD_S, &deck, &rr(-110.0, -7.0, 220.0, 12.0, 0.0));
    for i in 0..9 {
        let x = -84.0 + i as f32 * 21.0;
        p.path(&[vec2(x, -15.0), vec2(x, -8.0)], 1.8, INK);
    }
    p.sh1(WOOD, 2.4, rr(-46.0, -3.0, 52.0, 8.0, 2.0));
    door(p, -20.0, -16.0, 42.0, 64.0, BROWN, BROWN_S);
    // curtains, and a box of flowers under them
    let glass = p.sh1(GLOW, 2.6, ell(33.0, -66.0, 17.0, 17.0));
    p.shade(RED_L, &glass, &ell_r(20.0, -72.0, 9.0, 17.0, 0.5));
    p.shade(RED_L, &glass, &ell_r(46.0, -72.0, 9.0, 17.0, -0.5));
    p.path(&[vec2(16.0, -66.0), vec2(50.0, -66.0)], 2.2, INK);
    let sway = trig::sin(p.t * 1.7);
    for (i, x) in [18.0, 28.0, 38.0, 48.0].into_iter().enumerate() {
        p.path(&[vec2(x, -42.0), vec2(x + sway, -49.0)], 2.4, LEAF);
        p.sh1(
            if i % 2 == 0 { GOLD } else { CREAM },
            1.4,
            ell(x + sway, -51.0, 3.6, 3.4),
        );
    }
    p.sh1(TEAL, 2.0, rr(12.0, -44.0, 42.0, 9.0, 2.5));
    // his rocking chair
    let rock = trig::sin(p.t * 1.5) * 0.07;
    p.at(80.0, -14.0, rock, 1.0, 1.0, |p| {
        for w in [7.0, 3.0] {
            let color = if w > 5.0 { INK } else { GOLD_S };
            p.line(&[(-15.0, -3.0), (0.0, 0.6), (15.0, -3.0)], w, color);
            p.path(&[vec2(-8.0, -1.0), vec2(-8.0, -15.0)], w, color);
            p.path(&[vec2(8.0, -1.0), vec2(9.0, -40.0)], w, color);
            p.path(&[vec2(-10.0, -15.0), vec2(9.0, -15.0)], w, color);
            p.path(&[vec2(-10.0, -24.0), vec2(8.0, -24.0)], w, color);
        }
    });
}

/// A gold melon, hollowed, with a round door: a small one lives here.
fn melon(p: &mut Pen, o: &Stand) {
    let sway = trig::sin(p.t * 1.1) * 2.0;
    let skin = p.sh1(GOLD_L, 3.0, ell(0.0, -66.0, 88.0, 69.0));
    for x in [-0.72f32, -0.38, 0.0, 0.38, 0.72] {
        let rib = ell_r(x * 88.0, -66.0, 9.6, 64.0 * (1.0 - x * x * 0.42), x * 0.36);
        p.shade(GOLD, &rib, &skin);
    }
    p.shade(GOLD_S, &skin, &ell(20.0, 2.0, 92.0, 26.0));
    p.line(
        &[(-66.0, -80.0), (-54.0, -106.0), (-34.0, -120.0)],
        4.4,
        GLOVE,
    );
    for (x, turn) in [(-5.0, -1.25), (5.0, 1.25)] {
        p.at(x, -130.0, turn + sway * 0.02, 1.0, 1.0, |p| {
            p.sh1(
                crate::crop_art::RUST,
                2.4,
                blob(
                    &[(0.0, 2.0), (-11.0, -16.0), (0.0, -36.0), (11.0, -16.0)],
                    0.2,
                ),
            );
            p.path(&[vec2(0.0, -6.0), vec2(0.0, -24.0)], 2.0, INK);
        });
    }
    let stem = [
        (0.0, -130.0),
        (0.0, -146.0),
        (8.0 + sway, -157.0),
        (20.0 + sway, -154.0),
    ];
    p.line(&stem, 16.0, INK);
    p.line(&stem, 10.4, Color::hex(0xb9713a));
    p.sh1(TEAL, 3.0, ell(0.0, -30.0, 27.0, 29.0));
    p.shade(
        TEAL_S,
        &ell(0.0, -30.0, 27.0, 29.0),
        &ell_r(20.0, -26.0, 14.0, 30.0, 0.0),
    );
    p.path(&[vec2(0.0, -58.0), vec2(0.0, -2.0)], 1.8, INK);
    p.sh1(GOLD, 1.5, ell(8.0, -28.0, 3.0, 3.0));
    p.sh1(WOOD, 2.4, rr(-26.0, -5.0, 52.0, 8.0, 3.0));
    for (x, y, r) in [
        (-49.0, -62.0, 12.0),
        (49.0, -62.0, 12.0),
        (0.0, -92.0, 10.0),
    ] {
        porthole(p, x, y, r, CREAM);
    }
    // a toy rocket left out, and a ball
    p.at(-62.0, 3.0, 0.0, 0.2, 0.2, |p| {
        crate::place_art::rocket(p, &crate::place_art::Rocket::STILL)
    });
    let ball = p.sh1(CREAM, 2.0, ell(-36.0, -3.0, 7.4, 7.4));
    p.shade(BLUE, &ball, &ell(-41.0, -3.0, 5.0, 9.0));
    p.shade(RED, &ball, &ell(-31.0, -3.0, 5.0, 9.0));
    pot(p, 58.0, 5.0, o.potted);
}

/// A flowerpot, waiting for something with eyes.
pub fn pot(p: &mut Pen, x: f32, y: f32, grown: bool) {
    p.at(x, y, 0.0, 1.0, 1.0, |p| {
        if grown {
            p.at(0.0, -15.0, trig::sin(p.t * 1.4) * 0.05, 0.86, 0.86, |p| {
                crate::crop_art::crop(p, &crate::crop_art::Plant::ripe(Crop::Berry, 11))
            });
        }
        let clay = p.sh1(
            COPPER,
            2.0,
            poly(&[(-12.0, -15.0), (12.0, -15.0), (9.0, 0.0), (-9.0, 0.0)]),
        );
        p.shade(COPPER_S, &clay, &rr(3.0, -20.0, 12.0, 24.0, 0.0));
        p.sh1(COPPER, 2.0, rr(-14.0, -20.0, 28.0, 6.4, 2.4));
        if !grown {
            p.fill(SOIL, &ell(0.0, -19.4, 10.0, 2.2));
        }
    });
}

/// The mail's hut on the next planet.
fn stop(p: &mut Pen, o: &Stand) {
    p.at(
        48.0,
        -62.0,
        PI / 2.0 * (1.0 - ease(o.flag)),
        1.0,
        1.0,
        |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -34.0)], 7.4, INK);
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -34.0)], 3.4, RED);
            p.sh1(RED, 2.0, rr(0.0, -38.0, 20.0, 14.0, 2.0));
        },
    );
    let wall = p.sh1(BLUE, 2.8, arch(0.0, 0.0, 96.0, 108.0));
    p.shade(BLUE_S, &wall, &ell_r(46.0, -44.0, 20.0, 62.0, 0.04));
    p.line(
        &[(-37.0, -56.0), (-32.0, -78.0), (-20.0, -92.0)],
        3.8,
        BLUE_L,
    );
    p.shade(BLUE_S, &wall, &rr(-60.0, -8.0, 120.0, 12.0, 0.0));
    let hatch = p.sh1(ROOM, 2.4, rr(-32.0, -66.0, 64.0, 34.0, 4.0));
    p.shade(GLOW, &hatch, &ell(0.0, -70.0, 40.0, 12.0));
    p.at(-16.0, -34.0, 0.0, 0.8, 0.8, boot);
    p.at(12.0, -34.0, 0.0, 0.8, 0.8, grease);
    p.sh1(WOOD, 2.2, rr(-38.0, -36.0, 76.0, 8.0, 3.0));
    awning(p, 0.0, -75.0, 72.0, 12.0, RED, CREAM);
    parcel(p, -40.0, 5.0, 0.9);
    p.at(0.0, -90.0, 0.0, 1.0, 1.0, |p| {
        p.sh1(CREAM, 2.0, rr(-26.0, -9.0, 52.0, 17.0, 5.0));
        sign(p, 0.0, 4.4, 13.0, RED, "MAIL");
    });
}

/// A frying pan lying on its face, about its middle: cracked, or as good as new.
pub fn pan(p: &mut Pen, cracked: bool) {
    p.path(&[vec2(10.0, -4.0), vec2(36.0, -14.0)], 9.0, INK);
    p.path(&[vec2(10.0, -4.0), vec2(36.0, -14.0)], 4.6, WOOD_S);
    let disc = p.sh1(COPPER, 2.0, ell(0.0, 0.0, 17.0, 17.0));
    p.shade(COPPER_S, &disc, &ell(6.0, 9.0, 17.0, 11.0));
    p.fill(COPPER_L, &ell(0.0, 0.0, 12.0, 12.0));
    if cracked {
        let crack = [
            vec2(-15.0, 5.0),
            vec2(-7.0, 0.0),
            vec2(-3.0, 4.0),
            vec2(4.0, -5.0),
            vec2(8.0, -2.0),
            vec2(14.0, -9.0),
        ];
        p.path(&crack, 4.6, INK);
        p.path(&crack, 1.6, FLAME);
    }
}

/// The stall's till, about the middle of its foot: a cash register with a face, whose drawer
/// shoots out as it rings, `rang` seconds ago.
pub fn till(p: &mut Pen, rang: f32, look: (f32, f32)) {
    let jump = wobble(rang / 0.6, 2.0);
    let out = keys(
        rang,
        &[(0.0, [0.0]), (0.08, [1.0]), (0.5, [1.0]), (0.8, [0.0])],
    )[0];
    p.at(0.0, 0.0, 0.0, 1.0 + jump * 0.1, 1.0 - jump * 0.14, |p| {
        // the drawer, and the box it sits in
        let foot = p.sh1(BROWN, 2.0, rr(-23.0, -11.0, 46.0, 11.0, 2.4));
        p.shade(BROWN_S, &foot, &rr(-24.0, -4.0, 48.0, 6.0, 0.0));
        let d = out * 6.0;
        p.sh1(
            WOOD,
            1.7,
            rr(
                -18.0 - d * 0.3,
                -9.0 + d * 0.7,
                36.0 + d * 0.6,
                7.0 + d * 0.5,
                1.6,
            ),
        );
        p.fill(GOLD, &ell(0.0, -5.4 + d, 2.4, 1.8));
        let body = p.sh1(
            RED,
            2.0,
            blob(
                &[
                    (-20.0, -11.0),
                    (-20.0, -28.0),
                    (-13.0, -45.0),
                    (13.0, -45.0),
                    (20.0, -28.0),
                    (20.0, -11.0),
                ],
                0.1,
            ),
        );
        p.shade(RED_S, &body, &ell_r(17.0, -24.0, 5.0, 18.0, -0.2));
        let open = if out > 0.5 { 1.0 } else { blink(p.t, 5) };
        for x in [-7.0, 7.0] {
            p.eye_ink(x, -32.0, 5.6, 7.0, look, open, 1.4);
        }
        if out > 0.3 {
            p.oh(0.0, -22.6, 9.0, 5.0);
        } else {
            p.smile(0.0, -20.0, 7.0, 3.4);
        }
        for (i, x) in [-13.0, 13.0].into_iter().enumerate() {
            p.sh1([GOLD, TEAL_L][i], 1.3, ell(x, -18.6, 2.6, 2.6));
        }
        // a bell for a hat
        p.at(0.0, -45.0, jump * 0.5, 1.0, 1.0, |p| {
            p.sh1(GOLD, 1.7, arch(0.0, 0.0, 16.0, 9.0));
            p.sh1(GOLD_S, 1.4, ell(0.0, -10.0, 2.4, 2.4));
        });
    });
}

/// The small things of a street.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Prop {
    /// Two boards on a post: the way to town, and the way to the rocket.
    Signpost,
    Lamp,
    Board,
    Bench,
    Stall,
    Barrel,
    Pump,
    /// Where letters for the farmer wait, by the rocket.
    Mailbox,
    /// What Burr builds on the square.
    Secret,
    /// Tall enough to hang lanterns from, over everybody's heads.
    Pole,
    /// The biology table, at first in its box.
    Lab,
    /// Where the pie shop stood before it moved.
    Lot,
    Fountain,
    Clock,
    /// Where lamps hang, on the dark planet.
    Rack,
    Windmill,
    /// A giant robot asleep in the ground.
    Sleeper,
    Kettle,
    Wreck,
    Chimes,
    /// Toadstools as high as a farmer, in a ring.
    Caps,
    /// A rowing boat, aground since the lake dried.
    Boat,
    /// Rock that the wind has worn through, wide enough to walk under.
    Arch,
    /// It has nothing to warn of here, and turns its light over the beds.
    Lighthouse,
    /// A hill that went to sleep with its cap on.
    Dozer,
    /// The skybean, or the plot that waits for it.
    Bean,
    /// Where the grounds of the farmer's own planet are sewn on, and what lies about there.
    Machine,
    Spools,
    Pins,
    Shears,
    Thimble,
}

/// How high a pole's string hangs.
pub const POLE: f32 = 168.0;

impl Prop {
    pub const ALL: [Prop; 31] = [
        Prop::Signpost,
        Prop::Lamp,
        Prop::Board,
        Prop::Bench,
        Prop::Stall,
        Prop::Barrel,
        Prop::Pump,
        Prop::Mailbox,
        Prop::Secret,
        Prop::Pole,
        Prop::Lab,
        Prop::Lot,
        Prop::Fountain,
        Prop::Clock,
        Prop::Rack,
        Prop::Windmill,
        Prop::Sleeper,
        Prop::Kettle,
        Prop::Wreck,
        Prop::Chimes,
        Prop::Caps,
        Prop::Boat,
        Prop::Arch,
        Prop::Lighthouse,
        Prop::Dozer,
        Prop::Bean,
        Prop::Machine,
        Prop::Spools,
        Prop::Pins,
        Prop::Shears,
        Prop::Thimble,
    ];
    pub fn foot(self) -> Vec2 {
        match self {
            Prop::Signpost | Prop::Lamp => vec2(12.0, 8.0),
            Prop::Board => vec2(38.0, 9.0),
            Prop::Bench => vec2(36.0, 10.0),
            Prop::Stall => vec2(60.0, 18.0),
            Prop::Lab => vec2(50.0, 15.0),
            Prop::Barrel => vec2(18.0, 10.0),
            Prop::Pump => vec2(24.0, 11.0),
            Prop::Mailbox | Prop::Pole => vec2(12.0, 8.0),
            Prop::Secret => vec2(30.0, 11.0),
            Prop::Lot => vec2(32.0, 8.0),
            Prop::Fountain => vec2(68.0, 18.0),
            Prop::Clock => vec2(38.0, 13.0),
            Prop::Windmill => vec2(58.0, 17.0),
            Prop::Sleeper => vec2(108.0, 22.0),
            Prop::Kettle => vec2(98.0, 22.0),
            Prop::Wreck => vec2(86.0, 18.0),
            Prop::Chimes => vec2(100.0, 24.0),
            Prop::Caps => vec2(104.0, 30.0),
            Prop::Boat => vec2(70.0, 16.0),
            Prop::Arch => vec2(130.0, 16.0),
            Prop::Rack => vec2(46.0, 10.0),
            Prop::Lighthouse => vec2(48.0, 16.0),
            Prop::Dozer => vec2(118.0, 24.0),
            Prop::Bean => vec2(52.0, 17.0),
            Prop::Machine => vec2(78.0, 16.0),
            Prop::Spools => vec2(102.0, 22.0),
            Prop::Pins => vec2(106.0, 24.0),
            Prop::Shears => vec2(32.0, 11.0),
            Prop::Thimble => vec2(52.0, 16.0),
        }
    }
    /// How far it reaches from its foot, whichever way.
    pub fn tall(self) -> f32 {
        match self {
            Prop::Windmill => crate::mark_art::MILL,
            Prop::Kettle => crate::mark_art::STEAM,
            Prop::Clock => 300.0,
            Prop::Wreck | Prop::Sleeper | Prop::Lighthouse => 250.0,
            Prop::Dozer | Prop::Shears => 230.0,
            Prop::Spools | Prop::Pins => 200.0,
            Prop::Machine => 160.0,
            Prop::Bean => crate::bean_art::TALL,
            Prop::Chimes | Prop::Caps | Prop::Pole | Prop::Arch | Prop::Boat => 190.0,
            _ => 130.0,
        }
    }
    /// Whether it is one of those one steers by.
    pub fn is_a_mark(self) -> bool {
        self as u32 >= Prop::Windmill as u32 && self != Prop::Machine
    }
}

/// `state` is how many letters wait in the mailbox, and how far along Burr's secret is.
pub fn prop(p: &mut Pen, what: Prop, seed: u32, planet: u32, state: u32) {
    let t = p.t;
    match what {
        Prop::Lab => crate::lab_art::table(p, state),
        Prop::Signpost => {
            p.shadow(2.0, 0.0, 18.0, 5.0);
            p.path(&[vec2(0.0, -2.0), vec2(0.0, -76.0)], 13.0, INK);
            p.path(&[vec2(0.0, -2.0), vec2(0.0, -76.0)], 7.6, WOOD_S);
            let nod = trig::sin(t * 1.5) * 0.02;
            p.at(0.0, -64.0, nod, 1.0, 1.0, |p| {
                p.sh1(
                    WOOD,
                    2.4,
                    poly(&[
                        (-34.0, -12.0),
                        (32.0, -12.0),
                        (46.0, 0.0),
                        (32.0, 12.0),
                        (-34.0, 12.0),
                    ]),
                );
                sign(
                    p,
                    -1.0,
                    5.2,
                    14.0,
                    INK,
                    if matches!(planet, 1 | crate::DRY | crate::DARK | crate::YOURS) {
                        "MAIL"
                    } else {
                        "TOWN"
                    },
                );
            });
            p.at(0.0, -36.0, -nod, 1.0, 1.0, |p| {
                p.sh1(
                    CREAM,
                    2.4,
                    poly(&[
                        (30.0, -10.0),
                        (-28.0, -10.0),
                        (-40.0, 0.0),
                        (-28.0, 10.0),
                        (30.0, 10.0),
                    ]),
                );
                p.at(-4.0, 8.6, 0.0, 0.088, 0.088, |p| {
                    crate::place_art::rocket(p, &crate::place_art::Rocket::STILL)
                });
            });
        }
        Prop::Lamp => {
            p.shadow(2.0, 0.0, 16.0, 5.0);
            let sway = trig::sin(t * 1.2 + seed as f32) * 1.6;
            let post = [
                (0.0, -2.0),
                (0.0, -60.0),
                (4.0, -88.0),
                (20.0, -98.0),
                (32.0, -88.0),
            ];
            p.line(&post, 11.0, INK);
            p.line(&post, 5.6, TEAL_S);
            p.sh1(
                TEAL_S,
                2.0,
                blob(
                    &[(-9.0, 1.0), (-5.0, -10.0), (5.0, -10.0), (9.0, 1.0)],
                    0.12,
                ),
            );
            p.at(32.0, -88.0, sway * 0.05, 1.0, 1.0, |p| {
                p.path(&[vec2(0.0, 0.0), vec2(0.0, 7.0)], 3.0, INK);
                let star: Vec<Vec2> = (0..10)
                    .map(|i| {
                        let (s, c) = trig::sin_cos(i as f32 * PI / 5.0 - PI / 2.0);
                        let r = if i % 2 == 1 { 8.0 } else { 15.0 };
                        vec2(c * r, 20.0 + s * r)
                    })
                    .collect();
                p.sh1(LAMP, 2.4, star);
                p.fill(FLAME_L, &ell(0.0, 20.0, 4.0, 4.0));
            });
        }
        Prop::Board => {
            p.shadow(2.0, 0.0, 44.0, 6.0);
            for x in [-30.0, 30.0] {
                p.path(&[vec2(x, 0.0), vec2(x, -62.0)], 10.0, INK);
                p.path(&[vec2(x, 0.0), vec2(x, -62.0)], 5.0, WOOD_S);
            }
            p.sh1(WOOD, 2.6, rr(-40.0, -64.0, 80.0, 42.0, 4.0));
            p.fill(WOOD_S, &rr(-36.0, -60.0, 72.0, 34.0, 2.0));
            p.sh1(
                RED,
                2.4,
                poly(&[(-48.0, -62.0), (0.0, -80.0), (48.0, -62.0)]),
            );
            for (i, (x, y, turn, color)) in [
                (-22.0, -44.0, -0.08, GLOVE),
                (0.0, -42.0, 0.05, GOLD_L),
                (22.0, -45.0, 0.1, GLOVE),
            ]
            .into_iter()
            .enumerate()
            {
                let flutter = trig::sin(t * 2.3 + i as f32 * 2.0) * 0.02;
                p.at(x, y, turn + flutter, 1.0, 1.0, |p| {
                    p.sh1(color, 1.6, rr(-8.5, -11.0, 17.0, 23.0, 1.0));
                    for k in 0..3 {
                        let y = -3.0 + k as f32 * 4.6;
                        p.path(&[vec2(-5.0, y), vec2(4.0 - k as f32, y)], 1.5, STEEL_S);
                    }
                    p.fill(RED, &ell(0.0, -8.6, 2.2, 2.2));
                });
            }
        }
        Prop::Bench => {
            p.shadow(2.0, 1.0, 40.0, 6.0);
            for x in [-26.0, 26.0] {
                p.line(&[(x, 0.0), (x, -16.0), (x * 1.04, -36.0)], 8.0, INK);
                p.line(&[(x, 0.0), (x, -16.0), (x * 1.04, -36.0)], 3.4, STEEL);
            }
            for y in [-36.0, -27.0] {
                p.sh1(TEAL, 2.2, rr(-36.0, y, 72.0, 6.6, 2.6));
            }
            let seat = p.sh1(TEAL, 2.2, rr(-38.0, -18.0, 76.0, 9.0, 3.0));
            p.shade(TEAL_S, &seat, &rr(-40.0, -13.0, 80.0, 8.0, 0.0));
        }
        Prop::Stall => {
            p.shadow(4.0, 2.0, 66.0, 11.0);
            for x in [-50.0, 50.0] {
                p.path(&[vec2(x, 0.0), vec2(x, -84.0)], 9.0, INK);
                p.path(&[vec2(x, 0.0), vec2(x, -84.0)], 4.0, WOOD_S);
            }
            for (i, crop) in [Crop::Melon, Crop::Berry].into_iter().enumerate() {
                let x = -36.0 + i as f32 * 25.0;
                for (dx, dy) in [(-6.0, 0.0), (6.0, 0.0), (0.0, -8.0)] {
                    p.at(x + dx, -36.0 + dy, dx * 0.02, 0.62, 0.62, |p| {
                        picked(p, crop)
                    });
                }
            }
            // its till, which keeps it alone
            p.at(27.0, -36.0, 0.0, 0.84, 0.84, |p| {
                till(p, 99.0, (trig::sin(t * 0.7) * 0.7, 0.2))
            });
            let front = p.sh1(WOOD, 2.6, rr(-58.0, -37.0, 116.0, 38.0, 4.0));
            p.shade(WOOD_S, &front, &rr(-60.0, -8.0, 120.0, 12.0, 0.0));
            for i in 0..5 {
                let x = -36.0 + i as f32 * 18.0;
                p.path(&[vec2(x, -30.0), vec2(x, -4.0)], 1.8, WOOD_S);
            }
            p.sh1(CREAM, 2.0, rr(-22.0, -28.0, 44.0, 17.0, 4.0));
            sign(p, 0.0, -16.0, 9.4, RED, "FRESH");
            awning(p, 0.0, -96.0, 124.0, 24.0, GOLD, CREAM);
        }
        Prop::Pole => {
            p.shadow(3.0, 1.0, 14.0, 4.4);
            for (wide, color) in [(12.0, INK), (6.6, WOOD_S)] {
                p.path(&[vec2(0.0, 0.0), vec2(0.0, -POLE)], wide, color);
            }
            // a ribbon wound round it, and a knob on top
            for i in 0..4 {
                let y = -16.0 - i as f32 * 38.0;
                p.path(&[vec2(-3.4, y), vec2(3.4, y - 9.0)], 5.0, RED_L);
            }
            p.sh1(GOLD, 2.2, ell(0.0, -POLE - 5.0, 7.4, 7.4));
            p.fill(GOLD_L, &ell(-2.0, -POLE - 7.4, 2.4, 2.2));
        }
        Prop::Barrel => {
            p.shadow(2.0, 0.0, 20.0, 5.0);
            let tub = p.sh1(
                WOOD,
                2.4,
                blob(
                    &[
                        (-14.0, -36.0),
                        (14.0, -36.0),
                        (18.0, -18.0),
                        (14.0, 0.0),
                        (-14.0, 0.0),
                        (-18.0, -18.0),
                    ],
                    0.12,
                ),
            );
            p.shade(WOOD_S, &tub, &rr(6.0, -40.0, 16.0, 44.0, 0.0));
            for y in [-29.0, -10.0] {
                p.shade(STEEL_S, &tub, &rr(-24.0, y, 48.0, 5.0, 0.0));
            }
            p.sh1(WATER, 2.0, ell(0.0, -36.0, 14.0, 4.4));
            p.fill(
                GLOVE,
                &ell(-4.0 + trig::sin(t * 1.4) * 2.0, -36.4, 4.0, 1.0),
            );
        }
        Prop::Pump => {
            p.shadow(2.0, 0.0, 26.0, 6.0);
            let creak = trig::sin(t * 0.8 + seed as f32).max(0.0) * 0.16;
            p.at(0.0, -58.0, -0.35 + creak, 1.0, 1.0, |p| {
                p.path(&[vec2(-4.0, 0.0), vec2(30.0, 0.0)], 8.0, INK);
                p.path(&[vec2(-4.0, 0.0), vec2(30.0, 0.0)], 3.6, STEEL);
                p.sh1(RED, 1.6, ell(31.0, 0.0, 4.4, 4.4));
            });
            let spout = [(-4.0, -42.0), (-20.0, -42.0), (-23.0, -32.0)];
            p.line(&spout, 11.0, INK);
            p.line(&spout, 5.6, TEAL);
            let body = p.sh1(TEAL, 2.4, rr(-9.0, -60.0, 18.0, 60.0, 5.0));
            p.shade(TEAL_S, &body, &rr(3.0, -64.0, 10.0, 70.0, 0.0));
            p.sh1(GOLD, 1.8, ell(0.0, -61.0, 7.0, 4.4));
            p.sh1(STEEL, 2.2, rr(-34.0, -12.0, 24.0, 13.0, 3.0));
            p.fill(WATER, &rr(-32.0, -10.6, 20.0, 4.0, 2.0));
        }
        Prop::Mailbox => mailbox(p, state),
        Prop::Secret => secret(p, state),
        Prop::Lot => mark_art::lot(p),
        Prop::Fountain => mark_art::fountain(p),
        Prop::Clock => mark_art::clock(p, state),
        Prop::Windmill => mark_art::windmill(p),
        Prop::Sleeper => mark_art::sleeper(p),
        Prop::Kettle => mark_art::kettle(p),
        Prop::Wreck => mark_art::wreck(p, seed),
        Prop::Chimes => mark_art::chimes(p),
        Prop::Caps => mark_art::caps(p),
        // on the farm `bean_art::on_farm` draws it, as it stands
        Prop::Bean => crate::bean_art::plant(p, &crate::bean_art::Show::PLOT),
        Prop::Boat => crate::lands_art::boat(p, state & 1 > 0, state > 1),
        Prop::Arch => crate::lands_art::arch(p),
        Prop::Rack => crate::lamps_art::rack(p, state),
        Prop::Lighthouse => crate::lands_art::lighthouse(p, state as f32 / 1000.0),
        Prop::Dozer => crate::lamps_art::dozer(p),
        Prop::Machine => crate::quilt_art::machine(p, state > 0),
        Prop::Spools => crate::quilt_art::spools(p),
        Prop::Pins => crate::quilt_art::pincushion(p),
        Prop::Shears => crate::quilt_art::shears(p),
        Prop::Thimble => crate::quilt_art::thimble(p),
    }
}

/// The farmer's own mailbox, as the post office is one: its flag up while a letter waits.
fn mailbox(p: &mut Pen, waiting: u32) {
    let t = p.t;
    p.shadow(2.0, 0.0, 18.0, 5.0);
    p.path(&[vec2(0.0, -2.0), vec2(0.0, -40.0)], 12.0, INK);
    p.path(&[vec2(0.0, -2.0), vec2(0.0, -40.0)], 6.8, WOOD_S);
    let full = waiting > 0;
    // it hops for joy when there is something in it
    let hop = if full { (t * 0.8).fract() } else { 1.0 };
    let give = wobble(hop / 0.5, 1.5) * 0.1;
    p.at(0.0, -36.0, 0.0, 1.0 + give, 1.0 - give, |p| {
        p.at(
            21.0,
            -20.0,
            if full { 0.0 } else { PI / 2.0 },
            1.0,
            1.0,
            |p| {
                p.path(&[vec2(0.0, 0.0), vec2(0.0, -24.0)], 5.6, INK);
                p.path(&[vec2(0.0, 0.0), vec2(0.0, -24.0)], 2.6, RED);
                p.sh1(RED, 1.8, rr(-1.0, -26.0, 14.0, 10.0, 2.0));
            },
        );
        let tin = p.sh1(BLUE, 2.4, arch(0.0, 0.0, 44.0, 38.0));
        p.shade(BLUE_S, &tin, &ell_r(20.0, -14.0, 7.0, 26.0, 0.04));
        p.line(
            &[(-16.0, -16.0), (-14.0, -25.0), (-8.0, -31.0)],
            2.8,
            BLUE_L,
        );
        if full {
            crate::folk_art::letter(p, 0.0, -16.0 + trig::sin(t * 2.2) * 1.5, -0.12, 1.15);
        }
        p.sh1(NIGHT, 1.6, rr(-14.0, -14.0, 28.0, 5.0, 2.4));
        p.fill(BLUE, &rr(-15.0, -9.2, 30.0, 6.0, 0.0));
        p.fill(GOLD, &ell(0.0, -5.0, 2.0, 2.0));
    });
}

const BRONZE: Color = Color::hex(0xc08a4e);
const BRONZE_S: Color = Color::hex(0x99683a);
const BRONZE_L: Color = Color::hex(0xe0b57d);

/// What Burr builds on the square, a piece at a time: boots, legs, a body, a basket held up, all
/// of it under a sheet, and then it is you.
fn secret(p: &mut Pen, stage: u32) {
    let t = p.t;
    p.shadow(4.0, 1.0, 40.0, 8.0);
    let foot = p.sh1(ROCK, 2.6, rr(-32.0, -20.0, 64.0, 21.0, 4.0));
    p.shade(ROCK_S, &foot, &rr(-40.0, -7.0, 80.0, 12.0, 0.0));
    let top = p.sh1(ROCK, 2.4, rr(-26.0, -28.0, 52.0, 11.0, 3.0));
    p.shade(ROCK_S, &top, &rr(12.0, -32.0, 20.0, 20.0, 0.0));
    if stage == 0 {
        // nothing yet but a tool or two, and a board that says so
        p.at(-9.0, -28.0, 0.0, 0.8, 0.8, |p| wrench(p, 1.0));
        p.at(9.0, -28.0, trig::sin(t * 1.4) * 0.03, 1.0, 1.0, |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -14.0)], 6.0, INK);
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -14.0)], 2.6, WOOD_S);
            p.sh1(WOOD, 1.8, rr(-16.0, -29.0, 32.0, 16.0, 3.0));
            sign(p, 0.0, -17.4, 9.0, INK, "SOON");
        });
        return;
    }
    p.at(0.0, -27.0, 0.0, 0.92, 0.92, |p| {
        if stage >= 6 {
            // all of it, in bronze, waving
            p.cast = Some([BRONZE_S, BRONZE, BRONZE_L]);
            crate::farmer_art::farmer(
                p,
                &crate::farmer_art::Farmer {
                    act: crate::farmer_art::Act::None,
                    basket: crate::Crops::pair(0, [2, 2]),
                    ..crate::farmer_art::Farmer::STILL
                },
            );
            p.cast = None;
            return;
        }
        if stage == 5 {
            for x in [-7.0, 7.0] {
                p.sh1(BRONZE, 2.0, ell(x, -5.0, 9.0, 6.0));
            }
            let stir = trig::sin(t * 1.3) * 1.4;
            let sheet = p.sh1(
                CREAM,
                2.4,
                blob(
                    &[
                        (-28.0 + stir, -6.0),
                        (-24.0, -44.0),
                        (-22.0, -92.0),
                        (0.0, -104.0),
                        (22.0, -92.0),
                        (24.0, -44.0),
                        (28.0 + stir, -6.0),
                        (14.0 + stir, -11.0),
                        (0.0 + stir, -5.0),
                        (-14.0 + stir, -11.0),
                    ],
                    0.16,
                ),
            );
            p.shade(GLOVE_S, &sheet, &ell_r(24.0, -46.0, 9.0, 50.0, 0.0));
            for x in [-11.0, 2.0] {
                p.line(
                    &[(x * 0.7, -76.0), (x, -44.0), (x * 1.3 + stir, -14.0)],
                    2.0,
                    GLOVE_S,
                );
            }
            // a rope round the middle, in a bow
            p.line(&[(-24.0, -48.0), (0.0, -43.0), (24.0, -48.0)], 5.0, INK);
            p.line(&[(-24.0, -48.0), (0.0, -43.0), (24.0, -48.0)], 2.4, RED);
            p.at(0.0, -30.0, 0.0, 0.8, 0.8, |p| ribbon(p, RED));
            return;
        }
        if stage >= 2 {
            for x in [-6.5, 6.5] {
                p.path(&[vec2(x, -6.0), vec2(x, -26.0)], 11.0, INK);
                p.path(&[vec2(x, -6.0), vec2(x, -26.0)], 7.0, BRONZE);
            }
        }
        for x in [-7.0, 7.0] {
            let boot = p.sh1(BRONZE, 2.0, ell(x, -5.0, 9.0, 6.0));
            p.shade(BRONZE_S, &boot, &rr(x - 10.0, -3.0, 20.0, 6.0, 0.0));
        }
        if stage >= 3 {
            let body = p.sh1(
                BRONZE,
                2.4,
                blob(
                    &[
                        (-13.0, -52.0),
                        (13.0, -52.0),
                        (17.0, -34.0),
                        (15.0, -20.0),
                        (-15.0, -20.0),
                        (-17.0, -34.0),
                    ],
                    0.15,
                ),
            );
            p.shade(BRONZE_S, &body, &ell_r(15.0, -34.0, 6.0, 22.0, 0.0));
            p.line(
                &[(-10.0, -28.0), (-10.5, -38.0), (-8.0, -47.0)],
                2.4,
                BRONZE_L,
            );
        }
        if stage >= 4 {
            for s in [-1.0, 1.0] {
                let arm = [(s * 12.0, -49.0), (s * 22.0, -62.0), (s * 16.0, -78.0)];
                p.line(&arm, 10.0, INK);
                p.line(&arm, 6.0, BRONZE);
            }
            let basket = p.sh1(
                BRONZE_L,
                2.2,
                poly(&[(-23.0, -92.0), (23.0, -92.0), (17.0, -76.0), (-17.0, -76.0)]),
            );
            p.shade(BRONZE, &basket, &rr(-30.0, -83.0, 60.0, 12.0, 0.0));
        }
    });
}

/// Paper lanterns on a line between two high places.
pub fn lanterns(p: &mut Pen, a: Vec2, b: Vec2, n: usize) {
    let at = |u: f32| a + (b - a) * u + vec2(0.0, 4.0 * u * (1.0 - u) * 20.0);
    let line: Vec<Vec2> = (0..=12).map(|i| at(i as f32 / 12.0)).collect();
    p.path(&line, 2.6, INK);
    for i in 0..n {
        let q = at((i as f32 + 0.5) / n as f32);
        let sway = trig::sin(p.t * 1.6 + i as f32 * 1.3) * 0.14;
        let color = [RED, TEAL, BLUE, RED_L][i % 4];
        p.at(q.x, q.y, sway, 1.0, 1.0, |p| {
            let ball = p.sh1(GLOW, 1.9, ell(0.0, 13.0, 9.6, 10.6));
            for y in [2.6, 23.4] {
                p.shade(color, &ball, &rr(-12.0, y - 3.4, 24.0, 6.8, 0.0));
            }
            for x in [-3.6, 3.6] {
                p.path(
                    &[vec2(x, 5.0), vec2(x * 1.3, 13.0), vec2(x, 21.0)],
                    1.1,
                    color,
                );
            }
        });
    }
}

/// Flags on a line between two roofs.
pub fn bunting(p: &mut Pen, a: Vec2, b: Vec2, n: usize) {
    let sag = 26.0;
    let at = |u: f32| a + (b - a) * u + vec2(0.0, 4.0 * u * (1.0 - u) * sag);
    let line: Vec<Vec2> = (0..=12).map(|i| at(i as f32 / 12.0)).collect();
    p.path(&line, 2.6, INK);
    for i in 0..n {
        let q = at((i as f32 + 0.5) / n as f32);
        let flap = trig::sin(p.t * 3.2 + i as f32 * 1.3) * 0.16;
        let color = [RED, GOLD, TEAL, CREAM, BLUE][i % 5];
        p.at(q.x, q.y, flap, 1.0, 1.0, |p| {
            p.sh1(color, 1.7, poly(&[(-8.0, 0.0), (8.0, 0.0), (0.0, 17.0)]));
        });
    }
}
