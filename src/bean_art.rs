//! The skybean as it is drawn: the plot that waits for it, the bean with its face and the stalk
//! that comes out of it, the same out of the planet on the star map, and the picture of it in
//! flower. The bean gets rounder as it is fed, and each hoop it was given goes up with the stalk.

use crate::bean::{GROWTHS, SHOOTS};
use crate::crop_art::picked;
use crate::folk_art::{Act, Folk, Who, folk};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::{Crop, World};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

pub const SKIN: Color = Color::hex(0xc75a72);
pub const SKIN_S: Color = Color::hex(0x9c3f58);
const SKIN_L: Color = Color::hex(0xe794a2);
const SPOT: Color = Color::hex(0x7b2f49);
const STEM: Color = Color::hex(0x7fb04a);
const STEM_S: Color = Color::hex(0x5a8a34);
const STEM_L: Color = Color::hex(0xb4d778);
const VINE: Color = Color::hex(0xa3cb5c);
const CLOUD: Color = Color::hex(0xfbf6ec);
const CLOUD_S: Color = Color::hex(0xdcd3e2);
const PETAL: Color = Color::hex(0xf7a8b8);
const GLOW: Color = Color::hex(0xffe3a1);

/// How far it reaches from its foot, cloud and all.
pub const TALL: f32 = 580.0;

/// How high the stalk is after each growth. The last is up in space, where nobody on the ground
/// sees it.
const HIGH: [f32; GROWTHS + 1] = [16.0, 92.0, 208.0, 344.0, 486.0, 486.0];
/// How round the bean is.
const ROUND: [f32; GROWTHS + 1] = [19.0, 24.0, 31.0, 37.0, 42.0, 46.0];
/// How far up the stalk each hoop ends, once all of them are on.
const HOOPS: [f32; GROWTHS] = [452.0, 372.0, 286.0, 196.0, 104.0];

/// How it stands.
#[derive(Clone, Copy)]
pub struct Show {
    pub came: bool,
    pub planted: bool,
    pub grown: u32,
    /// How far up it has shot since it last grew, 0 to 1.
    pub up: f32,
    /// How much it has had of what it wants, 0 to 1.
    pub fed: f32,
    pub gulp: f32,
    pub hoops: [f32; GROWTHS],
    pub look: (f32, f32),
    /// Lanterns that hang on it.
    pub lights: u32,
}

impl Show {
    pub const PLOT: Show = Show {
        came: false,
        planted: false,
        grown: 0,
        up: 1.0,
        fed: 0.0,
        gulp: 0.0,
        hoops: [0.0; GROWTHS],
        look: (0.0, 0.0),
        lights: 0,
    };

    pub fn of(w: &World) -> Show {
        let bean = &w.bean;
        let (had, wants) = w.bean_had();
        let e = w
            .bean_at()
            .map_or(Vec2::ZERO, |at| w.globe().delta(at, w.farmer.pos));
        let look = if e.length() < 260.0 {
            let way = e.normalized();
            (way.x * 0.9, way.y * 0.9)
        } else {
            (trig::sin(w.clock as f32 / 150.0) * 0.5, -0.2)
        };
        Show {
            came: bean.came,
            planted: bean.planted,
            grown: bean.grown,
            up: (w.bean_since / SHOOTS).min(1.0),
            fed: had as f32 / wants.max(1) as f32,
            gulp: w.bean_gulp,
            hoops: bean.hoops,
            look,
            lights: w.bean_lights(),
        }
    }

    /// How high the stalk is just now.
    fn high(&self) -> f32 {
        let to = HIGH[self.grown.min(GROWTHS as u32) as usize];
        let from = HIGH[self.grown.saturating_sub(1).min(GROWTHS as u32) as usize];
        // up it goes, too far, and back a little
        let u = self.up;
        let k = if u >= 1.0 {
            1.0
        } else {
            1.0 - (1.0 - u) * (1.0 - u) * trig::cos(u * PI * 3.2)
        };
        from + (to - from) * k
    }
}

/// Where the middle of the stalk is, so high up: it winds, and sways in the wind.
fn stalk_x(y: f32, t: f32) -> f32 {
    let wind = trig::sin(t * 0.7) * 5.0 * (y / 480.0) * (y / 480.0);
    trig::sin(y / 58.0) * 9.0 * (y / 90.0).min(1.0) + wind
}

/// Half as wide as the stalk is at a height, of so high a one.
fn half(y: f32, high: f32) -> f32 {
    let foot = 4.0 + high * 0.034;
    foot * (1.0 - 0.55 * (y / high.max(1.0)))
}

/// A leaf that points right, about where it hangs on.
fn leaf(p: &mut Pen, size: f32) {
    let k = size;
    let out = p.sh1(
        STEM,
        2.4,
        blob(
            &[
                (0.0, 0.0),
                (0.24 * k, -0.33 * k),
                (0.62 * k, -0.3 * k),
                (1.0 * k, 0.05 * k),
                (0.6 * k, 0.24 * k),
                (0.2 * k, 0.22 * k),
            ],
            0.17,
        ),
    );
    p.shade(STEM_S, &out, &ell(0.5 * k, 0.32 * k, 0.6 * k, 0.24 * k));
    p.line(
        &[
            (0.06 * k, -0.02 * k),
            (0.45 * k, -0.08 * k),
            (0.84 * k, 0.03 * k),
        ],
        2.0,
        STEM_L,
    );
}

