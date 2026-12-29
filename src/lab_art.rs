//! The biology table, drawn: what each quirk looks like on a crop, the germs that carry them,
//! the table with its microscope, its page, and the drop under the lens.

use crate::crop_art::{self, Crop, Plant, RIPE, leaf};
use crate::lab::{FINDS, JARS, PLACES, Quirk, Quirks, ROOM, Said};
use crate::lens::{DROP, Germ, Lens, REACH, WANTED};
use crate::letters::{self, Face as Type};
use crate::life::Find;
use crate::life_art;
use crate::pen::{pal::*, *};
use crate::talk::{pill, tick, wrapped};
use crate::{World, looks};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// The fruit of a crop with a face on it: its middle, and how far it reaches.
pub struct Face {
    x: f32,
    y: f32,
    r: f32,
}

impl Face {
    pub fn at(x: f32, y: f32, r: f32) -> Face {
        Face { x, y, r }
    }
}

const BAND: Color = RED;
const SHOE: Color = Color::hex(0x7a3f8c);

/// The middle of a growing crop's fruit.
fn fruit(kind: Crop) -> (f32, f32) {
    match kind {
        Crop::Melon => (0.0, -11.0),
        Crop::Berry => (-8.0, -20.0),
        Crop::Vine => (4.0, -44.0),
        Crop::Root => (-1.0, -12.0),
        Crop::Stalk => (1.0, -50.0),
        Crop::Cloud => (0.0, -17.0),
        Crop::Bulb => (0.0, -11.0),
        Crop::Tip | Crop::Blue => (12.0, -49.0),
        Crop::Leek => (9.0, -20.0),
    }
}

/// How much larger a crop is for its quirks.
pub fn grown_by(o: &Plant) -> f32 {
    if o.quirks.has(Quirk::Big) {
        [1.0, 1.0, 1.12, 1.26, 1.4][o.stage.min(RIPE) as usize]
    } else {
        1.0
    }
}

/// What lies behind a crop: the light of a glowing one.
pub fn under(p: &mut Pen, o: &Plant) {
    if !o.quirks.has(Quirk::Glowing) || o.stage < 2 {
        return;
    }
    let (x, y) = fruit(o.kind);
    let k = grown_by(o) * [0.0, 0.0, 0.5, 0.8, 1.0][o.stage.min(RIPE) as usize];
    let beat = 1.0 + trig::sin(p.t * 2.2 + o.seed as f32) * 0.05;
    glow(p, x * grown_by(o), y * grown_by(o), 27.0 * k * beat);
}

/// Light round a place, with a few rays that turn slowly.
pub(crate) fn glow(p: &mut Pen, x: f32, y: f32, r: f32) {
    p.fill_a(FLAME_L, 0.36, &ell(x, y, r * 1.25, r * 1.25));
    p.fill_a(FLAME_L, 0.6, &ell(x, y, r * 0.92, r * 0.92));
    for i in 0..8 {
        let way = Vec2::from_angle(i as f32 * TAU / 8.0 + p.t * 0.25);
        let long = if i % 2 == 0 { 1.62 } else { 1.48 };
        p.path(
            &[vec2(x, y) + way * (r * 1.32), vec2(x, y) + way * (r * long)],
            r * 0.1,
            FLAME,
        );
    }
}

/// What stands or flies beside a crop: a thrifty one's glass, a singing one's notes.
pub fn beside(p: &mut Pen, o: &Plant) {
    let k = grown_by(o);
    let (x, y) = fruit(o.kind);
    if o.quirks.has(Quirk::Thrifty) {
        let at = match o.kind {
            Crop::Berry => 16.0 * k,
            _ => 19.0 * k,
        };
        let ripe = o.stage >= RIPE;
        let mouth = (x * k + 7.0 - at, (y + 6.0) * k - 3.0);
        glass(p, at, 4.0, 1.0, o.full, ripe.then_some(mouth));
    }
    if o.quirks.has(Quirk::Singing) && o.stage >= RIPE && o.sang < 0.9 {
        let u = o.sang / 0.9;
        let at = (x * k + 14.0 + u * 10.0, y * k - 20.0 - u * 24.0);
        note(
            p,
            at.0,
            at.1,
            trig::sin(u * 7.0) * 0.2,
            1.0 - ease(u * 2.0 - 1.0),
        );
    }
}

/// A note, its head on the origin.
fn note(p: &mut Pen, x: f32, y: f32, turn: f32, s: f32) {
    p.at(x, y, turn, s, s, |p| {
        p.path(
            &[vec2(4.0, 0.0), vec2(4.0, -15.0), vec2(10.0, -10.0)],
            4.6,
            INK,
        );
        p.sh1(PLUM, 1.6, ell_r(0.0, 0.0, 4.8, 3.6, -0.3));
    });
}

/// A small glass of water with a striped straw, `full` of the way, its foot at `x, y`. The
/// straw leads to a mouth, told from the glass, or only stands in it.
fn glass(p: &mut Pen, x: f32, y: f32, s: f32, full: f32, mouth: Option<(f32, f32)>) {
    p.at(x, y, 0.0, s, s, |p| {
        let end = mouth.map_or(vec2(4.5, -21.0), |(x, y)| vec2(x, y));
        let straw = [vec2(0.0, -3.0), vec2(1.0, -16.0), end];
        let straw = if mouth.is_some() {
            spline(&straw)
        } else {
            straw.to_vec()
        };
        p.path(&straw, 4.6, INK);
        p.path(&straw, 2.2, GLOVE);
        for pair in straw.as_chunks::<2>().0 {
            p.path(pair, 2.2, RED);
        }
        let cup = |top: f32| {
            let wide = 4.6 + 1.6 * (-top / 13.0);
            poly(&[(-wide, top), (wide, top), (4.6, 0.0), (-4.6, 0.0)])
        };
        p.sh1(GLASS, 1.5, cup(-13.0));
        if full > 0.02 {
            p.fill(WATER, &cup(-2.0 - 9.0 * full.min(1.0)));
        }
        p.path(&[vec2(-3.4, -10.0), vec2(-3.0, -4.0)], 1.2, GLOVE);
    });
}

/// What quirks do to a fruit's own face, about its middle and after its eyes.
pub fn face(p: &mut Pen, o: &Plant, f: &Face) {
    if o.quirks.is_none() || o.stage + 1 < RIPE {
        return;
    }
    let ripe = o.stage >= RIPE;
    if o.quirks.has(Quirk::Strolling) && ripe {
        let hangs = matches!(
            o.kind,
            Crop::Berry | Crop::Vine | Crop::Stalk | Crop::Tip | Crop::Blue
        );
        waiting_legs(p, f, hangs, o.seed);
    }
    if o.quirks.has(Quirk::Hasty) {
        sweatband(p, f, o.seed);
    }
    if ripe && (o.quirks.has(Quirk::Singing) || o.quirks.has(Quirk::Thrifty)) {
        let sings = o.quirks.has(Quirk::Singing);
        mouth(p, f, if sings { o.sang } else { looks::LONG });
    }
}

/// A mouth, wide open just after a note.
fn mouth(p: &mut Pen, f: &Face, sang: f32) {
    let y = f.y + f.r * 0.47;
    if sang < 0.45 {
        let k = 1.0 - sang / 0.45;
        p.oh(
            f.x,
            y - f.r * 0.1,
            f.r * (0.36 + 0.22 * k),
            f.r * (0.14 + 0.24 * k),
        );
    } else {
        p.line(
            &[
                (f.x - f.r * 0.26, y),
                (f.x, y + f.r * 0.17),
                (f.x + f.r * 0.26, y),
            ],
            1.7,
            INK,
        );
    }
}

