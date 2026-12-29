//! The planets as they look from space, for the star map and the page of the pups' routes: balls
//! that turn, with a day side and a night side. Pebble is sand with craters, Cushion is moss
//! under clouds, Roundabout has hills, the ring road and a town whose lamps are lit at night,
//! Biscuit is baked clay, cracked right across, with table rocks and an empty lake, and Nightcap
//! is dark all round, with groves that glow, a lighthouse and a striped cap over its pole. They
//! are pictures and no maps: where things lie on them is chosen for how it looks. Only the farm is told by the state, as a green patch that grows with what is planted.

use crate::World;
use crate::pen::{pal::*, *};
use crate::planet::*;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// Seconds a planet takes to turn once.
pub(crate) const DAY: [f32; PLANETS] = [60.0, 78.0, 110.0, 94.0, 86.0, 90.0];
/// How far the axis leans over, and how far its top leans toward whoever looks.
const LEAN: [(f32, f32); PLANETS] = [
    (-0.3, 0.22),
    (0.2, 0.3),
    (-0.2, 0.26),
    (0.26, 0.24),
    (0.34, 0.42),
    (-0.24, 0.3),
];
/// The way to the sun: up on the left, and this side of the planets.
const SUN: Vec3 = Vec3::new(-0.66, -0.56, 0.5);
/// How much of the ball is dusk, and how much is night: the smaller, the more.
const DUSK: f32 = 0.42;
const NIGHT_IN: f32 = 0.62;

/// A place on a ball: how far up from its middle, and how far round, in radians.
type Spot = (f32, f32);

/// The farm, which faces whoever opens the map.
const FARM: [Spot; PLANETS] = [
    (0.12, -0.22),
    (0.1, -0.3),
    (0.24, -0.5),
    (0.2, -0.34),
    (0.02, -0.3),
    (0.34, -0.3),
];

/// What stands out from the ball, and shows on its edge: where, how wide and how high.
const KNOLLS: &[(Spot, f32, f32)] = &[
    ((0.95, 0.4), 0.42, 0.055),
    ((0.55, 1.25), 0.36, 0.06),
    ((-0.62, -0.75), 0.4, 0.05),
    ((-0.35, 2.05), 0.42, 0.065),
    ((0.35, 2.75), 0.38, 0.055),
    ((-0.95, 1.1), 0.4, 0.05),
    ((0.75, -1.9), 0.42, 0.06),
    ((-0.2, -2.5), 0.4, 0.06),
    ((-0.9, 3.0), 0.42, 0.055),
    ((0.2, -1.35), 0.3, 0.05),
];
const CRATERS: &[(Spot, f32)] = &[
    ((-0.42, 0.42), 0.36),
    ((0.62, 0.42), 0.2),
    ((0.02, 1.5), 0.27),
    ((-0.72, 2.5), 0.24),
    ((0.42, 2.3), 0.34),
    ((-0.32, -1.62), 0.32),
    ((0.72, -1.0), 0.17),
    ((0.25, -2.75), 0.22),
    ((-0.95, -0.35), 0.15),
];

/// Cushion's moss grows in puffs.
const PUFFS: &[(Spot, f32, f32)] = &[
    ((0.78, 0.35), 0.4, 0.045),
    ((0.92, -0.75), 0.36, 0.04),
    ((0.35, 0.85), 0.34, 0.045),
    ((-0.42, 0.25), 0.4, 0.045),
    ((-0.62, -0.7), 0.38, 0.045),
    ((-0.2, 1.4), 0.4, 0.05),
    ((0.72, 1.6), 0.38, 0.045),
    ((-0.85, 1.2), 0.38, 0.04),
    ((0.2, 2.2), 0.42, 0.05),
    ((-0.5, 2.5), 0.38, 0.045),
    ((0.8, 2.8), 0.4, 0.045),
    ((0.0, -3.05), 0.4, 0.05),
    ((-0.8, -2.3), 0.4, 0.045),
    ((0.45, -2.3), 0.4, 0.05),
    ((-0.12, -1.85), 0.34, 0.045),
    ((0.5, -1.4), 0.34, 0.045),
    ((-0.35, -1.3), 0.3, 0.04),
];
/// Clouds: where, how large, and how much faster than the ground they go round.
const CLOUDS: &[(Spot, f32, f32)] = &[
    ((0.55, 0.45), 1.0, 0.35),
    ((-0.5, -0.15), 0.85, 0.5),
    ((0.05, 1.9), 1.1, 0.4),
    ((0.62, -2.5), 0.9, 0.35),
    ((-0.55, 3.0), 1.0, 0.5),
    ((-0.02, -1.5), 0.8, 0.4),
];