/// A lantern on a string, lit.
fn lantern(p: &mut Pen, x: f32, y: f32, k: usize) {
    let swing = trig::sin(p.t * 1.3 + k as f32 * 1.9) * 0.14;
    p.at(x, y, swing, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(0.0, 13.0)], 2.2, INK);
        p.fill_a(GLOW, 0.3, &ell(0.0, 25.0, 22.0, 22.0));
        p.sh1(GLOW, 2.0, ell(0.0, 25.0, 9.0, 11.0));
        p.sh1(RED, 1.6, rr(-7.0, 11.0, 14.0, 5.0, 2.0));
        p.sh1(RED, 1.6, rr(-6.0, 34.0, 12.0, 4.0, 2.0));
    });
}

/// A pod, for whoever carries things.
fn pod(p: &mut Pen, x: f32, y: f32, turn: f32) {
    p.at(x, y, turn, 1.0, 1.0, |p| {
        let out = p.sh1(
            VINE,
            2.2,
            blob(
                &[
                    (0.0, 0.0),
                    (8.0, 14.0),
                    (7.0, 34.0),
                    (0.0, 46.0),
                    (-6.0, 32.0),
                    (-5.0, 12.0),
                ],
                0.17,
            ),
        );
        p.shade(STEM_S, &out, &ell(8.0, 26.0, 5.0, 26.0));
        for i in 0..3 {
            p.line(
                &[
                    (-3.0, 13.0 + i as f32 * 10.0),
                    (3.0, 12.0 + i as f32 * 10.0),
                ],
                1.8,
                STEM_S,
            );
        }
    });
}

/// The stalk with all that hangs on it, up out of the bean.
fn stalk(p: &mut Pen, o: &Show, foot: f32) {
    let t = p.t;
    let high = o.high();
    let n = ((high / 26.0) as usize).max(3);
    let on = |y: f32| vec2(stalk_x(y, t), -foot - y);
    let grown = o.grown.min(GROWTHS as u32) as usize;
    // leaves to the left and to the right by turns, those on the far side first
    let leaves: Vec<(f32, f32)> = (0..12)
        .map(|i| (34.0 + i as f32 * 41.0, if i % 2 == 0 { -1.0 } else { 1.0 }))
        .filter(|&(y, _)| y < high - 12.0)
        .collect();
    let size = |y: f32| (15.0 + high * 0.085) * (1.0 - 0.4 * y / high.max(1.0));
    let flap = |y: f32| trig::sin(t * 1.1 + y) * 0.07;
    for &(y, _) in leaves.iter().filter(|l| l.1 < 0.0) {
        let q = on(y);
        p.at(q.x, q.y, 0.16 + flap(y), -1.0, 1.0, |p| leaf(p, size(y)));
    }
    let mut out: Vec<Vec2> = (0..=n)
        .map(|i| {
            let y = high * i as f32 / n as f32;
            on(y) - vec2(half(y, high), 0.0)
        })
        .collect();
    out.extend((0..=n).rev().map(|i| {
        let y = high * i as f32 / n as f32;
        on(y) + vec2(half(y, high), 0.0)
    }));
    p.sh1(STEM, 2.8, out);
    // its shaded side
    let dark: Vec<Vec2> = (0..=n)
        .map(|i| {
            let y = high * i as f32 / n as f32;
            on(y) + vec2(half(y, high) * 0.55, 0.0)
        })
        .collect();
    p.path(&dark, half(0.0, high) * 0.42, STEM_S);
    // a second one that winds round it, where it comes to the front
    if high > 60.0 {
        let turn = 30.0;
        let mut y = 20.0;
        while y + turn * PI < high {
            let run: Vec<Vec2> = (0..=6)
                .map(|i| {
                    let a = i as f32 / 6.0 * PI;
                    let y = y + a * turn;
                    on(y) - vec2(trig::cos(a) * (half(y, high) + 1.5), 0.0)
                })
                .collect();
            let w = 3.0 + half(y, high) * 0.42;
            p.path(&run, w + 4.4, INK);
            p.path(&run, w, VINE);
            y += turn * TAU;
        }
    }
    // the hoops it was given, each as clean as it was welded
    for (i, &clean) in o.hoops.iter().enumerate().take(grown) {
        // the oldest is the highest, and all of them are lower on a shorter one
        let y = HOOPS[i]
            - (HIGH[GROWTHS] - HIGH[grown]) * if grown < 4 { 1.0 } else { 0.0 }
            - (HIGH[grown] - high).max(0.0);
        let y = y.max(12.0 + 16.0 * (grown - 1 - i) as f32);
        let q = on(y);
        let r = half(y, high) + 3.0;
        let band = p.sh1(STEEL, 2.2, rr(q.x - r, q.y - 5.0, r * 2.0, 11.0, 4.0));
        p.shade(STEEL_S, &band, &rr(q.x + r * 0.2, q.y - 8.0, r, 20.0, 0.0));
        p.fill(GLOVE, &ell(q.x - r * 0.45, q.y - 1.0, 2.2, 1.6));
        if clean < 0.7 {
            // that one wears a plaster
            p.at(q.x, q.y, -0.5, 1.0, 1.0, |p| {
                p.sh1(SKIN_L, 1.4, rr(-8.0, -3.0, 16.0, 6.0, 3.0));
            });
        }
    }
    for &(y, _) in leaves.iter().filter(|l| l.1 > 0.0) {
        let q = on(y);
        p.at(q.x, q.y, -0.16 - flap(y), 1.0, 1.0, |p| leaf(p, size(y)));
    }
    if grown >= 3 && o.up >= 1.0 {
        for (y, side) in [(128.0, -1.0), (250.0, 1.0), (292.0, -1.0)] {
            let q = on(y) + vec2(side * (half(y, high) + 3.0), 0.0);
            pod(p, q.x, q.y, side * -0.3 + trig::sin(t + y) * 0.05);
        }
    }
    for k in 0..o.lights as usize {
        let (y, side) = [(168.0, 1.0), (126.0, -1.0), (332.0, 1.0), (374.0, -1.0)][k % 4];
        if y < high {
            let q = on(y) + vec2(side * (half(y, high) + size(y) * 0.62), 2.0);
            lantern(p, q.x, q.y, k);
        }
    }
    let top = on(high);
    if grown < 4 {
        // a tip that still curls
        let k = 0.55 + grown as f32 * 0.16;
        let nod = trig::sin(t * 1.4) * 0.08;
        p.at(top.x, top.y + 4.0, nod, k, k, |p| {
            let curl = [
                (0.0, 0.0),
                (2.0, -16.0),
                (14.0, -24.0),
                (24.0, -15.0),
                (17.0, -7.0),
                (11.0, -13.0),
            ];
            p.line(&curl, 12.0, INK);
            p.line(&curl, 7.0, VINE);
            p.at(-1.0, -5.0, 0.5, -1.0, 1.0, |p| leaf(p, 25.0));
        });
    } else {
        // and then it is in the clouds
        cloud(p, top.x, top.y - 4.0, 1.0);
        if o.grown as usize >= GROWTHS {
            petals(p, top.x, top.y);
        }
    }
}

