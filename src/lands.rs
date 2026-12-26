//! Two planets drawn ahead, and not in the game yet: a dry one, whose water is pumped and
//! piped, and a dark one, whose crops grow by lamplight. Each is a whole planet that wraps
//! as the others do, with its rocket, tractor and long row where they always are.
//! `sheet:dry` and `sheet:dark` show them at play size, `sheet:drylap` and `sheet:darklap`
//! on a walk right round, `sheet:drycrop` and `sheet:darkcrop` their crops up close.

use crate::cave_art;
use crate::farmer_art::{Act, Farmer, View, farmer};
use crate::lands_art as art;
use crate::later_art::{self, Later};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art::{self, Rocket};
use crate::planet::*;
use crate::robot_art::{Kind, Pose, crate_of, robot};
use crate::view::{SMALL, VIEW, gust, hash, lump};
use crate::{RIPE, tractor_art};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const WRAP: Globe = Globe::new(Wrap::Hexagon, SIZE);
/// As large as the first planet, for now.
const SIZE: (usize, usize) = (32, 28);
/// The farmer's way round, clear of everything on both planets.
const LANE: f32 = 14.95 * T;

#[derive(Clone, Copy, PartialEq)]
pub enum Which {
    Dry,
    Dark,
}

/// What stands on them. The number is its seed, which tells two of a kind apart.
#[derive(Clone, Copy)]
enum Prop {
    Cactus(u32),
    Barrel(u32),
    Mesa(u32, f32),
    Arch,
    Pump,
    Tower,
    Boat,
    Shroom(u32, f32),
    Crystal(u32, f32),
    Lamp(u32),
    Lighthouse,
}

impl Prop {
    /// How far it reaches to either side, and up.
    fn reach(self) -> (f32, f32) {
        match self {
            Cactus(_) => (46.0, 122.0),
            Barrel(_) => (28.0, 52.0),
            Mesa(_, s) => (54.0 * s, 72.0 * s),
            Arch => (132.0, 164.0),
            Pump => (140.0, 152.0),
            Tower => (62.0, 180.0),
            Boat => (80.0, 70.0),
            Shroom(_, s) => (56.0 * s, 190.0 * s),
            Crystal(_, s) => (50.0 * s, 96.0 * s),
            Lamp(_) => (52.0, 112.0),
            Lighthouse => (72.0, 244.0),
        }
    }
}

/// Where everything is, in tiles.
struct Plan {
    /// What grows here, a crop to a row.
    crops: [Later; 3],
    /// The first tile of each field.
    fields: [(f32, f32); 2],
    crates: [(f32, f32); 2],
    props: &'static [(Prop, f32, f32)],
    ways: &'static [&'static [(f32, f32)]],
    /// The dried lake, or the pond the moon lies in: its middle and how far it reaches.
    lake: [f32; 4],
}

use Prop::*;

static DRY: Plan = Plan {
    crops: [Later::Tealbulb, Later::Rusttip, Later::Limestalk],
    fields: [(4.0, 8.3), (19.7, 7.6)],
    crates: [(10.5, 12.7), (25.6, 12.7)],
    lake: [7.4, 17.7, 4.1, 1.75],
    props: &[
        (Pump, 11.9, 8.6),
        (Tower, 27.6, 10.0),
        (Boat, 6.9, 18.0),
        (Arch, 25.4, 18.9),
        (Cactus(3), 17.7, 17.6),
        (Cactus(4), 13.0, 18.9),
        (Cactus(5), 1.6, 14.0),
        (Cactus(6), 29.9, 14.2),
        (Cactus(8), 30.4, 18.7),
        (Cactus(10), 17.0, 4.4),
        (Cactus(11), 2.0, 8.6),
        (Cactus(12), 20.4, 18.8),
        (Cactus(15), 30.6, 7.4),
        (Barrel(1), 15.0, 17.7),
        (Barrel(2), 19.2, 16.4),
        (Barrel(3), 28.9, 16.7),
        (Barrel(5), 3.0, 13.2),
        (Mesa(1, 1.3), 0.2, 11.6),
        (Mesa(2, 1.0), 31.4, 12.6),
        (Mesa(3, 0.8), 1.5, 12.4),
        (Mesa(4, 1.0), 0.9, 18.4),
        // the far side, past the long row
        (Mesa(5, 1.5), 14.2, 25.2),
        (Mesa(6, 1.2), 16.6, 25.7),
        (Mesa(7, 0.8), 12.4, 26.0),
        (Mesa(8, 1.1), 27.8, 2.4),
        (Cactus(16), 4.6, 24.0),
        (Cactus(18), 8.6, 26.6),
        (Cactus(19), 20.8, 23.6),
        (Cactus(21), 24.6, 26.2),
        (Cactus(22), 29.8, 24.2),
        (Cactus(24), 6.2, 2.4),
        (Cactus(27), 13.4, 1.8),
        (Cactus(28), 20.4, 2.8),
        (Barrel(7), 10.4, 23.7),
        (Barrel(8), 26.6, 24.0),
        (Barrel(9), 9.8, 3.6),
        (Barrel(11), 23.6, 1.4),
    ],
    ways: &[
        &[(15.6, 13.7), (13.4, 14.4), (11.2, 13.5), (10.4, 12.2)],
        &[(15.6, 13.7), (18.0, 14.7), (20.4, 14.6), (21.6, 13.7)],
        &[(20.4, 14.6), (23.8, 15.4), (25.4, 17.6), (25.4, 19.6)],
    ],
};

static DARK: Plan = Plan {
    crops: [Later::Cloudberry, Later::Bluetip, Later::Moonleek],
    fields: [(4.9, 7.8), (21.6, 16.2)],
    crates: [(11.6, 12.0), (19.6, 16.6)],
    lake: [8.2, 17.5, 3.5, 1.6],
    props: &[
        (Lighthouse, 26.6, 12.7),
        (Lamp(1), 3.5, 9.6),
        (Lamp(2), 11.3, 9.4),
        (Lamp(3), 20.2, 18.4),
        (Lamp(4), 28.0, 17.6),
        (Lamp(5), 18.1, 13.9),
        (Shroom(1, 1.2), 13.6, 8.5),
        (Shroom(3, 1.0), 19.2, 9.2),
        (Shroom(2, 1.1), 1.9, 13.6),
        (Shroom(4, 1.25), 22.9, 9.0),
        (Shroom(5, 0.9), 30.4, 10.2),
        (Shroom(6, 1.1), 13.9, 19.0),
        (Shroom(7, 0.85), 30.6, 17.8),
        (Shroom(8, 0.9), 2.6, 18.8),
        (Crystal(1, 1.0), 16.6, 7.4),
        (Crystal(2, 1.2), 0.5, 9.4),
        (Crystal(3, 0.9), 30.9, 13.2),
        (Crystal(4, 0.8), 17.2, 18.2),
        (Crystal(5, 0.7), 12.3, 14.0),
        // the far side, past the long row
        (Shroom(9, 1.35), 15.4, 25.4),
        (Shroom(10, 0.9), 17.9, 26.2),
        (Shroom(11, 1.0), 6.4, 24.6),
        (Shroom(12, 1.1), 26.2, 25.0),
        (Shroom(13, 0.9), 5.0, 2.8),
        (Shroom(14, 1.2), 11.8, 3.2),
        (Shroom(15, 1.0), 21.2, 2.6),
        (Shroom(16, 0.8), 28.6, 3.8),
        (Crystal(6, 1.3), 12.6, 26.2),
        (Crystal(7, 1.0), 22.6, 23.9),
        (Crystal(8, 0.9), 2.4, 26.4),
        (Crystal(9, 1.1), 16.8, 2.2),
        (Lamp(6), 9.6, 23.4),
        (Lamp(7), 20.6, 26.6),
    ],
    ways: &[
        &[(15.6, 13.7), (13.8, 14.3), (12.0, 12.9), (11.0, 10.8)],
        &[(15.6, 13.7), (18.0, 14.7), (20.4, 14.6), (21.6, 13.7)],
        &[(20.4, 14.6), (23.8, 14.6), (26.6, 13.2)],
        &[(18.8, 14.7), (19.4, 16.0), (18.9, 17.6), (18.6, 19.6)],
    ],
};

