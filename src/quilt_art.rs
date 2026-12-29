//! The farmer's own planet as it looks: a patchwork of plain cloths, stitched together, with pins
//! for trees and buttons for rocks and ponds. Where a patch has taken on another planet's ground
//! it has that one's color, and that one's trees and rocks stand there. What somebody left lying
//! about who sews stands here too, each drawn about the middle of its foot.

use crate::ground::runs;
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::quilt::{ACROSS, PATCHES, REACH, SIDE, shapes, under};
use crate::view::{Look, VIEW, hash, land_of, lump};
use crate::{World, lands_art, place_art};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// The plain cloths, each with what is printed on it and with its light.
const CLOTHS: [[Color; 3]; 7] = [
    [
        Color::hex(0xefe4d0),
        Color::hex(0xe0d1b8),
        Color::hex(0xf9f2e4),
    ],
    [
        Color::hex(0xefc9c0),
        Color::hex(0xe4b3a8),
        Color::hex(0xf7dfd8),
    ],
    [
        Color::hex(0xbfd7e0),
        Color::hex(0xa8c6d3),
        Color::hex(0xd7e7ec),
    ],
    [
        Color::hex(0xf2dda9),
        Color::hex(0xe6ca88),
        Color::hex(0xf9ecca),
    ],
    [
        Color::hex(0xc6d8b4),
        Color::hex(0xb1c89a),
        Color::hex(0xdbe7cd),
    ],
    [
        Color::hex(0xd7cae3),
        Color::hex(0xc4b4d5),
        Color::hex(0xe8e0ef),
    ],
    [
        Color::hex(0xf2cda8),
        Color::hex(0xe5b78a),
        Color::hex(0xf8e0c8),
    ],
];
/// The thread it is all sewn with.
const THREAD: Color = Color::hex(0xc0563f);
/// The colors of pins and buttons.
const BRIGHT: [[Color; 2]; 6] = [
    [RED, RED_L],
    [TEAL, TEAL_L],
    [GOLD, GOLD_L],
    [BLUE, Color::hex(0xa9d3ee)],
    [PLUM, Color::hex(0xc3a4d6)],
    [CREAM, GLOVE],
];

/// What never changes about a patch: which cloth it is of, and what lies on it, all of it about
/// the patch's own middle.
struct Cut {
    cloth: usize,
    /// Spots, or stripes: which it has is told by which there are any of.
    dots: Vec<Vec2>,
    lines: Vec<[Vec2; 2]>,
    /// What lies on it once it has another planet's ground.
    lumps: Vec<(u32, Vec2, f32)>,
    tufts: Vec<(Vec2, f32)>,
    /// The stitches along its upper side and its left one, and those two sides.
    seams: [Vec<Vec2>; 2],
    stitches: Vec<[Vec2; 4]>,
}

/// Whether a place lies in an outline.
fn within(out: &[Vec2], at: Vec2) -> bool {
    let mut inside = false;
    for (k, a) in out.iter().enumerate() {
        let b = out[(k + 1) % out.len()];
        if (a.y > at.y) != (b.y > at.y) && at.x < (b.x - a.x) * (at.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
    }
    inside
}

/// The part of a line that lies in an outline, if it goes in once and out once.
fn inside(out: &[Vec2], a: Vec2, b: Vec2) -> Option<[Vec2; 2]> {
    let n = 40;
    let on = |i: i32| a + (b - a) * (i as f32 / n as f32);
    let first = (0..=n).find(|&i| within(out, on(i)))?;
    let last = (0..=n).rev().find(|&i| within(out, on(i)))?;
    (last > first + 1).then(|| [on(first), on(last)])
}

/// No two that lie side by side are of one cloth.
fn cloths() -> &'static [usize] {
    static ALL: OnceLock<Vec<usize>> = OnceLock::new();
    ALL.get_or_init(|| {
        let wrap = map(YOURS).globe(Wrap::Hexagon);
        let mut out: Vec<usize> = Vec::new();
        for (k, s) in shapes().iter().enumerate() {
            let near = |c: usize| {
                let had = out.iter().zip(shapes()).filter(|&(&had, _)| had == c);
                had.map(|(_, o)| wrap.distance(o.middle, s.middle) / SIDE)
                    .fold(9.0f32, f32::min)
            };
            // the farthest from its like, and of two as far whichever comes first by turns
            let from = (hash(k as u32, 640) * 7.0) as usize;
            let mut best = from % 7;
            for c in (1..7).map(|i| (from + i) % 7) {
                if near(c).min(2.6) > near(best).min(2.6) + 0.01 {
                    best = c;
                }
            }
            out.push(best);
        }
        out
    })
}

fn cuts() -> &'static [Cut] {
    static ALL: OnceLock<Vec<Cut>> = OnceLock::new();
    ALL.get_or_init(|| (0..PATCHES).map(cut).collect())
}