/// The one cloud over Roundabout, with a stalk through it.
fn cloud(p: &mut Pen, x: f32, y: f32, k: f32) {
    let drift = trig::sin(p.t * 0.4) * 4.0;
    p.at(x + drift, y, 0.0, k, k, |p| {
        p.sh(
            CLOUD,
            2.8,
            &[
                ell(-50.0, 4.0, 34.0, 21.0),
                ell(-14.0, -14.0, 38.0, 30.0),
                ell(32.0, -7.0, 36.0, 26.0),
                ell(64.0, 8.0, 24.0, 15.0),
                ell(6.0, 10.0, 58.0, 17.0),
            ],
        );
        p.fill(CLOUD_S, &ell(4.0, 19.0, 62.0, 7.0));
    });
}

/// What falls from the flower far above, a petal now and then.
fn petals(p: &mut Pen, x: f32, y: f32) {
    let t = p.t;
    for i in 0..5 {
        let u = (t * 0.09 + i as f32 * 0.2).fract();
        let side = trig::sin(t * 1.4 + i as f32 * 2.0) * 26.0;
        let at = vec2(
            x + (i as f32 - 2.0) * 44.0 + side,
            y + 30.0 + u * (-y - 20.0),
        );
        let turn = trig::sin(t * 1.4 + i as f32 * 2.0 + 0.8) * 0.9;
        let k = (u * 9.0).min((1.0 - u) * 9.0).min(1.0);
        p.at(at.x, at.y, turn, k, k, |p| {
            p.sh1(PETAL, 1.6, ell(0.0, 0.0, 8.0, 4.6));
        });
    }
}