/// A red band round the brow, its two ends flying behind.
fn sweatband(p: &mut Pen, f: &Face, seed: u32) {
    let (y, r) = (f.y - f.r * 0.52, f.r);
    let half = r * 0.83;
    let flap = trig::sin(p.t * 11.0 + seed as f32) * r * 0.13;
    for (dy, late) in [(-0.1, 0.0), (0.24, 1.0)] {
        let tail = [
            (f.x + half * 0.94, y),
            (f.x + half + r * 0.3, y + r * dy * 0.6 + flap * 0.5),
            (
                f.x + half + r * 0.66,
                y + r * dy - flap * (1.0 - late * 0.5),
            ),
        ];
        p.line(&tail, r * 0.17 + 3.0, INK);
        p.line(&tail, r * 0.17, BAND);
    }
    let band = [
        (f.x - half, y + r * 0.05),
        (f.x, y - r * 0.12),
        (f.x + half, y + r * 0.05),
    ];
    p.line(&band, r * 0.26 + 3.2, INK);
    p.line(&band, r * 0.26, BAND);
    p.line(&band, r * 0.07, GLOVE);
}

/// A shoe, its ankle on the origin, toe to the right.
fn shoe(p: &mut Pen, s: f32, turn: f32) {
    p.at(0.0, 0.0, turn, s, s, |p| {
        let shoe = p.sh1(
            SHOE,
            1.6,
            blob(
                &[
                    (-3.6, -2.6),
                    (1.0, -3.2),
                    (6.6, -0.6),
                    (7.0, 2.6),
                    (-3.8, 2.8),
                ],
                0.14,
            ),
        );
        p.shade(GLOVE_S, &shoe, &rr(-6.0, 1.5, 16.0, 3.0, 0.0));
    });
}

/// The legs of one that is ripe and cannot wait: it taps a foot, or kicks where it hangs.
fn waiting_legs(p: &mut Pen, f: &Face, hangs: bool, seed: u32) {
    let r = f.r;
    let t = p.t * 1.6 * TAU + seed as f32;
    for side in [-1.0, 1.0] {
        let hip = (
            f.x + side * r * 0.36,
            f.y + r * if hangs { 1.02 } else { 0.72 },
        );
        let kick = trig::sin(t * 0.5 + side * 1.4);
        let foot = if hangs {
            (hip.0 + side * 1.5 + kick * 3.4, hip.1 + r * 0.72)
        } else {
            (hip.0 + side * r * 0.42, hip.1 + r * 0.42)
        };
        p.line(
            &[
                hip,
                ((hip.0 + foot.0) / 2.0 + side * 1.4, (hip.1 + foot.1) / 2.0),
                foot,
            ],
            3.4,
            INK,
        );
        let tap = if hangs {
            kick * 0.4
        } else if side > 0.0 {
            -0.45 * trig::sin(t).max(0.0)
        } else {
            0.0
        };
        p.at(foot.0, foot.1, 0.0, side, 1.0, |p| shoe(p, r / 17.0, tap));
    }
}

/// A picked crop as its quirks make it, standing at the origin as `crop_art::picked` has it.
pub fn picked(p: &mut Pen, kind: Crop, quirks: Quirks) {
    if quirks.is_none() {
        return crop_art::picked(p, kind);
    }
    // the middle and the reach of each as it lies
    let (y, r) = lying(kind);
    if quirks.has(Quirk::Glowing) {
        glow(p, 0.0, y, r * 1.35);
    }
    let k = if quirks.has(Quirk::Big) { 1.2 } else { 1.0 };
    p.at(0.0, 0.0, 0.0, k, k, |p| {
        crop_art::picked(p, kind);
        let f = Face::at(0.0, y, r);
        if quirks.has(Quirk::Big) {
            // two chevrons, as a rank
            for dy in [0.0, 5.6] {
                let v = [
                    (-5.0, y + dy + 1.0),
                    (0.0, y + dy - 4.0),
                    (5.0, y + dy + 1.0),
                ];
                p.line(&v, 5.4, INK);
                p.line(&v, 2.6, GOLD_L);
            }
        }
        if quirks.has(Quirk::Hasty) {
            sweatband(p, &f, 0);
        }
        if quirks.has(Quirk::Strolling) {
            for side in [-1.0, 1.0] {
                p.at(side * r * 0.44, y + r * 0.96, 0.0, side, 1.0, |p| {
                    shoe(p, r / 15.0, 0.0)
                });
            }
        }
        if quirks.has(Quirk::Singing) {
            mouth(p, &f, 0.12);
            note(p, r * 0.95, y - r * 0.95, 0.1, 0.72);
        }
        if quirks.has(Quirk::Thrifty) {
            glass(p, r * 0.96, y + r * 1.02, 0.86, 1.0, None);
        }
    });
}

/// The middle of a picked crop, and how far it reaches.
fn lying(kind: Crop) -> (f32, f32) {
    match kind {
        Crop::Melon => (-11.9, 14.5),
        Crop::Berry => (-12.6, 12.6),
        Crop::Vine => (-10.5, 11.0),
        Crop::Root => (-11.0, 12.0),
        Crop::Stalk => (-11.0, 13.0),
        Crop::Cloud => (-10.0, 12.0),
        Crop::Bulb => (-10.0, 13.0),
        Crop::Tip | Crop::Blue => (-10.0, 8.0),
        Crop::Leek => (-11.0, 9.0),
    }
}

/// The seed in the farmer's hand.
pub fn seed_in_hand(p: &mut Pen, kind: Crop, quirks: Quirks) {
    let k = if quirks.is_none() { 1.0 } else { 0.86 };
    p.at(0.0, 0.0, 0.0, k, k, |p| picked(p, kind, quirks));
}

/// A ripe crop on its two feet, going to the right.
pub struct Walk {
    pub crop: Crop,
    pub quirks: Quirks,
    pub phase: f32,
    pub moving: f32,
    /// How far it goes in a radian of its phase.
    pub stride: Vec2,
}

/// Where a foot is at `a` of its round, from the place under its hip: half of it on the ground,
/// left behind as the rest goes on, and half in the air on its way to the front.
fn footfall(a: f32, stride: Vec2) -> Vec2 {
    let a = a.rem_euclid(TAU);
    if a < PI {
        stride * (PI / 2.0 - a)
    } else {
        let u = (a - PI) / PI;
        stride * (ease(u) * PI - PI / 2.0) - vec2(0.0, trig::sin(u * PI) * 6.5)
    }
}

