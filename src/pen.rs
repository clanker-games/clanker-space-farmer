//! The rubber hose pen: thick ink round flat color, and hoses in place of limbs.
//! Every figure is worked out from a pose as it is drawn, with no frames kept. A figure is
//! drawn about its own ground point in its own pixels, and the pen places, turns and scales it.

use crate::view::VIEW;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

pub mod pal {
    use engine::prelude::Color;
    pub const INK: Color = Color::hex(0x211815);
    pub const GLOVE: Color = Color::hex(0xfdf6e4);
    pub const GLOVE_S: Color = Color::hex(0xdccfae);
    pub const RED: Color = Color::hex(0xd24b34);
    pub const RED_S: Color = Color::hex(0xa83523);
    pub const RED_L: Color = Color::hex(0xee8a72);
    pub const TEAL: Color = Color::hex(0x3f978f);
    pub const TEAL_S: Color = Color::hex(0x2c716c);
    pub const TEAL_L: Color = Color::hex(0x7cc4ba);
    pub const GOLD: Color = Color::hex(0xecb03f);
    pub const GOLD_S: Color = Color::hex(0xc2842a);
    pub const GOLD_L: Color = Color::hex(0xf8d583);
    pub const BROWN: Color = Color::hex(0x94573a);
    pub const BROWN_S: Color = Color::hex(0x6f3e29);
    pub const STEEL: Color = Color::hex(0xa9aaa6);
    pub const STEEL_S: Color = Color::hex(0x7d7f7e);
    pub const CREAM: Color = Color::hex(0xf8ebcb);
    pub const SKIN: Color = Color::hex(0xf0b98d);
    pub const BLUE: Color = Color::hex(0x4f9fd0);
    pub const LEAF: Color = Color::hex(0x6fa53c);
    pub const GROUND: Color = Color::hex(0xe6cf9c);
    pub const GROUND_2: Color = Color::hex(0xdcc18a);
    pub const GROUND_3: Color = Color::hex(0xeedbb0);
    pub const PATH: Color = Color::hex(0xd3b780);
    pub const SOIL: Color = Color::hex(0x8d5b42);
    pub const SOIL_WET: Color = Color::hex(0x6b4233);
    pub const SOIL_HI: Color = Color::hex(0xa57254);
    pub const SOIL_EDGE: Color = Color::hex(0x7a4c37);
    pub const ROCK: Color = Color::hex(0x7f9cab);
    pub const ROCK_S: Color = Color::hex(0x5d7a8a);
    pub const NIGHT: Color = Color::hex(0x23384f);
    pub const NIGHT_2: Color = Color::hex(0x31506b);
    pub const PLUM: Color = Color::hex(0x8f6aa6);
    pub const DENIM: Color = Color::hex(0x4d7fae);
    pub const DENIM_S: Color = Color::hex(0x365f88);
    pub const SUIT: Color = Color::hex(0xf3ede0);
    pub const GLASS: Color = Color::hex(0xcfe8e6);
    pub const STRAW: Color = Color::hex(0xefc766);
    pub const STRAW_S: Color = Color::hex(0xc8963a);
    pub const WOOD: Color = Color::hex(0xc9965a);
    pub const WOOD_S: Color = Color::hex(0x8f6335);
    pub const TIRE: Color = Color::hex(0x3b302b);
    pub const LUG: Color = Color::hex(0x7a6a5e);
    pub const MOUTH: Color = Color::hex(0x5a1a16);
    pub const TONGUE: Color = Color::hex(0xe2725b);
    pub const HOSE_L: Color = Color::hex(0x6d5d52);
    pub const WATER: Color = Color::hex(0x7cc6e4);
    pub const SEED: Color = Color::hex(0xf3dc9b);
    pub const SEED_S: Color = Color::hex(0xd9a04a);
    pub const FLAME: Color = Color::hex(0xffb03a);
    pub const FLAME_L: Color = Color::hex(0xfff0b8);
}
use pal::*;