/// The bean itself, half out of the ground: its face says how it is.
fn bulb(p: &mut Pen, o: &Show) -> f32 {
    let t = p.t;
    let full = o.fed >= 1.0 && (o.grown as usize) < GROWTHS;
    let r = ROUND[o.grown.min(GROWTHS as u32) as usize]
        * (1.0 + 0.2 * o.fed)
        * (1.0 + 0.1 * trig::sin(o.gulp * PI));
    // full to bursting it trembles
    let shake = if full { trig::sin(t * 34.0) * 1.1 } else { 0.0 };
    let breath = 1.0 + trig::sin(t * 1.5) * 0.018;
    p.at(shake, -r * 0.6, 0.0, 1.0 / breath, breath, |p| {
        let skin = p.sh1(SKIN, 3.0, ell(0.0, 0.0, r * 1.16, r));
        p.shade(
            SKIN_S,
            &skin,
            &ell_r(r * 0.7, r * 0.45, r * 0.9, r * 0.8, 0.4),
        );
        for (x, y, s) in [
            (-0.78, -0.3, 0.1),
            (-0.5, -0.66, 0.08),
            (0.62, -0.58, 0.1),
            (0.9, -0.1, 0.07),
            (-0.92, 0.14, 0.07),
        ] {
            p.fill(SPOT, &ell_r(x * r, y * r, s * r * 1.3, s * r, 0.5));
        }
        p.line(
            &[(-0.72 * r, -0.52 * r), (-0.46 * r, -0.76 * r)],
            3.0,
            SKIN_L,
        );
        let open = if o.up < 1.0 { 1.0 } else { blink(t, 5) };
        for side in [-1.0, 1.0] {
            p.eye(
                side * r * 0.3,
                -r * 0.22,
                r * 0.23,
                r * 0.31,
                if full { (0.0, -0.8) } else { o.look },
                open,
            );
            p.fill_a(
                SKIN_L,
                0.8,
                &ell(side * r * 0.72, r * 0.1, r * 0.17, r * 0.1),
            );
        }
        if o.gulp > 0.2 {
            p.oh(0.0, r * 0.24, r * 0.32, r * 0.34);
        } else if full {
            // cheeks full, mouth shut
            p.smile(0.0, r * 0.2, r * 0.3, -r * 0.08);
        } else if o.fed > 0.02 || o.grown > 0 {
            p.grin(0.0, r * 0.14, r * 0.56, r * 0.3);
        } else {
            p.smile(0.0, r * 0.18, r * 0.44, r * 0.12);
        }
    });
    // the ground it sits in
    for (x, y, rx, ry) in [
        (-r * 0.8, 0.0, r * 0.6, 7.0),
        (r * 0.72, 1.0, r * 0.64, 7.5),
        (0.0, 4.0, r * 0.9, 7.0),
    ] {
        p.sh1(SOIL, 2.2, ell(x, y, rx, ry));
    }
    for (x, y, rx) in [
        (-r * 0.6, 0.6, r * 0.56),
        (r * 0.5, 1.6, r * 0.7),
        (0.0, 3.4, r * 0.86),
    ] {
        p.fill(SOIL, &ell(x, y, rx, 6.4));
    }
    r
}

/// The plot, about the middle of its foot, and whatever has become of it.
pub fn plant(p: &mut Pen, o: &Show) {
    p.shadow(3.0, 3.0, 66.0, 15.0);
    let bed = p.sh1(SOIL_WET, 2.6, ell(0.0, 1.0, 58.0, 16.0));
    p.shade(SOIL, &bed, &ell(-6.0, -3.0, 50.0, 12.0));
    if o.planted {
        let r = ROUND[o.grown.min(GROWTHS as u32) as usize];
        stalk(p, o, r * 1.2);
        bulb(p, o);
    } else if o.came {
        parcel(p);
    }
    // a ring of pebbles, to keep off whoever means well
    for i in 0..9 {
        let a = PI * (0.06 + i as f32 * 0.11);
        let (s, c) = trig::sin_cos(a);
        let size = 6.0 + (i * 5 % 4) as f32;
        let (x, y) = (c * 57.0, 2.0 + s * 15.0);
        p.sh1(ROCK, 2.0, ell(x, y, size, size * 0.72));
        p.fill(GLASS, &ell(x - 2.0, y - 2.0, 2.0, 1.4));
    }
    if !o.planted && !o.came {
        // a board that says that something is still to come
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -34.0)], 9.0, INK);
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -34.0)], 4.6, WOOD_S);
        let board = p.sh1(WOOD, 2.6, rr(-27.0, -66.0, 54.0, 36.0, 6.0));
        p.shade(WOOD_S, &board, &rr(-30.0, -37.0, 60.0, 10.0, 0.0));
        let mark = letters::outlines(Face::Loud, 0.0, -39.0, 27.0, "?");
        let xs = mark.iter().flatten().map(|q| q.x);
        let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
        for out in mark {
            let out: Vec<Vec2> = out
                .iter()
                .map(|q| vec2(q.x - (lo + hi) / 2.0, q.y))
                .collect();
            p.fill(INK, &out);
        }
    }
}

/// One bean, in brown paper and string, and it looks out.
fn parcel(p: &mut Pen) {
    let hop = bounce(p.t * 0.8) * 4.0;
    p.at(0.0, -hop, trig::sin(p.t * 5.0) * 0.02, 1.0, 1.0, |p| {
        p.at(0.0, -40.0, 0.0, 1.0, 1.0, |p| {
            let skin = p.sh1(SKIN, 2.6, ell(0.0, 0.0, 23.0, 20.0));
            p.shade(SKIN_S, &skin, &ell(14.0, 8.0, 16.0, 16.0));
            p.fill(SPOT, &ell_r(-14.0, -10.0, 3.0, 2.2, 0.5));
            for side in [-1.0, 1.0] {
                p.eye(side * 7.0, -4.0, 5.4, 7.0, (0.0, 0.4), blink(p.t, 5));
            }
        });
        let card = p.sh1(WOOD, 2.8, rr(-31.0, -34.0, 62.0, 36.0, 4.0));
        p.shade(WOOD_S, &card, &rr(12.0, -40.0, 24.0, 50.0, 0.0));
        p.path(&[vec2(0.0, -33.0), vec2(0.0, 1.0)], 5.0, RED);
        p.path(&[vec2(-30.0, -17.0), vec2(30.0, -17.0)], 5.0, RED);
        for side in [-1.0, 1.0] {
            p.sh1(RED, 1.8, ell_r(side * 7.0, -22.0, 7.0, 4.0, side * -0.5));
        }
    });
}