pub fn stroller(p: &mut Pen, o: &Walk) {
    let k = if o.quirks.has(Quirk::Big) { 1.35 } else { 1.0 };
    let (y, r) = lying(o.crop);
    let hip = -13.0 - (k - 1.0) * 6.0;
    // up on each step, twice a round
    let bob = -trig::sin(o.phase).abs() * 2.4 * o.moving;
    let roll = trig::sin(o.phase) * 0.07 * o.moving;
    p.shadow(0.0, 0.0, 13.0 * k, 4.0);
    let foot = |i: usize| footfall(o.phase + i as f32 * PI, o.stride * o.moving);
    let side = [-1.0, 1.0];
    let leg = |p: &mut Pen, i: usize| {
        let at = foot(i) + vec2(side[i] * 3.6 * k, 0.0);
        let top = vec2(side[i] * 3.6 * k, hip + 4.0 + bob);
        p.hose((top.x, top.y), (at.x, at.y - 2.0), 14.0, -0.5, 4.0, None);
        let a = (o.phase + i as f32 * PI).rem_euclid(TAU);
        // the toe up as it comes down in front
        let lifts = if a > PI {
            trig::sin(a - PI) * -0.3 * o.moving
        } else {
            0.0
        };
        p.at(at.x, at.y - 1.6, 0.0, 1.0, 1.0, |p| shoe(p, 1.0, lifts));
    };
    // up or down the picture both legs are under it, and going away it shows its back
    let upright = o.stride.y.abs() > o.stride.x.abs();
    let away = upright && o.stride.y < 0.0;
    // the far leg and arm behind it
    leg(p, 0);
    if upright {
        leg(p, 1);
    }
    let arm = |p: &mut Pen, i: usize| {
        let swing = trig::sin(o.phase + i as f32 * PI + PI) * 0.7 * o.moving;
        let at = vec2(side[i] * r * 0.86 * k, hip + y * k * 0.72 + bob);
        let hand = at + vec2(side[i] * 3.5 + trig::sin(swing) * 10.0, 9.0);
        p.hose(
            (at.x, at.y),
            (hand.x, hand.y),
            13.0,
            side[i] * 0.4,
            3.2,
            None,
        );
        p.sh1(GLOVE, 1.4, ell(hand.x, hand.y, 3.5, 3.3));
    };
    arm(p, 0);
    if o.quirks.has(Quirk::Glowing) {
        glow(p, 0.0, hip + y * k + bob, r * 1.4 * k);
    }
    p.at(0.0, hip + bob, roll, k, k, |p| {
        crop_art::picked(p, o.crop);
        if away {
            if o.quirks.has(Quirk::Hasty) {
                sweatband(p, &Face::at(0.0, y, r), 0);
            }
            return;
        }
        let open = blink(p.t, 3);
        for x in [-0.12, 0.42] {
            p.eye_ink(
                x * r,
                y - r * 0.06,
                r * 0.25,
                r * 0.35,
                (0.8, 0.1),
                open,
                1.4,
            );
        }
        let f = Face::at(r * 0.12, y, r * 0.98);
        if o.quirks.has(Quirk::Hasty) {
            // its ends fly out behind
            p.at(0.0, 0.0, 0.0, -1.0, 1.0, |p| {
                sweatband(p, &Face::at(0.0, y, r), 0)
            });
        }
        let sings = o.quirks.has(Quirk::Singing);
        let sang = if sings {
            (p.t * 1.3).fract()
        } else {
            looks::LONG
        };
        mouth(p, &f, sang);
    });
    arm(p, 1);
    if !upright {
        leg(p, 1);
    }
    if o.quirks.has(Quirk::Singing) {
        let u = (p.t * 1.3).fract();
        note(
            p,
            r + u * 6.0,
            hip + y * k - 14.0 - u * 18.0,
            0.1,
            1.0 - ease(u * 2.0 - 1.0),
        );
    }
    if o.quirks.has(Quirk::Thrifty) {
        glass(p, 15.0 * k, hip + 2.0 + bob, 0.8, 0.8, None);
    }
}

/// The color of a quirk, on its jar and its germ.
pub fn tint(quirk: Quirk) -> Color {
    match quirk {
        Quirk::Big => RED_L,
        Quirk::Hasty => GOLD,
        Quirk::Thrifty => WATER,
        Quirk::Glowing => GOLD_L,
        Quirk::Singing => Color::hex(0xb98fd0),
        Quirk::Strolling => Color::hex(0x9cc46a),
    }
}

/// A germ about its middle, some forty pixels across: one that carries a quirk, or only a germ.
/// `held` is how far the dropper has it, 0 to 1, and `tail` the way it is pulled.
pub fn germ(p: &mut Pen, quirk: Option<Quirk>, seed: u32, held: f32) {
    let t = p.t + seed as f32 * 0.7;
    let wob = trig::sin(t * 3.1);
    let (color, r) = match quirk {
        Some(Quirk::Big) => (tint(Quirk::Big), 19.0),
        Some(q) => (tint(q), 15.5),
        None => (Color::hex(0xb9c9b4), 14.0),
    };
    if quirk == Some(Quirk::Glowing) {
        glow(p, 0.0, 0.0, r * 1.15);
    }
    if quirk == Some(Quirk::Strolling) {
        let stride = vec2(3.4, 0.0);
        for i in 0..2 {
            let side = [-1.0, 1.0][i];
            let at = footfall(t * 7.0 + i as f32 * PI, stride) + vec2(side * 4.0, r + 9.0);
            p.path(&[vec2(side * 4.0, r * 0.7), at], 3.6, INK);
            p.at(at.x, at.y, 0.0, 1.0, 1.0, |p| shoe(p, 1.0, 0.0));
        }
    }
    if quirk == Some(Quirk::Big) {
        // arms, flexed
        for side in [-1.0, 1.0] {
            let up = trig::sin(t * 4.0) * 1.6;
            let arm = [
                (side * r * 0.8, 2.0),
                (side * (r + 9.0), 4.0),
                (side * (r + 9.0), -9.0 - up),
            ];
            p.line(&arm, 5.0, INK);
            p.sh1(GLOVE, 1.6, ell(side * (r + 8.0), -12.0 - up, 5.2, 5.0));
        }
    }
    // hairs all round
    let n = if quirk.is_some() { 0 } else { 9 };
    for i in 0..n {
        let way = Vec2::from_angle(i as f32 * TAU / n as f32 + wob * 0.12);
        p.path(&[way * (r - 1.0), way * (r + 5.0 + wob)], 3.0, INK);
    }
    let long = 1.0 + held * 0.5;
    p.at(0.0, 0.0, 0.0, 1.0 / long, long, |p| {
        let points: Vec<(f32, f32)> = (0..8)
            .map(|i| {
                let a = i as f32 * TAU / 8.0;
                let q = r * (1.0 + trig::sin(t * 2.6 + i as f32 * 2.1) * 0.06);
                let (s, c) = trig::sin_cos(a);
                if quirk == Some(Quirk::Thrifty) && i == 6 {
                    // a drop has a point
                    (0.0, -r * 1.5)
                } else {
                    (c * q, s * q)
                }
            })
            .collect();
        let body = p.sh1(color, 2.0, blob(&points, 0.17));
        p.shade(
            mix(color, INK, 0.2),
            &body,
            &ell_r(r * 0.6, r * 0.45, r * 0.5, r, 0.7),
        );
        p.fill(GLOVE, &ell_r(-r * 0.46, -r * 0.5, r * 0.2, r * 0.12, -0.7));
        let open = if quirk.is_none() {
            // half asleep
            0.55
        } else {
            blink(p.t, seed) * if held > 0.0 { 1.2 } else { 1.0 }
        };
        let look = (
            trig::sin(t * 0.9) * 0.7,
            if held > 0.0 { -0.9 } else { 0.0 },
        );
        for x in [-0.32, 0.32] {
            p.eye_ink(x * r, -r * 0.08, r * 0.27, r * 0.37, look, open, 1.4);
        }
        let f = Face::at(0.0, 0.0, r);
        match quirk {
            Some(Quirk::Hasty) => sweatband(p, &f, seed),
            Some(Quirk::Singing) => mouth(p, &f, (t * 1.2).fract() * 0.6),
            Some(_) => mouth(p, &f, if held > 0.0 { 0.1 } else { 9.0 }),
            None => {}
        }
    });
    if quirk == Some(Quirk::Singing) {
        let u = (t * 0.6).fract();
        note(
            p,
            r + 3.0,
            -r - 2.0 - u * 12.0,
            0.1,
            0.8 * (1.0 - ease(u * 2.0 - 1.0)),
        );
    }
    if quirk == Some(Quirk::Thrifty) {
        glass(p, r + 3.0, r + 1.0, 0.92, 0.7, None);
    }
}

/// A round-cornered box whose long sides have points on them, so it stays one when it is large.
pub(crate) fn soft(x: f32, y: f32, w: f32, h: f32, r: f32) -> Out {
    let box_ = rr(x, y, w, h, r);
    let mut out = Vec::with_capacity(box_.len() * 3);
    for (i, &a) in box_.iter().enumerate() {
        let b = box_[(i + 1) % box_.len()];
        let n = ((b - a).length() / 5.0).ceil().max(1.0) as u32;
        out.extend((0..n).map(|k| a + (b - a) * (k as f32 / n as f32)));
    }
    out
}