/// The colors of the ground, in the dark or by day.
struct Ground {
    ground: Color,
    patches: [Color; 3],
    path: Color,
    rim: Color,
    lip: Color,
    tuft: Color,
    pebble: Color,
    soil: Color,
    edge: Color,
    hi: Color,
    wet: Color,
}

static DRY_GROUND: Ground = Ground {
    ground: Color::hex(0xeeb288),
    patches: [
        Color::hex(0xe6a478),
        Color::hex(0xf6c59f),
        Color::hex(0xe89a7a),
    ],
    path: Color::hex(0xdd9a6e),
    rim: Color::hex(0xcf8660),
    lip: Color::hex(0xfbd9b8),
    tuft: Color::hex(0xc27b52),
    pebble: Color::hex(0xc9805c),
    soil: Color::hex(0x6f3b3c),
    edge: Color::hex(0x5b2e32),
    hi: Color::hex(0x8b4f4a),
    wet: Color::hex(0x4f272d),
};

static DARK_GROUND: Ground = Ground {
    ground: Color::hex(0x323a68),
    patches: [
        Color::hex(0x2c335d),
        Color::hex(0x3a4376),
        Color::hex(0x334a70),
    ],
    path: Color::hex(0x454d80),
    rim: Color::hex(0x262c52),
    lip: Color::hex(0x5662a0),
    tuft: Color::hex(0x5fa0b0),
    pebble: Color::hex(0x505b94),
    soil: Color::hex(0x5a4650),
    edge: Color::hex(0x3f3042),
    hi: Color::hex(0x765e64),
    wet: Color::hex(0x44333f),
};

/// What everything goes toward where no light falls.
const NIGHTFALL: Color = Color::hex(0x20264a);

/// One light on the ground.
struct Light {
    at: Vec2,
    reach: Vec2,
    color: Glow,
    /// How much of its color the ground takes.
    strong: f32,
}

/// A light's color on the ground, from its outer ring in. Lamplight goes by way of violet to
/// a warm sand, since a plain mix of the two would be gray.
type Glow = [Color; 3];
const WARM: Glow = [
    Color::hex(0x484a82),
    Color::hex(0x7e6a96),
    Color::hex(0xc4a084),
];
const GLOW: [Glow; 3] = [
    [
        Color::hex(0x35507c),
        Color::hex(0x3b7390),
        Color::hex(0x55a5a6),
    ],
    [
        Color::hex(0x443f80),
        Color::hex(0x5f51a0),
        Color::hex(0x8772c8),
    ],
    [
        Color::hex(0x4b4072),
        Color::hex(0x7c5576),
        Color::hex(0xb67d68),
    ],
];

/// How a planet is seen this moment.
struct Sight {
    which: Which,
    farmer: (Vec2, bool, Farmer),
    cam: Vec2,
    /// Seconds, by the frame: for what travels.
    now: f32,
}

impl Sight {
    fn plan(&self) -> &'static Plan {
        if self.which == Which::Dry {
            &DRY
        } else {
            &DARK
        }
    }
    fn ground(&self) -> &'static Ground {
        if self.which == Which::Dry {
            &DRY_GROUND
        } else {
            &DARK_GROUND
        }
    }
    fn each(&self, at: Vec2, margin: f32, mut f: impl FnMut(Vec2)) {
        for q in WRAP.copies(WRAP.norm(at), self.cam, VIEW, margin) {
            f(q);
        }
    }
}

fn tiles(at: (f32, f32)) -> Vec2 {
    vec2(at.0 * T, at.1 * T)
}

/// A crop's place, kind and stage: both fields, then the long row.
fn planted(plan: &Plan) -> Vec<(Vec2, Later, u8, u32)> {
    let mut out = Vec::new();
    let stage = |i: u32| [4, 3, 4, 2, 4, 1, 3, 1, 0, 2][(hash(i, 2672) * 10.0) as usize % 10];
    for (f, &first) in plan.fields.iter().enumerate() {
        for i in 0..PLOT {
            let (row, col) = (i / COLS, i % COLS);
            let n = (f * PLOT + i) as u32;
            let at = tiles(first) + vec2(col as f32 * T, row as f32 * ROW_PITCH);
            out.push((at, plan.crops[(row + f) % 3], stage(n), n));
        }
    }
    for k in 0..SIZE.0 {
        let n = (PLOT * 2 + k) as u32;
        let at = vec2((k as f32 + 0.5) * T, RING_Y);
        out.push((at, plan.crops[k / 4 % 3], stage(n), n));
    }
    out
}

/// Whether bare ground is wanted here: no bed, lake or thing within `margin`.
fn bare(plan: &Plan, at: Vec2, margin: f32) -> bool {
    let bed = plan.fields.iter().any(|&f| {
        let f = tiles(f);
        at.x > f.x - 50.0 - margin
            && at.x < f.x + 6.0 * T + margin
            && at.y > f.y - 30.0 - margin
            && at.y < f.y + ROW_PITCH * 2.0 + 28.0 + margin
    });
    let [x, y, rx, ry] = plan.lake;
    let e = WRAP.delta(vec2(x * T, y * T), at);
    let lake = vec2(
        e.x / (rx * T + 24.0 + margin),
        e.y / (ry * T + 20.0 + margin),
    )
    .length()
        < 1.0;
    let thing = plan.props.iter().any(|&(_, x, y)| {
        let e = WRAP.delta(vec2(x * T, y * T), at);
        vec2(e.x / (34.0 + margin), e.y / (18.0 + margin)).length() < 1.0
    });
    !bed && !lake && !thing && (at.y - RING_Y).abs() > 28.0 + margin
}

// ---- light ----