fn cut(k: usize) -> Cut {
    let s = &shapes()[k];
    let seed = k as u32;
    // how far from the seam anything printed stays
    let tight: Vec<Vec2> = s.out.iter().map(|&q| q * 0.9).collect();
    let (mut dots, mut lines) = (Vec::new(), Vec::new());
    let far = SIDE * 0.8;
    match (k % ACROSS + 2 * (k / ACROSS)) % 4 {
        0 => {
            for r in -4..=4 {
                for c in -4..=4 {
                    let aside = if r % 2 == 0 { 0.0 } else { 0.5 };
                    let at = vec2(c as f32 + aside, r as f32) * 58.0;
                    if within(&tight, at) {
                        dots.push(at);
                    }
                }
            }
        }
        1 => {
            // stripes that lean, one way or the other
            let lean = if hash(seed, 611) > 0.5 { 0.5 } else { -0.5 };
            for i in -7..=7 {
                let x = i as f32 * 44.0;
                let (a, b) = (vec2(x - lean * far, -far), vec2(x + lean * far, far));
                lines.extend(inside(&tight, a, b));
            }
        }
        2 => {
            // checks
            for i in -3..=3 {
                let x = i as f32 * 74.0;
                lines.extend(inside(&tight, vec2(x, -far), vec2(x, far)));
                lines.extend(inside(&tight, vec2(-far, x), vec2(far, x)));
            }
        }
        _ => {}
    }
    let lumps = (0..4).map(|i| {
        let id = 7700 + seed * 4 + i;
        let at = vec2(
            (i % 2) as f32 * 150.0 - 75.0 + (hash(id, 1) - 0.5) * 60.0,
            (i / 2) as f32 * 150.0 - 75.0 + (hash(id, 2) - 0.5) * 60.0,
        );
        // back from the seams until none of it hangs over one
        let (mut at, mut size) = (at, 34.0 + hash(id, 3) * 34.0);
        let over = |at: Vec2, size: f32| lump(id, size).iter().any(|&q| !within(&tight, at + q));
        while size > 20.0 && over(at, size) {
            (at, size) = (at * 0.94, size * 0.97);
        }
        (id, at, size)
    });
    let tufts = (0..14).map(|i| {
        let id = 8200 + seed * 14 + i;
        let at = vec2(hash(id, 1) - 0.5, hash(id, 2) - 0.5) * SIDE;
        (at, hash(id, 3))
    });
    let o = &s.out;
    let seams = [vec![o[0], o[1], o[2]], vec![o[0], o[7], o[6]]].map(|side| spline(&side));
    let mut stitches = Vec::new();
    for side in &seams {
        let long: f32 = side.windows(2).map(|w| w[0].distance(w[1])).sum();
        let n = (long / 27.0).round().max(1.0);
        let (mut gone, mut next, mut i) = (0.0, 0.5 * long / n, 0u32);
        for w in side.windows(2) {
            let e = w[1] - w[0];
            let step = e.length().max(0.01);
            while next < gone + step {
                let at = w[0] + e * ((next - gone) / step);
                let along = e / step;
                let across = vec2(-along.y, along.x);
                // there and back again, as a needle goes
                let lean = if i.is_multiple_of(2) { 4.5 } else { -4.5 };
                let (a, b) = (
                    at - across * 8.0 - along * lean,
                    at + across * 8.0 + along * lean,
                );
                // four corners and no round ends, which costs a third as much to draw
                let e = (b - a).normalized() * 1.7;
                let side = vec2(-e.y, e.x);
                stitches.push([a + side, b + side, b - side, a - side]);
                next += long / n;
                i += 1;
            }
            gone += step;
        }
    }
    Cut {
        cloth: cloths()[k],
        dots,
        lines,
        lumps: lumps.collect(),
        tufts: tufts.filter(|t| within(&tight, t.0)).collect(),
        seams,
        stitches,
    }
}

/// The colors of a patch: the ground, what is on it, its light and its seam.
fn colors(w: &World, k: usize) -> [Color; 3] {
    match w.quilt.land(k) {
        Some(planet) => {
            let land = land_of(planet);
            [land.ground, land.patches[0], land.patches[1]]
        }
        None => CLOTHS[cuts()[k].cloth],
    }
}

/// The color of the ground at a place.
pub(crate) fn ground_at(w: &World, at: Vec2) -> Color {
    colors(w, crate::patch_at(at))[0]
}

/// The whole of the ground: the patches that show, their seams, the ways and the ponds.
pub(crate) fn ground(look: &Look, p: &mut Pen) {
    let w = look.w;
    let mut seen = Vec::new();
    for (k, s) in shapes().iter().enumerate() {
        look.each(s.middle, REACH, |q| seen.push((k, q)));
    }
    let moved = |out: &[Vec2], q: Vec2, size: f32| -> Vec<Vec2> {
        out.iter().map(|&e| q + e * size).collect()
    };
    for &(k, q) in &seen {
        let (s, cut) = (&shapes()[k], &cuts()[k]);
        p.tag("patch", k as u32);
        let land = w.quilt.land(k);
        let spread = w.spread(k);
        if land.is_none() || spread < 1.0 {
            let [cloth, print, light] = CLOTHS[cut.cloth];
            // a hair over its own edge, and no gap shows under the seam
            p.fill(cloth, &moved(&s.out, q, 1.004));
            for (i, &at) in cut.dots.iter().enumerate() {
                let color = if i % 5 == 2 { light } else { print };
                p.fill(color, &ell(q.x + at.x, q.y + at.y, 7.5, 5.4));
            }
            for line in &cut.lines {
                p.path(&line.map(|e| q + e), 7.0, print);
            }
        }
        if let Some(planet) = land {
            let land = land_of(planet);
            let grow = if spread < 1.0 { spread } else { 1.004 };
            p.fill(land.ground, &moved(&s.out, q, grow));
            if spread < 0.8 {
                continue;
            }
            for &(id, at, size) in &cut.lumps {
                let color = land.patches[(id % 3) as usize];
                let out = lump(id, size);
                p.at(q.x + at.x, q.y + at.y, 0.0, 1.0, 1.0, |p| {
                    p.fill(color, &out)
                });
            }
            for &(at, size) in &cut.tufts {
                let q = q + at;
                if size < 0.6 {
                    for x in [-4.0f32, 0.0, 4.0] {
                        let blade = [q + vec2(x * 0.5, 0.0), q + vec2(x, -7.0 + x.abs() * 0.4)];
                        p.path(&blade, 2.0, land.tuft);
                    }
                } else {
                    p.fill(
                        land.pebble,
                        &ell(q.x, q.y, 3.0 + size * 3.0, 2.0 + size * 1.4),
                    );
                }
            }
        }
    }
    p.tag("seam", 0);
    for &(k, q) in &seen {
        let cut = &cuts()[k];
        for side in &cut.seams {
            p.path(&moved(side, q, 1.0), 4.0, Color::hex(0xb59f8c));
        }
    }
    for &(k, q) in &seen {
        let bright = w.sewn[k] < 1.4 && ((w.sewn[k] * 9.0) as u32).is_multiple_of(2);
        let color = if bright { GOLD_L } else { THREAD };
        for stitch in &cuts()[k].stitches {
            p.fill(color, &stitch.map(|e| q + e));
        }
    }
    ways(look, p);
    for (i, &(at, r)) in w.map().ponds.iter().enumerate() {
        look.each(at, r.x + 40.0, |q| {
            p.tag("pond", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                pond(p, r, BRIGHT[[3, 0, 2, 1, 4][i % 5]])
            });
        });
    }
}