/// Roundabout's hills.
const HILLS: &[(Spot, f32, f32)] = &[
    ((1.0, 0.35), 0.28, 0.05),
    ((0.98, -0.9), 0.27, 0.042),
    ((1.02, 2.2), 0.28, 0.055),
    ((1.0, -2.4), 0.28, 0.046),
    ((0.68, 0.95), 0.26, 0.05),
    ((0.72, -0.35), 0.24, 0.042),
    ((0.64, -1.35), 0.27, 0.055),
    ((0.62, 1.85), 0.25, 0.046),
    ((0.66, 2.75), 0.26, 0.05),
    ((0.62, -2.2), 0.24, 0.042),
    ((0.47, 0.38), 0.19, 0.055),
    ((0.36, 1.5), 0.22, 0.046),
    ((0.3, -1.75), 0.21, 0.05),
    ((0.33, 2.45), 0.2, 0.042),
    ((0.36, -2.75), 0.21, 0.055),
    ((-0.28, -1.0), 0.22, 0.046),
    ((-0.42, -0.45), 0.26, 0.05),
    ((-0.36, 0.22), 0.2, 0.042),
    ((-0.62, 0.5), 0.25, 0.055),
    ((-0.36, 1.3), 0.2, 0.046),
    ((-0.5, 1.95), 0.26, 0.05),
    ((-0.55, -3.0), 0.26, 0.055),
    ((-0.36, -2.35), 0.23, 0.046),
    ((-0.5, -1.6), 0.26, 0.05),
    ((-1.0, -0.4), 0.28, 0.042),
    ((-0.98, 1.2), 0.27, 0.055),
    ((-1.02, 2.6), 0.28, 0.046),
    ((-0.98, -2.2), 0.27, 0.05),
];
/// Biscuit's table rocks, which stand in rows as the wind left them.
const TABLES: &[(Spot, f32, f32)] = &[
    ((0.86, 0.3), 0.2, 0.06),
    ((0.74, 0.74), 0.16, 0.05),
    ((0.98, -0.6), 0.2, 0.06),
    ((-0.52, -0.52), 0.18, 0.06),
    ((-0.7, -0.1), 0.15, 0.05),
    ((-0.42, 1.55), 0.2, 0.065),
    ((-0.2, 1.95), 0.15, 0.05),
    ((0.5, 1.8), 0.19, 0.06),
    ((0.72, 2.5), 0.2, 0.065),
    ((-0.6, 2.8), 0.2, 0.06),
    ((0.1, 2.9), 0.17, 0.05),
    ((-0.36, -2.6), 0.2, 0.065),
    ((0.5, -2.4), 0.19, 0.055),
    ((0.62, -1.6), 0.18, 0.06),
    ((-0.24, -1.5), 0.17, 0.05),
    ((-0.9, -1.4), 0.2, 0.06),
    ((-0.95, 0.9), 0.2, 0.06),
];
/// The cracks in it, each a line along the ground.
const CRACKS: &[&[Spot]] = &[
    &[
        (0.62, -0.3),
        (0.5, 0.1),
        (0.52, 0.42),
        (0.3, 0.7),
        (0.36, 1.1),
        (0.16, 1.5),
    ],
    &[(0.52, 0.42), (0.72, 0.56), (0.9, 1.0)],
    &[(0.3, 0.7), (0.06, 0.62), (-0.1, 0.86)],
    &[
        (-0.3, -1.1),
        (-0.12, -0.84),
        (-0.2, -0.5),
        (-0.4, -0.24),
        (-0.36, 0.12),
    ],
    &[(-0.2, -0.5), (0.0, -0.3), (-0.02, 0.0)],
    &[(-0.75, 0.3), (-0.62, 0.8), (-0.74, 1.3), (-0.6, 1.8)],
    &[
        (0.36, 2.0),
        (0.2, 2.4),
        (0.4, 2.8),
        (0.28, 3.3),
        (0.42, 3.7),
    ],
    &[(0.2, 2.4), (-0.1, 2.5), (-0.3, 2.3)],
    &[
        (0.0, -2.9),
        (-0.1, -2.4),
        (0.14, -2.0),
        (0.06, -1.6),
        (0.26, -1.2),
    ],
    &[(0.14, -2.0), (0.36, -1.9), (0.7, -2.1)],
];
/// Where its lake was.
const LAKEBED: Spot = (-0.12, 0.42);

/// Nightcap's hills, all of them asleep.
const HUMPS: &[(Spot, f32, f32)] = &[
    ((0.5, 0.85), 0.34, 0.05),
    ((0.36, -1.2), 0.32, 0.055),
    ((-0.5, -0.65), 0.36, 0.05),
    ((-0.3, 1.35), 0.32, 0.055),
    ((-0.75, 0.55), 0.36, 0.05),
    ((0.45, 2.2), 0.34, 0.055),
    ((-0.35, 2.65), 0.36, 0.05),
    ((-0.6, -2.3), 0.34, 0.055),
    ((0.25, -2.5), 0.32, 0.05),
    ((-0.2, -1.6), 0.3, 0.05),
    ((-1.05, -1.3), 0.36, 0.05),
    ((-1.0, 2.0), 0.36, 0.055),
    // the bobble on its cap
    ((PI / 2.0, 0.0), 0.12, 0.06),
];
/// The groves that glow on it: where, and in which of the three colors.
const GROVES: &[(Spot, usize)] = &[
    ((0.42, 0.2), 0),
    ((-0.28, -0.05), 1),
    ((-0.52, 0.18), 2),
    ((0.12, 0.62), 1),
    ((0.5, -0.75), 2),
    ((-0.1, -0.85), 0),
    ((-0.12, 1.1), 0),
    ((0.3, 1.5), 2),
    ((-0.62, 1.2), 1),
    ((0.1, 2.0), 1),
    ((-0.5, 2.2), 0),
    ((0.35, 2.8), 0),
    ((-0.15, 3.1), 2),
    ((-0.6, -2.8), 1),
    ((0.15, -2.2), 1),
    ((-0.35, -1.95), 2),
    ((0.3, -1.6), 0),
    ((-0.62, -1.4), 0),
];

/// The stuffing of the farmer's own, which bulges between the seams.
const STUFFING: &[(Spot, f32, f32)] = &[
    ((1.0, -3.0), 0.3, 0.034),
    ((1.0, -2.21), 0.3, 0.042),
    ((1.0, -1.43), 0.3, 0.034),
    ((1.0, -0.65), 0.3, 0.042),
    ((1.0, 0.14), 0.3, 0.034),
    ((1.0, 0.93), 0.3, 0.042),
    ((1.0, 1.71), 0.3, 0.034),
    ((1.0, 2.5), 0.3, 0.042),
    ((0.6, -2.61), 0.3, 0.042),
    ((0.6, -1.82), 0.3, 0.034),
    ((0.6, -1.04), 0.3, 0.042),
    ((0.6, -0.25), 0.3, 0.034),
    ((0.6, 0.53), 0.3, 0.042),
    ((0.6, 1.32), 0.3, 0.034),
    ((0.6, 2.1), 0.3, 0.042),
    ((0.6, 2.89), 0.3, 0.034),
    ((0.2, -3.0), 0.3, 0.034),
    ((0.2, -2.21), 0.3, 0.042),
    ((0.2, -1.43), 0.3, 0.034),
    ((0.2, -0.65), 0.3, 0.042),
    ((0.2, 0.14), 0.3, 0.034),
    ((0.2, 0.93), 0.3, 0.042),
    ((0.2, 1.71), 0.3, 0.034),
    ((0.2, 2.5), 0.3, 0.042),
    ((-0.2, -2.61), 0.3, 0.042),
    ((-0.2, -1.82), 0.3, 0.034),
    ((-0.2, -1.04), 0.3, 0.042),
    ((-0.2, -0.25), 0.3, 0.034),
    ((-0.2, 0.53), 0.3, 0.042),
    ((-0.2, 1.32), 0.3, 0.034),
    ((-0.2, 2.1), 0.3, 0.042),
    ((-0.2, 2.89), 0.3, 0.034),
    ((-0.6, -3.0), 0.3, 0.034),
    ((-0.6, -2.21), 0.3, 0.042),
    ((-0.6, -1.43), 0.3, 0.034),
    ((-0.6, -0.65), 0.3, 0.042),
    ((-0.6, 0.14), 0.3, 0.034),
    ((-0.6, 0.93), 0.3, 0.042),
    ((-0.6, 1.71), 0.3, 0.034),
    ((-0.6, 2.5), 0.3, 0.042),
    ((-1.0, -2.61), 0.3, 0.042),
    ((-1.0, -1.82), 0.3, 0.034),
    ((-1.0, -1.04), 0.3, 0.042),
    ((-1.0, -0.25), 0.3, 0.034),
    ((-1.0, 0.53), 0.3, 0.042),
    ((-1.0, 1.32), 0.3, 0.034),
    ((-1.0, 2.1), 0.3, 0.042),
    ((-1.0, 2.89), 0.3, 0.034),
];