/// Where the lighthouse looks, in radians, and where its light falls.
fn beam(now: f32) -> (f32, Vec2) {
    let way = now * 0.62 + 1.9;
    let (s, c) = trig::sin_cos(way);
    let foot = DARK
        .props
        .iter()
        .find(|p| matches!(p.0, Lighthouse))
        .map_or(HOME, |p| tiles((p.1, p.2)));
    (way, foot + vec2(c * 400.0, s * 262.0))
}

fn lights(s: &Sight, t: f32) -> Vec<Light> {
    if s.which == Which::Dry {
        return Vec::new();
    }
    let mut out = Vec::new();
    for &(prop, x, y) in s.plan().props {
        let at = vec2(x * T, y * T);
        let breath = 1.0 + trig::sin(t * 1.1 + x * 3.0) * 0.025;
        match prop {
            Lamp(_) => out.push(Light {
                at: at + vec2(16.0, 6.0),
                reach: vec2(272.0, 180.0),
                color: WARM,
                strong: 1.0,
            }),
            Shroom(seed, size) => out.push(Light {
                at,
                reach: vec2(128.0, 82.0) * (size * breath),
                color: GLOW[seed as usize % 3],
                strong: 0.9,
            }),
            Crystal(seed, size) => out.push(Light {
                at,
                reach: vec2(92.0, 56.0) * (size * breath),
                color: GLOW[(seed as usize + 1) % 3],
                strong: 0.7,
            }),
            Lighthouse => out.push(Light {
                at,
                reach: vec2(150.0, 92.0),
                color: WARM,
                strong: 0.7,
            }),
            _ => {}
        }
    }
    out.push(Light {
        at: beam(s.now).1,
        reach: vec2(150.0, 98.0),
        color: WARM,
        strong: 0.9,
    });
    let (at, left, f) = &s.farmer;
    let way = match f.view {
        View::Side if *left => vec2(-1.0, 0.0),
        View::Side => vec2(1.0, 0.0),
        View::Front => vec2(0.0, 0.6),
        View::Back => vec2(0.0, -1.0),
    };
    out.push(Light {
        at: *at + vec2(way.x * 90.0, way.y * 60.0),
        reach: vec2(150.0, 92.0),
        color: WARM,
        strong: 0.9,
    });
    out
}

/// How light it is somewhere, 0 to 1. By day it is 1 all over.
fn level(s: &Sight, lights: &[Light], at: Vec2) -> f32 {
    if s.which == Which::Dry {
        return 1.0;
    }
    lights.iter().fold(0.0, |most: f32, l| {
        let e = WRAP.delta(l.at, at);
        let d = vec2(e.x / l.reach.x, e.y / l.reach.y).length();
        most.max((1.0 - ease(d - 0.3)) * l.strong)
    })
}

/// Its three rings, one inside another: how large each is.
const RINGS: [f32; 3] = [1.0, 0.76, 0.5];

/// A pool of light: a large one has more corners than the pen gives, or they would show.
fn pool(q: Vec2, reach: Vec2, size: f32) -> Out {
    let n = ((reach.x * size) as usize / 3).clamp(28, 96);
    ell_n(q.x, q.y, reach.x * size, reach.y * size, 0.0, n)
}

// ---- the ground ----

fn ground(s: &Sight, p: &mut Pen, lights: &[Light]) {
    let (g, plan) = (s.ground(), s.plan());
    let dry = s.which == Which::Dry;
    let lit = |color: Color, at: Vec2| {
        if dry {
            color
        } else {
            mix(color, Color::hex(0xc9b48e), level(s, lights, at) * 0.5)
        }
    };
    p.d.clear(g.ground);
    p.tag("ground", 0);
    for i in 0..28 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        let size = 50.0 + hash(i, 3) * 90.0;
        s.each(at, size * 1.8, |q| {
            let out = lump(i, size);
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.fill(g.patches[(i % 3) as usize], &out)
            });
        });
    }
    // every light's outer ring, then every middle one: where two meet they run together
    for (k, size) in RINGS.into_iter().enumerate() {
        for l in lights {
            if k == 0 && l.reach.x < 165.0 {
                // a small one does with two
                continue;
            }
            s.each(l.at, l.reach.x, |q| {
                p.fill(mix(g.ground, l.color[k], l.strong), &pool(q, l.reach, size));
            });
        }
    }
    for i in 100..114 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        let r = 14.0 + hash(i, 3) * 28.0;
        if !bare(plan, at, r * 1.4) {
            continue;
        }
        s.each(at, r * 1.5, |q| {
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.fill(lit(g.rim, at), &ell(0.0, 0.0, r * 1.3, r * 0.72));
                p.fill(lit(g.path, at), &ell(1.5, r * 0.12, r * 1.12, r * 0.55));
                p.line(
                    &[(-r * 1.1, r * 0.42), (0.0, r * 0.74), (r * 1.1, r * 0.42)],
                    3.0,
                    lit(g.lip, at),
                );
            });
        });
    }
    if dry {
        // ripples the wind left, and mud that cracked as it dried
        for i in 500..524 {
            let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
            if !bare(plan, at, 34.0) {
                continue;
            }
            s.each(at, 70.0, |q| {
                for k in 0..3 {
                    let (y, w) = (k as f32 * 11.0, 44.0 - k as f32 * 9.0);
                    p.path(
                        &spline(&[
                            q + vec2(-w, y + 4.0),
                            q + vec2(-w * 0.4, y - 3.0),
                            q + vec2(w * 0.35, y + 2.0),
                            q + vec2(w, y - 3.0),
                        ]),
                        2.4,
                        g.tuft.with_alpha(150),
                    );
                }
            });
        }
        for i in 540..549 {
            let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
            if bare(plan, at, 60.0) {
                s.each(at, 90.0, |q| {
                    p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                        mud(p, i, vec2(62.0, 36.0), g.rim, g.lip)
                    })
                });
            }
        }
    }
    for i in 200..330 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        if !bare(plan, at, 4.0) {
            continue;
        }
        let k = hash(i, 3);
        s.each(at, 12.0, |q| {
            if !dry && k < 0.6 {
                for x in [-4.0f32, 0.0, 4.0] {
                    p.path(
                        &[q + vec2(x * 0.5, 0.0), q + vec2(x, -7.0 + x.abs() * 0.4)],
                        2.0,
                        lit(g.tuft, at),
                    );
                }
            } else if k < 0.3 {
                p.path(
                    &[
                        q,
                        q + vec2(8.0, 3.0),
                        q + vec2(13.0, -1.0),
                        q + vec2(20.0, 2.0),
                    ],
                    2.0,
                    g.tuft,
                );
            } else {
                p.fill(
                    lit(g.pebble, at),
                    &ell(q.x, q.y, 3.0 + k * 3.0, 2.0 + k * 1.4),
                );
            }
        });
    }
    for way in plan.ways {
        let way: Vec<Vec2> = way.iter().map(|&q| tiles(q)).collect();
        let way = spline(&way);
        s.each(way[0], W * 0.5, |q| {
            let points: Vec<Vec2> = way.iter().map(|&w| w - way[0] + q).collect();
            if dry {
                p.path(&points, 28.0, g.path);
            } else {
                // stepping stones, each as light as its place
                for (i, pair) in points.windows(2).enumerate() {
                    let (a, b) = (pair[0], pair[1]);
                    let at = way[i];
                    let n = ((b - a).length() / 26.0).ceil().max(1.0);
                    for j in 0..n as u32 {
                        let q = a + (b - a) * (j as f32 / n);
                        p.fill(
                            lit(g.path, at),
                            &ell(q.x, q.y + (j % 2) as f32 * 4.0 - 2.0, 10.0, 6.4),
                        );
                    }
                }
            }
        });
    }
    let [x, y, rx, ry] = plan.lake;
    s.each(vec2(x * T, y * T), rx * T + 40.0, |q| {
        p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
            let r = vec2(rx * T, ry * T);
            if dry {
                p.tag("lake", 0);
                p.fill(g.lip, &ell(0.0, 5.0, r.x + 17.0, r.y + 15.0));
                p.fill(g.rim, &ell(0.0, 0.0, r.x + 8.0, r.y + 7.0));
                mud(p, 7, r, Color::hex(0xb5694f), Color::hex(0xdfa07a));
            } else {
                moon_pond(p, r, lit(g.path, vec2(x * T, y * T)))
            }
        });
    });
}