/// The ways are not worn into cloth: somebody has marked them with a long running stitch.
fn ways(look: &Look, p: &mut Pen) {
    p.tag("way", 0);
    for way in &crate::ground::grounds(YOURS).ways {
        let Some(&first) = way.first() else { continue };
        let far = way
            .iter()
            .map(|&w| (w - first).length())
            .fold(0.0, f32::max);
        look.each(first, far + 40.0, |q| {
            let e = q - first;
            let seen = |at: Vec2| {
                let at = at + e;
                (-60.0..VIEW.x + 60.0).contains(&at.x) && (-60.0..VIEW.y + 60.0).contains(&at.y)
            };
            // told from the way's own beginning, so the stitches stay where they are
            for run in runs(way, seen) {
                let ahead = (run.as_ptr() as usize - way.as_ptr() as usize) / size_of::<Vec2>();
                let gone: f32 = way[..=ahead].windows(2).map(|w| w[0].distance(w[1])).sum();
                dashes(run, gone, 34.0, 20.0, |a, b| {
                    for (wide, color) in [(11.0, Color::hex(0xa8917c)), (7.4, GLOVE)] {
                        p.path(&[a + e, b + e], wide, color);
                    }
                });
            }
        });
    }
}

/// Every so often along a way, a piece of it: from where to where. `gone` is how far along the
/// first point is.
fn dashes(way: &[Vec2], gone: f32, every: f32, long: f32, mut f: impl FnMut(Vec2, Vec2)) {
    let mut far = gone;
    let mut from: Option<Vec2> = None;
    for w in way.windows(2) {
        let step = w[0].distance(w[1]);
        let n = (step / 3.0).ceil().max(1.0) as u32;
        for i in 0..n {
            let at = w[0] + (w[1] - w[0]) * (i as f32 / n as f32);
            let on = (far + step * i as f32 / n as f32) % every < long;
            match (on, from) {
                (true, None) => from = Some(at),
                (false, Some(a)) => {
                    f(a, at);
                    from = None;
                }
                _ => {}
            }
        }
        far += step;
    }
}

/// A button as wide as a pond, face up, and full of rain.
fn pond(p: &mut Pen, r: Vec2, [color, light]: [Color; 2]) {
    let (x, y) = (r.x, r.y);
    let deep = mix(color, INK, 0.32);
    p.fill_a(INK, 0.16, &ell(3.0, 12.0, x + 18.0, y + 14.0));
    p.sh1(deep, 3.0, ell(0.0, 9.0, x + 13.0, y + 11.0));
    p.sh1(color, 3.0, ell(0.0, 0.0, x + 13.0, y + 11.0));
    p.line(
        &[
            (-x * 0.86, -y * 0.52 - 5.0),
            (-x * 0.5, -y * 0.9 - 5.0),
            (0.0, -y - 6.0),
        ],
        4.0,
        light,
    );
    let water = p.sh1(Color::hex(0x4f97b8), 2.6, ell(0.0, 1.0, x, y));
    p.shade(
        Color::hex(0x3f7f9e),
        &water,
        &ell(0.0, y * 0.36, x * 0.96, y * 0.86),
    );
    // its four holes, deep down
    for (a, b) in [(-0.26, -0.3), (0.26, -0.3), (-0.26, 0.34), (0.26, 0.34)] {
        p.fill(Color::hex(0x2c5f7a), &ell(a * x, b * y, x * 0.12, y * 0.15));
    }
    let w = trig::sin(p.t * 1.4) * 5.0;
    p.line(
        &[
            (-x * 0.6 + w, y * 0.5),
            (-x * 0.42 + w, y * 0.62),
            (-x * 0.2 + w, y * 0.66),
        ],
        3.0,
        WATER,
    );
    p.line(
        &[(x * 0.4 - w, -y * 0.58), (x * 0.62 - w, -y * 0.42)],
        3.0,
        WATER,
    );
}