/// What stands out from each planet.
const LUMPS: [&[(Spot, f32, f32)]; PLANETS] =
    [KNOLLS, PUFFS, HILLS, TABLES, HUMPS, STUFFING];

/// The town, and the lamps by the ring road and on the farms along it.
const TOWN: Spot = (0.02, 0.78);

/// One ball where it hangs, as it is turned just now.
struct Ball {
    c: Vec2,
    r: f32,
    turn: f32,
    lean: (f32, f32),
}

fn unit(v: Vec3) -> Vec3 {
    let n = v.length().max(1e-6);
    Vec3::new(v.x / n, v.y / n, v.z / n)
}

impl Ball {
    /// Which way a place looks: x right, y down, z toward whoever looks.
    fn way(&self, (up, round): Spot) -> Vec3 {
        let ((s, c), (sl, cl)) = (trig::sin_cos(up), trig::sin_cos(round + self.turn));
        let (x, y, z) = (c * sl, -s, c * cl);
        // the top comes forward, and then it leans over
        let (sp, cp) = trig::sin_cos(self.lean.1);
        let (y, z) = (y * cp + z * sp, z * cp - y * sp);
        let (st, ct) = trig::sin_cos(self.lean.0);
        Vec3::new(x * ct - y * st, x * st + y * ct, z)
    }

    fn at(&self, way: Vec3) -> Vec2 {
        self.c + vec2(way.x, way.y) * self.r
    }

    /// An outline round a place, `out` giving how far away it is each way round. What lies past
    /// the edge comes to lie on it. Nothing, if none of it is on this side.
    fn round(&self, spot: Spot, n: usize, out: impl Fn(f32) -> f32) -> Out {
        let m = self.way(spot);
        // two ways along the ground from there
        let east = unit(Vec3::new(m.z, 0.0, -m.x));
        let north = Vec3::new(
            m.y * east.z - m.z * east.y,
            m.z * east.x - m.x * east.z,
            m.x * east.y - m.y * east.x,
        );
        let mut seen = false;
        let points = (0..n)
            .map(|i| {
                let a = i as f32 * TAU / n as f32;
                let ((sa, ca), (sd, cd)) = (trig::sin_cos(a), trig::sin_cos(out(a)));
                let on = |m: f32, e: f32, n: f32| m * cd + (e * ca + n * sa) * sd;
                let mut q = Vec3::new(
                    on(m.x, east.x, north.x),
                    on(m.y, east.y, north.y),
                    on(m.z, east.z, north.z),
                );
                if q.z < 0.0 {
                    q = unit(Vec3::new(q.x, q.y, 0.0));
                } else {
                    seen = true;
                }
                self.at(q)
            })
            .collect();
        if seen { points } else { Vec::new() }
    }

    fn cap(&self, spot: Spot, wide: f32) -> Out {
        let n = if wide * self.r > 16.0 { 22 } else { 14 };
        self.round(spot, n, |_| wide)
    }

    /// A line along the ground, in the pieces of it that are on this side.
    fn line(&self, spots: &[Spot]) -> Vec<Vec<Vec2>> {
        let mut out = vec![Vec::new()];
        for &spot in spots {
            let way = self.way(spot);
            if way.z > 0.02 {
                out.last_mut()
                    .into_iter()
                    .for_each(|l| l.push(self.at(way)));
            } else if out.last().is_some_and(|l| !l.is_empty()) {
                out.push(Vec::new());
            }
        }
        out.retain(|l| l.len() > 1);
        out
    }

    /// The edge, with whatever stands out from it.
    fn edge(&self, lumps: &[(Spot, f32, f32)]) -> Out {
        let lumps: Vec<(Vec3, f32, f32)> = lumps
            .iter()
            .map(|&(spot, wide, high)| (self.way(spot), trig::cos(wide), high))
            .filter(|l| l.0.z.abs() < 0.5)
            .collect();
        let n = if lumps.is_empty() { 64 } else { 96 };
        (0..n)
            .map(|i| {
                let (s, c) = trig::sin_cos(i as f32 * TAU / n as f32);
                let up = lumps.iter().fold(0.0f32, |up, &(way, near, high)| {
                    let k = ((way.x * c + way.y * s - near) / (1.0 - near)).max(0.0);
                    up.max(high * k.sqrt())
                });
                self.c + vec2(c, s) * (self.r * (1.0 + up))
            })
            .collect()
    }

    /// The part of the ball the sun does not reach, its inner line `deep` of the way over.
    fn dark(&self, edge: &[Vec2], deep: f32) -> Out {
        let sun = vec2(SUN.x, SUN.y).normalized();
        let across = vec2(-sun.y, sun.x);
        let mut out: Out = edge
            .iter()
            .copied()
            .filter(|&q| (q - self.c).dot(sun) < 0.0)
            .collect();
        // the edge goes round from one end of the line to the other: begin where it begins
        let gap = (1..out.len()).find(|&i| (out[i] - out[i - 1]).length() > self.r * 0.5);
        if let Some(i) = gap {
            out.rotate_left(i);
        }
        let far = |q: Option<&Vec2>| q.map_or(1.0, |q| q.distance(self.c) / self.r);
        let ends = [far(out.last()), far(out.first())];
        let side = if out.first().is_some_and(|&q| (q - self.c).dot(across) > 0.0) {
            -1.0
        } else {
            1.0
        };
        out.extend((0..=20).map(|i| {
            let (s, c) = trig::sin_cos(i as f32 / 20.0 * PI);
            // it meets the edge where that stands out, too
            let end = if c > 0.0 { ends[0] } else { ends[1] };
            self.c + (across * (side * c * (1.0 + (end - 1.0) * c * c)) - sun * (s * deep)) * self.r
        }));
        out
    }