/// Plates of dry mud with cracks between them, in an oval that reaches `r`.
fn mud(p: &mut Pen, seed: u32, r: Vec2, crack: Color, plate: Color) {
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

/// Still water with a moon in it.
fn moon_pond(p: &mut Pen, r: Vec2, bank: Color) {
    let (x, y) = (r.x, r.y);
    p.tag("pond", 0);
    p.fill(bank, &ell(0.0, 6.0, x + 16.0, y + 15.0));
    let water = p.sh1(
        Color::hex(0x3d6fb0),
        3.0,
        blob(
            &[
                (-x, 0.0),
                (-x * 0.7, -y * 0.8),
                (0.0, -y),
                (x * 0.75, -y * 0.75),
                (x, 0.1),
                (x * 0.6, y * 0.85),
                (-x * 0.1, y),
                (-x * 0.72, y * 0.75),
            ],
            0.17,
        ),
    );
    p.shade(
        Color::hex(0x2f5794),
        &water,
        &ell(0.0, 14.0, x * 0.95, y * 0.9),
    );
    let w = trig::sin(p.t * 1.1);
    // the moon breaks into bars at its foot
    let moon = Color::hex(0xfdf1c4);
    p.fill(moon.with_alpha(60), &ell(-10.0, -6.0, 62.0, 40.0));
    p.fill(moon, &ell(-10.0, -10.0, 42.0, 27.0));
    p.fill(Color::hex(0xe9d596), &ell(-22.0, -15.0, 9.0, 5.0));
    p.fill(Color::hex(0xe9d596), &ell(4.0, -3.0, 6.4, 3.6));
    p.fill(Color::hex(0xe9d596), &ell(2.0, -21.0, 5.0, 2.8));
    for (i, (y, half)) in [(23.0, 32.0), (32.0, 21.0), (40.0, 11.0)]
        .into_iter()
        .enumerate()
    {
        let x = -10.0 + w * [4.0, -5.0, 6.0][i];
        p.path(&[vec2(x - half, y), vec2(x + half, y)], 4.6, moon);
    }
    for i in 0..9 {
        let (s, c) = trig::sin_cos(i as f32 * 2.4);
        let k = 0.55 + (i % 4) as f32 * 0.1;
        let size = 1.8 + trig::sin(p.t * 2.0 + i as f32 * 1.7) * 0.8;
        p.fill(CREAM, &ell(c * k * x, s * k * y, size, size));
    }
    for (a, b) in [(-0.72, 0.36), (0.6, 0.3), (0.44, -0.5)] {
        p.line(
            &[
                (a * x + w * 4.0, b * y),
                (a * x + 14.0 + w * 4.0, b * y + 3.0),
                (a * x + 28.0 + w * 4.0, b * y),
            ],
            3.0,
            Color::hex(0x86b6e6),
        );
    }
}

fn beds(s: &Sight, p: &mut Pen, lights: &[Light]) {
    let (g, plan) = (s.ground(), s.plan());
    let dry = s.which == Which::Dry;
    let warm = |color: Color, k: f32| mix(color, Color::hex(0xb98a6a), k);
    // a bed, and the light that falls on it
    let bed = |p: &mut Pen, q: Vec2, at: Vec2, half: f32, round: f32| {
        // the long row is four beds end to end: no seam may show between them
        let long = round <= 0.0;
        let side = if long { 0.0 } else { 3.0 };
        let body = rr(
            q.x - half + side,
            q.y - 20.0,
            (half - side) * 2.0,
            43.0,
            (round - 3.0).max(0.0),
        );
        p.fill(
            warm(
                g.edge,
                if dry || long {
                    0.0
                } else {
                    level(s, lights, at) * 0.4
                },
            ),
            &rr(q.x - half, q.y - 23.0, half * 2.0, 51.0, round),
        );
        p.fill(g.soil, &body);
        for (size, k) in RINGS.into_iter().zip([0.2, 0.45, 0.7]) {
            for l in lights {
                let e = WRAP.delta(at, l.at);
                if e.x.abs() < half + l.reach.x && e.y.abs() < 24.0 + l.reach.y {
                    p.shade(
                        warm(g.soil, k * l.strong),
                        &body,
                        &pool(q + e, l.reach, size),
                    );
                }
            }
        }
    };
    for (f, &first) in plan.fields.iter().enumerate() {
        for row in 0..ROWS {
            let half = COLS as f32 * T / 2.0 + 5.0;
            let at = tiles(first) + vec2(2.5 * T, row as f32 * ROW_PITCH);
            s.each(at, half + 10.0, |q| {
                p.tag("bed", (f * ROWS + row) as u32);
                bed(p, q, at, half, 17.0);
            });
        }
    }
    p.tag("bed", 9);
    for k in 0..4 {
        let half = W / 8.0;
        let at = vec2((k as f32 * 2.0 + 1.0) * half, RING_Y);
        s.each(at, half + 10.0, |q| bed(p, q, at, half + 0.5, 0.0));
    }
    for (at, kind, stage, n) in planted(plan) {
        let lit = level(s, lights, at);
        let k = if dry { 0.0 } else { lit * 0.45 };
        s.each(at, 40.0, |q| {
            p.tag("tile", n);
            if hash(n, 72) < 0.7 || stage < 3 {
                p.fill(warm(g.wet, k), &ell(q.x, q.y + 2.0, 24.0, 19.0));
            } else {
                p.path(
                    &[q + vec2(-14.0, -9.0), q + vec2(12.0, -10.0)],
                    2.6,
                    warm(g.hi, k),
                );
                p.path(
                    &[q + vec2(-12.0, 13.0), q + vec2(14.0, 12.0)],
                    2.6,
                    warm(g.hi, k),
                );
            }
            if !dry && kind == Later::Cloudberry && stage >= 3 {
                // it needs no lamp: its berries light the soil
                let r = if stage == RIPE { 1.0 } else { 0.7 };
                p.fill(
                    mix(g.soil, later_art::PINK, 0.34),
                    &ell(q.x, q.y + 2.0, 27.0 * r, 18.0 * r),
                );
                p.fill(
                    mix(g.soil, later_art::PINK, 0.62),
                    &ell(q.x, q.y + 3.0, 22.0 * r, 12.5 * r),
                );
            }
        });
    }
}

// ---- the water of the dry planet ----

/// The pipes from the well to the head of each field and to the tower, in tiles.
const MAINS: [&[(f32, f32)]; 4] = [
    &[(11.9, 8.7), (11.6, 9.5), (10.9, 9.8), (10.35, 9.9)],
    &[(10.35, 8.0), (10.35, 9.6), (10.35, 11.35)],
    &[
        (12.0, 8.7),
        (12.5, 9.6),
        (13.6, 10.1),
        (15.6, 10.2),
        (17.4, 10.0),
        (18.45, 9.6),
    ],
    &[
        (18.45, 10.65),
        (18.45, 9.0),
        (18.45, 7.4),
        (18.9, 6.6),
        (20.4, 6.45),
        (24.0, 6.4),
        (26.4, 6.6),
        (27.4, 7.6),
        (27.6, 9.6),
    ],
];

fn water(s: &Sight, p: &mut Pen) {
    // the thin hoses first: one along the head of each row, which drips on every plant
    s.each(vec2(16.0 * T, 9.0 * T), W * 0.5 + 100.0, |q| {
        let from = q - vec2(16.0 * T, 9.0 * T);
        let near =
            |at: Vec2| at.x > -20.0 && at.y > -20.0 && at.x < VIEW.x + 20.0 && at.y < VIEW.y + 20.0;
        let mut thin = Vec::new();
        for (f, &first) in DRY.fields.iter().enumerate() {
            for row in 0..ROWS {
                let y = first.1 * T + row as f32 * ROW_PITCH - 21.0;
                let (a, b) = (first.0 * T - 20.0, first.0 * T + 5.0 * T + 18.0);
                let head = if f == 0 { 10.35 * T } else { 18.45 * T };
                let (a, b) = if f == 0 { (head, a) } else { (head, b) };
                thin.push(vec![
                    from + vec2(a, y),
                    from + vec2((a + b) * 0.5, y),
                    from + vec2(b, y),
                ]);
            }
        }
        p.tag("pipes", 0);
        art::pipes(p, &thin, 5.4, s.now, near);
        let mains: Vec<Vec<Vec2>> = MAINS
            .iter()
            .map(|line| {
                let line: Vec<Vec2> = line.iter().map(|&q| from + tiles(q)).collect();
                spline(&line)
            })
            .collect();
        p.tag("pipes", 1);
        art::pipes(p, &mains, 12.0, s.now, near);
        for (x, y, upright) in [
            (10.35, 8.05, true),
            (10.35, 11.3, true),
            (18.45, 10.6, true),
            (18.45, 8.5, true),
            (22.0, 6.42, false),
            (25.2, 6.45, false),
            (27.55, 8.5, true),
            (12.5, 9.62, true),
        ] {
            let q = from + tiles((x, y));
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| art::joint(p, 12.0, upright));
        }
    });
}