/// A pin stuck in the cloth, as high as a tree.
pub(crate) fn pin(p: &mut Pen, seed: u32, wind: f32) {
    let [color, light] = BRIGHT[(hash(seed, 621) * 6.0) as usize % 6];
    let high = 66.0 + hash(seed, 622) * 24.0;
    let lean = (hash(seed, 623) - 0.5) * 22.0 + trig::sin(p.t * 1.3 + seed as f32) * 1.2;
    let top = vec2(lean + wind * 5.0, -high);
    p.shadow(3.0, 0.0, 17.0, 5.0);
    // the cloth it goes through is drawn together about it
    for a in [-0.5f32, 0.4, 2.7, 3.6] {
        let (s, c) = trig::sin_cos(a);
        p.path(
            &[vec2(c * 6.0, s * 3.0), vec2(c * 15.0, s * 7.0)],
            2.2,
            Color::hex(0xb59f8c),
        );
    }
    p.path(&[Vec2::ZERO, top], 8.6, INK);
    p.path(&[Vec2::ZERO, top], 4.2, STEEL);
    p.path(&[vec2(-0.8, -8.0), top * 0.9 - vec2(0.8, 0.0)], 1.4, GLOVE);
    if hash(seed, 624) < 0.3 {
        // a flat one, cut like a flower
        let out: Out = (0..30)
            .map(|i| {
                let a = i as f32 * TAU / 30.0;
                let (s, c) = trig::sin_cos(a);
                let r = 17.0 + 4.0 * trig::sin(a * 6.0);
                top + vec2(c * r, s * r)
            })
            .collect();
        let out = p.sh1(color, 2.6, out);
        p.shade(
            mix(color, INK, 0.2),
            &out,
            &ell(top.x + 5.0, top.y + 14.0, 22.0, 12.0),
        );
        p.sh1(light, 1.8, ell(top.x, top.y, 7.0, 7.0));
        return;
    }
    let r = 16.5 + hash(seed, 625) * 4.0;
    let ball = p.sh1(color, 2.6, ell(top.x, top.y, r, r));
    p.shade(
        mix(color, INK, 0.2),
        &ball,
        &ell(top.x + r * 0.3, top.y + r * 0.75, r * 1.1, r * 0.7),
    );
    p.fill(
        light,
        &ell_r(top.x - r * 0.35, top.y - r * 0.42, r * 0.34, r * 0.2, -0.6),
    );
}