/// An outline: points, closed from the last to the first.
pub type Out = Vec<Vec2>;

#[derive(Clone, Copy)]
struct Mat {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    x: f32,
    y: f32,
}

impl Mat {
    fn at(&self, p: Vec2) -> Vec2 {
        vec2(
            self.a * p.x + self.c * p.y + self.x,
            self.b * p.x + self.d * p.y + self.y,
        )
    }
    /// How much a length grows, as the root of the area's growth.
    fn grow(&self) -> f32 {
        (self.a * self.d - self.b * self.c).abs().sqrt()
    }
}

/// Points for a circle of this radius on the screen: enough that no corner shows.
fn corners(r: f32) -> usize {
    ((r.max(0.0).sqrt() * 5.0) as usize).clamp(8, 40)
}

/// The most points a circle of [`circle`]'s has.
const ROUND: usize = 40;

/// The points of a circle of radius 1 in `n` steps, the sine and the cosine of each, worked
/// out once for all of them: a frame draws thousands of circles.
fn circle(n: usize) -> &'static [(f32, f32)] {
    static ALL: LazyLock<Vec<Vec<(f32, f32)>>> = LazyLock::new(|| {
        (0..=ROUND)
            .map(|n| {
                (0..n)
                    .map(|i| trig::sin_cos(i as f32 * TAU / n as f32))
                    .collect()
            })
            .collect()
    });
    &ALL[n]
}

/// The same for the four corners of a rounded rectangle, each a quarter in `n` steps, at most
/// a quarter of [`ROUND`].
fn quarters(n: usize) -> &'static [(f32, f32)] {
    static ALL: LazyLock<Vec<Vec<(f32, f32)>>> = LazyLock::new(|| {
        (0..=ROUND / 4)
            .map(|n| {
                (0..4)
                    .flat_map(|q| (0..=n).map(move |i| (q, i)))
                    .map(|(q, i)| trig::sin_cos((q as f32 + i as f32 / n as f32) * PI / 2.0))
                    .collect()
            })
            .collect()
    });
    &ALL[n]
}

pub fn ell_n(x: f32, y: f32, rx: f32, ry: f32, rot: f32, n: usize) -> Out {
    let (s, c) = if rot == 0.0 {
        (0.0, 1.0)
    } else {
        trig::sin_cos(rot)
    };
    let place = |&(py, px): &(f32, f32)| {
        let (px, py) = (px * rx, py * ry);
        vec2(x + px * c - py * s, y + px * s + py * c)
    };
    if n <= ROUND {
        return circle(n).iter().map(place).collect();
    }
    (0..n)
        .map(|i| place(&trig::sin_cos(i as f32 * TAU / n as f32)))
        .collect()
}

pub fn ell(x: f32, y: f32, rx: f32, ry: f32) -> Out {
    ell_n(x, y, rx, ry, 0.0, corners(rx.max(ry)))
}

pub fn ell_r(x: f32, y: f32, rx: f32, ry: f32, rot: f32) -> Out {
    ell_n(x, y, rx, ry, rot, corners(rx.max(ry)))
}

pub fn rr(x: f32, y: f32, w: f32, h: f32, r: f32) -> Out {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.01 {
        return vec![
            vec2(x, y),
            vec2(x + w, y),
            vec2(x + w, y + h),
            vec2(x, y + h),
        ];
    }
    let n = (corners(r) / 4).max(2);
    let middles = [
        (x + w - r, y + h - r),
        (x + r, y + h - r),
        (x + r, y + r),
        (x + w - r, y + r),
    ];
    (quarters(n).iter().enumerate())
        .map(|(at, &(s, c))| {
            let (cx, cy) = middles[at / (n + 1)];
            vec2(cx + c * r, cy + s * r)
        })
        .collect()
}

pub fn poly(points: &[(f32, f32)]) -> Out {
    points.iter().map(|&(x, y)| vec2(x, y)).collect()
}