// ---- what stands on it ----

enum Thing {
    Crop(Later, u8, u32),
    Prop(Prop),
    Wild(u32),
    Rocket,
    Tractor,
    Crate(usize),
    Robot(Kind, Pose, f32),
    Tap(u32, f32),
    Weed(f32, f32),
    Moth(f32, f32, f32),
    Farmer,
}

/// Tumbleweeds: which way across the planet, how fast, and from where.
const WEEDS: [(f32, f32, f32); 4] = [
    (13.7, 118.0, 420.0),
    (19.55, 92.0, 1000.0),
    (4.8, 104.0, 200.0),
    (24.8, 126.0, 700.0),
];

fn things(s: &Sight, t: f32) -> Vec<(f32, Vec2, Vec2, Thing)> {
    let plan = s.plan();
    let dry = s.which == Which::Dry;
    let mut out = Vec::new();
    // each reaches `wide` to either side and `tall` up: what lies past the view is left out
    let mut add = |at: Vec2, (wide, tall): (f32, f32), lift: f32, make: &dyn Fn() -> Thing| {
        s.each(at, wide.max(tall), |q| {
            if q.x > -wide && q.x < VIEW.x + wide && q.y > -18.0 && q.y < VIEW.y + tall {
                out.push((q.y + lift, q, at, make()));
            }
        });
    };
    for (at, kind, stage, n) in planted(plan) {
        add(at, (40.0, 76.0), 0.0, &|| Thing::Crop(kind, stage, n));
    }
    for &(prop, x, y) in plan.props {
        add(vec2(x * T, y * T), prop.reach(), 0.0, &|| Thing::Prop(prop));
    }
    for i in 400..438 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        if bare(plan, at, 16.0) && WRAP.delta(HOME, at).length() > 100.0 {
            add(at, (14.0, 26.0), 0.0, &|| Thing::Wild(i));
        }
    }
    add(HOME, (100.0, 210.0), 0.0, &|| Thing::Rocket);
    add(TRACTOR, (150.0, 130.0), 6.0, &|| Thing::Tractor);
    for (i, &at) in plan.crates.iter().enumerate() {
        add(tiles(at), (30.0, 60.0), 0.0, &|| Thing::Crate(i));
    }
    let (at, _, _) = s.farmer;
    add(at, (50.0, 140.0), 0.0, &|| Thing::Farmer);

    // the robots: one at a crop, one that flies to and fro, one that hops, and the waterer,
    // who has the day off where there are pipes
    let slow = Pose::STILL;
    let row = |f: usize, row: f32, col: f32| tiles(plan.fields[f]) + vec2(col * T, row * ROW_PITCH);
    let u = (t % 1.6) / 0.55;
    let work = if u < 1.0 { u.max(0.001) } else { 0.0 };
    let waterer = if dry {
        (
            vec2(29.3 * T, 11.0 * T),
            Pose {
                asleep: true,
                ..slow
            },
            -1.0,
        )
    } else {
        (
            row(0, 2.0, 2.0) + vec2(-30.0, 22.0),
            Pose { work, ..slow },
            1.0,
        )
    };
    add(waterer.0, (60.0, 90.0), 0.0, &|| {
        Thing::Robot(Kind::Waterer, waterer.1, waterer.2)
    });
    let at = row(1, 1.0, 3.0) + vec2(30.0, 24.0);
    add(at, (60.0, 90.0), 0.0, &|| {
        Thing::Robot(
            Kind::Picker,
            Pose {
                work: if work > 0.0 { work } else { 0.0 },
                seed: 2,
                ..slow
            },
            -1.0,
        )
    });
    let at = row(0, 0.0, 1.0) + vec2(-28.0, 26.0);
    add(at, (60.0, 90.0), 0.0, &|| {
        Thing::Robot(
            Kind::Planter,
            Pose {
                phase: t * 1.6,
                moving: 0.3,
                seed: 4,
                ..slow
            },
            1.0,
        )
    });
    // there and back between a crate and the rocket, slowing at both ends
    let (from, to) = (
        tiles(plan.crates[0]) + vec2(24.0, 8.0),
        HOPPER + vec2(-96.0, 26.0),
    );
    let v = (s.now / 9.0).fract() * 2.0;
    let (k, face) = if v < 1.0 {
        (ease(v), 1.0)
    } else {
        (ease(2.0 - v), -1.0)
    };
    let on = ease((0.5 - (v.fract() - 0.5).abs()) * 6.0);
    add(from + (to - from) * k, (50.0, 140.0), 60.0, &|| {
        Thing::Robot(
            Kind::Hauler,
            Pose {
                phase: t * 6.0,
                moving: on,
                seed: 6,
                ..slow
            },
            face,
        )
    });

    if dry {
        for (f, &first) in plan.fields.iter().enumerate() {
            for r in 0..ROWS {
                let (x, face) = if f == 0 { (10.0, -1.0) } else { (18.8, 1.0) };
                let at = vec2(x * T, first.1 * T + r as f32 * ROW_PITCH + 2.0);
                add(at, (24.0, 44.0), 0.0, &|| {
                    Thing::Tap((f * 3 + r) as u32, face)
                });
            }
        }
        for (y, speed, from) in WEEDS {
            // it bounds: each bound a little higher where the wind gusts
            let gone = s.now * speed;
            let hop = trig::sin((gone / 74.0).fract() * PI) * 20.0;
            add(vec2(from + gone, y * T), (26.0, 64.0), 0.0, &|| {
                Thing::Weed(gone / 16.0, hop)
            });
        }
    } else {
        for &(prop, x, y) in plan.props {
            let Lamp(seed) = prop else { continue };
            let a = s.now * 1.7 + seed as f32 * 2.1;
            let (sin, cos) = trig::sin_cos(a);
            let high = 78.0 + trig::sin(s.now * 2.9 + seed as f32) * 14.0;
            let at = vec2(x * T + 17.0 + cos * 36.0, y * T + sin * 13.0);
            add(at, (24.0, 120.0), 0.0, &|| {
                Thing::Moth(
                    high,
                    s.now * 24.0 + seed as f32,
                    if sin > 0.0 { -1.0 } else { 1.0 },
                )
            });
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// Draws it with a rim of cold light round it, so that it shows against the dark.
fn rimmed<'a>(p: &mut Pen<'a>, dark: bool, light: f32, f: impl Fn(&mut Pen<'a>)) {
    if dark && light < 0.6 {
        p.rim = Some((mix(Color::hex(0x8fa4ea), NIGHTFALL, light * 0.7), 2.0));
        f(p);
        p.rim = None;
    }
    f(p);
}

fn stand(s: &Sight, p: &mut Pen, lights: &[Light], q: Vec2, at: Vec2, thing: &Thing) {
    let dark = s.which == Which::Dark;
    let light = level(s, lights, at);
    p.gloom = (NIGHTFALL, 0.5 * (1.0 - light));
    let wind = if dark { 0.0 } else { gust(p.t, at.x) };
    match *thing {
        Thing::Crop(kind, stage, n) => {
            if kind == Later::Cloudberry {
                p.gloom.1 *= if stage >= 3 { 0.0 } else { 0.6 };
            }
            let e = WRAP.delta(at, s.farmer.0);
            let look = if e.length() < 170.0 {
                let way = e.normalized();
                (way.x * 0.9, way.y * 0.9)
            } else {
                (0.0, 0.0)
            };
            let plant = crate::crop_art::Plant {
                stage,
                into: if stage == RIPE {
                    0.0
                } else {
                    hash(n, 73) * 0.9
                },
                look,
                ..later_art::ripe(n * 7 % 45)
            };
            let lean = if stage == 0 { 0.0 } else { wind * 0.16 };
            p.tag("crop", n).at(q.x, q.y + 3.0, lean, 1.0, 1.0, |p| {
                // what stands in the dark keeps a rim, so that no crop is lost in it
                let rim = p.gloom.1 > 0.32 && stage > 0;
                rimmed(p, rim, light, |p| later_art::crop(p, kind, &plant))
            });
        }
        Thing::Prop(prop) => {
            let glows = matches!(prop, Shroom(..) | Crystal(..) | Lamp(_));
            if glows {
                p.gloom.1 = 0.0;
            }
            p.tag("prop", at.x as u32)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| match prop {
                    Cactus(seed) => art::cactus(p, seed, wind),
                    Barrel(seed) => art::barrel(p, seed),
                    Mesa(seed, size) => art::mesa(p, seed, size),
                    Arch => art::arch(p),
                    Pump => art::pump(p),
                    Tower => art::tower(p, 0.62 + trig::sin(p.t * 0.4) * 0.12),
                    Boat => art::boat(p),
                    Shroom(seed, size) => art::shroom(p, seed, size),
                    Crystal(seed, size) => art::crystal(p, seed, size),
                    Lamp(seed) => p.at(0.0, 0.0, 0.0, 1.15, 1.15, |p| cave_art::lamp(p, 1.0, seed)),
                    Lighthouse => {
                        p.gloom.1 = 0.1;
                        let way = beam(s.now).0;
                        rimmed(p, true, 0.3, |p| art::lighthouse(p, way))
                    }
                });
        }
        Thing::Wild(i) => {
            p.gloom.1 = 0.0;
            p.tag("wild", i).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                if dark {
                    art::bellcup(p, i)
                } else {
                    art::twig(p, i, wind)
                }
            });
        }
        Thing::Rocket => {
            p.gloom.1 *= 0.7;
            p.tag("rocket", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                rimmed(p, dark, light, |p| place_art::rocket(p, &Rocket::STILL))
            });
        }
        Thing::Tractor => {
            let pose = tractor_art::Pose {
                broken: false,
                welded: true,
                roll: 0.0,
                run: 0.0,
                nose: 0.0,
                glad: 5.0,
                down: false,
            };
            p.tag("tractor", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| {
                    tractor_art::plow(p, false, 0.0, 0.0)
                });
                rimmed(p, dark, light, |p| tractor_art::tractor(p, &pose, |_| {}));
            });
        }
        Thing::Crate(i) => {
            let color = if i == 0 { Color::hex(0xd8694f) } else { BLUE };
            p.tag("crate", i as u32).at(q.x, q.y, 0.0, 1.45, 1.45, |p| {
                p.shadow(0.0, 0.0, 18.0, 5.0);
                // one of each crop of the planet
                for (k, &kind) in s.plan().crops.iter().enumerate() {
                    let x = (k as f32 - 1.0) * 8.6;
                    p.at(x, -13.0, x * 0.03, 0.52, 0.52, |p| {
                        later_art::picked(p, kind)
                    });
                }
                crate_of(p, None, 0, color);
            });
        }
        Thing::Robot(kind, pose, face) => {
            p.gloom.1 *= 0.7;
            p.tag("robot", kind as u32)
                .at(q.x, q.y, 0.0, face * SMALL, SMALL, |p| {
                    robot(p, kind, &pose)
                });
        }
        Thing::Tap(seed, face) => {
            p.tag("tap", seed)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| art::tap(p, seed, face));
        }
        Thing::Weed(roll, up) => {
            p.tag("weed", 0)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| art::weed(p, roll, up));
        }
        Thing::Moth(high, flap, face) => {
            p.gloom.1 = 0.0;
            p.tag("moth", 0)
                .at(q.x, q.y - high, 0.0, 0.8, 0.8, |p| art::moth(p, flap, face));
        }
        Thing::Farmer => {
            p.gloom.1 = 0.0;
            let (_, left, f) = &s.farmer;
            p.tag("farmer", 0)
                .at(q.x, q.y, 0.0, if *left { -1.0 } else { 1.0 }, 1.0, |p| {
                    rimmed(p, dark, 0.4, |p| farmer(p, f))
                });
        }
    }
    p.gloom.1 = 0.0;
}