/// It on the farm, with a sign that says how much it has had.
pub fn on_farm(w: &World, p: &mut Pen, q: Vec2) {
    let show = Show::of(w);
    p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| plant(p, &show));
    if !show.planted || w.in_flower() {
        return;
    }
    let (x, y) = (q.x + 88.0, q.y + 4.0);
    p.shadow(x + 2.0, y, 15.0, 4.0);
    p.path(&[vec2(x, y), vec2(x, y - 34.0)], 9.0, INK);
    p.path(&[vec2(x, y), vec2(x, y - 34.0)], 4.6, WOOD_S);
    let full = w.wants_a_hoop();
    p.sh1(
        if full { GOLD_L } else { CREAM },
        2.4,
        rr(x - 33.0, y - 74.0, 66.0, 42.0, 9.0),
    );
    if full {
        hoop(p, x, y - 53.0);
        return;
    }
    // what it lacks most, and how full it is of all of it
    let lacks = w.bean_lacks();
    let most = Crop::ALL
        .into_iter()
        .rev()
        .max_by_key(|&c| lacks[c as usize]);
    if let Some(crop) = most {
        p.at(x - 17.0, y - 46.0, 0.0, 0.62, 0.62, |p| picked(p, crop));
        letters::text(
            p.d,
            Face::Loud,
            x - 3.0,
            y - 50.0,
            17.0,
            INK,
            &lacks[crop as usize].to_string(),
        );
    }
    p.sh1(GLOVE_S, 1.4, rr(x - 26.0, y - 44.0, 52.0, 6.0, 3.0));
    let wide = 52.0 * show.fed;
    if wide > 3.0 {
        p.fill(LEAF, &rr(x - 26.0, y - 44.0, wide, 6.0, 3.0));
    }
}

/// A hoop with a gap in it.
pub fn hoop(p: &mut Pen, x: f32, y: f32) {
    let ring: Vec<Vec2> = (0..=18)
        .map(|i| {
            let (s, c) = trig::sin_cos(0.32 + i as f32 / 18.0 * (TAU - 0.64));
            vec2(x + s * 16.0, y - c * 11.0)
        })
        .collect();
    p.path(&ring, 9.0, INK);
    p.path(&ring, 5.0, STEEL);
    for (dx, dy) in [(0.0, -20.0), (-6.0, -18.0), (6.0, -18.0)] {
        p.line(&[(x + dx * 0.4, y - 13.0), (x + dx, y + dy)], 2.2, FLAME);
    }
}

/// The weld, close up: the bean's own belly, and the hoop whose ends are to meet.
pub fn close_up(p: &mut Pen, t: f32) {
    p.d.clear(SKIN);
    p.fill(
        SKIN_S,
        &blob(
            &[
                (-60.0, 610.0),
                (320.0, 650.0),
                (760.0, 600.0),
                (1340.0, 640.0),
                (1340.0, 820.0),
                (-60.0, 820.0),
            ],
            0.17,
        ),
    );
    for (x, y, s) in [
        (120.0, 90.0, 34.0),
        (300.0, 150.0, 22.0),
        (1010.0, 120.0, 38.0),
        (1190.0, 60.0, 22.0),
        (180.0, 690.0, 24.0),
        (930.0, 690.0, 30.0),
    ] {
        p.fill(SPOT, &ell_r(x, y, s * 1.4, s, 0.4));
    }
    // it breathes in
    let puff = trig::sin(t * 2.0) * 3.0;
    p.fill(
        INK,
        &rr(-40.0, 212.0 - puff, 1360.0, 396.0 + puff * 2.0, 0.0),
    );
    p.fill(
        STEEL,
        &rr(-40.0, 220.0 - puff, 1360.0, 380.0 + puff * 2.0, 0.0),
    );
    p.fill(STEEL_S, &rr(-40.0, 520.0, 1360.0, 80.0 + puff, 0.0));
    p.fill(GLASS, &rr(-40.0, 246.0 - puff, 1360.0, 22.0, 0.0));
    for x in [90.0, 250.0, 410.0, 870.0, 1030.0, 1190.0] {
        for y in [310.0, 480.0] {
            p.sh1(STEEL_S, 5.0, ell(x, y, 20.0, 20.0));
            p.fill(GLOVE, &ell_r(x - 6.0, y - 6.0, 6.0, 4.0, -0.6));
        }
    }
}