fn bezier(p: [Vec2; 4], t: f32) -> Vec2 {
    let u = 1.0 - t;
    p[0] * (u * u * u) + p[1] * (3.0 * u * u * t) + p[2] * (3.0 * u * t * t) + p[3] * (t * t * t)
}

/// A closed smooth outline through the points; `k` is how round it is.
pub fn blob(points: &[(f32, f32)], k: f32) -> Out {
    let n = points.len();
    let at = |i: usize| vec2(points[i % n].0, points[i % n].1);
    let mut out = Vec::with_capacity(n * 5);
    for i in 0..n {
        let (a, b, d, e) = (at(i + n - 1), at(i), at(i + 1), at(i + 2));
        let curve = [b, b + (d - a) * k, d - (e - b) * k, d];
        let steps = ((d - b).length().sqrt() * 1.1).clamp(3.0, 9.0) as usize;
        out.extend((0..steps).map(|s| bezier(curve, s as f32 / steps as f32)));
    }
    out
}

fn area2(p: &[Vec2]) -> f32 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum()
}

/// The outline moved out by `w` along its normals: the ink round a shape.
pub fn grown(p: &[Vec2], w: f32) -> Out {
    let n = p.len();
    let turn = if area2(p) >= 0.0 { 1.0 } else { -1.0 };
    let normal = |a: Vec2, b: Vec2| {
        let e = (b - a).normalized();
        vec2(e.y, -e.x) * turn
    };
    (0..n)
        .map(|i| {
            let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (n1, n2) = (normal(a, b), normal(b, c));
            let mid = (n1 + n2).normalized();
            let miter = (1.0 / mid.dot(n1).max(0.62)).min(1.6);
            if mid == Vec2::ZERO {
                b + n1 * w
            } else {
                b + mid * (w * miter)
            }
        })
        .collect()
}

/// A line `half` wide either side as one outline, with round ends and round corners. The
/// engine's own stroke draws a disc at every point, which costs several times as much.
fn ribbon(points: &[Vec2], half: f32) -> Out {
    let mut p: Vec<Vec2> = Vec::with_capacity(points.len());
    for &q in points {
        if p.last().is_none_or(|&last| last.distance(q) > 0.01) {
            p.push(q);
        }
    }
    if p.len() < 2 {
        return p
            .first()
            .map(|&q| ell(q.x, q.y, half, half))
            .unwrap_or_default();
    }
    // out along one side and back along the other; a turn away from the side is an arc, a
    // turn towards it goes through the point itself, so nothing outside the line is covered
    let round = |out: &mut Out, at: Vec2, from: f32, turn: f32| {
        let n = ((turn.abs() * half.sqrt() * 0.9) as usize).clamp(1, 12);
        out.extend(
            (0..=n).map(|i| at + Vec2::from_angle(from + turn * i as f32 / n as f32) * half),
        );
    };
    let mut out = Vec::with_capacity(p.len() * 2 + 24);
    let n = p.len();
    let back: Vec<Vec2> = p.iter().rev().copied().collect();
    for side in [&p, &back] {
        for i in 0..n - 1 {
            let e = (side[i + 1] - side[i]).normalized();
            let normal = vec2(e.y, -e.x);
            if i == 0 {
                out.push(side[0] + normal * half);
                continue;
            }
            let was = (side[i] - side[i - 1]).normalized();
            let before = vec2(was.y, -was.x);
            let cross = was.x * e.y - was.y * e.x;
            let dot = was.dot(e);
            if dot > 0.93 {
                let mid = (before + normal).normalized();
                out.push(side[i] + mid * half);
            } else if cross > 0.0 {
                round(&mut out, side[i], before.angle(), trig::atan2(cross, dot));
            } else {
                out.extend([side[i] + before * half, side[i], side[i] + normal * half]);
            }
        }
        let e = (side[n - 1] - side[n - 2]).normalized();
        round(&mut out, side[n - 1], vec2(e.y, -e.x).angle(), PI);
    }
    out
}