/// The light out of the lighthouse, from its lamp to where it falls.
fn shaft(s: &Sight, p: &mut Pen) {
    let (way, end) = beam(s.now);
    let (sin, cos) = trig::sin_cos(way);
    let from = end - vec2(cos * 400.0, sin * 262.0);
    s.each(from, 460.0, |q| {
        let lamp = q + vec2(cos * 0.03 * art::LANTERN + cos * 9.0, -art::LANTERN + 7.0);
        let fall = q + vec2(cos * 400.0, sin * 262.0);
        // from the lamp to the two sides of the pool it makes, seen from here
        let e = (fall - lamp).normalized();
        let side = vec2(-e.y, e.x);
        let mut out = vec![lamp + side * 5.0];
        let a = side.angle();
        out.extend((0..=16).map(|i| {
            let (s, c) = trig::sin_cos(a - PI * i as f32 / 16.0);
            fall + vec2(c * 114.0, s * 74.0)
        }));
        out.push(lamp - side * 5.0);
        p.tag("beam", 0).fill_a(FLAME_L, 0.15, &out);
    });
}

fn fireflies(s: &Sight, p: &mut Pen) {
    p.tag("firefly", 0);
    for i in 600..626u32 {
        let k = |n| hash(i, n);
        let t = s.now;
        let at = vec2(k(1) * W, k(2) * H)
            + vec2(
                trig::sin(t * (0.5 + k(4) * 0.4) + k(5) * TAU) * 46.0,
                trig::sin(t * (0.7 + k(6) * 0.5) + k(7) * TAU) * 26.0,
            );
        // it goes out now and then
        let on = ease(trig::sin(t * 1.3 + k(8) * TAU) * 1.6 + 0.9);
        if on > 0.05 {
            s.each(at, 20.0, |q| {
                p.fill_a(Color::hex(0xf5f08a), 0.2 * on, &ell(q.x, q.y, 10.0, 10.0));
                p.fill(Color::hex(0xfbf7b0), &ell(q.x, q.y, 2.8 * on, 2.8 * on));
            });
        }
    }
}