    /// How far a place is into the night, 0 by day to 1.
    fn night(&self, way: Vec3) -> f32 {
        let sun = vec2(SUN.x, SUN.y).normalized();
        let (x, y) = (
            -(way.x * sun.x + way.y * sun.y),
            way.x * -sun.y + way.y * sun.x,
        );
        let line = (1.0 - y * y).max(0.0).sqrt() * NIGHT_IN;
        ((x - line) / 0.07 + 0.3).clamp(0.0, 1.0)
    }
}

/// How much of a planet's ground is planted: 0 nothing, 1 every tile there is.
pub(crate) fn planted(w: &World, planet: u32) -> f32 {
    let (n, all) = if planet == w.planet {
        let n = w.tiles.iter().filter(|t| t.crop.is_some()).count();
        (n, w.tiles.len())
    } else {
        w.left(planet).map_or((0, 1), crate::Left::planted)
    };
    n as f32 / all.max(1) as f32
}

/// A planet from outside.
pub(crate) fn planet(p: &mut Pen, w: &World, planet: u32, c: Vec2, r: f32) {
    let farm = w.been(planet).then(|| planted(w, planet));
    let left = w.away.iter().find(|l| l.planet == planet);
    let lake = left.map_or(w.lake(), |l| l.water.lake);
    let wet = planet == crate::planet::DRY && lake >= 1.0;
    if planet == MAIN {
        crate::bean_art::from_space(p, w.bean.grown, c, r);
    }
    let lands: Vec<u8> = w.quilt.patches.iter().map(|p| p.land).collect();
    globe(p, planet, c, r, w.map_open as f32 / 60.0, farm, wet, &lands);
}

/// The same, `t` seconds after the map opened, with a farm that is planted so far, and with the
/// lake on Biscuit back if it is `wet`. `lands` are the grounds on the patches of the farmer's own.
#[allow(clippy::too_many_arguments)]
pub(crate) fn globe(
    p: &mut Pen,
    planet: u32,
    c: Vec2,
    r: f32,
    t: f32,
    farm: Option<f32>,
    wet: bool,
    lands: &[u8],
) {
    let k = nth(planet);
    let ball = Ball {
        c,
        r,
        turn: t * TAU / DAY[k],
        lean: LEAN[k],
    };
    let land = crate::view::land_of(planet);
    if k == 1 {
        clouds(p, &ball, t, false);
    }
    if k == 5 {
        needle(p, &ball, t, false);
    }
    let edge = ball.edge(LUMPS[k]);
    // the dark one is a little lighter than its ground, or it would be lost among the stars
    let ground = if k == 4 { INDIGO } else { land.ground };
    p.sh1(ground, 4.0, edge.clone());
    match k {
        0 => sand(p, &ball),
        1 => moss(p, &ball),
        2 => heather(p, &ball),
        3 => clay(p, &ball, wet),
        4 => bedtime(p, &ball),
        _ => patchwork(p, &ball, lands),
    }
    if let Some(full) = farm {
        // on the farmer's own it leaves room for the patches
        field(p, &ball, FARM[k], if k == 5 { full * 0.3 } else { full });
    }
    let dark = [
        Color::hex(0x5b3a2c),
        Color::hex(0x1f4a4a),
        Color::hex(0x3a2355),
        Color::hex(0x57202c),
        Color::hex(0x141a3c),
        Color::hex(0x4a2f4e),
    ][k];
    p.fill_a(dark, 0.2, &ball.dark(&edge, DUSK));
    p.fill_a(
        dark,
        [0.42, 0.42, 0.68, 0.46, 0.5, 0.44][k],
        &ball.dark(&edge, NIGHT_IN),
    );
    if k == 2 {
        lamps(p, &ball);
    }
    if k == 4 {
        groves(p, &ball, t);
    }
    if farm.is_some() {
        lamp(p, &ball, FARM[k], 2.6);
    }
    if k == 1 {
        clouds(p, &ball, t, true);
    }
    if k == 5 {
        needle(p, &ball, t, true);
    }
}

fn farm_size(ball: &Ball, full: f32) -> f32 {
    0.06 + 8.0 / ball.r + 0.18 * full.sqrt()
}

/// The outline of the farm, nearly square as fields are.
fn patch(ball: &Ball, at: Spot, full: f32) -> Out {
    let size = farm_size(ball, full);
    ball.round(at, 24, |a| size * (1.0 - 0.07 * trig::cos(a * 4.0)))
}

/// The farm: a green patch with its rows, larger the more is planted.
fn field(p: &mut Pen, ball: &Ball, at: Spot, full: f32) {
    let size = farm_size(ball, full);
    let out = patch(ball, at, full);
    if out.is_empty() {
        return;
    }
    p.fill(INK, &grown(&out, 2.0));
    p.fill(if full > 0.0 { LEAF } else { SOIL }, &out);
    // rows, that end where the patch does
    let rows = if full > 0.0 {
        Color::hex(0x4d7f2b)
    } else {
        SOIL_WET
    };
    let step = 5.4 / ball.r;
    let n = (size * 0.8 / step) as i32;
    for i in -n..=n {
        let y = i as f32 * step;
        let half = (size * size - y * y).max(0.0).sqrt() * 0.72;
        let along: Vec<Spot> = (-3..=3)
            .map(|k| (at.0 + y, at.1 + half * k as f32 / 3.0))
            .collect();
        for line in ball.line(&along) {
            p.path(&line, 1.9, rows);
        }
    }
}