/// The part of `p` inside `clip`, which must be convex. Both are outlines.
pub fn clipped(p: &[Vec2], clip: &[Vec2]) -> Out {
    let turn = if area2(clip) >= 0.0 { 1.0 } else { -1.0 };
    // the outline goes from one of two lists to the other, a point or two more each time
    let mut out = Vec::with_capacity(p.len() + 8);
    out.extend_from_slice(p);
    let mut from = Vec::with_capacity(p.len() + 8);
    for i in 0..clip.len() {
        if out.len() < 3 {
            return Vec::new();
        }
        let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
        let side = |q: Vec2| ((b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x)) * turn;
        std::mem::swap(&mut out, &mut from);
        out.clear();
        let mut q = from[0];
        let mut sq = side(q);
        for j in 1..=from.len() {
            let r = if j < from.len() { from[j] } else { from[0] };
            let sr = side(r);
            if sq >= 0.0 {
                out.push(q);
            }
            if (sq >= 0.0) != (sr >= 0.0) {
                out.push(q + (r - q) * (sq / (sq - sr)));
            }
            (q, sq) = (r, sr);
        }
    }
    if out.len() < 3 { Vec::new() } else { out }
}

/// A smooth open line through the points.
pub fn spline(p: &[Vec2]) -> Vec<Vec2> {
    let n = p.len();
    if n < 3 {
        return p.to_vec();
    }
    let mut out = vec![p[0]];
    for i in 0..n - 1 {
        let (a, b, d, e) = (
            p[i.saturating_sub(1)],
            p[i],
            p[i + 1],
            p[(i + 2).min(n - 1)],
        );
        let curve = [b, b + (d - a) / 6.0, d - (e - b) / 6.0, d];
        out.extend((1..=3).map(|s| bezier(curve, s as f32 / 3.0)));
    }
    out
}

/// Drawn larger than this, a figure's curves get twice their points.
const CLOSE: f32 = 1.9;
/// And than this, twice as many again, and only a sharp corner stays one.
const HUGE: f32 = 3.0;

/// The same line with a point more between every two, on the curve through them. A real
/// corner, where it turns by more than the cosine `bend`, stays one.
fn finer(p: &[Vec2], closed: bool, bend: f32) -> Vec<Vec2> {
    let n = p.len();
    if n < 3 {
        return p.to_vec();
    }
    let sharp = |i: usize| {
        if !closed && (i == 0 || i == n - 1) {
            return true;
        }
        let (a, b) = (p[i] - p[(i + n - 1) % n], p[(i + 1) % n] - p[i]);
        a.dot(b) < bend * a.length() * b.length()
    };
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..n {
        out.push(p[i]);
        let j = (i + 1) % n;
        if j == 0 && !closed {
            break;
        }
        if sharp(i) || sharp(j) {
            continue;
        }
        let ends = p[(i + n - 1) % n] + p[(j + 1) % n];
        out.push((p[i] + p[j]) * 0.5625 - ends * 0.0625);
    }
    out
}

/// What a glove does.
#[derive(Clone, Copy, PartialEq)]
pub enum Hand {
    Open,
    Hold,
    Fist,
}

/// Draws one figure at a time into the frame's draw list.
pub struct Pen<'a> {
    pub d: &'a mut DrawList,
    m: Mat,
    tag: (&'static str, u32),
    /// The clock of poses, in seconds: it moves 12 times a second, as film did.
    pub t: f32,
    /// What light there is: every color goes this far toward this one, 0 for full day.
    pub gloom: (Color, f32),
    /// The color of the light that falls on everything, white by day. What gives light of its
    /// own is as bright under any.
    pub sun: Color,
    /// Everything is of one metal: the color of its dark, of itself and of its light. Ink stays.
    pub cast: Option<[Color; 3]>,
    /// Draws only this one color, and every shape this much larger. A figure drawn so and then
    /// drawn again as itself has a rim of light.
    pub rim: Option<(Color, f32)>,
}

