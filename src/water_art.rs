//! The water of the dry planet as it is drawn on the farm: the pipes on the ground, the hose in
//! hand, the bed of the lake, and the gauge of the tower.

use crate::World;
use crate::lands_art as art;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::view::{VIEW, hash};
use engine::prelude::*;
use std::collections::BTreeMap;
use std::f32::consts::PI;

/// How thick a pipe is, one along a row, and the hose in hand.
const MAIN_PIPE: f32 = 12.0;
const THIN: f32 = 5.4;
const HOSE: f32 = 9.0;
/// Seconds a hose takes to snap into a pipe.
const SNAP: f32 = 0.42;
/// The squares pipes keep to.
const CELL: f32 = 24.0;

/// The same line with its corners rounded off.
fn rounded(line: &[Vec2], r: f32) -> Vec<Vec2> {
    let n = line.len();
    let mut out = Vec::with_capacity(n * 4);
    for i in 0..n {
        if i == 0 || i + 1 == n {
            out.push(line[i]);
            continue;
        }
        let (a, b, c) = (line[i - 1], line[i], line[i + 1]);
        let (u, v) = (a - b, c - b);
        let r = r.min(u.length() * 0.5).min(v.length() * 0.5);
        let (from, to) = (b + u.normalized() * r, b + v.normalized() * r);
        for k in 0..=5 {
            let t = k as f32 / 5.0;
            let s = 1.0 - t;
            out.push(from * (s * s) + b * (2.0 * s * t) + to * (t * t));
        }
    }
    out
}

/// So many points evenly along a line.
fn evenly(line: &[Vec2], n: usize) -> Vec<Vec2> {
    let all: f32 = line.windows(2).map(|p| p[0].distance(p[1])).sum();
    let mut out = Vec::with_capacity(n);
    let (mut i, mut gone) = (0, 0.0);
    for k in 0..n {
        let want = all * k as f32 / (n - 1) as f32;
        while i + 2 < line.len() && gone + line[i].distance(line[i + 1]) < want {
            gone += line[i].distance(line[i + 1]);
            i += 1;
        }
        let long = line[i].distance(line[i + 1]).max(0.01);
        out.push(line[i] + (line[i + 1] - line[i]) * ((want - gone) / long).clamp(0.0, 1.0));
    }
    out
}

/// All the pipes as the lines they make together, each stretch once however many share it.
/// Told in places on the map, which may run on past its edge.
fn net(w: &World) -> Vec<Vec<Vec2>> {
    const WAYS: [Vec2; 4] = [
        vec2(1.0, 0.0),
        vec2(0.0, 1.0),
        vec2(-1.0, 0.0),
        vec2(0.0, -1.0),
    ];
    let wrap = w.globe();
    let key = |at: Vec2| {
        let at = wrap.norm(at + vec2(1.0, 1.0));
        ((at.x / CELL) as i32, (at.y / CELL) as i32)
    };
    let mut open: BTreeMap<(i32, i32), [bool; 4]> = BTreeMap::new();
    for (run, pipe) in w.water.runs.iter().zip(&w.water.works.laid) {
        if run.age < SNAP {
            continue;
        }
        let base = w.source(pipe.from);
        for pair in run.way.windows(2) {
            let (e, long) = (pair[1] - pair[0], pair[0].distance(pair[1]));
            let way = match (e.x.abs() > e.y.abs(), e.x + e.y > 0.0) {
                (true, true) => 0,
                (false, true) => 1,
                (true, false) => 2,
                (false, false) => 3,
            };
            for k in 0..(long / CELL).round() as u32 {
                let at = base + pair[0] + WAYS[way] * (CELL * k as f32);
                open.entry(key(at)).or_default()[way] = true;
                open.entry(key(at + WAYS[way] * CELL)).or_default()[(way + 2) % 4] = true;
            }
        }
    }
    let ends: Vec<(i32, i32)> = open
        .iter()
        .filter(|(_, ways)| ways.iter().filter(|&&w| w).count() != 2)
        .map(|(&at, _)| at)
        .collect();
    let mut out = Vec::new();
    for start in ends {
        for first in 0..4 {
            if !open[&start][first] {
                continue;
            }
            let mut at = vec2(start.0 as f32, start.1 as f32) * CELL;
            let mut line = vec![at];
            let mut way = first;
            loop {
                open.entry(key(at)).or_default()[way] = false;
                at += WAYS[way] * CELL;
                let here = open.entry(key(at)).or_default();
                here[(way + 2) % 4] = false;
                let left: Vec<usize> = (0..4).filter(|&k| here[k]).collect();
                // on through the squares that have one way in and one way out
                let &[next] = left.as_slice() else { break };
                if ends_here(&line, at, key(at), start) {
                    break;
                }
                if next != way {
                    line.push(at);
                }
                way = next;
            }
            line.push(at);
            out.push(line);
        }
    }
    out
}