/// The microscope, its foot on the origin and some 110 pixels high, looking down at its stage.
pub fn scope(p: &mut Pen, look: (f32, f32), glad: f32) {
    let nod = trig::sin(p.t * 1.7) * 0.02 + wobble(glad / 0.6, 2.0) * 0.1;
    // foot and stage
    let foot = p.sh1(TEAL_S, 2.4, soft(-34.0, -11.0, 68.0, 11.0, 5.0));
    p.shade(TEAL, &foot, &soft(-40.0, -12.0, 80.0, 6.0, 0.0));
    // the arm, one fat hose from the foot up and over
    let arm = [(20.0, -8.0), (33.0, -34.0), (30.0, -66.0), (12.0, -84.0)];
    p.line(&arm, 18.0, INK);
    p.line(&arm, 13.0, TEAL);
    p.sh1(STEEL, 2.0, soft(-28.0, -30.0, 50.0, 7.0, 3.0));
    // a drop on its slide
    p.sh1(GLASS, 1.3, soft(-20.0, -34.0, 30.0, 4.0, 1.6));
    p.fill(WATER, &ell(-6.0, -35.0, 6.0, 2.4));
    // the wheel that sets it
    p.at(33.0, -46.0, p.t * 0.6, 1.0, 1.0, |p| {
        crate::folk_art::cog(p, 0.0, 0.0, 0.0, 1.1)
    });
    p.at(2.0, -78.0, -0.16 + nod, 1.0, 1.0, |p| {
        // its nose, down to the drop
        let nose = p.sh1(
            STEEL,
            2.0,
            poly(&[(-8.0, 16.0), (8.0, 16.0), (5.0, 38.0), (-5.0, 38.0)]),
        );
        p.shade(STEEL_S, &nose, &soft(2.0, 10.0, 10.0, 34.0, 0.0));
        let tube = p.sh1(CREAM, 2.6, soft(-17.0, -30.0, 34.0, 50.0, 13.0));
        p.shade(GLOVE_S, &tube, &soft(9.0, -34.0, 14.0, 60.0, 0.0));
        // the eyepiece, for a hat
        p.sh1(TEAL_S, 2.2, soft(-10.0, -47.0, 20.0, 17.0, 3.0));
        p.sh1(GOLD, 2.0, soft(-14.0, -51.0, 28.0, 7.0, 3.0));
        let open = blink(p.t, 8);
        for x in [-7.2, 7.2] {
            p.eye_ink(x, -10.0, 7.0, 9.0, look, open, 1.7);
        }
        p.smile(0.0, 6.0, 7.0, 4.0);
    });
}

/// A round flask with something in it that bubbles, its foot on the origin.
fn flask(p: &mut Pen, color: Color, seed: f32) {
    let t = p.t + seed;
    p.sh1(GLASS, 1.8, rr(-3.6, -27.0, 7.2, 14.0, 2.0));
    let ball = p.sh1(GLASS, 1.8, ell(0.0, -9.0, 10.0, 9.0));
    let slosh = trig::sin(t * 2.0) * 0.8;
    p.shade(color, &ball, &rr(-12.0, -10.0 + slosh, 24.0, 14.0, 0.0));
    p.sh1(WOOD_S, 1.6, rr(-4.6, -31.0, 9.2, 5.0, 1.6));
    let u = (t * 0.9).fract();
    p.fill(
        GLOVE,
        &ell(trig::sin(t * 3.0) * 3.0, -3.0 - u * 6.0, 1.7, 1.7),
    );
}

/// What the table in the farm shows of how things stand: 0 while it is boxed up.
pub fn state(w: &World) -> u32 {
    if w.lab.open {
        w.lab.known.how_many() as u32
    } else {
        0
    }
}

/// The table, standing on the origin: at first a box with somebody in it, and then a bench with
/// a microscope and a flask for each quirk known.
pub fn table(p: &mut Pen, state: u32) {
    if state == 0 {
        return boxed(p);
    }
    p.shadow(0.0, 0.0, 58.0, 9.0);
    // two pairs of legs with shoes on
    for x in [-40.0, 40.0] {
        p.path(&[vec2(x, -34.0), vec2(x * 1.04, -4.0)], 8.0, INK);
        p.path(&[vec2(x, -34.0), vec2(x * 1.04, -4.0)], 3.8, WOOD);
        p.at(x * 1.04, -2.6, 0.0, x.signum(), 1.0, |p| shoe(p, 1.25, 0.0));
    }
    // a shelf below, with a jar and a book
    p.sh1(WOOD_S, 2.0, rr(-40.0, -17.0, 80.0, 5.0, 2.0));
    p.sh1(RED_L, 1.6, rr(-26.0, -24.0, 20.0, 7.0, 1.6));
    p.sh1(TEAL_L, 1.6, rr(-23.0, -30.0, 18.0, 6.0, 1.6));
    let top = p.sh1(WOOD, 2.6, rr(-56.0, -44.0, 112.0, 11.0, 4.0));
    p.shade(WOOD_S, &top, &rr(-60.0, -37.0, 120.0, 8.0, 0.0));
    // a sprout under a bell of glass
    p.at(40.0, -43.0, 0.0, 1.0, 1.0, |p| {
        p.fill(SOIL, &ell(0.0, -2.0, 11.0, 3.2));
        for x in [-1.0, 1.0] {
            leaf(
                p,
                x,
                x * (0.9 + trig::sin(p.t * 2.0) * 0.08),
                12.0,
                4.0,
                LEAF,
                false,
            );
        }
        p.fill_a(GLASS, 0.45, &rr(-13.0, -30.0, 26.0, 30.0, 12.0));
        let bell = [
            (-13.0, 0.0),
            (-13.0, -18.0),
            (-6.0, -29.0),
            (6.0, -29.0),
            (13.0, -18.0),
            (13.0, 0.0),
        ];
        p.line(&bell, 2.4, INK);
        p.sh1(GOLD, 1.5, ell(0.0, -32.0, 3.0, 3.0));
    });
    for (i, quirk) in Quirk::ALL.into_iter().enumerate().take(state as usize) {
        // the first of them in front of the microscope, the rest behind
        let (x, y, k) = [
            (-46.0, -43.0, 0.9),
            (16.0, -43.0, 0.86),
            (-31.0, -46.0, 0.78),
            (29.0, -46.0, 0.7),
            (-54.0, -46.0, 0.7),
            (52.0, -46.0, 0.72),
        ][i];
        p.at(x, y, 0.0, k, k, |p| flask(p, tint(quirk), i as f32 * 1.3));
    }
    p.at(-14.0, -43.0, 0.0, 0.66, 0.66, |p| {
        scope(p, (trig::sin(p.t * 0.6) * 0.8, 0.3), looks::LONG)
    });
}

/// The box it came in. Somebody looks out through a gap.
fn boxed(p: &mut Pen) {
    p.shadow(0.0, 0.0, 54.0, 9.0);
    let hop = (p.t * 0.21).fract();
    let shake = if hop < 0.06 {
        trig::sin(p.t * 40.0) * 0.02
    } else {
        0.0
    };
    p.at(0.0, 0.0, shake, 1.0, 1.0, |p| {
        let side = p.sh1(WOOD, 2.8, rr(-46.0, -68.0, 92.0, 67.0, 3.0));
        p.shade(WOOD_S, &side, &rr(26.0, -72.0, 30.0, 80.0, 0.0));
        for y in [-52.0, -18.0] {
            p.path(&[vec2(-45.0, y), vec2(45.0, y)], 2.0, INK);
        }
        // the gap
        p.sh1(INK, 1.0, rr(-28.0, -48.0, 56.0, 20.0, 6.0));
        let look = (trig::sin(p.t * 0.8) * 0.9, trig::sin(p.t * 0.5) * 0.4);
        let open = blink(p.t, 21);
        for x in [-9.0, 9.0] {
            p.eye_ink(x + look.0 * 5.0, -38.0, 7.0, 7.6, look, open, 0.6);
        }
        for x in [-38.0, 38.0] {
            let post = p.sh1(SEED_S, 2.2, rr(x - 6.0, -70.0, 12.0, 71.0, 2.0));
            p.shade(WOOD_S, &post, &rr(x + 2.0, -74.0, 10.0, 80.0, 0.0));
            for y in [-62.0, -8.0] {
                p.fill(INK, &ell(x, y, 1.7, 1.7));
            }
        }
        // a drop and a leaf stenciled on it
        p.fill(
            BROWN_S,
            &blob(
                &[(-8.0, -16.0), (-3.0, -7.0), (-8.0, -3.0), (-13.0, -7.0)],
                0.17,
            ),
        );
        p.at(6.0, -3.0, 0.0, 1.0, 1.0, |p| {
            p.fill(
                BROWN_S,
                &blob(&[(0.0, 0.0), (-4.0, -7.0), (3.0, -13.0), (6.0, -6.0)], 0.17),
            );
        });
        // a lid that does not quite close
        let up = 1.5 + trig::sin(p.t * 1.6).max(0.0) * 2.0;
        p.at(-46.0, -69.0, -0.02 * up, 1.0, 1.0, |p| {
            p.sh1(SEED_S, 2.4, rr(-4.0, -8.0, 100.0, 9.0, 3.0));
        });
    });
}