/// A color as it looks under a colored light.
pub fn under(color: Color, sun: Color) -> Color {
    let dim = |c: u8, s: u8| (u32::from(c) * u32::from(s) / 255) as u8;
    Color {
        r: dim(color.r, sun.r),
        g: dim(color.g, sun.g),
        b: dim(color.b, sun.b),
        a: color.a,
    }
}

/// What gives light of its own: windows, the star of a lamp, a flame.
const SHINES: [Color; 4] = [
    Color::hex(0xf6d58a),
    Color::hex(0xffe3a1),
    Color::hex(0xffb03a),
    Color::hex(0xfff0b8),
];

/// The color a share of the way from one to another.
pub fn mix(a: Color, b: Color, k: f32) -> Color {
    let part = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * k.clamp(0.0, 1.0)).round() as u8;
    Color {
        r: part(a.r, b.r),
        g: part(a.g, b.g),
        b: part(a.b, b.b),
        a: a.a,
    }
}

impl<'a> Pen<'a> {
    pub fn new(d: &'a mut DrawList, t: f32) -> Pen<'a> {
        let m = Mat {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            x: 0.0,
            y: 0.0,
        };
        Pen {
            d,
            m,
            tag: ("art", 0),
            t,
            gloom: (INK, 0.0),
            sun: Color::WHITE,
            cast: None,
            rim: None,
        }
    }

    pub fn tag(&mut self, kind: &'static str, id: u32) -> &mut Pen<'a> {
        self.tag = (kind, id);
        self
    }

    /// Draws `f` about `x, y`, turned and scaled. A negative `sx` mirrors it.
    pub fn at(&mut self, x: f32, y: f32, rot: f32, sx: f32, sy: f32, f: impl FnOnce(&mut Pen<'a>)) {
        let was = self.m;
        let (s, c) = trig::sin_cos(rot);
        let o = was.at(vec2(x, y));
        self.m = Mat {
            a: (was.a * c + was.c * s) * sx,
            b: (was.b * c + was.d * s) * sx,
            c: (was.c * c - was.a * s) * sy,
            d: (was.d * c - was.b * s) * sy,
            x: o.x,
            y: o.y,
        };
        f(self);
        self.m = was;
    }

    pub fn fill(&mut self, color: Color, out: &[Vec2]) {
        if out.len() < 3 {
            return;
        }
        let mut points: Vec<Vec2> = out.iter().map(|&p| self.m.at(p)).collect();
        if self.m.grow() > CLOSE {
            points = finer(&points, true, 0.62);
            if self.m.grow() > HUGE {
                points = finer(&points, true, 0.42);
            }
        }
        let mut color = self.lit(color);
        if let Some((rim, wide)) = self.rim {
            if color.a < 255 {
                return;
            }
            points = grown(&points, wide);
            color = rim;
        }
        self.put(&points, color);
    }

    /// Hands an outline on, unless all of it lies past an edge of the view: the engine works
    /// through every row of a shape, also of one off to the side.
    fn put(&mut self, out: &[Vec2], color: Color) {
        let past = |far: &dyn Fn(&Vec2) -> bool| out.iter().all(far);
        if past(&|q| q.x < 0.0)
            || past(&|q| q.x > VIEW.x)
            || past(&|q| q.y < 0.0)
            || past(&|q| q.y > VIEW.y)
        {
            return;
        }
        self.d.polygon(out, color).tag(self.tag.0, self.tag.1);
    }

    pub(crate) fn lit(&self, color: Color) -> Color {
        let color = match self.cast {
            Some(metal) if color != INK => {
                let [r, g, b] = [color.r, color.g, color.b].map(f32::from);
                let light = (r * 0.3 + g * 0.59 + b * 0.11) / 255.0;
                let shown = if light < 0.5 {
                    mix(metal[0], metal[1], light * 2.0)
                } else {
                    mix(metal[1], metal[2], light * 2.0 - 1.0)
                };
                shown.with_alpha(color.a)
            }
            _ => color,
        };
        let color = if self.sun == Color::WHITE || SHINES.contains(&color) {
            color
        } else {
            under(color, self.sun)
        };
        if self.gloom.1 <= 0.0 {
            color
        } else {
            mix(color, self.gloom.0, self.gloom.1)
        }
    }

    pub fn fill_a(&mut self, color: Color, alpha: f32, out: &[Vec2]) {
        self.fill(color.with_alpha((alpha.clamp(0.0, 1.0) * 255.0) as u8), out);
    }

    /// Ink round outlines that overlap, then their one color.
    pub fn sh(&mut self, color: Color, w: f32, outs: &[Out]) {
        for out in outs {
            self.fill(INK, &grown(out, w));
        }
        for out in outs {
            self.fill(color, out);
        }
    }

    pub fn sh1(&mut self, color: Color, w: f32, out: Out) -> Out {
        self.fill(INK, &grown(&out, w));
        self.fill(color, &out);
        out
    }

    /// Color on the part of `on` that lies in `patch`, a convex outline.
    pub fn shade(&mut self, color: Color, on: &[Vec2], patch: &[Vec2]) {
        if self.rim.is_some() {
            return;
        }
        self.fill(color, &clipped(on, patch));
    }

    /// A smooth line with round ends.
    pub fn line(&mut self, points: &[(f32, f32)], w: f32, color: Color) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
        self.path(&spline(&points), w, color);
    }

    pub fn path(&mut self, points: &[Vec2], w: f32, color: Color) {
        let mut placed: Vec<Vec2> = points.iter().map(|&p| self.m.at(p)).collect();
        if self.m.grow() > CLOSE {
            placed = finer(&placed, false, 0.62);
            if self.m.grow() > HUGE {
                placed = finer(&placed, false, 0.42);
            }
        }
        let mut half = w * self.m.grow() / 2.0;
        let mut color = self.lit(color);
        if let Some((rim, wide)) = self.rim {
            half += wide;
            color = rim;
        }
        let out = ribbon(&placed, half);
        self.put(&out, color);
    }

    pub fn shadow(&mut self, x: f32, y: f32, rx: f32, ry: f32) {
        self.fill_a(INK, 0.2, &ell(x, y, rx, ry));
    }

    /// A hose of a fixed length between two ends: the shorter the reach, the more it bows.
    /// Without a color it is a robot's black hose, with one a sleeve.
    pub fn hose(
        &mut self,
        a: (f32, f32),
        b: (f32, f32),
        length: f32,
        bend: f32,
        w: f32,
        color: Option<Color>,
    ) {
        let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1));
        let reach = (b - a).length().max(0.01);
        let sag = if reach < length {
            (length * length - reach * reach).sqrt() * 0.62 * bend
        } else {
            0.0
        };
        let n = vec2(-(b.y - a.y), b.x - a.x) / reach;
        let points: Vec<Vec2> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                a + (b - a) * t + n * (4.0 * t * (1.0 - t) * sag * 0.75)
            })
            .collect();
        match color {
            Some(color) => {
                self.path(&points, w + 3.6, INK);
                self.path(&points, w - 0.4, color);
            }
            None => {
                self.path(&points, w, INK);
                let lit: Vec<Vec2> = points
                    .iter()
                    .map(|&p| p + vec2(-w * 0.17, -w * 0.12))
                    .collect();
                self.path(&lit, w * 0.24, HOSE_L);
            }
        }
    }

    /// A glove at the wrist `x, y`, the hand along `angle`.
    #[allow(clippy::too_many_arguments)]
    pub fn glove(
        &mut self,
        x: f32,
        y: f32,
        angle: f32,
        s: f32,
        flip: bool,
        hand: Hand,
        cuff: Color,
    ) {
        self.at(x, y, angle, s, if flip { -s } else { s }, |p| {
            let parts = match hand {
                Hand::Fist => vec![ell(5.5, 0.0, 6.0, 5.6), ell_r(4.0, -5.0, 3.0, 2.4, -0.5)],
                Hand::Hold => vec![
                    ell(4.5, 0.0, 5.2, 6.0),
                    ell(9.0, -3.6, 2.6, 2.4),
                    ell(9.6, 0.0, 2.6, 2.4),
                    ell(9.0, 3.6, 2.6, 2.4),
                    ell(3.0, -6.4, 2.6, 2.3),
                ],
                Hand::Open => vec![
                    ell(5.0, 0.0, 5.4, 5.6),
                    ell_r(11.5, -4.0, 4.0, 2.4, -0.35),
                    ell(12.8, 0.4, 4.2, 2.4),
                    ell_r(11.4, 4.6, 4.0, 2.4, 0.4),
                    ell_r(3.4, -6.8, 2.4, 3.8, 0.5),
                ],
            };
            p.sh(GLOVE, 1.9, &parts);
            p.sh1(cuff, 1.7, ell(-0.6, 0.0, 2.2, 5.2));
        });
    }

    /// The pie-cut eye. `open` from 0, shut, to 1.
    pub fn eye(&mut self, x: f32, y: f32, rx: f32, ry: f32, look: (f32, f32), open: f32) {
        self.eye_ink(x, y, rx, ry, look, open, 1.7);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn eye_ink(
        &mut self,
        x: f32,
        y: f32,
        rx: f32,
        ry: f32,
        look: (f32, f32),
        open: f32,
        w: f32,
    ) {
        if open < 0.2 {
            self.line(
                &[
                    (x - rx, y + ry * 0.1),
                    (x, y + ry * 0.55),
                    (x + rx, y + ry * 0.1),
                ],
                w * 1.3,
                INK,
            );
            return;
        }
        let open = open.max(0.25);
        let white = self.sh1(GLOVE, w, ell(x, y, rx, ry * open));
        let (px, py) = (x + look.0 * rx * 0.36, y + look.1 * ry * 0.34);
        let (prx, pry) = (rx * 0.66, ry * 0.68);
        // the slice is left out of the pupil, so an eye is three shapes and not four
        let n = corners(prx.max(pry));
        let mut pupil = vec![vec2(px - prx * 0.1, py + pry * 0.12)];
        for i in 0..=n {
            let (s, c) = trig::sin_cos(-0.4 + (TAU - 0.82) * i as f32 / n as f32);
            pupil.push(vec2(px + prx * c, py + pry * s));
        }
        if look.0.abs() > 0.3 || look.1.abs() > 0.3 || open < 1.0 {
            self.shade(INK, &pupil, &white);
        } else {
            self.fill(INK, &pupil);
        }
    }

    pub fn grin(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let mut out = Vec::new();
        for i in 0..=4 {
            let t = i as f32 / 4.0 * 2.0 - 1.0;
            out.push(vec2(x + t * w, y + h * 0.5 * (1.0 - t * t)));
        }
        for (k, dy) in [
            (0.8, 1.3),
            (0.4, 1.85),
            (0.0, 2.0),
            (-0.4, 1.85),
            (-0.8, 1.3),
        ] {
            out.push(vec2(x + k * w, y + h * dy));
        }
        self.sh1(MOUTH, 1.5, out);
        self.fill(TONGUE, &ell(x, y + h * 1.62, w * 0.42, h * 0.3));
    }

    pub fn oh(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.sh1(MOUTH, 1.5, ell(x, y + h * 0.7, w * 0.45, h * 0.8));
    }

    /// A smile without teeth when `h` is above 0, a frown below.
    pub fn smile(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.line(&[(x - w, y), (x, y + h), (x + w, y)], 2.2, INK);
    }
}