/// A line that has come back to where it began goes no further.
fn ends_here(line: &[Vec2], at: Vec2, key: (i32, i32), start: (i32, i32)) -> bool {
    key == start && line[0].distance(at) > 1.0
}

/// Where a place on the map is in the picture. Other places near it are told from it.
fn seen(w: &World, cam: Vec2, at: Vec2) -> Vec2 {
    w.globe().delta(cam, at) + VIEW * 0.5
}

/// The pipes that are laid, those along the rows, and the hose in hand.
pub fn on_ground(w: &World, p: &mut Pen, cam: Vec2) {
    if w.map().well.is_none() {
        return;
    }
    let wrap = w.globe();
    let from_here = |base: Vec2, line: &[Vec2]| -> Vec<Vec2> {
        let q = seen(w, cam, wrap.norm(base));
        line.iter().map(|&at| q + (at - base)).collect()
    };
    let t = w.clock as f32 / 60.0;
    // the thin ones first: along the head of each row, with a drip for every plant
    let mut thin = Vec::new();
    let taps = w.taps();
    for pipe in &w.water.works.laid {
        let tap = &taps[pipe.tap as usize];
        let at = seen(w, cam, tap.at);
        let row = |i: usize| at + wrap.delta(tap.at, w.tile_at(i)) + vec2(0.0, -21.0);
        if tap.tiles.iter().any(|&tile| w.plot(tile).is_some()) {
            // down along the heads of its rows, and into each as far as that goes
            let mut ends: BTreeMap<i32, f32> = BTreeMap::new();
            for &tile in &tap.tiles {
                let q = row(tile);
                let end = ends.entry(q.y.round() as i32).or_insert(at.x);
                if (q.x - at.x).abs() > (*end - at.x).abs() {
                    *end = q.x;
                }
            }
            let heads = ends.keys().map(|&y| y as f32).chain([at.y]);
            let (top, low) = heads.fold((at.y, at.y), |(a, b), y| (a.min(y), b.max(y)));
            thin.push(vec![vec2(at.x, top), vec2(at.x, low)]);
            for (&y, &x) in &ends {
                let past = if x < at.x { -20.0 } else { 20.0 };
                thin.push(vec![vec2(at.x, y as f32), vec2(x + past, y as f32)]);
            }
            continue;
        }
        let (Some(&first), Some(&last)) = (tap.tiles.first(), tap.tiles.last()) else {
            continue;
        };
        let (a, b) = (row(first), row(last));
        let (a, b) = (a - vec2(20.0, 0.0), b + vec2(20.0, 0.0));
        if field_of(first) == 2 {
            thin.push(vec![a, b]);
        } else {
            let end = if tap.face < 0.0 { a } else { b };
            thin.push(vec![vec2(at.x, a.y), end]);
        }
    }
    p.tag("pipes", 0);
    art::pipes(p, &thin, &[], THIN, t);
    let lines: Vec<Vec<Vec2>> = net(w)
        .iter()
        .map(|line: &Vec<Vec2>| rounded(&from_here(line[0], line), 16.0))
        .collect();
    let mut flows = Vec::new();
    let mut late: Vec<Vec<Vec2>> = Vec::new();
    for (run, pipe) in w.water.runs.iter().zip(&w.water.works.laid) {
        let q = seen(w, cam, w.source(pipe.from));
        let way: Vec<Vec2> = run.way.iter().map(|&at| q + at).collect();
        if run.age >= SNAP {
            if w.water.works.level >= 1.0 {
                flows.push(way);
            }
        } else if run.lay.len() > 1 {
            // it snaps from where it lay to where it goes, past it and back
            let u = pop(run.age / SNAP);
            let (a, b) = (evenly(&run.lay, 28), evenly(&way, 28));
            late.push(
                a.iter()
                    .zip(&b)
                    .map(|(&a, &b)| q + a + (b - q - a) * u)
                    .collect(),
            );
        }
    }
    p.tag("pipes", 1);
    art::pipes(p, &lines, &flows, MAIN_PIPE, t);
    // brass where one goes off another
    let mut met: BTreeMap<(i32, i32), (u32, Vec2)> = BTreeMap::new();
    for line in &lines {
        for &q in line.first().into_iter().chain(line.last()) {
            let key = ((q.x / 4.0).round() as i32, (q.y / 4.0).round() as i32);
            met.entry(key).or_insert((0, q)).0 += 1;
        }
    }
    for (n, q) in met.values() {
        if *n > 2 {
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.sh1(GOLD, 2.0, ell(0.0, 0.0, 10.0, 9.0));
                p.fill(GOLD_L, &ell(-2.6, -3.0, 3.4, 2.2));
            });
        }
    }
    if let Some(hose) = &w.water.hose {
        let q = seen(w, cam, w.source(hose.from));
        late.push(hose.trail.iter().map(|&at| q + at).collect());
    }
    let taut = w.water.hose.as_ref().map_or(0.0, |h| h.taut);
    p.tag("hose", 0);
    let late: Vec<Vec<Vec2>> = late.iter().map(|line| spline(line)).collect();
    art::pipes(p, &late, &[], HOSE - taut * 2.6, t);
}