fn sand(p: &mut Pen, ball: &Ball) {
    let land = crate::view::land_of(0);
    for (i, &(at, wide, _)) in KNOLLS.iter().enumerate() {
        p.fill(land.dim, &ball.cap((at.0 - 0.06, at.1 + 0.06), wide * 0.9));
        let top = if i % 2 == 0 { land.lip } else { land.ground };
        p.fill(top, &ball.cap((at.0 + 0.04, at.1 - 0.04), wide * 0.72));
    }
    for &(at, wide) in CRATERS {
        let rim = ball.cap(at, wide);
        if rim.is_empty() {
            continue;
        }
        // its ink comes in from the edge with it
        let ink = 1.6 * ease((ball.way(at).z - 0.1) / 0.3);
        p.fill(INK, &grown(&rim, ink));
        p.fill(land.lip, &rim);
        let bowl = ball.cap(at, wide * 0.76);
        p.fill(Color::hex(0xa9845a), &bowl);
        // the sun falls on the far side of it
        let lit = ball.cap((at.0 - wide * 0.24, at.1 + wide * 0.24), wide * 0.72);
        p.shade(Color::hex(0xd0ad78), &bowl, &lit);
    }
}

fn moss(p: &mut Pen, ball: &Ball) {
    let land = crate::view::land_of(1);
    let under = Color::hex(0x9dbb8d);
    // a lake or two between the puffs
    for (at, wide) in [
        ((-0.08, 0.6), 0.17),
        ((0.3, -3.0), 0.24),
        ((-0.45, 1.9), 0.18),
    ] {
        let lake = ball.round(at, 18, |a| wide * (1.0 + 0.2 * trig::sin(a * 2.0)));
        if !lake.is_empty() {
            p.sh1(WATER, 1.5, lake);
        }
    }
    for (i, &(at, wide, _)) in PUFFS.iter().enumerate() {
        // each has a scalloped hem
        let hem = |a: f32| wide * (0.84 + 0.1 * trig::sin(a * 7.0 + i as f32).abs());
        p.fill(under, &ball.round((at.0 - 0.05, at.1 + 0.05), 28, hem));
        let top = if i % 2 == 0 { land.lip } else { land.ground };
        p.fill(top, &ball.cap((at.0 + 0.03, at.1 - 0.03), wide * 0.74));
    }
}

/// The clouds behind the ball, or those before it.
fn clouds(p: &mut Pen, ball: &Ball, t: f32, before: bool) {
    const HIGH: f32 = 1.07;
    for &((up, round), size, fast) in CLOUDS {
        let way = ball.way((up, round + t * TAU / DAY[1] * fast));
        if (way.z > 0.0) != before {
            continue;
        }
        let q = ball.at(Vec3::new(way.x * HIGH, way.y * HIGH, way.z));
        // it is seen from its side at the edge, where it goes round the ball
        let turn = vec2(way.x, way.y).angle();
        let flat = 0.42 + 0.58 * way.z.abs();
        let s = size * ball.r / 82.0;
        let puffs: Vec<Out> = [
            (-15.0, 2.0, 8.5, 6.5),
            (-5.0, -3.0, 10.0, 9.0),
            (7.0, -1.0, 9.0, 7.5),
            (16.0, 3.0, 7.0, 5.0),
        ]
        .into_iter()
        .map(|(x, y, rx, ry)| {
            let mut out = ell_n(x * s, y * s, rx * s, ry * s, 0.0, 16);
            for o in &mut out {
                // pressed together along the way to the edge
                let e = Vec2::from_angle(turn);
                let far = o.dot(e);
                *o = q + *o - e * (far * (1.0 - flat));
            }
            out
        })
        .collect();
        let late = ball.night(way);
        p.sh(mix(GLOVE, Color::hex(0x8fb0b0), late * 0.8), 1.8, &puffs);
    }
}

/// Baked ground: broad stains, cracks right across it, an empty lake, and table rocks.
fn clay(p: &mut Pen, ball: &Ball, wet: bool) {
    let land = crate::view::land_of(DRY);
    for (i, (at, wide)) in [
        ((0.7, 0.2), 0.5),
        ((-0.5, -0.8), 0.56),
        ((0.3, 1.9), 0.6),
        ((-0.6, 2.4), 0.55),
        ((0.5, -2.2), 0.6),
        ((-0.5, 0.9), 0.4),
    ]
    .into_iter()
    .enumerate()
    {
        let color = if i % 2 == 0 { land.lip } else { land.dim };
        let out = ball.round(at, 26, |a| {
            wide * (1.0 + 0.14 * trig::sin(a * 3.0 + i as f32 * 1.7))
        });
        p.fill(color, &out);
    }
    let dark = Color::hex(0xa95a42);
    for crack in CRACKS {
        // its bends rounded off, and thinner toward its end
        let points: Vec<Vec2> = crack.iter().map(|&(up, round)| vec2(up, round)).collect();
        let spots: Vec<Spot> = spline(&points).into_iter().map(|q| (q.x, q.y)).collect();
        for line in ball.line(&spots) {
            p.path(&line, 3.4 * (ball.r / 100.0).max(0.6), dark);
        }
    }
    // the bed of the lake, pale and cracked, with the shore round it
    let shore = ball.round(LAKEBED, 22, |a| 0.2 * (1.0 + 0.3 * trig::cos(a * 2.0)));
    if !shore.is_empty() {
        p.sh1(Color::hex(0xc67c5a), 1.4, shore);
        p.fill(
            if wet { WATER } else { Color::hex(0xf9dcbb) },
            &ball.round(LAKEBED, 22, |a| 0.165 * (1.0 + 0.3 * trig::cos(a * 2.0))),
        );
        for a in [0.4f32, 2.5, 4.4].into_iter().filter(|_| !wet) {
            let (s, c) = trig::sin_cos(a);
            let to = (LAKEBED.0 + s * 0.14, LAKEBED.1 + c * 0.2);
            for line in ball.line(&[LAKEBED, to]) {
                p.path(&line, 1.4, dark);
            }
        }
    }
    for (i, &(at, wide, _)) in TABLES.iter().enumerate() {
        let foot = ball.cap(at, wide * 0.95);
        if foot.is_empty() {
            continue;
        }
        let ink = 1.4 * ease((ball.way(at).z - 0.1) / 0.3);
        p.fill(INK, &grown(&foot, ink));
        p.fill(Color::hex(0xa8493a), &foot);
        let side = [0xc9573d, 0xd2694a][i % 2];
        p.fill(
            Color::hex(side),
            &ball.cap((at.0 + 0.03, at.1 - 0.03), wide * 0.8),
        );
        p.fill(
            Color::hex(0xf6bd84),
            &ball.cap((at.0 + 0.055, at.1 - 0.055), wide * 0.5),
        );
    }
}