/// A flat button seen from a little above: its middle, how wide, and how far it leans.
fn button(p: &mut Pen, at: Vec2, r: f32, flat: f32, [color, light]: [Color; 2], two: bool) {
    let deep = mix(color, INK, 0.3);
    let thick = 7.0;
    p.sh1(deep, 2.6, ell(at.x, at.y + thick, r, r * flat));
    let face = p.sh1(color, 2.6, ell(at.x, at.y, r, r * flat));
    let dish = ell(at.x, at.y, r * 0.72, r * flat * 0.72);
    p.shade(mix(color, INK, 0.14), &face, &dish);
    p.shade(
        color,
        &face,
        &ell(
            at.x + 1.0,
            at.y + r * flat * 0.08,
            r * 0.68,
            r * flat * 0.66,
        ),
    );
    let d = r * 0.24;
    let holes: &[(f32, f32)] = if two {
        &[(-1.0, 0.0), (1.0, 0.0)]
    } else {
        &[(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
    };
    for &(x, y) in holes {
        p.fill(
            INK,
            &ell(
                at.x + x * d,
                at.y + y * d * flat,
                r * 0.13,
                r * 0.13 * flat.max(0.7),
            ),
        );
    }
    let arc: Vec<Vec2> = (0..7)
        .map(|i| {
            let (s, c) = trig::sin_cos(3.4 + i as f32 * 0.2);
            at + vec2(c * r * 0.86, s * r * flat * 0.86)
        })
        .collect();
    p.path(&arc, 2.6, light);
}

/// Buttons that lie where they fell, one on the other, for want of rocks.
pub(crate) fn buttons(p: &mut Pen, seed: u32, s: f32) {
    let of = |k: u32| BRIGHT[(hash(seed, 631 + k) * 6.0) as usize % 6];
    p.shadow(5.0 * s, 0.0, 42.0 * s, 10.0 * s);
    let face = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    p.at(0.0, 0.0, 0.0, face * s, s, |p| {
        // one stands on its edge behind the others
        button(
            p,
            vec2(15.0, -33.0),
            25.0,
            0.92,
            of(0),
            seed.is_multiple_of(3),
        );
        button(p, vec2(-6.0, -10.0), 35.0, 0.42, of(1), false);
        button(p, vec2(-13.0, -23.0), 22.0, 0.42, of(2), seed % 3 != 1);
    });
}

/// What lies in the cloth for want of flowers: a small button, or a tuft of yarn.
pub(crate) fn tuft(p: &mut Pen, seed: u32, wind: f32) {
    let [color, light] = BRIGHT[(hash(seed, 641) * 6.0) as usize % 6];
    if seed.is_multiple_of(2) {
        p.sh1(color, 1.6, ell(0.0, -3.0, 8.0, 5.0));
        for x in [-2.4, 2.4] {
            p.fill(INK, &ell(x, -3.2, 1.3, 1.0));
        }
        p.path(&[vec2(-5.0, -5.0), vec2(-2.0, -6.8)], 1.4, light);
        return;
    }
    let sway = trig::sin(p.t + seed as f32) + wind * 4.0;
    for (wide, color) in [(4.6, INK), (2.2, color)] {
        for (x, y) in [(-9.0, -9.0), (-3.5, -14.0), (3.5, -14.0), (9.0, -9.0)] {
            p.path(&[vec2(0.0, 0.0), vec2(x + sway, y)], wide, color);
        }
    }
    p.sh1(light, 1.4, ell(0.0, -2.0, 4.0, 2.6));
}

/// What stands where a tree does, a rock, a flower: on bare cloth its own, and on a patch with
/// another planet's ground that one's.
pub(crate) fn tree(w: &World, i: usize) -> Option<u32> {
    w.quilt.land(usize::from(under().trees[i]))
}
pub(crate) fn rock(w: &World, i: usize) -> Option<u32> {
    w.quilt.land(usize::from(under().rocks[i]))
}

/// A planet's own kind of tree, `size` for the toadstools of the dark one.
pub(crate) fn tall_tree(p: &mut Pen, planet: u32, i: u32, size: f32, wind: f32) {
    match (planet, i % 4) {
        (DRY, 3) => lands_art::barrel(p, i),
        (DRY, _) => lands_art::cactus(p, i, wind),
        (DARK, _) => lands_art::shroom(p, i, size),
        _ => place_art::curl_tree(p, i, wind),
    }
}

/// The sewing machine, where the farmer lays the grounds. It stands on its own iron table, and
/// what it sews on runs off over the edge. `sews` while something has just been sewn.
pub(crate) fn machine(p: &mut Pen, sews: bool) {
    let t = p.t;
    let (black, shine) = (Color::hex(0x35313c), Color::hex(0x5b5668));
    let quick = if sews { 26.0 } else { 1.5 };
    p.shadow(3.0, 2.0, 84.0, 15.0);
    // iron legs with a scroll in them, and the treadle between
    for x in [-1.0, 1.0] {
        let leg = [
            (x * 58.0, -44.0),
            (x * 40.0, -26.0),
            (x * 58.0, -12.0),
            (x * 66.0, 0.0),
        ];
        let back = [
            (x * 34.0, -44.0),
            (x * 52.0, -26.0),
            (x * 38.0, -12.0),
            (x * 32.0, 0.0),
        ];
        for (wide, color) in [(10.0, INK), (4.6, TEAL_S)] {
            p.line(&back, wide, color);
            p.line(&leg, wide, color);
        }
    }
    let tread = trig::sin(t * quick * 0.5) * 0.08;
    p.at(0.0, -9.0, tread, 1.0, 1.0, |p| {
        let plate = p.sh1(TEAL, 2.4, rr(-30.0, -4.0, 60.0, 9.0, 4.0));
        p.shade(TEAL_S, &plate, &rr(-32.0, 1.0, 64.0, 8.0, 0.0));
    });
    p.path(&[vec2(24.0, -10.0), vec2(56.0, -40.0)], 4.6, INK);
    p.path(&[vec2(24.0, -10.0), vec2(56.0, -40.0)], 1.8, STEEL);
    let top = p.sh1(WOOD, 3.0, rr(-80.0, -56.0, 160.0, 13.0, 4.0));
    p.shade(WOOD_S, &top, &rr(-84.0, -49.0, 170.0, 10.0, 0.0));
    // the patchwork under the needle, which goes over the edge of the table and down
    let sway = trig::sin(t * 1.4) * 2.0;
    let squares = [
        (CLOTHS[2][0], RED_L),
        (CLOTHS[3][0], TEAL),
        (CLOTHS[1][0], GOLD_S),
    ];
    p.sh1(
        GLOVE,
        2.6,
        blob(
            &[
                (-22.0, -61.0),
                (-70.0, -62.0),
                (-93.0, -52.0),
                (-96.0 + sway * 0.5, -28.0),
                (-101.0 + sway, -4.0),
                (-70.0 + sway, 2.0),
                (-70.0 + sway * 0.4, -28.0),
                (-68.0, -52.0),
                (-22.0, -54.0),
            ],
            0.07,
        ),
    );
    for (i, (cloth, print)) in squares.into_iter().enumerate() {
        let y = -50.0 + i as f32 * 17.0;
        let x = -84.0 + sway * i as f32 * 0.4 - i as f32 * 1.6;
        p.fill(cloth, &rr(x - 11.0, y, 23.0, 15.0, 2.0));
        p.fill(print, &ell(x, y + 7.5, 3.2, 3.2));
    }
    // the machine itself
    let neck = [
        (38.0, -58.0),
        (40.0, -84.0),
        (37.0, -101.0),
        (16.0, -106.0),
        (-24.0, -106.0),
        (-42.0, -100.0),
    ];
    p.sh1(black, 3.0, rr(-60.0, -64.0, 122.0, 9.0, 4.0));
    p.line(&neck, 33.0, INK);
    p.line(&neck, 27.0, black);
    let head = p.sh1(black, 3.0, rr(-58.0, -117.0, 25.0, 45.0, 9.0));
    p.line(
        &[(-6.0, -116.0), (16.0, -116.0), (36.0, -112.0)],
        2.6,
        shine,
    );
    p.shade(shine, &head, &rr(-56.0, -114.0, 4.0, 30.0, 2.0));
    // gold scrolls, as they all have
    for x in [30.0, 44.0] {
        let curl: Vec<Vec2> = (0..10)
            .map(|i| {
                let (s, c) = trig::sin_cos(1.2 + i as f32 * 0.6);
                let r = 6.5 - i as f32 * 0.5;
                vec2(x + c * r, -74.0 + s * r)
            })
            .collect();
        p.path(&curl, 2.0, GOLD);
    }
    // it looks at what it does, and is pleased with it
    let open = blink(t, 5);
    for x in [-16.0, 6.0] {
        p.eye(x, -104.0, 9.0, 11.0, (-0.5, 0.6), open);
    }
    p.smile(-5.0, -90.0, 13.0, 5.0);
    // needle and foot
    let dip = trig::sin(t * quick) * if sews { 6.0 } else { 2.0 };
    p.path(
        &[vec2(-46.0, -74.0), vec2(-46.0, -64.0 + dip * 0.5)],
        5.4,
        INK,
    );
    p.path(
        &[vec2(-46.0, -74.0), vec2(-46.0, -62.0 + dip * 0.5)],
        2.2,
        STEEL,
    );
    p.sh1(STEEL, 1.8, rr(-52.0, -66.0, 12.0, 4.0, 1.5));
    // the wheel
    p.at(64.0, -92.0, 0.0, 0.62, 1.0, |p| {
        p.sh1(RED, 3.0, ell(0.0, 0.0, 21.0, 21.0));
        p.fill(black, &ell(0.0, 0.0, 14.0, 14.0));
        p.at(0.0, 0.0, t * quick * 0.6, 1.0, 1.0, |p| {
            for i in 0..3 {
                let way = Vec2::from_angle(i as f32 * PI / 3.0) * 14.0;
                p.path(&[way, way * -1.0], 4.0, RED_L);
            }
            p.sh1(GOLD, 1.6, ell(0.0, -15.0, 4.0, 4.0));
        });
    });
    // its spool, and the thread down to the needle
    spool(p, vec2(14.0, -121.0), 0.3, RED, 0.0);
    p.line(
        &[
            (8.0, -132.0),
            (-20.0, -127.0),
            (-44.0, -120.0),
            (-46.0, -74.0),
        ],
        1.8,
        RED,
    );
}

/// A spool that stands: the middle of its foot, how large, and the color of its thread.
fn spool(p: &mut Pen, at: Vec2, s: f32, color: Color, turn: f32) {
    p.at(at.x, at.y, turn, s, s, |p| {
        let ink = 2.8 / s.max(0.5);
        let low = p.sh1(WOOD, ink, ell(0.0, -8.0, 42.0, 13.0));
        p.shade(WOOD_S, &low, &ell(0.0, 0.0, 44.0, 12.0));
        let body = p.sh1(
            color,
            ink,
            blob(
                &[
                    (-32.0, -14.0),
                    (-34.0, -50.0),
                    (-32.0, -88.0),
                    (32.0, -88.0),
                    (34.0, -50.0),
                    (32.0, -14.0),
                    (0.0, -8.0),
                ],
                0.1,
            ),
        );
        p.shade(
            mix(color, INK, 0.22),
            &body,
            &rr(14.0, -100.0, 30.0, 100.0, 0.0),
        );
        for i in 0..6 {
            let y = -78.0 + i as f32 * 12.0;
            p.line(
                &[(-31.0, y), (0.0, y + 6.0), (31.0, y - 1.0)],
                2.0,
                mix(color, INK, 0.34),
            );
        }
        p.line(
            &[(-24.0, -76.0), (-26.0, -50.0), (-24.0, -26.0)],
            4.0,
            mix(color, GLOVE, 0.5),
        );
        let top = p.sh1(WOOD, ink, ell(0.0, -92.0, 42.0, 13.0));
        p.shade(Color::hex(0xdcb07a), &top, &ell(-6.0, -96.0, 34.0, 8.0));
        p.fill(INK, &ell(0.0, -93.0, 8.0, 3.4));
    });
}

/// Three spools as high as a house, and the end of one's thread, which has got away.
pub(crate) fn spools(p: &mut Pen) {
    p.shadow(4.0, 2.0, 122.0, 18.0);
    let t = p.t;
    let end = trig::sin(t * 1.1) * 3.0;
    let loose = [
        (66.0, -8.0),
        (96.0, 10.0),
        (128.0, 4.0),
        (142.0, 18.0),
        (170.0, 14.0 + end),
    ];
    p.line(&loose, 7.0, INK);
    p.line(&loose, 3.4, GOLD);
    spool(p, vec2(-58.0, -2.0), 1.22, TEAL, 0.0);
    spool(p, vec2(56.0, 0.0), 0.94, GOLD, 0.0);
    // one on top of the two, a little askew
    spool(p, vec2(4.0, -104.0), 0.74, RED, 0.07);
    // a pie-eyed one
    let open = blink(t, 3);
    for x in [-72.0, -48.0] {
        p.eye(x, -72.0, 9.5, 12.0, (0.4, 0.5), open);
    }
    p.smile(-60.0, -50.0, 18.0, 7.0);
}

/// A pincushion like a tomato, and it has not minded the pins for years.
pub(crate) fn pincushion(p: &mut Pen) {
    let t = p.t;
    let breath = trig::sin(t * 0.9);
    p.shadow(4.0, 2.0, 118.0, 18.0);
    // the strawberry that hangs on it by a cord
    let swing = trig::sin(t * 1.2) * 2.0;
    p.line(
        &[(70.0, -78.0), (104.0, -80.0), (124.0, -46.0 + swing)],
        6.0,
        INK,
    );
    p.line(
        &[(70.0, -78.0), (104.0, -80.0), (124.0, -46.0 + swing)],
        2.8,
        LEAF,
    );
    p.at(126.0, -20.0 + swing * 0.4, 0.1, 1.0, 1.0, |p| {
        let berry = p.sh1(
            RED,
            2.6,
            blob(
                &[
                    (0.0, 20.0),
                    (-19.0, -4.0),
                    (-15.0, -20.0),
                    (0.0, -23.0),
                    (15.0, -20.0),
                    (19.0, -4.0),
                ],
                0.18,
            ),
        );
        p.shade(RED_S, &berry, &ell(12.0, 6.0, 12.0, 22.0));
        for (x, y) in [(-8.0, -8.0), (3.0, -11.0), (-3.0, 2.0), (7.0, 0.0)] {
            p.fill(GOLD_L, &ell(x, y, 1.7, 2.4));
        }
        p.sh1(LEAF, 2.0, ell(0.0, -22.0, 12.0, 4.6));
    });
    p.at(
        0.0,
        0.0,
        0.0,
        1.0 - breath * 0.008,
        1.0 + breath * 0.014,
        |p| {
            // pins at the back
            for (x, y, a, k) in [
                (-54.0, -96.0, -0.5, 0),
                (-14.0, -112.0, -0.12, 1),
                (44.0, -102.0, 0.4, 2),
            ] {
                stuck(p, x, y, a, 44.0, BRIGHT[k + 1]);
            }
            let body = p.sh1(
                RED,
                3.4,
                blob(
                    &[
                        (-62.0, 3.0),
                        (-104.0, -24.0),
                        (-104.0, -66.0),
                        (-60.0, -102.0),
                        (0.0, -108.0),
                        (60.0, -102.0),
                        (104.0, -66.0),
                        (104.0, -24.0),
                        (62.0, 3.0),
                        (0.0, 7.0),
                    ],
                    0.17,
                ),
            );
            p.shade(RED_S, &body, &ell_r(88.0, -30.0, 36.0, 78.0, -0.2));
            p.line(
                &[(-86.0, -58.0), (-72.0, -82.0), (-46.0, -94.0)],
                6.0,
                RED_L,
            );
            // drawn in by a thread, into slices
            for x in [-1.0, 1.0] {
                for wide in [22.0, 66.0] {
                    p.line(
                        &[
                            (x * 5.0, -104.0),
                            (x * wide, -76.0),
                            (x * (wide + 6.0), -36.0),
                            (x * wide * 0.7, 2.0),
                        ],
                        2.8,
                        RED_S,
                    );
                }
            }
            // its green star
            let star: Out = (0..10)
                .map(|i| {
                    let (s, c) = trig::sin_cos(i as f32 * PI / 5.0 - PI / 2.0);
                    let r = if i % 2 == 0 { 40.0 } else { 13.0 };
                    vec2(c * r, -100.0 + s * r * 0.36)
                })
                .collect();
            p.sh1(LEAF, 2.6, star);
            // asleep or nearly
            let open = blink(p.t, 9) * 0.55;
            for x in [-24.0, 24.0] {
                p.eye(x, -56.0, 13.0, 16.0, (0.1, 0.4), open);
            }
            p.smile(0.0, -26.0, 26.0, 8.0);
            stuck(p, -78.0, -70.0, -0.9, 36.0, BRIGHT[3]);
            stuck(p, 80.0, -66.0, 0.95, 34.0, BRIGHT[5]);
        },
    );
}

/// A pin that sticks in something: where it goes in, how it leans, how much of it shows.
fn stuck(p: &mut Pen, x: f32, y: f32, lean: f32, long: f32, [color, light]: [Color; 2]) {
    p.at(x, y, lean, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -long)], 6.6, INK);
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -long)], 2.8, STEEL);
        p.sh1(color, 2.4, ell(0.0, -long, 10.0, 10.0));
        p.fill(light, &ell(-3.0, -long - 3.4, 3.4, 2.4));
    });
}