/// The bed of the lake there was: plates of mud, with the cracks between them, in an oval that
/// reaches `r`.
pub fn mud(p: &mut Pen, seed: u32, r: Vec2, crack: Color, plate: Color) {
    const SIDE: f32 = 21.0;
    p.fill(crack, &ell(0.0, 0.0, r.x, r.y));
    let oval = ell(0.0, 0.0, r.x - 3.0, r.y - 3.0);
    // six-sided plates in a comb, whose corners are shared and each a little off its place
    let (dx, dy) = (SIDE * 1.732, SIDE * 1.5);
    let corner = |x: f32, y: f32| {
        let k = ((x + 900.0) * 0.21).round() as u32 * 977 + ((y + 900.0) * 0.21).round() as u32;
        vec2(
            x + (hash(k, seed + 5) - 0.5) * 13.0,
            (y + (hash(k, seed + 6) - 0.5) * 13.0) * 0.62,
        )
    };
    let (nx, ny) = ((r.x / dx) as i32 + 1, (r.y / dy / 0.62) as i32 + 1);
    for j in -ny..=ny {
        for i in -nx..=nx {
            let c = vec2(
                (i as f32 + if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 }) * dx,
                j as f32 * dy,
            );
            if vec2(c.x / (r.x + 6.0), c.y * 0.62 / (r.y + 6.0)).length() > 1.0 {
                continue;
            }
            let points: Vec<Vec2> = (0..6)
                .map(|k| {
                    let (s, co) = trig::sin_cos((k as f32 + 0.5) * PI / 3.0);
                    corner(c.x + co * SIDE, c.y + s * SIDE)
                })
                .collect();
            let mid = points.iter().fold(Vec2::ZERO, |a, &q| a + q) / 6.0;
            let points: Vec<Vec2> = points
                .iter()
                .map(|&q| q - (q - mid).normalized() * 1.9)
                .collect();
            let k = hash((i + 50) as u32 * 61 + (j + 50) as u32, seed);
            p.shade(mix(plate, crack, k * 0.34), &points, &oval);
        }
    }
}