const INDIGO: Color = Color::hex(0x4a5596);

/// Ground that never saw a morning: moors, sleeping hills, a pond with a moon in it, and a cap
/// of red and cream over the pole.
fn bedtime(p: &mut Pen, ball: &Ball) {
    for (i, (at, wide)) in [
        ((0.2, 0.35), 0.5),
        ((-0.55, -0.35), 0.52),
        ((0.35, -1.6), 0.55),
        ((-0.45, 1.8), 0.6),
        ((0.3, 2.7), 0.55),
        ((-0.55, -2.4), 0.58),
    ]
    .into_iter()
    .enumerate()
    {
        let color = [0x434d8c, 0x55609f][i % 2];
        let out = ball.round(at, 26, |a| {
            wide * (1.0 + 0.13 * trig::sin(a * 3.0 + i as f32 * 1.4))
        });
        p.fill(Color::hex(color), &out);
    }
    for &(at, wide, _) in &HUMPS[..HUMPS.len() - 1] {
        let foot = ball.cap(at, wide * 0.92);
        if foot.is_empty() {
            continue;
        }
        p.fill(Color::hex(0x384180), &foot);
        let top = ball.cap((at.0 + 0.045, at.1 - 0.045), wide * 0.84);
        p.fill(Color::hex(0x5c68ac), &top);
        let lit = ball.cap((at.0 + 0.1, at.1 - 0.1), wide * 0.46);
        p.fill(Color::hex(0x7480c4), &lit);
    }
    let pond = ball.round((-0.12, 0.5), 20, |a| {
        0.16 * (1.0 + 0.3 * trig::cos(a * 2.0))
    });
    if !pond.is_empty() {
        p.sh1(Color::hex(0x3d6fb0), 1.5, pond);
        p.fill(Color::hex(0xfdf1c4), &ball.cap((-0.11, 0.48), 0.07));
    }
    // the cap: its hem, and stripes up to the bobble
    let top = PI / 2.0;
    let scallop = |a: f32| 0.6 + 0.03 * trig::sin(a * 9.0).abs();
    let hem = ball.round((top, 0.0), 44, scallop);
    p.fill(INK, &grown(&hem, 2.2));
    p.fill(GLOVE, &hem);
    for (i, wide) in [0.52, 0.41, 0.3, 0.19].into_iter().enumerate() {
        let color = if i % 2 == 0 { RED } else { CREAM };
        p.fill(color, &ball.cap((top, 0.0), wide));
    }
    let bobble = ball.cap((top, 0.0), 0.1);
    p.fill(INK, &grown(&bobble, 1.6));
    p.fill(GLOVE, &bobble);
}

/// Its groves, which glow by day and by night, and its lighthouse, which looks round.
fn groves(p: &mut Pen, ball: &Ball, t: f32) {
    let s = ball.r / 110.0;
    for (i, &(at, k)) in GROVES.iter().enumerate() {
        let glow = [0x6fd6cc, 0xb394ee, 0xf2a26a][k];
        for (j, (up, round)) in [(0.0, 0.0), (0.07, 0.09), (-0.05, 0.12)]
            .into_iter()
            .enumerate()
        {
            let way = ball.way((at.0 + up, at.1 + round));
            if way.z < 0.12 {
                continue;
            }
            let q = ball.at(way);
            let r = [4.6, 3.2, 2.7][j] * s.max(0.6) * (0.6 + 0.4 * way.z);
            let beat = 1.0 + trig::sin(t * 1.3 + i as f32 + j as f32) * 0.08;
            p.fill_a(
                Color::hex(glow),
                0.22,
                &ell(q.x, q.y, r * 2.4 * beat, r * 1.9 * beat),
            );
            // a cap on a short stalk
            p.path(&[q, q + vec2(0.0, -r * 1.1)], r * 0.8, CREAM);
            let hood = [
                (-r, -r * 0.8),
                (-r * 0.7, -r * 1.7),
                (0.0, -r * 2.05),
                (r * 0.7, -r * 1.7),
                (r, -r * 0.8),
            ];
            let hood: Vec<Vec2> = hood.iter().map(|&(x, y)| q + vec2(x, y)).collect();
            p.sh1(Color::hex(glow), 1.3, hood);
        }
    }
    let foot = (0.14, 0.02);
    let way = ball.way(foot);
    if way.z < 0.1 {
        return;
    }
    let q = ball.at(way);
    let k = s.max(0.55) * (0.5 + 0.5 * way.z);
    let lamp = q + vec2(0.0, -15.0 * k);
    let (sin, cos) = trig::sin_cos(t * 0.9);
    let falls = lamp + vec2(cos * 40.0, sin * 17.0 + 12.0) * k;
    let side = (falls - lamp).normalized();
    let side = vec2(-side.y, side.x) * (9.0 * k);
    p.fill_a(FLAME_L, 0.42, &[lamp, falls + side, falls - side]);
    p.at(q.x, q.y, 0.0, k, k, |p| {
        let tube = poly(&[(-4.4, 0.0), (-3.0, -13.0), (3.0, -13.0), (4.4, 0.0)]);
        let tube = p.sh1(CREAM, 1.5, tube);
        p.shade(RED, &tube, &rr(-6.0, -7.6, 12.0, 3.4, 0.0));
        p.sh1(FLAME_L, 1.4, rr(-2.8, -17.6, 5.6, 4.6, 1.0));
        p.sh1(RED, 1.4, poly(&[(-4.2, -17.6), (0.0, -21.6), (4.2, -17.6)]));
    });
}