/// Shears stuck in the ground by their points, taller than a house.
pub(crate) fn shears(p: &mut Pen) {
    p.shadow(4.0, 2.0, 40.0, 10.0);
    // where they went in
    let nod = trig::sin(p.t * 0.8) * 0.006;
    p.at(0.0, 0.0, 0.1 + nod, 1.0, 1.0, |p| {
        for side in [-1.0f32, 1.0] {
            p.at(0.0, -104.0, side * 0.16, side, 1.0, |p| {
                // the blade
                let blade = p.sh1(
                    STEEL,
                    3.0,
                    blob(
                        &[
                            (-9.0, -4.0),
                            (-7.0, 60.0),
                            (0.0, 108.0),
                            (8.0, 60.0),
                            (11.0, -4.0),
                        ],
                        0.08,
                    ),
                );
                p.shade(STEEL_S, &blade, &rr(2.0, -20.0, 20.0, 140.0, 0.0));
                p.path(&[vec2(-4.0, 6.0), vec2(-2.0, 70.0)], 2.4, GLOVE);
                // its handle
                let arm = [(0.0, 0.0), (6.0, -26.0), (16.0, -44.0)];
                p.line(&arm, 17.0, INK);
                p.line(&arm, 11.0, TEAL);
                let ring: Vec<Vec2> = (0..=22)
                    .map(|i| {
                        let (s, c) = trig::sin_cos(i as f32 * TAU / 22.0);
                        vec2(28.0 + c * 25.0, -72.0 + s * 33.0)
                    })
                    .collect();
                p.path(&ring, 17.0, INK);
                p.path(&ring, 11.0, TEAL);
                p.path(&ring[11..17], 2.8, TEAL_L);
            });
        }
        p.sh1(GOLD, 2.8, ell(0.0, -104.0, 9.0, 9.0));
        p.path(&[vec2(-4.0, -108.0), vec2(4.0, -100.0)], 2.4, INK);
    });
    let heap = [
        (-34.0, 3.0),
        (-22.0, -9.0),
        (0.0, -13.0),
        (24.0, -9.0),
        (36.0, 3.0),
        (0.0, 8.0),
    ];
    p.sh1(CLOTHS[0][0], 2.4, blob(&heap, 0.17));
    p.line(
        &[(-16.0, -4.0), (-4.0, -8.0), (4.0, -3.0)],
        2.0,
        CLOTHS[0][1],
    );
}