/// From 0 to 1 and level at both ends.
pub fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A swing that dies down: 0 at 0, `n` swings to and fro, 0 from 1 on.
pub fn wobble(u: f32, n: f32) -> f32 {
    if !(0.0..1.0).contains(&u) {
        return 0.0;
    }
    (1.0 - u) * (1.0 - u) * trig::sin(u * n * TAU)
}

/// From 0 past 1 and back to it: how a thing pops into being.
pub fn pop(u: f32) -> f32 {
    let v = u.clamp(0.0, 1.0) - 1.0;
    1.0 + v * v * (2.7 * v + 1.7)
}

/// Where one foot of a walk is.
pub struct Step {
    /// Ahead of the hip, and behind it below 0, in radians of the walk's phase: times how far
    /// the walker goes in a radian, it is a distance.
    pub ahead: f32,
    /// How high off the ground, 0 to 1.
    pub lift: f32,
    /// The shoe's tilt, facing right: below 0 the toe is up, above 0 the heel.
    pub roll: f32,
}

/// The foot that lands at phase 0. It stands for `stance` of the walk, and as it stands it
/// goes back under the walker just as fast as the walker goes on, so it stays where it is on
/// the ground. Then it is lifted, and only then does it swing forward.
pub fn step(phase: f32, stance: f32) -> Step {
    let q = (phase / TAU).rem_euclid(1.0);
    let reach = stance * PI;
    if q < stance {
        let u = q / stance;
        return Step {
            ahead: reach * (1.0 - 2.0 * u),
            lift: 0.0,
            // it lands on its heel, and leaves by its toe
            roll: -0.42 * (1.0 - ease(u / 0.18)) + 0.7 * ease((u - 0.6) / 0.4),
        };
    }
    let v = (q - stance) / (1.0 - stance);
    Step {
        ahead: reach * (2.0 * ease(v) - 1.0),
        lift: trig::sin(v * PI),
        roll: keys(
            v,
            &[(0.0, [0.7]), (0.25, [0.85]), (0.75, [-0.3]), (1.0, [-0.42])],
        )[0],
    }
}