/// The farmer's own: every patch in the color of its ground, the seams between them, and a
/// button sewn on at the pole.
fn patchwork(p: &mut Pen, ball: &Ball, lands: &[u8]) {
    for (spots, color, planet) in crate::quilt_art::balls(lands) {
        let ways: Vec<Vec3> = spots.iter().map(|&spot| ball.way(spot)).collect();
        if ways.iter().all(|way| way.z < 0.02) {
            continue;
        }
        let out: Out = (ways.iter())
            .map(|&way| {
                let way = if way.z < 0.0 {
                    unit(Vec3::new(way.x, way.y, 0.0))
                } else {
                    way
                };
                ball.at(way)
            })
            .collect();
        p.fill(if planet == Some(DARK) { INDIGO } else { color }, &out);
        let Some(planet) = planet else { continue };
        // a few of what grows there, as small as moss from here
        let n = spots.len() as f32;
        let (up, round) = (spots.iter()).fold((0.0, 0.0), |a, s| (a.0 + s.0 / n, a.1 + s.1 / n));
        let tufts = crate::Crop::pair(planet).map(crate::Crop::color);
        for (i, (y, x)) in [(0.1, -0.16), (-0.02, 0.14), (-0.12, -0.1), (0.12, 0.1)]
            .into_iter()
            .enumerate()
        {
            let way = ball.way((up + y, round + x));
            if way.z > 0.12 {
                let q = ball.at(way);
                let r = ball.r * 0.028;
                p.fill(tufts[i % 2], &ell(q.x, q.y, r * way.z.max(0.5), r));
            }
        }
    }
    let thread = Color::hex(0xb04a36);
    for seam in crate::quilt_art::ball_seams() {
        for line in ball.line(seam) {
            // every other piece of it is under the cloth
            for (i, pair) in line.windows(2).enumerate() {
                if i % 2 == 0 {
                    p.path(pair, 1.9 * (ball.r / 80.0).max(0.7), thread);
                }
            }
        }
    }
    let top = PI / 2.0;
    let rim = ball.cap((top, 0.0), 0.42);
    if !rim.is_empty() {
        p.fill(INK, &grown(&rim, 2.0));
        p.fill(RED, &rim);
        p.fill(RED_S, &ball.cap((top, 0.0), 0.31));
        p.fill(RED, &ball.cap((top, 0.0), 0.27));
        for i in 0..4 {
            let hole = ball.cap((top - 0.13, 0.4 + i as f32 * PI / 2.0), 0.05);
            p.fill(INK, &hole);
        }
    }
}

/// The needle it was sewn with, which goes round it still, and the thread after it.
fn needle(p: &mut Pen, ball: &Ball, t: f32, before: bool) {
    let at = t * 0.5 + 0.7;
    let place = |a: f32| {
        let (s, c) = trig::sin_cos(a);
        let q = vec2(c * 1.36, s * 0.3) * ball.r;
        let (st, ct) = trig::sin_cos(-0.3);
        ball.c + vec2(q.x * ct - q.y * st, q.x * st + q.y * ct)
    };
    let k = (ball.r / 80.0).max(0.6);
    let n = 54;
    let step = 4.4 / n as f32;
    let mut line: Vec<Vec2> = Vec::new();
    let flush = |p: &mut Pen, line: &mut Vec<Vec2>| {
        if line.len() > 1 {
            p.path(line, 4.6 * k, INK);
            p.path(line, 2.2 * k, RED_L);
        }
        line.clear();
    };
    for i in 0..=n {
        let a = at - 0.16 - i as f32 * step;
        if (trig::sin(a) > 0.0) == before {
            line.push(place(a));
        } else {
            flush(p, &mut line);
        }
    }
    flush(p, &mut line);
    if (trig::sin(at) > 0.0) == before {
        let (tail, tip) = (place(at - 0.2), place(at + 0.26));
        let way = (tip - tail).normalized();
        let side = vec2(-way.y, way.x);
        let out = [
            tail - side * (2.6 * k),
            tip,
            tail + side * (2.6 * k),
            tail - way * (3.0 * k),
        ];
        p.sh1(STEEL, 1.7, out.to_vec());
        let eye = tail + way * (4.0 * k);
        p.path(&[eye, eye + way * (5.0 * k)], 1.6 * k, INK);
    }
}

fn heather(p: &mut Pen, ball: &Ball) {
    let land = crate::view::land_of(2);
    // moors, darker and lighter
    for (i, (at, wide)) in [
        ((0.62, 0.7), 0.62),
        ((-0.6, -0.2), 0.6),
        ((0.55, -1.9), 0.6),
        ((-0.6, 1.7), 0.62),
        ((0.55, 2.5), 0.6),
        ((-0.62, -2.4), 0.62),
        ((0.1, -1.0), 0.4),
    ]
    .into_iter()
    .enumerate()
    {
        let color = if i % 3 == 2 {
            land.lip
        } else {
            Color::hex(0xcab2d0)
        };
        let out = ball.round(at, 26, |a| {
            wide * (1.0 + 0.12 * trig::sin(a * 3.0 + i as f32))
        });
        p.fill(color, &out);
    }
    // the duck lake, and a longer one round the back
    for (at, wide) in [
        ((0.27, 0.12), 0.13),
        ((-0.32, 2.6), 0.22),
        ((0.2, -2.3), 0.15),
    ] {
        let lake = ball.round(at, 20, |a| wide * (1.0 + 0.3 * trig::cos(a * 2.0)));
        if !lake.is_empty() {
            p.sh1(WATER, 1.5, lake);
        }
    }
    hills(p, ball);
    let road: Vec<Spot> = (0..=90).map(|i| ring_road(i as f32 / 90.0)).collect();
    let road = ball.line(&road);
    for (wide, color) in [(5.0, INK), (2.6, CREAM)] {
        for line in &road {
            p.path(line, wide, color);
        }
    }
}

/// The road that goes right round, by the farm and through the town.
fn ring_road(u: f32) -> Spot {
    let round = (u - 0.5) * TAU;
    (
        0.02 + 0.09 * trig::sin((round - TOWN.1) * 2.0) + 0.05 * trig::sin((round - TOWN.1) * 3.0),
        round,
    )
}

/// The hills, each with its light side and its shade.
fn hills(p: &mut Pen, ball: &Ball) {
    for (i, &(at, wide, _)) in HILLS.iter().enumerate() {
        let foot = ball.cap(at, wide * 0.92);
        if foot.is_empty() {
            continue;
        }
        let color = [0xb79ac6, 0xc4a9d0, 0xab8cbc][i % 3];
        let color = Color::hex(color);
        p.fill(mix(color, PLUM, 0.62), &foot);
        let top = ball.cap((at.0 + 0.045, at.1 - 0.045), wide * 0.84);
        p.fill(color, &top);
        let lit = ball.cap((at.0 + 0.1, at.1 - 0.1), wide * 0.5);
        p.fill(mix(color, GLOVE, 0.42), &lit);
    }
}