// The page.

const CARD: Rect = Rect::new(36.0, 24.0, 992.0, 672.0);
const STAGE: Rect = Rect::new(62.0, 112.0, 328.0, 322.0);

/// Where each thing that can be chosen is: the dishes, the jars and the pocket.
pub fn place(i: u32) -> Rect {
    if i < JARS {
        Rect::new(560.0 + i as f32 * 226.0, 42.0, 216.0, 58.0)
    } else if i < FINDS {
        let k = i - JARS;
        Rect::new(
            410.0 + (k % 3) as f32 * 200.0,
            112.0 + (k / 3) as f32 * 166.0,
            192.0,
            158.0,
        )
    } else {
        let k = i - FINDS;
        Rect::new(62.0 + k as f32 * 118.0, 544.0, 110.0, 84.0)
    }
}

pub fn done_pill() -> Rect {
    Rect::new(CARD.right() - 206.0, CARD.bottom() - 58.0, 180.0, 44.0)
}

/// What the page says about the place chosen, or about what was just done there.
fn told(w: &World) -> String {
    let crop = w.on_bench();
    if let Some(said) = w.bench.said.filter(|_| w.bench.age < 260) {
        return match said {
            Said::Empty => "Nobody's in it yet. Try something from your pocket!".into(),
            Said::Found(find, quirk) => {
                format!("{} had something {} in it!", the(find), quirk.name())
            }
            Said::Known(find) => format!("Nothing new in {}. You keep it.", find.told()),
            Said::NoFind => "You don't have one. They lie about of a morning.".into(),
            Said::Full => "Two quirks are plenty. Take one out first.".into(),
            Said::NeverDrinks => "Pinkroots never drink. They'd only look at it.".into(),
        };
    }
    if w.pick < JARS {
        let crop = w.dishes()[w.pick as usize];
        if crop == w.on_bench() && w.crops().len() > 2 {
            return "Press again for the crops of the next planet.".into();
        }
        format!("What your quirky {} are like.", crop.plural())
    } else if w.pick < FINDS {
        let quirk = Quirk::ALL[(w.pick - JARS) as usize];
        if w.lab.known.has(quirk) {
            quirk.does().into()
        } else {
            "An empty jar. The right odd thing would fill it.".into()
        }
    } else {
        let find = Find::ALL[(w.pick - FINDS) as usize];
        let has = w.town.life.pocket[find as usize] > 0;
        let _ = crop;
        match (has, w.town.life.known & (1 << find as u32) != 0) {
            (true, _) => format!("{}. What's in it?", find.name()),
            (false, true) => format!("{}. You're out of them.", find.name()),
            (false, false) => "Something you haven't found yet.".into(),
        }
    }
}

fn the(find: Find) -> String {
    let told = find.told();
    let name = told.split_once(' ').map_or(told, |(_, name)| name);
    format!("The {name}")
}

/// What the button would do.
fn does(w: &World) -> &'static str {
    let k = w.on_bench() as usize;
    if w.pick < JARS {
        return "{a} Put it on the table";
    }
    if w.pick >= FINDS {
        return "{a} Look for germs in it";
    }
    let quirk = Quirk::ALL[(w.pick - JARS) as usize];
    if !w.lab.known.has(quirk) {
        ""
    } else if w.lab.mix[k].has(quirk) {
        "{a} Leave it out"
    } else if w.lab.caught[k].has(quirk) {
        "{a} Put it in the seed"
    } else {
        "{a} Catch it under the lens"
    }
}

/// A glass jar about the middle of its foot, with whoever is in it.
fn jar(p: &mut Pen, quirk: Option<Quirk>, seed: u32) {
    let body = rr(-37.0, -78.0, 74.0, 78.0, 16.0);
    let body = p.sh1(GLASS, 2.6, body);
    p.shade(
        quirk.map_or(GLOVE_S, |q| mix(tint(q), GLOVE, 0.62)),
        &body,
        &rr(-40.0, -54.0, 80.0, 60.0, 0.0),
    );
    p.sh1(GLASS, 2.4, rr(-27.0, -88.0, 54.0, 11.0, 4.0));
    p.sh1(WOOD, 2.4, rr(-23.0, -99.0, 46.0, 13.0, 4.0));
    match quirk {
        Some(quirk) => {
            let bob = trig::sin(p.t * 1.8 + seed as f32) * 3.0;
            p.at(0.0, -36.0 + bob, 0.0, 1.12, 1.12, |p| {
                germ(p, Some(quirk), seed, 0.0)
            });
        }
        None => {
            for out in letters::outlines(Type::Loud, 0.0, -18.0, 40.0, "?") {
                p.fill(BROWN, &out);
            }
        }
    }
    p.path(&[vec2(-28.0, -62.0), vec2(-28.0, -24.0)], 4.0, GLOVE);
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let crop = w.on_bench();
    let k = crop as usize;
    let mix_now = w.lab.mix[k];
    p.tag("bench", 0);
    // the bench it all stands on
    let front = p.sh1(WOOD, 4.0, rr(-20.0, 640.0, 1320.0, 100.0, 10.0));
    p.shade(WOOD_S, &front, &rr(-40.0, 690.0, 1360.0, 80.0, 0.0));
    p.sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    letters::text(
        p.d,
        Type::Loud,
        CARD.x + 30.0,
        CARD.y + 58.0,
        34.0,
        INK,
        "The biology table",
    );
    // the two dishes
    for (i, crop) in w.dishes().into_iter().enumerate() {
        let at = place(i as u32);
        let (here, on) = (w.pick == i as u32, w.on_bench() == crop);
        p.tag("dish", i as u32);
        chosen(&mut p, at, here);
        p.sh1(
            if on { GOLD_L } else { GLOVE_S },
            2.2,
            rr(at.x + 4.0, at.y + 4.0, at.w - 8.0, at.h - 8.0, 22.0),
        );
        p.at(at.x + 34.0, at.y + 47.0, 0.0, 0.98, 0.98, |p| {
            crop_art::picked(p, crop)
        });
        letters::text(
            p.d,
            Type::Plain,
            at.x + 58.0,
            at.y + 37.0,
            22.0,
            if on { INK } else { BROWN_S },
            crop.plural(),
        );
    }
    stage(w, &mut p, crop, mix_now);
    for (i, quirk) in Quirk::ALL.into_iter().enumerate() {
        shelf(w, &mut p, i as u32, quirk, crop);
    }
    // what it says
    p.tag("told", 0);
    let words = told(w);
    letters::text(p.d, Type::Plain, 416.0, 470.0, 23.0, INK, &words);
    p.tag("pocket", 0);
    letters::text(
        p.d,
        Type::Plain,
        66.0,
        532.0,
        21.0,
        BROWN_S,
        "In your pocket. Each odd thing has a germ in it.",
    );
    for (i, find) in Find::ALL.into_iter().enumerate() {
        let at = place(FINDS + i as u32);
        let here = w.pick == FINDS + i as u32;
        let n = w.town.life.pocket[i];
        p.tag("find", i as u32);
        chosen(&mut p, at, here);
        p.sh1(
            if n > 0 { GROUND_3 } else { GLOVE },
            1.8,
            rr(at.x + 4.0, at.y + 4.0, at.w - 8.0, at.h - 8.0, 14.0),
        );
        let hop = if here && n > 0 {
            bounce(t).abs() * 5.0
        } else {
            0.0
        };
        if n > 0 {
            p.at(
                at.center().x - 6.0,
                at.bottom() - 16.0 - hop,
                0.0,
                1.5,
                1.5,
                |p| life_art::find(p, find),
            );
            letters::centered(
                p.d,
                Type::Plain,
                at.right() - 20.0,
                at.bottom() - 13.0,
                21.0,
                INK,
                &n.to_string(),
            );
        } else {
            // a dent where one would lie
            p.fill(GLOVE_S, &ell(at.center().x, at.bottom() - 26.0, 24.0, 9.0));
        }
    }
    p.tag("bench", 1);
    letters::text(
        p.d,
        Type::Plain,
        66.0,
        CARD.bottom() - 28.0,
        24.0,
        BROWN_S,
        does(w),
    );
    pill(&mut p, done_pill(), LEAF, "Done {b}");
    // whoever helps
    p.tag("scope", 0);
    let at = place(w.pick).center();
    let e = (at - vec2(1130.0, 400.0)).normalized();
    p.at(1140.0, 668.0, 0.0, 2.9, 2.9, |p| {
        scope(p, (e.x * 0.9, e.y * 0.9), w.bench.age as f32 / 60.0)
    });
}