/// A thimble as large as a shed.
pub(crate) fn thimble(p: &mut Pen) {
    p.shadow(4.0, 2.0, 62.0, 13.0);
    let body = p.sh1(
        STEEL,
        3.2,
        blob(
            &[
                (-50.0, -2.0),
                (-44.0, -60.0),
                (-30.0, -96.0),
                (0.0, -106.0),
                (30.0, -96.0),
                (44.0, -60.0),
                (50.0, -2.0),
                (0.0, 6.0),
            ],
            0.12,
        ),
    );
    p.shade(STEEL_S, &body, &ell_r(42.0, -40.0, 20.0, 74.0, -0.14));
    for r in 0..5 {
        let y = -90.0 + r as f32 * 13.0;
        let half = 20.0 + r as f32 * 5.5;
        let n = 3 + r;
        for i in 0..=n {
            let x = -half + 2.0 * half * i as f32 / n as f32;
            p.fill(
                Color::hex(0x6b6d6c),
                &ell(x, y + (1.0 - (x / half).powi(2)) * 3.0, 3.0, 2.6),
            );
        }
    }
    p.line(
        &[(-38.0, -56.0), (-30.0, -82.0), (-18.0, -94.0)],
        4.4,
        GLOVE,
    );
    let band = p.sh1(GOLD, 2.8, rr(-54.0, -25.0, 108.0, 24.0, 9.0));
    p.shade(GOLD_S, &band, &rr(20.0, -30.0, 40.0, 34.0, 0.0));
    p.line(&[(-44.0, -19.0), (-20.0, -17.0), (0.0, -16.0)], 3.0, GOLD_L);
    let open = blink(p.t, 21);
    for x in [-13.0, 13.0] {
        p.eye(x, -46.0, 8.5, 10.5, (-0.4, 0.3), open);
    }
    p.oh(0.0, -29.0, 8.0, 5.0);
}