/// How the houses of the town stand about its middle.
const ROOFS: [(f32, f32, Color); 9] = [
    (0.1, -0.17, RED),
    (0.13, -0.02, DENIM),
    (0.1, 0.14, GOLD_S),
    (-0.09, -0.22, TEAL),
    (-0.1, -0.08, RED),
    (-0.11, 0.07, GOLD_S),
    (-0.08, 0.22, DENIM),
    (0.22, 0.08, RED),
    (-0.21, 0.0, TEAL),
];

/// The town by day, and its lamps and those along the road by night.
fn lamps(p: &mut Pen, ball: &Ball) {
    for (up, round, roof) in ROOFS {
        let at = (TOWN.0 + up, TOWN.1 + round);
        let way = ball.way(at);
        if way.z < 0.08 {
            continue;
        }
        let q = ball.at(way);
        let late = ball.night(way);
        let s = ball.r / 120.0;
        // a house: walls and a roof, that stand up straight
        p.at(q.x, q.y, 0.0, s * (0.5 + 0.5 * way.z), s, |p| {
            let night = Color::hex(0x3a2355);
            let walls = mix(CREAM, FLAME, late * 0.9);
            p.sh1(
                walls,
                1.5,
                poly(&[(-3.8, 0.0), (-3.8, -5.0), (3.8, -5.0), (3.8, 0.0)]),
            );
            p.sh1(
                mix(roof, night, late * 0.45),
                1.5,
                poly(&[(-5.6, -5.0), (0.0, -10.2), (5.6, -5.0)]),
            );
        });
    }
    for (up, round, _) in ROOFS {
        lamp(p, ball, (TOWN.0 + up + 0.025, TOWN.1 + round), 3.0);
    }
    for i in 0..22 {
        lamp(p, ball, ring_road(i as f32 / 22.0), 1.9);
    }
    // farms and hamlets off the road
    for at in [
        (-0.42, 0.95),
        (-0.3, 1.35),
        (0.4, 1.2),
        (-0.36, 1.85),
        (0.3, 2.1),
        (0.22, 2.2),
        (0.3, 2.32),
        (0.18, 2.05),
        (-0.64, 2.9),
        (-0.12, 2.9),
        (0.45, 3.0),
        (0.38, 3.12),
        (-0.2, -2.75),
        (-0.28, -2.62),
        (-0.16, -2.55),
        (-0.3, -2.9),
        (0.4, -2.65),
        (0.35, -1.55),
        (0.26, -1.45),
        (0.42, -1.42),
        (-0.24, -1.8),
        (-0.32, -1.68),
        (-0.42, -1.9),
    ] {
        lamp(p, ball, at, 2.1);
    }
}

/// A lamp, which shows once it is dark there.
fn lamp(p: &mut Pen, ball: &Ball, at: Spot, size: f32) {
    let way = ball.way(at);
    let late = ball.night(way);
    if way.z < 0.05 || late <= 0.0 {
        return;
    }
    let q = ball.at(way);
    let size = size * (ball.r / 120.0).max(0.7) * late;
    p.fill_a(FLAME, 0.26, &ell(q.x, q.y, size * 2.6, size * 2.6));
    p.fill(FLAME_L, &ell(q.x, q.y, size, size));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(planet: u32, t: f32, farm: Option<f32>) -> DrawList {
        let mut d = DrawList::default();
        globe(
            &mut Pen::new(&mut d, 0.0),
            planet,
            vec2(640.0, 226.0),
            120.0,
            t,
            farm,
            false,
            &[],
        );
        d
    }

    fn area(out: &[Vec2]) -> f32 {
        let n = out.len();
        let twice: f32 = (0..n)
            .map(|i| out[i].x * out[(i + 1) % n].y - out[(i + 1) % n].x * out[i].y)
            .sum();
        twice.abs() / 2.0
    }

    /// Whichever side it shows, a planet stays inside the ring of dots round the chosen one, but
    /// for its clouds, and is the same again once it has turned.
    #[test]
    fn a_planet_keeps_its_size_all_the_way_round() {
        let c = vec2(640.0, 226.0);
        for planet in 0..PLANETS as u32 {
            for i in 0..60 {
                let t = DAY[nth(planet)] * i as f32 / 60.0;
                let ball = Ball {
                    c,
                    r: 120.0,
                    turn: t * TAU / DAY[nth(planet)],
                    lean: LEAN[nth(planet)],
                };
                let edge = ball.edge(LUMPS[nth(planet)]);
                let far = |q: &Vec2| q.distance(c);
                assert!(edge.iter().all(|q| (119.9..128.2).contains(&far(q))));
                for deep in [DUSK, NIGHT_IN] {
                    let dark = ball.dark(&edge, deep);
                    assert!(dark.iter().all(|q| far(q) < 128.2), "{planet} at {t}");
                    let part = area(&dark) / area(&edge);
                    assert!(
                        (0.1..0.4).contains(&part),
                        "{part} of {planet} is dark at {t}"
                    );
                }
                assert!(!drawn(planet, t, Some(0.5)).is_empty());
            }
        }
    }

    /// The farm faces whoever opens the map, and is larger the more is planted.
    #[test]
    fn the_patch_of_the_farm_grows() {
        for (k, &at) in FARM.iter().enumerate() {
            let ball = Ball {
                c: Vec2::ZERO,
                r: crate::stars_art::ball(k as u32).1,
                turn: 0.0,
                lean: LEAN[k],
            };
            assert!(ball.way(at).z > 0.7, "the farm on {k} is round the side");
            assert!(ball.night(ball.way(at)) == 0.0);
            let mut was = 0.0;
            for i in 0..=10 {
                let now = area(&patch(&ball, at, i as f32 / 10.0));
                assert!(now > was, "{i} tenths of {k} planted: {now} after {was}");
                was = now;
            }
            assert!(was < 0.25 * PI * ball.r * ball.r, "it hides planet {k}");
        }
        let town = Ball {
            c: Vec2::ZERO,
            r: 120.0,
            turn: 0.0,
            lean: LEAN[2],
        };
        assert!(town.night(town.way((TOWN.0 - 0.08, TOWN.1 + 0.22))) > 0.9);
    }
}