/// The ring round what is chosen.
fn chosen(p: &mut Pen, at: Rect, here: bool) {
    if here {
        p.fill(
            INK,
            &rr(at.x - 3.0, at.y - 3.0, at.w + 6.0, at.h + 6.0, 22.0),
        );
        p.fill(GOLD, &rr(at.x, at.y, at.w, at.h, 20.0));
    }
}

/// The crop as its seed would grow it, on a bit of soil.
fn stage(w: &World, p: &mut Pen, crop: Crop, quirks: Quirks) {
    p.tag("stage", 0);
    let glows = quirks.has(Quirk::Glowing);
    let sky = p.sh1(
        if glows { NIGHT_2 } else { Color::hex(0xcfe3d6) },
        2.8,
        rr(STAGE.x, STAGE.y, STAGE.w, STAGE.h, 20.0),
    );
    p.shade(
        if glows { Color::hex(0x4a5d58) } else { GROUND },
        &sky,
        &rr(
            STAGE.x - 10.0,
            STAGE.bottom() - 74.0,
            STAGE.w + 20.0,
            90.0,
            0.0,
        ),
    );
    let c = STAGE.center().x;
    let y = STAGE.bottom() - 48.0;
    p.fill(SOIL_EDGE, &ell(c, y + 6.0, 106.0, 26.0));
    p.fill(SOIL, &ell(c, y + 4.0, 98.0, 21.0));
    p.fill(SOIL_WET, &ell(c, y + 4.0, 60.0, 14.0));
    let since = w.bench.age as f32 / 60.0;
    let plant = Plant {
        since: (since * 24.0).floor() / 24.0,
        quirks,
        sang: (p.t * 0.8).fract() * 1.25,
        full: 0.8,
        ..Plant::ripe(crop, 4)
    };
    let s = if quirks.has(Quirk::Big) { 3.1 } else { 3.7 };
    let s = if matches!(
        crop,
        Crop::Vine | Crop::Stalk | Crop::Tip | Crop::Blue | Crop::Leek
    ) {
        s * 0.82
    } else {
        s
    };
    p.at(c, y + 8.0, 0.0, s, s, |p| crop_art::crop(p, &plant));
    // how it is called
    let names: Vec<&str> = quirks.iter().map(Quirk::name).collect();
    let first = if names.is_empty() {
        "Just plain".to_string()
    } else {
        let mut words = names.join(" and ");
        words[..1].make_ascii_uppercase();
        words
    };
    letters::centered(p.d, Type::Loud, c, 466.0, 23.0, INK, &first);
    letters::centered(p.d, Type::Plain, c, 494.0, 22.0, BROWN_S, crop.plural());
}

/// One jar on the shelf, and what it is to the crop on the table.
fn shelf(w: &World, p: &mut Pen, i: u32, quirk: Quirk, crop: Crop) {
    let at = place(JARS + i);
    let here = w.pick == JARS + i;
    let k = crop as usize;
    let known = w.lab.known.has(quirk);
    let mixed = w.lab.mix[k].has(quirk);
    p.tag("jar", i);
    chosen(p, at, here);
    p.sh1(
        if mixed { GOLD_L } else { GROUND_3 },
        2.0,
        rr(at.x + 5.0, at.y + 5.0, at.w - 10.0, at.h - 10.0, 16.0),
    );
    let c = at.center().x;
    let jump = if here { bounce(p.t).abs() * 3.0 } else { 0.0 };
    p.at(c, at.bottom() - 40.0 - jump, 0.0, 0.98, 0.98, |p| {
        jar(p, known.then_some(quirk), i)
    });
    letters::centered(
        p.d,
        Type::Loud,
        c,
        at.bottom() - 14.0,
        19.0,
        if known { INK } else { BROWN },
        if known { quirk.label() } else { "Empty" },
    );
    if mixed {
        p.sh1(GLOVE, 2.0, ell(at.right() - 26.0, at.y + 26.0, 15.0, 15.0));
        p.at(at.right() - 26.0, at.y + 26.0, 0.0, 1.2, 1.2, |p| {
            tick(p, 0.0, 0.0)
        });
    } else if known && !w.lab.caught[k].has(quirk) && !(quirk == Quirk::Thrifty && !crop.drinks()) {
        // still to be caught: a small lens
        let (x, y) = (at.right() - 28.0, at.y + 26.0);
        p.path(
            &[vec2(x + 6.0, y + 7.0), vec2(x + 13.0, y + 15.0)],
            7.0,
            INK,
        );
        p.path(
            &[vec2(x + 7.0, y + 8.0), vec2(x + 12.0, y + 14.0)],
            3.0,
            WOOD,
        );
        p.sh1(GLASS, 3.0, ell(x, y, 9.0, 9.0));
    }
}

// Under the lens.

pub fn draw_lens(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let Some(lens) = &w.lens else { return };
    p.d.clear(NIGHT);
    p.tag("lens", 0);
    // the brass of the tube, and the drop in its light
    let c = DROP;
    p.fill(INK, &ell_n(c.x, c.y, REACH + 58.0, REACH + 58.0, 0.0, 80));
    p.fill(
        GOLD_S,
        &ell_n(c.x, c.y, REACH + 53.0, REACH + 53.0, 0.0, 80),
    );
    p.fill(
        GOLD,
        &ell_n(c.x - 3.0, c.y - 4.0, REACH + 45.0, REACH + 45.0, 0.0, 80),
    );
    p.fill(INK, &ell_n(c.x, c.y, REACH + 32.0, REACH + 32.0, 0.0, 80));
    p.fill(
        Color::hex(0xb8d8d2),
        &ell_n(c.x, c.y, REACH + 26.0, REACH + 26.0, 0.0, 80),
    );
    p.fill(
        Color::hex(0xd3eae2),
        &ell_n(c.x, c.y, REACH - 4.0, REACH - 4.0, 0.0, 80),
    );
    p.fill(
        Color::hex(0xe6f4ea),
        &ell_n(c.x - 40.0, c.y - 50.0, 150.0, 140.0, 0.0, 60),
    );
    // specks that drift
    for i in 0..16u32 {
        let h = |k: u32| crate::view::hash(i, 70 + k);
        let way = Vec2::from_angle(h(1) * TAU + t * 0.04);
        let at = c + way * (REACH * 0.92 * h(2).sqrt());
        let r = 2.0 + h(3) * 4.0;
        p.fill(Color::hex(0xb8d8d2), &ell(at.x, at.y, r, r));
    }
    if lens.done == 0 {
        for germ in &lens.germs {
            swimmer(&mut p, lens, germ);
        }
    } else {
        sprouting(&mut p, lens);
    }
    dropper(&mut p, lens);
    card(&mut p, lens);
}

fn swimmer(p: &mut Pen, lens: &Lens, g: &Germ) {
    p.tag("germ", g.seed);
    let held = (g.held / 0.34).min(1.0);
    p.at(g.pos.x, g.pos.y, 0.0, 1.42, 1.42, |p| {
        germ(p, g.quirky.then_some(lens.quirk), g.seed, held)
    });
}