fn planet(d: &mut DrawList, s: &Sight) {
    // poses change 12 times a second, as film did
    let t = (s.now * 12.0 + 0.01).floor() / 12.0;
    let mut p = Pen::new(d, t);
    let p = &mut p;
    let lights = lights(s, t);
    ground(s, p, &lights);
    beds(s, p, &lights);
    if s.which == Which::Dry {
        water(s, p);
    }
    let behind = trig::sin(beam(s.now).0) < 0.0;
    if s.which == Which::Dark && behind {
        shaft(s, p);
    }
    for (_, q, at, thing) in things(s, t) {
        stand(s, p, &lights, q, at, &thing);
    }
    if s.which == Which::Dark {
        if !behind {
            shaft(s, p);
        }
        fireflies(s, p);
    }
}

/// How long a walk right round takes, with a wave before it and one after.
pub const LAP: f32 = 11.0;

pub fn sheet(name: &str, clock: u32, d: &mut DrawList) {
    let now = clock as f32 / 60.0;
    let which = if name.starts_with("dry") {
        Which::Dry
    } else {
        Which::Dark
    };
    let still = Farmer {
        lamp: which == Which::Dark,
        ..Farmer::STILL
    };
    match name {
        "lands" => pieces(d, now),
        "drycrop" | "darkcrop" => close(d, which, now),
        // the side the rocket is on, or the other one
        "dry" | "dark" | "dryfar" | "darkfar" => {
            let far = name.ends_with("far");
            let (at, cam) = if far {
                ((18.4, 23.4), (16.4, 26.6))
            } else {
                ((16.6, LANE / T), (16.4, 13.05))
            };
            planet(
                d,
                &Sight {
                    which,
                    farmer: (tiles(at), false, still),
                    cam: tiles(cam).rounded(),
                    now,
                },
            )
        }
        _ => {
            const PACE: f32 = 185.0;
            let u = now % LAP;
            let start = 1.3;
            let gone = ((u - start) * PACE).clamp(0.0, W);
            let on = gone > 0.0 && gone < W;
            let ends = start + W / PACE;
            let at = vec2(16.6 * T + gone, LANE);
            let farmer = Farmer {
                view: if on || (u - ends).abs() < 0.2 {
                    View::Side
                } else {
                    View::Front
                },
                phase: (u - start) * 12.5,
                moving: if on { 1.0 } else { 0.0 },
                act: if u > 0.2 && u < start - 0.15 || u > ends + 0.3 {
                    Act::Wave
                } else {
                    Act::None
                },
                u: if u < start { u - 0.2 } else { u - ends - 0.3 },
                still: if u > ends { u - ends } else { 9.0 },
                ..still
            };
            planet(
                d,
                &Sight {
                    which,
                    farmer: (at, false, farmer),
                    cam: vec2(at.x, 13.05 * T).rounded(),
                    now: u,
                },
            )
        }
    }
}

trait Rounded {
    fn rounded(self) -> Vec2;
}

impl Rounded for Vec2 {
    /// Whole pixels, so the ground does not swim.
    fn rounded(self) -> Vec2 {
        vec2(self.x.round(), self.y.round())
    }
}