/// The middle of a patch on the ball, and its corners: how far up, and how far round. The rocket's
/// own patch faces whoever opens the map.
fn on_ball(i: f32, j: f32) -> (f32, f32) {
    ((3.5 - j) / 7.0 * 2.64, (i - 2.3) / 8.0 * TAU)
}

/// Each patch on the ball: its outline as places there, and its color; bare ones as the cloth.
pub(crate) fn balls(lands: &[u8]) -> impl Iterator<Item = (Vec<(f32, f32)>, Color, Option<u32>)> {
    (0..PATCHES).map(move |k| {
        let s = &shapes()[k];
        let corner = |n: usize| (s.middle + s.out[n % 8]) / SIDE;
        let mut out = Vec::with_capacity(24);
        for n in 0..8 {
            let (a, b) = (corner(n), corner(n + 1));
            out.extend((0..3).map(|i| {
                let q = a + (b - a) * (i as f32 / 3.0);
                on_ball(q.x, q.y)
            }));
        }
        let land = lands.get(k).copied().unwrap_or(0);
        let planet = (land > 0).then(|| u32::from(land) - 1);
        let color = planet.map_or(CLOTHS[cloths()[k]][0], |planet| land_of(planet).ground);
        (out, color, planet)
    })
}

/// The seams on the ball, each a line of places.
pub(crate) fn ball_seams() -> &'static [Vec<(f32, f32)>] {
    static ALL: OnceLock<Vec<Vec<(f32, f32)>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        for s in shapes() {
            for side in [[0, 1, 2], [0, 7, 6]] {
                let ends = side.map(|n| (s.middle + s.out[n]) / SIDE);
                let line = spline(&ends);
                out.push(line.into_iter().map(|q| on_ball(q.x, q.y)).collect());
            }
        }
        out
    })
}

/// The planet laid out flat, `k` times as large as it is, from its upper left corner: the patches
/// as they are, the ponds, what is plowed, and the rocket.
pub(crate) fn flat(w: &World, p: &mut Pen, corner: Vec2, k: f32) {
    let on = |at: Vec2| corner + at * k;
    for (i, s) in shapes().iter().enumerate() {
        let out: Vec<Vec2> = s.out.iter().map(|&q| on(s.middle + q)).collect();
        p.tag("patch", i as u32).fill(INK, &grown(&out, 2.6));
    }
    for (i, s) in shapes().iter().enumerate() {
        let c = &cuts()[i];
        let [cloth, print, _] = colors(w, i);
        let out: Vec<Vec2> = s.out.iter().map(|&q| on(s.middle + q * 1.004)).collect();
        p.tag("patch", i as u32).fill(cloth, &out);
        let at = |q: Vec2| on(s.middle + q);
        if w.quilt.land(i).is_none() {
            for &dot in c.dots.iter().step_by(2) {
                let q = at(dot);
                p.fill(print, &ell_n(q.x, q.y, 2.3, 1.9, 0.0, 8));
            }
            for line in c.lines.iter().step_by(2) {
                p.path(&line.map(at), 2.0, print);
            }
        } else {
            for &(_, e, size) in &c.lumps {
                let q = at(e);
                p.fill(
                    print,
                    &ell_n(q.x, q.y, size * k * 1.3, size * k * 0.8, 0.0, 14),
                );
            }
        }
    }
    p.tag("seam", 0);
    for (s, c) in shapes().iter().zip(cuts()) {
        for side in &c.seams {
            let side: Vec<Vec2> = side.iter().map(|&q| on(s.middle + q)).collect();
            dashes(&side, 0.0, 8.0, 5.0, |a, b| p.path(&[a, b], 1.8, THREAD));
        }
    }
    p.tag("pond", 0);
    for &(at, r) in w.map().ponds {
        let q = on(at);
        p.sh1(Color::hex(0x4f97b8), 1.8, ell(q.x, q.y, r.x * k, r.y * k));
    }
    p.tag("soil", 0);
    for i in 0..w.tiles.len() {
        if w.tiles[i].tilled {
            let q = on(w.tile_at(i));
            let (x, y) = (T * k * 0.5, 23.0 * k);
            p.fill(SOIL, &rr(q.x - x, q.y - y, x * 2.0, y * 2.0, 0.0));
        }
    }
    let q = on(HOME);
    p.tag("rocket", 0).at(q.x, q.y, 0.0, 0.2, 0.2, |p| {
        place_art::rocket(p, &place_art::Rocket::STILL)
    });
}

/// Each patch as it lies from a place, and its color: for the ball in the corner of the screen.
/// One on the far side comes from both ways round.
pub(crate) fn on_the_map(w: &World, from: Vec2) -> Vec<(Vec<Vec2>, Color)> {
    let wrap = w.globe();
    let mut all = Vec::new();
    for (k, s) in shapes().iter().enumerate() {
        let at = wrap.delta(from, s.middle);
        let (x, y) = (wrap.w, wrap.h);
        let round = [
            Vec2::ZERO,
            vec2(x, 0.0),
            vec2(-x, 0.0),
            vec2(x * 0.5, y),
            vec2(-x * 0.5, y),
            vec2(x * 0.5, -y),
            vec2(-x * 0.5, -y),
        ];
        for at in round.map(|e| at + e) {
            if at.length() < x * 0.5 + SIDE * 0.7 {
                let out = s.out.iter().map(|&q| at + q * 1.01).collect();
                all.push((out, colors(w, k)[0]));
            }
        }
    }
    all
}