/// The stalk as it comes out of a planet, seen from space: `c` and `r` are the planet's.
pub fn from_space(p: &mut Pen, grown: u32, c: Vec2, r: f32) {
    if grown == 0 {
        return;
    }
    let t = p.t;
    let long = r * [0.0, 0.14, 0.3, 0.5, 0.74, 0.86][grown.min(GROWTHS as u32) as usize];
    let foot = 0.62;
    let on = |u: f32| {
        // up and over to the right, as if it would like to see the next one
        let a = foot + u * u * 0.3 * long / r;
        let (s, co) = trig::sin_cos(a);
        let out = r * 0.96 + long * u;
        let side = trig::sin(u * 7.0) * r * 0.025 * (long / r).min(1.0);
        c + vec2(s, -co) * out + vec2(co, s) * side
    };
    let line: Vec<Vec2> = (0..=10).map(|i| on(i as f32 / 10.0)).collect();
    let w = r * (0.03 + 0.012 * grown as f32);
    p.path(&line, w + 4.0, INK);
    p.path(&line, w, STEM);
    let n = grown.min(4) + 1;
    for i in 1..n {
        let u = i as f32 / n as f32;
        let q = on(u);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        p.at(q.x, q.y, 0.5 - side * 0.3, side, 1.0, |p| leaf(p, r * 0.15));
    }
    let top = on(1.0);
    let k = r / 101.0;
    if grown == 4 {
        // a bud
        let nod = 0.6 + trig::sin(t * 1.2) * 0.06;
        p.at(top.x, top.y, nod, k, k, |p| {
            p.sh1(
                PETAL,
                2.2,
                blob(
                    &[
                        (-9.0, 0.0),
                        (-11.0, -14.0),
                        (0.0, -30.0),
                        (11.0, -14.0),
                        (9.0, 0.0),
                    ],
                    0.17,
                ),
            );
            p.sh1(STEM, 2.0, ell(0.0, -2.0, 11.0, 7.0));
        });
    } else if grown as usize >= GROWTHS {
        let glow = 40.0 + trig::sin(t * 2.0) * 3.0;
        p.at(top.x, top.y, 0.0, k, k, |p| {
            p.fill_a(GLOW, 0.22, &ell(0.0, 0.0, glow, glow));
            blossom(p, 27.0, t * 0.1, 1.0, false);
        });
    }
}

/// The flower from the front: a petal for every crop there is, so far open.
fn blossom(p: &mut Pen, r: f32, turn: f32, open: f32, close: bool) {
    let ink = if close { 5.0 } else { 1.6 };
    let colors = [
        Color::hex(0xf4bf4f),
        Color::hex(0xe0634e),
        Color::hex(0x7cc6e4),
        Color::hex(0xf28fb2),
        Color::hex(0xb9dc55),
        Color::hex(0xe9b3e6),
        Color::hex(0x4fb0a5),
        Color::hex(0xe08a4a),
        Color::hex(0x5d8fdc),
        Color::hex(0xd8efb0),
    ];
    // every other one lies behind
    for pass in 0..2 {
        for i in (0..10).filter(|i| i % 2 == pass) {
            let a = turn + i as f32 * TAU / 10.0;
            let long = r * (0.45 + 0.55 * open);
            let wide = r * (0.13 + 0.13 * open);
            p.at(0.0, 0.0, a, 1.0, 1.0, |p| {
                let out = p.sh1(
                    colors[i],
                    ink,
                    blob(
                        &[
                            (0.0, 0.0),
                            (wide, -long * 0.5),
                            (wide * 0.86, -long * 0.86),
                            (0.0, -long),
                            (-wide * 0.86, -long * 0.86),
                            (-wide, -long * 0.5),
                        ],
                        0.17,
                    ),
                );
                if close {
                    p.shade(
                        mix(colors[i], INK, 0.16),
                        &out,
                        &ell(wide * 0.9, -long * 0.5, wide * 0.7, long * 0.6),
                    );
                    if open > 0.9 {
                        // what it is of, further out where another petal lies over it
                        let (k, far) = if pass == 0 { (0.8, 0.8) } else { (1.0, 0.66) };
                        let k = k * r / 118.0;
                        p.at(0.0, -long * far, -a, k, k, |p| picked(p, Crop::ALL[i]));
                    }
                }
            });
        }
    }
    let heart = r * (0.2 + 0.1 * open);
    p.sh1(GOLD, ink, ell(0.0, 0.0, heart, heart));
    p.fill(
        GOLD_L,
        &ell(-heart * 0.2, -heart * 0.25, heart * 0.66, heart * 0.6),
    );
}

/// When the flower lets its seed go, how long that flies, and where it comes to rest.
const SEED_GOES: f32 = 3.4;
const SEED_FLIES: f32 = 2.4;
const SEED_AT: Vec2 = vec2(424.0, 70.0);

