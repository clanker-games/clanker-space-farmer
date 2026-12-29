//! What lies on a planet's ground that nobody can touch: patches, craters, tufts, pebbles, the
//! ways worn into it and the paving in town. It is worked out once for each planet, since
//! nothing of it ever moves, and there is more of it the larger the planet is.

use crate::pen::spline;
use crate::planet::*;
use crate::view::hash;
use engine::prelude::*;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// One thing on the ground: which, where, and how large.
pub struct Speck {
    pub i: u32,
    pub at: Vec2,
    pub size: f32,
}

pub struct Grounds {
    pub patches: Vec<Speck>,
    pub craters: Vec<Speck>,
    /// Tufts and pebbles: the size says which.
    pub tufts: Vec<Speck>,
    pub ways: Vec<Vec<Vec2>>,
    pub roads: Vec<Vec<Vec2>>,
    /// Stones in the roads and the square.
    pub stones: Vec<Speck>,
}

/// How far the paving in the middle of town reaches.
pub const PAVED: Vec2 = vec2(7.6 * T, 3.5 * T);
/// How wide a road is.
pub const ROAD: f32 = 84.0;

pub fn grounds(planet: u32) -> &'static Grounds {
    static ALL: [OnceLock<Grounds>; PLANETS] = [const { OnceLock::new() }; PLANETS];
    ALL[nth(planet)].get_or_init(|| lay(map(planet)))
}

pub fn in_field(map: &Places, at: Vec2, margin: f32) -> bool {
    map.beds().iter().any(|f| {
        at.x > f.x - 24.0 - margin
            && at.x < f.x + (COLS as f32 - 0.5) * T + margin
            && at.y > f.y - 24.0 - margin
            && at.y < f.y + ROW_PITCH * 2.0 + 24.0 + margin
    }) || map.by_the_long_row(at.y, 24.0 + margin)
}

impl Grounds {
    /// Whether a place is on a road, or within so much of one, or in the square it leads to.
    pub fn near_road(&self, wrap: Globe, at: Vec2, margin: f32) -> bool {
        self.roads
            .iter()
            .any(|road| near_way(wrap, road, at) < ROAD / 2.0 + margin)
    }

    /// Whether a place is on a road.
    pub fn on_road(&self, wrap: Globe, at: Vec2) -> bool {
        self.roads
            .iter()
            .any(|road| near_way(wrap, road, at) < ROAD * 0.6)
    }
}

fn lay(map: &'static Places) -> Grounds {
    let wrap = map.globe(Wrap::Hexagon);
    let place = |i: u32| vec2(hash(i, 1) * wrap.w, hash(i, 2) * wrap.h);
    // the first ones are numbered as they always were, and the rest go on far from them
    let some = |from: u32, n: u32| {
        let all = (n as f32 * map.times()) as u32;
        (0..all).map(move |k| {
            if k < n {
                from + k
            } else {
                from * 10 + 5000 + k
            }
        })
    };
    let paved = |at: Vec2, margin: f32| {
        let e = wrap.delta(map.square, at);
        let r = PAVED + vec2(margin, margin);
        let square = !map.roads.is_empty() && vec2(e.x / r.x, e.y / r.y).length() < 1.0;
        square
            || map
                .roads
                .iter()
                .any(|r| near_way(wrap, r, at) < ROAD / 2.0 + margin)
    };
    let patches = some(0, 30).map(|i| Speck {
        i,
        at: place(i),
        size: 50.0 + hash(i, 3) * 90.0,
    });
    let craters = some(100, 17).map(|i| Speck {
        i,
        at: place(i),
        size: 14.0 + hash(i, 3) * 30.0,
    });
    let craters = craters.filter(|s| {
        let room = s.size * 1.4;
        !in_field(map, s.at, room) && !map.built(wrap, s.at, room) && !paved(s.at, room)
    });
    let tufts = some(200, 150).map(|i| Speck {
        i,
        at: place(i),
        size: hash(i, 3),
    });
    let tufts = tufts.filter(|s| !in_field(map, s.at, 10.0) && !paved(s.at, 4.0));
    let roads: Vec<Vec<Vec2>> = map.roads.iter().map(|w| spline(&spline(w))).collect();
    let mut stones = Vec::new();
    if !roads.is_empty() {
        // along the roads, a few to a stretch, and all over the square
        for (n, road) in roads.iter().enumerate() {
            for (k, pair) in road.windows(2).enumerate() {
                let e = pair[1] - pair[0];
                let many = (e.length() / 26.0).round() as u32;
                for j in 0..many {
                    let i = 20_000 + n as u32 * 2000 + k as u32 * 8 + j;
                    let side = vec2(-e.y, e.x).normalized() * ((hash(i, 5) - 0.5) * (ROAD - 24.0));
                    stones.push(Speck {
                        i,
                        at: pair[0] + e * ((j as f32 + 0.5) / many as f32) + side,
                        size: 5.0 + hash(i, 6) * 5.0,
                    });
                }
            }
        }
        for i in 40_000..40_090 {
            let (s, c) = trig::sin_cos(hash(i, 1) * TAU);
            let far = hash(i, 2).sqrt() * 0.92;
            stones.push(Speck {
                i,
                at: map.square + vec2(c * PAVED.x, s * PAVED.y) * far,
                size: 6.0 + hash(i, 6) * 6.0,
            });
        }
    }
    Grounds {
        patches: patches.collect(),
        craters: craters.collect(),
        tufts: tufts.collect(),
        ways: map.ways.iter().map(|w| spline(w)).collect(),
        roads,
        stones,
    }
}

/// How far a place is from a way.
fn near_way(wrap: Globe, way: &[Vec2], at: Vec2) -> f32 {
    let mut near = f32::MAX;
    for pair in way.windows(2) {
        let (e, q) = (pair[1] - pair[0], wrap.delta(pair[0], at));
        let u = (q.dot(e) / e.dot(e)).clamp(0.0, 1.0);
        near = near.min((q - e * u).length());
    }
    near
}

/// The parts of a way that show in a view, each a run of its points.
pub fn runs(way: &[Vec2], seen: impl Fn(Vec2) -> bool) -> Vec<&[Vec2]> {
    let mut out = Vec::new();
    let mut from: Option<usize> = None;
    for i in 1..way.len() {
        // a stretch shows if any place on it might
        let shows = seen(way[i - 1]) || seen(way[i]) || seen((way[i - 1] + way[i]) * 0.5);
        match (shows, from) {
            (true, None) => from = Some(i - 1),
            (false, Some(a)) => {
                out.push(&way[a..i]);
                from = None;
            }
            _ => {}
        }
    }
    if let Some(a) = from {
        out.push(&way[a..]);
    }
    out
}