/// The water in that bed, `full` of 1: first a puddle in its middle, and then all of it.
pub fn lake(p: &mut Pen, r: Vec2, full: f32) {
    if full <= 0.0 {
        return;
    }
    let k = 0.2 + 0.8 * ease(full);
    let (x, y) = ((r.x - 2.0) * k, (r.y - 2.0) * k);
    let shore: Vec<(f32, f32)> = (0..16)
        .map(|i| {
            let (s, c) = trig::sin_cos(i as f32 * PI / 8.0);
            // the shore is as crooked as the ground, until the bed is full
            let k = 1.0 - (1.0 - full) * hash(i, 93) * 0.3;
            (c * x * k, s * y * k)
        })
        .collect();
    let deep = Color::hex(0x3f8fb2);
    let water = p.sh1(deep, 3.0, blob(&shore, 0.17));
    p.shade(
        Color::hex(0x5cb3cd),
        &water,
        &ell(-4.0, 9.0, x * 0.93, y * 0.84),
    );
    p.shade(
        Color::hex(0x86d0dd),
        &water,
        &ell_r(-x * 0.42, -y * 0.5, x * 0.2, 4.0, -0.04),
    );
    for i in 0..4 {
        let q = (p.t * 0.28 + i as f32 * 0.25).fract();
        let at = vec2(
            (hash(i, 94) - 0.5) * x * 1.1,
            (hash(i, 95) - 0.35) * y * 0.7,
        );
        let ring = ell(at.x, at.y, 8.0 + q * 34.0, 3.0 + q * 13.0);
        let ring: Vec<Vec2> = ring.iter().chain(ring.first()).copied().collect();
        p.path(&ring, 2.8 * (1.0 - q), Color::hex(0xe9f8fb));
    }
    if full >= 1.0 {
        // something took root at once
        for (i, (kx, ky)) in [(0.72, 0.38), (0.8, 0.12), (-0.78, 0.3), (-0.6, 0.62)]
            .into_iter()
            .enumerate()
        {
            let at = vec2(kx * x, ky * y + trig::sin(p.t * 1.4 + i as f32) * 1.0);
            let pad = p.sh1(LEAF, 2.2, ell(at.x, at.y, 17.0, 8.4));
            p.shade(
                Color::hex(0x55842f),
                &pad,
                &ell(at.x + 5.0, at.y + 4.0, 14.0, 5.0),
            );
            p.path(&[at, at + vec2(14.0, -5.0)], 2.0, INK);
            if i % 2 == 0 {
                p.sh1(GLOVE, 1.8, ell(at.x - 4.0, at.y - 5.0, 6.4, 4.6));
                p.fill(GOLD, &ell(at.x - 4.0, at.y - 5.6, 2.4, 2.0));
            }
        }
    }
}

/// How full the tower is, over the purse: a tower no larger than a thumb, and how many waterings
/// are in it.
pub fn gauge(w: &World, p: &mut Pen) {
    if w.map().well.is_none() || w.inside.is_some() {
        return;
    }
    let (full, y) = (w.tower_full(), 494.0);
    p.tag("gauge", 0)
        .sh1(CREAM, 3.0, rr(18.0, y, 108.0, 68.0, 16.0));
    for x in [36.0, 58.0] {
        p.path(&[vec2(x, y + 44.0), vec2(x, y + 58.0)], 5.0, INK);
    }
    p.sh1(GLASS, 2.2, rr(32.0, y + 20.0, 30.0, 28.0, 4.0));
    let high = 28.0 * full;
    if high > 1.0 {
        let slap = trig::sin(p.t * 2.2) * 1.2;
        let (low, top) = (y + 48.0, y + 48.0 - high);
        p.fill(
            art::HOSE,
            &poly(&[
                (32.0, top - slap),
                (62.0, (top + slap).min(low)),
                (62.0, low),
                (32.0, low),
            ]),
        );
    }
    p.sh1(
        RED,
        2.0,
        poly(&[(27.0, y + 20.0), (47.0, y + 7.0), (67.0, y + 20.0)]),
    );
    let words = (w.water.works.level as u32).to_string();
    let color = if full < 0.08 { RED } else { INK };
    letters::centered(p.d, Face::Loud, 96.0, y + 44.0, 22.0, color, &words);
}