/// The one seed it sends off. Where that comes to rest a planet swells up, as soon as there is
/// one for it: `World::seed_planet`.
fn seed(w: &World, p: &mut Pen, from: Vec2, age: f32, t: f32) {
    let u = (age - SEED_GOES) / SEED_FLIES;
    if u <= 0.0 {
        return;
    }
    p.tag("seed", 0);
    let there = age - SEED_GOES - SEED_FLIES;
    if there > 0.0 {
        if let Some(planet) = w.seed_planet() {
            let r = 58.0 * pop((there / 0.9).min(1.0));
            if r > 1.0 {
                crate::space_art::planet(p, w, planet, SEED_AT, r);
            }
            return;
        }
        // a light of its own, a little brighter than any star
        let k = (there / 0.4).min(1.0) * (1.0 + 0.12 * trig::sin(t * 3.0));
        p.fill_a(GLOW, 0.25, &ell(SEED_AT.x, SEED_AT.y, 26.0 * k, 26.0 * k));
        for turn in 0..2 {
            let (long, thin) = (19.0 * k, 4.6 * k);
            let ray = [
                vec2(-long, 0.0),
                vec2(0.0, -thin),
                vec2(long, 0.0),
                vec2(0.0, thin),
            ];
            p.at(
                SEED_AT.x,
                SEED_AT.y,
                turn as f32 * PI / 2.0,
                1.0,
                1.0,
                |p| p.fill(GOLD_L, &ray),
            );
        }
        return;
    }
    // it floats up under its tuft, in a wide bow, and grows small in the distance
    let v = u * u * (3.0 - 2.0 * u);
    let over = vec2(560.0, 40.0);
    let start = from;
    let at = start * ((1.0 - v) * (1.0 - v)) + over * (2.0 * v * (1.0 - v)) + SEED_AT * (v * v);
    let k = 1.5 - 1.1 * v;
    p.at(at.x, at.y, trig::sin(age * 3.0) * 0.18, k, k, |p| {
        p.path(&[vec2(0.0, -4.0), vec2(0.0, -30.0)], 3.4, INK);
        for i in 0..7 {
            let a = -PI / 2.0 + (i as f32 - 3.0) * 0.36;
            let tip = vec2(0.0, -28.0) + Vec2::from_angle(a) * 22.0;
            p.path(&[vec2(0.0, -28.0), tip], 5.0, INK);
            p.path(&[vec2(0.0, -28.0), tip], 2.2, CREAM);
            p.sh1(CREAM, 1.8, ell(tip.x, tip.y, 4.6, 4.6));
        }
        p.sh1(SKIN, 2.6, ell(0.0, 6.0, 11.0, 14.0));
        for side in [-1.0, 1.0] {
            p.eye_ink(side * 4.2, 3.0, 3.6, 5.0, (-0.5, -0.6), 1.0, 1.4);
        }
        p.smile(0.0, 11.0, 6.0, 2.4);
    });
}