/// The value at `u` between key poses, each a time and its numbers, eased from one to the
/// next. Before the first and after the last it holds.
pub fn keys<const N: usize>(u: f32, poses: &[(f32, [f32; N])]) -> [f32; N] {
    let last = poses[poses.len() - 1];
    if u <= poses[0].0 {
        return poses[0].1;
    }
    for pair in poses.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if u < b {
            let k = ease((u - a) / (b - a));
            return std::array::from_fn(|i| from[i] + (to[i] - from[i]) * k);
        }
    }
    last.1
}

/// The beat the whole farm bobs to, from -1 to 1.
pub fn bounce(t: f32) -> f32 {
    trig::sin(t * TAU * 1.6)
}

/// 0 for the moment an eye is shut.
pub fn blink(t: f32, seed: u32) -> f32 {
    if (t * 0.31 + seed as f32 * 0.37).fract() > 0.965 {
        0.0
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walk goes forward: the foot in the air travels ahead, and the one that stands goes
    /// back under the walker exactly as fast as the walker goes on.
    #[test]
    fn a_standing_foot_does_not_skid_and_a_lifted_one_goes_ahead() {
        for stance in [0.33, 0.36, 0.42] {
            let small = 0.001;
            for i in 0..628 {
                let phase = i as f32 * 0.01;
                let (a, b) = (step(phase, stance), step(phase + small, stance));
                let speed = (b.ahead - a.ahead) / small;
                if a.lift == 0.0 && b.lift == 0.0 {
                    assert!((speed + 1.0).abs() < 0.02, "it skids at {phase}: {speed}");
                } else {
                    assert!(speed > -0.05, "a lifted foot goes back at {phase}: {speed}");
                }
            }
        }
    }
}