/// The dropper: its tip in the drop, the glass leaning away, and the glove that squeezes it.
fn dropper(p: &mut Pen, lens: &Lens) {
    p.tag("dropper", 0);
    let grows = lens.grows();
    // once all are in, it goes to the seed and lets them out, then away
    let seed = DROP + vec2(0.0, 6.0);
    let tip = if lens.done > 0 {
        let to = lens.tip + (seed + vec2(26.0, -70.0) - lens.tip) * ease(grows / 0.4);
        to + vec2(260.0, -300.0) * ease((grows - 1.0) / 0.5)
    } else {
        lens.tip
    };
    let squeeze = if lens.done > 0 {
        ease((grows - 0.4) / 0.2) * (1.0 - ease((grows - 0.9) / 0.2))
    } else if lens.on {
        1.0
    } else {
        0.0
    };
    let cough = if lens.spits > 0.0 {
        trig::sin(lens.spits * 60.0) * 0.06
    } else {
        0.0
    };
    // the sleeve comes in from the top, wherever the hand is
    let wrist = tip + {
        let (s, c) = trig::sin_cos(0.62 + cough);
        let q = vec2(52.0 - squeeze * 6.0, -206.0);
        vec2(q.x * c - q.y * s, q.x * s + q.y * c)
    };
    let from = vec2(wrist.x * 0.4 + 640.0, -60.0);
    let sag = ((wrist - from).length() * 1.08, 0.5);
    p.hose(
        (wrist.x, wrist.y),
        (from.x, from.y),
        sag.0,
        sag.1,
        27.0,
        Some(SUIT),
    );
    p.at(tip.x, tip.y, 0.62 + cough, 1.0, 1.0, |p| {
        if lens.on {
            // the pull on what is near
            for k in 0..2 {
                let u = (p.t * 2.4 + k as f32 * 0.5).fract();
                let r = 46.0 * (1.0 - u) + 8.0;
                let arc: Vec<Vec2> = (0..=8)
                    .map(|i| Vec2::from_angle(PI * (0.2 + 0.6 * i as f32 / 8.0)) * r)
                    .collect();
                p.path(&arc, 3.2 * u + 0.6, TEAL);
            }
        }
        let glass = blob(
            &[
                (0.0, 2.0),
                (5.0, -10.0),
                (7.0, -34.0),
                (17.0, -52.0),
                (17.0, -168.0),
                (-17.0, -168.0),
                (-17.0, -52.0),
                (-7.0, -34.0),
                (-5.0, -10.0),
            ],
            0.06,
        );
        let glass = p.sh1(GLASS, 3.4, glass);
        // what is in it: those caught so far, until they are let out
        let left = if lens.done > 0 {
            WANTED as f32 * (1.0 - ((grows - 0.45) / 0.5).clamp(0.0, 1.0))
        } else {
            lens.caught as f32
        };
        let level = 40.0 + left * 38.0;
        p.shade(WATER, &glass, &rr(-30.0, -level, 60.0, level + 10.0, 0.0));
        for i in 0..left.ceil() as u32 {
            let come = if i + 1 == lens.caught {
                ease(lens.since / 0.35)
            } else {
                1.0
            };
            let y = -62.0 - i as f32 * 36.0 * come;
            p.at(0.0, y, -0.62, 0.72, 0.72, |p| {
                germ(p, Some(lens.quirk), i, 0.0)
            });
        }
        p.path(&[vec2(-10.0, -150.0), vec2(-10.0, -66.0)], 4.0, GLOVE);
        // the bulb, and a glove round it
        p.sh1(BROWN, 3.0, rr(-21.0, -180.0, 42.0, 16.0, 5.0));
        let k = 1.0 - squeeze * 0.22;
        let bulb = p.sh1(
            RED,
            3.2,
            blob(
                &[
                    (-16.0 * k, -180.0),
                    (-25.0 * k, -206.0),
                    (-15.0 * k, -238.0),
                    (15.0 * k, -238.0),
                    (25.0 * k, -206.0),
                    (16.0 * k, -180.0),
                ],
                0.16,
            ),
        );
        p.shade(RED_S, &bulb, &ell(18.0, -200.0, 12.0, 40.0));
        p.glove(
            48.0 - squeeze * 6.0,
            -206.0,
            PI,
            2.7,
            false,
            Hand::Hold,
            RED,
        );
    });
}

/// The seed takes it: three drops, a shiver, and up it comes with its quirk.
fn sprouting(p: &mut Pen, lens: &Lens) {
    let g = lens.grows();
    let at = DROP + vec2(0.0, 90.0);
    p.tag("sprout", 0);
    p.fill(SOIL_EDGE, &ell(at.x, at.y + 8.0, 150.0, 38.0));
    p.fill(SOIL, &ell(at.x, at.y + 5.0, 140.0, 32.0));
    if g > 0.45 && g < 1.05 {
        for i in 0..3 {
            let u = ((g - 0.45 - i as f32 * 0.13) / 0.2).clamp(0.0, 1.0);
            if u > 0.0 && u < 1.0 {
                let from = DROP + vec2(26.0, -64.0);
                let y = from.y + (at.y - 30.0 - from.y) * u * u;
                p.sh1(
                    tint(lens.quirk),
                    2.4,
                    ell(from.x * (1.0 - u) + at.x * u, y, 8.0, 11.0),
                );
            }
        }
    }
    if g < 1.25 {
        // the seed, large
        let shake = if g > 0.7 {
            trig::sin(g * 90.0) * 0.12
        } else {
            0.0
        };
        let fat = 1.0 + ease((g - 0.6) / 0.6) * 0.3;
        p.at(at.x, at.y - 8.0, shake, fat, fat, |p| {
            let seed = p.sh1(
                if lens.crop == Crop::Melon {
                    SEED
                } else {
                    lens.crop.color()
                },
                3.4,
                blob(
                    &[
                        (0.0, -52.0),
                        (27.0, -22.0),
                        (20.0, 6.0),
                        (0.0, 12.0),
                        (-20.0, 6.0),
                        (-27.0, -22.0),
                    ],
                    0.17,
                ),
            );
            p.shade(SEED_S, &seed, &ell(16.0, -8.0, 14.0, 34.0));
            for x in [-9.0, 9.0] {
                p.eye_ink(
                    x,
                    -18.0,
                    7.0,
                    9.0,
                    (0.0, -0.8),
                    if g > 0.9 { 1.2 } else { 1.0 },
                    2.2,
                );
            }
            p.oh(0.0, -4.0, 9.0, 4.0 + 4.0 * ease((g - 0.8) / 0.3));
        });
        return;
    }
    let plant = Plant {
        since: ((g - 1.25) * 24.0).floor() / 24.0,
        quirks: Quirks::of(&[lens.quirk]),
        sang: (p.t * 0.8).fract() * 1.25,
        full: 0.8,
        ..Plant::ripe(lens.crop, 4)
    };
    let s = if lens.quirk == Quirk::Big { 3.6 } else { 4.4 };
    let s = if matches!(
        lens.crop,
        Crop::Vine | Crop::Stalk | Crop::Tip | Crop::Blue | Crop::Leek
    ) {
        s * 0.8
    } else {
        s
    };
    p.at(at.x, at.y + 8.0, 0.0, s, s, |p| crop_art::crop(p, &plant));
}