/// All of them up on the stalk, among the planets, as it opens.
pub fn flower(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let age = w.scene_age as f32 / 60.0;
    let mut p = Pen::new(d, t);
    crate::launch::stars(&mut p, w.clock as f32 * 0.05);
    for (planet, c, r) in [
        (0, vec2(116.0, 208.0), 40.0),
        (1, vec2(268.0, 96.0), 54.0),
        (3, vec2(1010.0, 104.0), 64.0),
        (4, vec2(1170.0, 260.0), 56.0),
    ] {
        p.tag("planet", planet);
        let c = c + vec2(0.0, trig::sin(t * 0.7 + planet as f32 * 2.0) * 3.0);
        crate::space_art::planet(&mut p, w, planet, c, r);
    }
    p.tag("planet", MAIN);
    crate::space_art::globe(
        &mut p,
        MAIN,
        vec2(640.0, 886.0),
        262.0,
        w.map_open as f32 / 60.0,
        None,
        false,
        &[],
    );
    let middle = vec2(640.0, 232.0);
    let open = pop(((age - 0.9) / 0.9).clamp(0.0, 1.0)).clamp(0.0, 1.12);
    // its light, out over everything
    p.tag("light", 0);
    let shine = ((age - 1.2) / 0.8).clamp(0.0, 1.0);
    if shine > 0.0 {
        for i in 0..12 {
            let a = t * 0.12 + i as f32 * TAU / 12.0;
            let (far, wide) = (760.0 * shine, 0.085);
            let ray = [
                middle,
                middle + Vec2::from_angle(a - wide) * far,
                middle + Vec2::from_angle(a + wide) * far,
            ];
            p.fill_a(GLOW, 0.13, &ray);
        }
        p.fill_a(GLOW, 0.2 * shine, &ell(middle.x, middle.y, 232.0, 232.0));
    }
    // the stalk, and four leaves to stand on
    p.tag("bean", 0);
    let stem: Vec<Vec2> = (0..=12)
        .map(|i| {
            let u = i as f32 / 12.0;
            vec2(640.0 + trig::sin(u * 9.0) * 15.0, 660.0 - u * 400.0)
        })
        .collect();
    let seats = [
        (vec2(634.0, 560.0), -1.0, 390.0),
        (vec2(648.0, 566.0), 1.0, 390.0),
        (vec2(634.0, 452.0), -1.0, 212.0),
        (vec2(648.0, 456.0), 1.0, 212.0),
    ];
    for (i, &(at, side, long)) in seats.iter().enumerate() {
        let dip = trig::sin(t * 1.2 + i as f32) * 0.012;
        p.at(at.x, at.y, side * dip, side, 1.0, |p| {
            let out = p.sh1(
                STEM,
                4.0,
                blob(
                    &[
                        (0.0, 0.0),
                        (long * 0.3, -14.0),
                        (long * 0.75, -12.0),
                        (long, 6.0),
                        (long * 0.7, 40.0),
                        (long * 0.25, 30.0),
                    ],
                    0.17,
                ),
            );
            p.shade(STEM_S, &out, &ell(long * 0.5, 36.0, long * 0.6, 18.0));
            p.line(
                &[(10.0, 6.0), (long * 0.5, 4.0), (long * 0.88, 9.0)],
                4.0,
                STEM_L,
            );
        });
    }
    p.path(&stem, 50.0, INK);
    p.path(&stem, 42.0, STEM);
    let dark: Vec<Vec2> = stem.iter().map(|&q| q + vec2(11.0, 0.0)).collect();
    p.path(&dark, 13.0, STEM_S);
    // whoever helped it up here
    let glad = age > 1.5;
    for (i, (who, x, y)) in [
        (Who::Gasket, 304.0, 562.0),
        (Who::Crumb, 404.0, 562.0),
        (Who::Burr, 874.0, 568.0),
        (Who::Dash, 978.0, 570.0),
        (Who::Blip, 790.0, 458.0),
    ]
    .into_iter()
    .enumerate()
    {
        p.tag("folk", i as u32).at(x, y, 0.0, 1.0, 1.0, |p| {
            folk(
                p,
                &Folk {
                    act: if glad { Act::Dance } else { Act::Gaze },
                    look: ((640.0 - x) / 420.0, -0.8),
                    ..Folk::still(who)
                },
            )
        });
    }
    p.tag("farmer", 0).at(486.0, 456.0, 0.0, 1.0, 1.0, |p| {
        crate::farmer_art::farmer(
            p,
            &crate::farmer_art::Farmer {
                act: if glad {
                    crate::farmer_art::Act::Wave
                } else {
                    crate::farmer_art::Act::None
                },
                overalls: w.town.wears.cloth(),
                ribbon: w.town.owns(crate::Good::Ribbon),
                ..crate::farmer_art::Farmer::STILL
            },
        )
    });
    // and the flower itself: a bud, that swells and then is open
    p.tag("flower", 0);
    let swell = 1.0 + 0.1 * trig::sin((age * 5.0).min(PI * 1.5)).max(0.0);
    p.at(middle.x, middle.y, 0.0, swell, swell, |p| {
        blossom(p, 196.0, trig::sin(t * 0.5) * 0.05, open, true);
        for side in [-1.0, 1.0] {
            let (r, shut) = (0.3 + 0.7 * open.min(1.0), open < 0.5);
            p.eye_ink(
                side * 19.0 * r,
                -8.0,
                14.0 * r,
                19.0 * r,
                (0.0, 0.7),
                if shut { 0.0 } else { blink(t, 3) },
                3.0,
            );
        }
        if open > 0.5 {
            p.grin(0.0, 16.0, 36.0, 19.0);
        }
    });
    seed(w, &mut p, middle, age, t);
    if age > 1.9 {
        p.tag("words", 0);
        letters::inked(
            p.d,
            Face::Loud,
            640.0,
            650.0,
            46.0,
            GOLD_L,
            7.0,
            "The skybean is in flower!",
        );
        letters::inked(
            p.d,
            Face::Plain,
            640.0,
            686.0,
            27.0,
            CREAM,
            5.0,
            if age < SEED_GOES + 1.0 {
                "Every crop, on every farm, grows faster in its light."
            } else if w.seed_planet().is_some() {
                "One seed came to rest, and grew into a planet. All of it is yours."
            } else {
                "And one seed flew off, out among the stars."
            },
        );
    }
    if w.scene_age > crate::bean::OPENS {
        letters::inked(
            p.d,
            Face::Plain,
            1160.0,
            694.0,
            22.0,
            CREAM,
            4.0,
            "{a} Back down",
        );
    }
}

/// For a sheet: every growth beside the next, and how it shoots up, frame by frame.
pub fn sheet(d: &mut DrawList, clock: u32) {
    let t = (clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.d.clear(crate::view::land_of(MAIN).ground);
    let clean = [0.95, 0.5, 0.9, 1.0, 0.8];
    let at = |p: &mut Pen, x: f32, y: f32, o: Show| {
        p.tag("bean", x as u32)
            .at(x, y, 0.0, 0.94, 0.94, |p| plant(p, &o));
    };
    let planted = Show {
        came: true,
        planted: true,
        hoops: clean,
        ..Show::PLOT
    };
    at(&mut p, 80.0, 150.0, Show::PLOT);
    at(
        &mut p,
        80.0,
        290.0,
        Show {
            came: true,
            ..Show::PLOT
        },
    );
    at(
        &mut p,
        80.0,
        430.0,
        Show {
            fed: 0.0,
            ..planted
        },
    );
    at(
        &mut p,
        80.0,
        570.0,
        Show {
            fed: 1.0,
            ..planted
        },
    );
    at(
        &mut p,
        80.0,
        700.0,
        Show {
            gulp: 0.5,
            fed: 0.5,
            ..planted
        },
    );
    for grown in 1..=5u32 {
        at(
            &mut p,
            50.0 + grown as f32 * 205.0,
            690.0,
            Show {
                grown,
                fed: [0.0, 0.0, 1.0, 0.5, 0.0, 0.0][grown as usize],
                lights: [0, 0, 2, 2, 4, 4][grown as usize],
                ..planted
            },
        );
    }
}