/// A planet's three crops up close on its own soil, from seed to ripe, then picked; on the
/// dark one, a last one ripe with no lamp near.
fn close(d: &mut DrawList, which: Which, now: f32) {
    const BIG: f32 = 2.25;
    let t = (now * 12.0 + 0.01).floor() / 12.0;
    let dry = which == Which::Dry;
    let (g, plan) = if dry {
        (&DRY_GROUND, &DRY)
    } else {
        (&DARK_GROUND, &DARK)
    };
    let mut pen = Pen::new(d, t);
    let p = &mut pen;
    p.d.clear(g.ground);
    for i in 0..14 {
        let at = vec2(hash(i, 11) * VIEW.x, hash(i, 12) * VIEW.y);
        p.at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
            p.fill(
                g.patches[(i % 3) as usize],
                &lump(i, 80.0 + hash(i, 13) * 80.0),
            )
        });
    }
    // two lamps light the seven first columns; the last lies out of their reach
    let pools = [
        (vec2(330.0, 396.0), 560.0, 400.0),
        (vec2(760.0, 396.0), 420.0, 400.0),
    ];
    if !dry {
        for (k, size) in RINGS.into_iter().enumerate() {
            for (at, rx, ry) in pools {
                p.fill(WARM[k], &pool(at, vec2(rx, ry), size));
            }
        }
    }
    let column = |c: usize| 230.0 + c as f32 * 152.0;
    for (r, &kind) in plan.crops.iter().enumerate() {
        let y = 206.0 + r as f32 * 226.0;
        let bed = |p: &mut Pen, a: f32, b: f32, lit: f32| {
            let m = |c: Color| mix(c, Color::hex(0xb98a6a), if dry { 0.0 } else { lit });
            p.fill(m(g.edge), &rr(a, y - 40.0, b - a, 88.0, 34.0));
            p.fill(m(g.soil), &rr(a + 6.0, y - 34.0, b - a - 12.0, 74.0, 28.0));
        };
        bed(p, column(0) - 74.0, column(4) + 80.0, 0.42);
        if !dry {
            bed(p, column(6) - 74.0, column(6) + 74.0, 0.0);
        }
        for c in 0..7 {
            let x = column(c);
            let unlit = !dry && c == 6;
            let stage = if c > 4 { RIPE } else { c as u8 };
            if c == 5 {
                p.at(x, y + 12.0, 0.0, BIG, BIG, |p| {
                    p.shadow(0.0, 0.0, 17.0, 4.6);
                    later_art::picked(p, kind)
                });
                continue;
            }
            if c == 6 && dry {
                // on the dry planet, how it hangs when no water comes
                bed(p, x - 74.0, x + 74.0, 0.0);
            }
            if !(c == 6 && dry) {
                let wet = mix(
                    g.wet,
                    Color::hex(0xb98a6a),
                    if dry || unlit { 0.0 } else { 0.3 },
                );
                p.fill(wet, &ell(x, y + 4.0, 54.0, 30.0));
            }
            let glows = !dry && kind == Later::Cloudberry && stage >= 3;
            if glows {
                for (r, k) in [(68.0, 0.34), (52.0, 0.62)] {
                    p.fill(
                        mix(g.soil, later_art::PINK, k),
                        &ell(x, y + 6.0, r, r * 0.5),
                    );
                }
            }
            p.gloom = (NIGHTFALL, if unlit && !glows { 0.5 } else { 0.0 });
            let plant = crate::crop_art::Plant {
                stage,
                into: if stage == RIPE { 0.0 } else { 0.4 },
                dry: dry && c == 6,
                ..later_art::ripe(c as u32 * 5 + r as u32)
            };
            p.at(x, y + 8.0, 0.0, BIG, BIG, |p| {
                rimmed(p, unlit && !glows, 0.0, |p| {
                    later_art::crop(p, kind, &plant)
                })
            });
            p.gloom.1 = 0.0;
        }
    }
    let ink = |d: &mut DrawList, x: f32, y: f32, size: f32, words: &str| {
        letters::inked(d, Face::Plain, x, y, size, CREAM, 3.0, words);
    };
    for (r, kind) in plan.crops.iter().enumerate() {
        ink(d, 82.0, 214.0 + r as f32 * 226.0, 25.0, kind.name());
    }
    for (c, words) in ["Seeds", "Sprout", "Leaves", "Fruits", "Ripe", "Picked"]
        .into_iter()
        .chain([if dry { "Thirsty" } else { "No lamp" }])
        .enumerate()
    {
        ink(d, column(c), 40.0, 22.0, words);
    }
}

/// What stands on the two planets, alone.
fn pieces(d: &mut DrawList, now: f32) {
    let t = (now * 12.0 + 0.01).floor() / 12.0;
    let mut pen = Pen::new(d, t);
    let p = &mut pen;
    p.d.clear(DRY_GROUND.ground);
    p.fill(DARK_GROUND.ground, &rr(0.0, 372.0, 1280.0, 348.0, 0.0));
    let mut on = |x: f32, y: f32, f: &dyn Fn(&mut Pen)| {
        p.at(x, y, 0.0, 1.2, 1.2, |p| f(p));
    };
    on(120.0, 222.0, &|p| art::pump(p));
    on(390.0, 222.0, &|p| art::tower(p, 0.6));
    on(620.0, 236.0, &|p| art::arch(p));
    on(860.0, 222.0, &|p| art::boat(p));
    on(1010.0, 222.0, &|p| art::mesa(p, 2, 1.0));
    on(1110.0, 222.0, &|p| art::cactus(p, 3, 0.0));
    on(1210.0, 222.0, &|p| art::cactus(p, 4, 0.0));
    on(80.0, 340.0, &|p| art::barrel(p, 1));
    on(170.0, 340.0, &|p| art::tap(p, 1, 1.0));
    on(250.0, 340.0, &|p| art::weed(p, now * 7.0, 0.0));
    on(330.0, 340.0, &|p| art::twig(p, 3, 0.0));
    on(400.0, 340.0, &|p| art::twig(p, 4, 0.0));
    on(130.0, 680.0, &|p| art::lighthouse(p, now * 0.62 + 1.0));
    for i in 0..3 {
        on(320.0 + i as f32 * 150.0, 680.0, &|p| {
            art::shroom(p, i + 3, 1.0)
        });
        on(770.0 + i as f32 * 130.0, 680.0, &|p| {
            art::crystal(p, i + 1, 1.0)
        });
        on(1110.0 + i as f32 * 50.0, 540.0, &|p| art::bellcup(p, i));
    }
    on(1150.0, 680.0, &|p| cave_art::lamp(p, 1.0, 2));
    on(1220.0, 640.0, &|p| art::moth(p, now * 24.0, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way round is clear, and nothing stands on a crop.
    #[test]
    fn the_lane_and_the_beds_are_clear() {
        for plan in [&DRY, &DARK] {
            let mut feet: Vec<(Vec2, f32)> = plan
                .props
                .iter()
                .map(|&(prop, x, y)| {
                    let r = match prop {
                        Mesa(_, s) | Crystal(_, s) => 44.0 * s,
                        Lighthouse => 62.0,
                        Shroom(_, s) => 24.0 * s,
                        _ => 18.0,
                    };
                    (vec2(x * T, y * T), r)
                })
                .collect();
            feet.extend(plan.crates.iter().map(|&c| (tiles(c), 24.0)));
            for &(at, r) in &feet {
                let e = (at.y - LANE).abs();
                assert!(
                    e > 10.0 + r * 0.25,
                    "something stands in the lane at {at:?}"
                );
                for (tile, ..) in planted(plan) {
                    let e = WRAP.delta(at, tile);
                    assert!(
                        vec2(e.x / (r + 20.0), e.y / (r * 0.35 + 20.0)).length() > 1.0,
                        "something at {:?} stands on the crop at {:?}",
                        at / T,
                        tile / T
                    );
                }
            }
        }
    }
}