/// What is wanted, and how many are in.
fn card(p: &mut Pen, lens: &Lens) {
    let at = Rect::new(842.0, 92.0, 398.0, 536.0);
    p.tag("card", 0);
    p.sh1(CREAM, 4.0, rr(at.x, at.y, at.w, at.h, 24.0));
    let c = at.center().x;
    let done = lens.grows() > 1.25;
    let (title, words) = if done {
        (
            "It took!",
            format!(
                "{} {}. {}",
                lens.quirk.label(),
                lens.crop.plural(),
                lens.quirk.does()
            ),
        )
    } else {
        (
            "Under the lens",
            format!(
                "Three {} germs for your {}.",
                lens.quirk.name(),
                lens.crop.plural()
            ),
        )
    };
    letters::centered(p.d, Type::Loud, c, at.y + 58.0, 32.0, INK, title);
    p.sh1(GROUND_3, 2.4, ell_n(c, at.y + 156.0, 82.0, 76.0, 0.0, 64));
    p.at(c, at.y + 156.0, 0.0, 2.3, 2.3, |p| {
        germ(p, Some(lens.quirk), 1, 0.0)
    });
    for (i, line) in wrapped(&words, 24.0, at.w - 56.0).iter().enumerate() {
        letters::centered(
            p.d,
            Type::Plain,
            c,
            at.y + 276.0 + i as f32 * 30.0,
            24.0,
            INK,
            line,
        );
    }
    // three rings to fill
    for i in 0..WANTED {
        let x = c + (i as f32 - 1.0) * 84.0;
        let y = at.y + 388.0;
        let full = i < lens.caught || lens.done > 0;
        p.sh1(
            if full { GOLD_L } else { GLOVE_S },
            2.6,
            ell(x, y, 34.0, 34.0),
        );
        if full {
            let k = if i + 1 == lens.caught {
                pop(lens.since / 0.35)
            } else {
                1.0
            };
            p.at(x, y, 0.0, k * 1.1, k * 1.1, |p| {
                germ(p, Some(lens.quirk), i, 0.0)
            });
        }
    }
    let (first, second) = if done {
        ("{a} Lovely", "")
    } else if lens.done > 0 {
        ("", "")
    } else if lens.spits > 0.0 {
        ("Ptoo! Not that one.", "{b} Leave it")
    } else {
        ("Hold {a} close to one", "{b} Leave it")
    };
    letters::centered(p.d, Type::Plain, c, at.y + 466.0, 25.0, INK, first);
    letters::centered(p.d, Type::Plain, c, at.y + 504.0, 21.0, BROWN, second);
}

/// The rows of `sheet:quirks`: each quirk on each crop, and the whole table.
pub fn sheet(d: &mut DrawList, t: f32) {
    let mut p = Pen::new(d, t);
    let crops = [Crop::Melon, Crop::Berry, Crop::Vine, Crop::Root];
    for (r, crop) in crops.into_iter().enumerate() {
        let y = 128.0 + r as f32 * 132.0;
        for (c, quirk) in Quirk::ALL.into_iter().enumerate() {
            let x = 70.0 + c as f32 * 106.0;
            p.fill(SOIL, &rr(x - 50.0, y - 18.0, 100.0, 40.0, 12.0));
            let plant = Plant {
                quirks: Quirks::of(&[quirk]),
                sang: (t * 0.7 + r as f32 * 0.3).fract(),
                full: 0.7,
                ..Plant::ripe(crop, r as u32 * 5 + c as u32)
            };
            p.at(x, y, 0.0, 1.35, 1.35, |p| crop_art::crop(p, &plant));
        }
        // two at once, picked, and on their way
        for (c, two) in [
            [Quirk::Big, Quirk::Glowing],
            [Quirk::Hasty, Quirk::Strolling],
            [Quirk::Thrifty, Quirk::Singing],
        ]
        .into_iter()
        .enumerate()
        {
            let quirks = Quirks::of(&two);
            let x = 720.0 + c as f32 * 100.0;
            p.fill(SOIL, &rr(x - 48.0, y - 18.0, 96.0, 40.0, 12.0));
            let plant = Plant {
                quirks,
                sang: (t * 0.7).fract(),
                ..Plant::ripe(crop, c as u32)
            };
            p.at(x, y, 0.0, 1.2, 1.2, |p| crop_art::crop(p, &plant));
            p.at(1010.0 + c as f32 * 52.0, y + 8.0, 0.0, 1.0, 1.0, |p| {
                picked(p, crop, quirks)
            });
        }
        let walk = Walk {
            crop,
            quirks: Quirks::of(
                &[
                    [Quirk::Strolling, Quirk::Hasty],
                    [Quirk::Strolling, Quirk::Big],
                ][r % 2],
            ),
            phase: t * 11.0,
            moving: 1.0,
            stride: vec2(6.0, 0.0),
        };
        p.at(1200.0, y + 8.0, 0.0, 1.5, 1.5, |p| stroller(p, &walk));
    }
    p.at(180.0, 690.0, 0.0, 1.0, 1.0, |p| table(p, 0));
    p.at(360.0, 690.0, 0.0, 1.0, 1.0, |p| table(p, 2));
    p.at(540.0, 690.0, 0.0, 1.0, 1.0, |p| table(p, 6));
    for (i, quirk) in Quirk::ALL.into_iter().map(Some).chain([None]).enumerate() {
        p.at(680.0 + i as f32 * 84.0, 650.0, 0.0, 1.3, 1.3, |p| {
            germ(p, quirk, i as u32, 0.0)
        });
    }
}

/// A stroll, frame by frame, past marks on the ground that stay where they are.
pub fn strolls(d: &mut DrawList) {
    let rows: [(Crop, Quirks, Vec2); 6] = [
        (Crop::Melon, Quirks::of(&[Quirk::Strolling]), vec2(6.0, 0.0)),
        (Crop::Berry, Quirks::of(&[Quirk::Strolling]), vec2(6.0, 0.0)),
        (
            Crop::Vine,
            Quirks::of(&[Quirk::Strolling, Quirk::Hasty]),
            vec2(6.0, 0.0),
        ),
        (
            Crop::Root,
            Quirks::of(&[Quirk::Strolling, Quirk::Big]),
            vec2(6.0, 0.0),
        ),
        (Crop::Melon, Quirks::of(&[Quirk::Strolling]), vec2(0.2, 3.1)),
        (
            Crop::Berry,
            Quirks::of(&[Quirk::Strolling]),
            vec2(0.2, -3.1),
        ),
    ];
    for (r, (crop, quirks, stride)) in rows.into_iter().enumerate() {
        for c in 0..10 {
            let phase = c as f32 / 10.0 * TAU;
            let mut p = Pen::new(d, 0.4);
            let at = vec2(70.0 + c as f32 * 124.0, 104.0 + r as f32 * 118.0);
            // the ground goes by under it
            let mark = at - stride * phase * 1.5;
            p.sh1(RED, 1.4, ell(mark.x + 24.0, mark.y + 7.0, 4.0, 2.4));
            p.at(at.x, at.y, 0.0, 1.5, 1.5, |p| {
                stroller(
                    p,
                    &Walk {
                        crop,
                        quirks,
                        phase,
                        moving: 1.0,
                        stride,
                    },
                )
            });
        }
    }
}

const _: () = assert!(FINDS + 8 == PLACES && ROOM == 2);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tuning;

    fn wide(words: &str, size: f32) -> f32 {
        letters::width(Type::Plain, words, size)
    }

    /// Whatever the page says fits beside the crop, and what the button does beside `Done`.
    #[test]
    fn what_the_table_says_fits_its_page() {
        let tuning = Tuning {
            start: "lab".into(),
            ..Tuning::default()
        };
        let mut w = World::new(1, tuning);
        let room = CARD.right() - 416.0 - 14.0;
        let mut said = vec![
            None,
            Some(Said::Empty),
            Some(Said::Full),
            Some(Said::NoFind),
        ];
        said.push(Some(Said::NeverDrinks));
        for find in Find::ALL {
            said.push(Some(Said::Known(find)));
            said.push(Some(Said::Found(find, crate::germ_in(find))));
        }
        for said in said {
            w.bench.said = said;
            w.bench.age = 0;
            for pick in 0..PLACES {
                w.pick = pick;
                let words = told(&w);
                assert!(wide(&words, 23.0) < room, "{words}");
                assert!(wide(does(&w), 24.0) < done_pill().x - 80.0);
            }
        }
        for quirk in Quirk::ALL {
            assert!(wide(quirk.does(), 23.0) < room, "{}", quirk.does());
        }
    }
}
