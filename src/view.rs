//! The farm as it looks: the ground, the soil, and everything that stands on it, back to front.

use crate::asks::Need;
use crate::clear;
use crate::crop_art::{self, Crop, Plant};
use crate::decor::Body;
use crate::decor_art::{self, About, Joins};
use crate::farm::{Chore, Facing};
use crate::farmer_art::{Act, Farmer, View, farmer};
use crate::folk_art::{Act as Doing, Folk, Who, folk};
use crate::ground::{Grounds, PAVED, ROAD, grounds, in_field, runs};
use crate::lamps_art::{self, Lit};
use crate::letters::{self, Face};
use crate::life::{Spot, Where, daylight};
use crate::looks::width;
use crate::pen::{pal::*, *};
use crate::place_art::{self as place, Rocket};
use crate::planet::*;
use crate::robot_art::{self, Kind, Pose, crate_of};
use crate::robots::Nap;
use crate::town_art::{self, House, Stand};
use crate::{Fly, Mote, RIPE, World, cave_art, life_art, quilt_art, tractor_art};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

pub const VIEW: Vec2 = vec2(1280.0, 720.0);
/// The robots are small.
pub const SMALL: f32 = 0.86;

/// A number from 0 to 1 that is always the same for the same two.
pub fn hash(i: u32, k: u32) -> f32 {
    let mut a = i.wrapping_mul(0x9e37_79b1) ^ k.wrapping_mul(0x85eb_ca77).wrapping_add(0x6d2b_79f5);
    a = (a ^ (a >> 15)).wrapping_mul(0x2c1b_3c6d);
    a = (a ^ (a >> 12)).wrapping_mul(0x297a_2d39);
    ((a ^ (a >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

pub(crate) struct Look<'w> {
    pub w: &'w World,
    pub cam: Vec2,
}

impl Look<'_> {
    pub fn each(&self, at: Vec2, margin: f32, mut f: impl FnMut(Vec2)) {
        for q in self.w.globe().copies(at, self.cam, VIEW, margin) {
            f(q);
        }
    }

    /// The same of something that reaches so far to either side, and may go right round the
    /// planet: where its middle would be, and from where to where of it can show.
    fn long(&self, at: Vec2, half: f32, mut f: impl FnMut(Vec2, f32, f32)) {
        for q in self.w.globe().copies(at, self.cam, VIEW, half + 40.0) {
            if (-40.0..VIEW.y + 40.0).contains(&q.y) {
                f(q, -q.x - 60.0, VIEW.x + 60.0 - q.x);
            }
        }
    }
}

/// A patch of ground, no two alike.
pub fn lump(i: u32, size: f32) -> Out {
    let points: Vec<(f32, f32)> = (0..8)
        .map(|k| {
            let (s, c) = trig::sin_cos(k as f32 * TAU / 8.0);
            let q = size * (0.7 + hash(i, 40 + k) * 0.55);
            (c * q * 1.35, s * q * 0.8)
        })
        .collect();
    blob(&points, 0.18)
}

/// The colors of a planet's ground.
pub struct Land {
    pub ground: Color,
    /// Its shaded side, seen from space.
    pub dim: Color,
    pub path: Color,
    /// Mixed with the ground already: a see-through patch this large costs more to draw.
    pub(crate) patches: [Color; 3],
    /// The edge of a bed, its soil, that soil wet, and the light on it.
    pub(crate) soil: [Color; 4],
    /// Round a crater, and the light on its lip.
    rim: Color,
    pub(crate) lip: Color,
    pub(crate) tuft: Color,
    pub(crate) pebble: Color,
    bank: Color,
    /// Where the plow is to go.
    dashes: Color,
    dust: Color,
}

const LANDS: [Land; PLANETS] = [
    // sand
    Land {
        ground: GROUND,
        dim: GROUND_2,
        path: PATH,
        patches: [
            Color::hex(0xdec48e),
            Color::hex(0xecd9ac),
            Color::hex(0xcfc591),
        ],
        soil: [SOIL_EDGE, SOIL, SOIL_WET, SOIL_HI],
        rim: Color::hex(0xc9ab74),
        lip: Color::hex(0xf3e4bd),
        tuft: Color::hex(0xa9a468),
        pebble: Color::hex(0xbda06c),
        bank: Color::hex(0xc7aa73),
        dashes: Color::hex(0xb99a62),
        dust: GROUND_3,
    },
    // moss
    Land {
        ground: Color::hex(0xc3d6b4),
        dim: Color::hex(0xaec6a2),
        path: Color::hex(0xafc199),
        patches: [
            Color::hex(0xb7cca9),
            Color::hex(0xd1e0c1),
            Color::hex(0xb3cfc0),
        ],
        soil: [SOIL_EDGE, SOIL, SOIL_WET, SOIL_HI],
        rim: Color::hex(0x9cb58f),
        lip: Color::hex(0xe2eed3),
        tuft: Color::hex(0x7f9f78),
        pebble: Color::hex(0x95ab88),
        bank: Color::hex(0x9fb890),
        dashes: Color::hex(0x8fa883),
        dust: Color::hex(0xdbe7cd),
    },
    // heather
    Land {
        ground: Color::hex(0xdccbdd),
        dim: Color::hex(0xc6b1cb),
        path: Color::hex(0xc9b2c4),
        patches: [
            Color::hex(0xd0bcd4),
            Color::hex(0xe8dbe6),
            Color::hex(0xd6c3c9),
        ],
        soil: [SOIL_EDGE, SOIL, SOIL_WET, SOIL_HI],
        rim: Color::hex(0xb79fbd),
        lip: Color::hex(0xefe5ee),
        tuft: Color::hex(0x9c7fa8),
        pebble: Color::hex(0xae97b4),
        bank: Color::hex(0xb9a2be),
        dashes: Color::hex(0xb196b8),
        dust: Color::hex(0xe6d9e6),
    },
    // baked clay
    Land {
        ground: Color::hex(0xeeb288),
        dim: Color::hex(0xdf9c72),
        path: Color::hex(0xdd9a6e),
        patches: [
            Color::hex(0xe6a478),
            Color::hex(0xf6c59f),
            Color::hex(0xe89a7a),
        ],
        soil: [
            Color::hex(0x5b2e32),
            Color::hex(0x6f3b3c),
            Color::hex(0x4f272d),
            Color::hex(0x8b4f4a),
        ],
        rim: Color::hex(0xcf8660),
        lip: Color::hex(0xfbd9b8),
        tuft: Color::hex(0xc27b52),
        pebble: Color::hex(0xc9805c),
        bank: Color::hex(0xcf8660),
        dashes: Color::hex(0xc98660),
        dust: Color::hex(0xf9d3b0),
    },
    // moss that never saw a morning
    Land {
        ground: Color::hex(0x323a68),
        dim: Color::hex(0x262c52),
        path: Color::hex(0x454d80),
        patches: [
            Color::hex(0x2c335d),
            Color::hex(0x3a4376),
            Color::hex(0x334a70),
        ],
        soil: [
            Color::hex(0x3f3042),
            Color::hex(0x5a4650),
            Color::hex(0x44333f),
            Color::hex(0x765e64),
        ],
        rim: Color::hex(0x262c52),
        lip: Color::hex(0x5662a0),
        tuft: Color::hex(0x5fa0b0),
        pebble: Color::hex(0x505b94),
        bank: Color::hex(0x454d80),
        dashes: Color::hex(0x6370ae),
        dust: Color::hex(0x6d79b4),
    },
    // cloth: each patch has a color of its own, in `quilt_art.rs`
    Land {
        ground: Color::hex(0xefe4d0),
        dim: Color::hex(0xd9c9b0),
        path: GLOVE,
        patches: [
            Color::hex(0xe0d1b8),
            Color::hex(0xf9f2e4),
            Color::hex(0xefc9c0),
        ],
        soil: [SOIL_EDGE, SOIL, SOIL_WET, SOIL_HI],
        rim: Color::hex(0xd0bea3),
        lip: Color::hex(0xf9f2e4),
        tuft: Color::hex(0xb59f8c),
        pebble: Color::hex(0xc9b69c),
        bank: Color::hex(0xc9b69c),
        dashes: Color::hex(0xb59f8c),
        dust: Color::hex(0xfaf4e8),
    },
];

pub fn land(w: &World) -> &'static Land {
    land_of(w.planet)
}

pub fn land_of(planet: u32) -> &'static Land {
    &LANDS[nth(planet)]
}

fn ground(look: &Look, p: &mut Pen, lights: &[Lit]) {
    let land = land(look.w);
    let wrap = look.w.globe();
    // by lamplight, each thing on the ground is as light as its place
    let on = |color: Color, at: Vec2| {
        if lights.is_empty() {
            color
        } else {
            lamps_art::sandy(color, lamps_art::level(wrap, lights, at))
        }
    };
    let grounds = grounds(look.w.planet);
    let clear = p.lit(land.ground);
    p.d.clear(clear);
    if look.w.on_own() {
        quilt_art::ground(look, p);
        lamplight(look, p);
        return;
    }
    p.tag("ground", 0);
    for s in &grounds.patches {
        let color = land.patches[(s.i % 3) as usize];
        look.each(s.at, s.size * 1.8, |q| {
            let out = lump(s.i, s.size);
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| p.fill(color, &out));
        });
    }
    lamps_art::pools(look.w, p, look.cam, lights, land.ground);
    p.tag("ground", 0);
    for s in &grounds.craters {
        let r = s.size;
        look.each(s.at, r * 1.5, |q| {
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.fill(on(land.rim, s.at), &ell(0.0, 0.0, r * 1.3, r * 0.72));
                p.fill(on(land.path, s.at), &ell(1.5, r * 0.12, r * 1.12, r * 0.55));
                p.line(
                    &[(-r * 1.1, r * 0.42), (0.0, r * 0.74), (r * 1.1, r * 0.42)],
                    3.0,
                    on(land.lip, s.at),
                );
            });
        });
    }
    for s in &grounds.tufts {
        let k = s.size;
        look.each(s.at, 12.0, |q| {
            if k < 0.6 {
                for x in [-4.0f32, 0.0, 4.0] {
                    p.path(
                        &[q + vec2(x * 0.5, 0.0), q + vec2(x, -7.0 + x.abs() * 0.4)],
                        2.0,
                        on(land.tuft, s.at),
                    );
                }
            } else {
                p.fill(
                    on(land.pebble, s.at),
                    &ell(q.x, q.y, 3.0 + k * 3.0, 2.0 + k * 1.4),
                );
            }
        });
    }
    for way in &grounds.ways {
        if look.w.is_dark() {
            stepping(look, p, way, |at| on(land.path, at));
        } else {
            worn(look, p, way, 28.0, land.path);
        }
    }
    if !grounds.roads.is_empty() {
        paving(look, p, grounds);
    }
    lamplight(look, p);
    if let Some(well) = look.w.map().well {
        let (at, r) = well.lake;
        look.each(at, r.x + 30.0, |q| {
            p.tag("lake", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.fill(land.lip, &ell(0.0, 5.0, r.x + 17.0, r.y + 15.0));
                p.fill(land.rim, &ell(0.0, 0.0, r.x + 8.0, r.y + 7.0));
                let (crack, plate) = (Color::hex(0xb5694f), Color::hex(0xdfa07a));
                crate::water_art::mud(p, 7, r, crack, plate);
                crate::water_art::lake(p, r, look.w.lake());
            });
        });
    }
    for (i, &(at, r)) in look.w.map().ponds.iter().enumerate() {
        look.each(at, r.x + 30.0, |q| {
            if i == 0 && look.w.is_dark() {
                p.tag("pond", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                    lamps_art::moon_pond(p, r, on(land.bank, at))
                });
            } else {
                pond(p, q, r, i == 0, on(land.bank, at));
            }
        });
    }
}

/// A pool of light under every lamp, once it is dark enough to see it.
fn lamplight(look: &Look, p: &mut Pen) {
    let land = land(look.w);
    let dark = 1.0 - f32::from(p.sun.g) / 255.0;
    if dark > 0.12 {
        let was = std::mem::replace(&mut p.sun, Color::WHITE);
        let pool = |p: &mut Pen, at: Vec2, r: f32, ground: Color| {
            look.each(at, r + 20.0, |q| {
                for (k, r) in [(0.4, r), (0.75, r * 0.64)] {
                    let warm = mix(ground, town_art::GLOW, 0.45);
                    p.fill(
                        mix(under(ground, was), warm, k),
                        &ell(q.x, q.y, r, r * 0.42),
                    );
                }
            });
        };
        for (at, r) in lamps(look.w) {
            let ground = if look.w.on_own() {
                quilt_art::ground_at(look.w, at)
            } else {
                land.ground
            };
            pool(p, at, r, ground);
        }
        p.sun = was;
    }
}

/// The part of a way that shows.
fn worn(look: &Look, p: &mut Pen, way: &[Vec2], wide: f32, color: Color) {
    let Some(&first) = way.first() else { return };
    let far = way.iter().map(|&w| (w - first).length());
    let far = far.fold(0.0, f32::max) + wide;
    look.each(first, far, |q| {
        let e = q - first;
        let seen = |at: Vec2| {
            let at = at + e;
            (-160.0..VIEW.x + 160.0).contains(&at.x) && (-160.0..VIEW.y + 160.0).contains(&at.y)
        };
        for run in runs(way, seen) {
            let points: Vec<Vec2> = run.iter().map(|&w| w + e).collect();
            p.path(&points, wide, color);
        }
    });
}

/// Stones to step on, along a way in the dark.
fn stepping(look: &Look, p: &mut Pen, way: &[Vec2], color: impl Fn(Vec2) -> Color) {
    let mut late = 0.0;
    let mut side = 3.0;
    for pair in way.windows(2) {
        let e = pair[1] - pair[0];
        let long = e.length().max(0.01);
        let mut far = late;
        while far < long {
            let at = pair[0] + e * (far / long) + vec2(0.0, side);
            look.each(at, 14.0, |q| p.fill(color(at), &ell(q.x, q.y, 11.0, 7.0)));
            side = -side;
            far += 27.0;
        }
        late = far - long;
    }
}

/// The road to town, the street and the square, which many feet have worn wide and somebody has
/// laid with stones.
fn paving(look: &Look, p: &mut Pen, grounds: &Grounds) {
    let square = look.w.square();
    for (more, color) in [(12.0, PAVING[0]), (0.0, PAVING[1])] {
        for road in &grounds.roads {
            worn(look, p, road, ROAD + more, color);
        }
        look.each(square, PAVED.x + 20.0, |q| {
            let r = PAVED + vec2(more, more) * 0.5;
            p.fill(color, &ell(q.x, q.y, r.x, r.y));
        });
    }
    for s in &grounds.stones {
        let color = PAVING[2 + (s.i % 2) as usize];
        look.each(s.at, 16.0, |q| {
            p.fill(color, &ell(q.x, q.y, s.size * 1.25, s.size * 0.62));
        });
    }
}

/// The edge of a road, its middle, and the stones in it.
const PAVING: [Color; 4] = [
    Color::hex(0xbda3b5),
    Color::hex(0xe2cfc6),
    Color::hex(0xd2bab8),
    Color::hex(0xefe1d6),
];

fn pond(p: &mut Pen, q: Vec2, r: Vec2, starry: bool, bank: Color) {
    p.tag("pond", u32::from(!starry))
        .at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
            let (x, y) = (r.x, r.y);
            p.fill(bank, &ell(0.0, 6.0, x + 16.0, y + 15.0));
            let water = p.sh1(
                if starry {
                    NIGHT_2
                } else {
                    Color::hex(0x3f7f9e)
                },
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
                if starry { NIGHT } else { Color::hex(0x336c89) },
                &water,
                &ell(0.0, 12.0, x * 0.94, y * 0.9),
            );
            if starry {
                for i in 0..15 {
                    let (s, c) = trig::sin_cos(i as f32 * 2.4);
                    let k = (i as f32 / 15.0).sqrt() * 0.84;
                    let size = 1.6 + trig::sin(p.t * 2.0 + i as f32 * 1.7) * 0.7;
                    p.fill(
                        if i % 4 == 0 { GOLD } else { CREAM },
                        &ell(c * k * x, s * k * y, size, size),
                    );
                }
            }
            let shine = if starry { Color::hex(0x5d86a4) } else { WATER };
            let w = trig::sin(p.t * 1.4) * 5.0;
            p.line(
                &[
                    (-x * 0.55 + w, y * 0.5),
                    (-x * 0.36 + w, y * 0.6),
                    (-x * 0.15 + w, y * 0.56),
                ],
                3.0,
                shine,
            );
            p.line(
                &[(x * 0.3 - w, -y * 0.55), (x * 0.5 - w, -y * 0.47)],
                3.0,
                shine,
            );
        });
}

fn soil(look: &Look, p: &mut Pen, lights: &[Lit]) {
    let w = look.w;
    let wrap = w.globe();
    let [edge, bed, wet, light] = land(w).soil;
    // one long bed for each row
    for f in 0..w.map().beds().len() {
        for row in 0..ROWS {
            let first = w.tile_at(f * PLOT + row * COLS);
            let middle = first + vec2((COLS as f32 - 1.0) * T / 2.0, 0.0);
            let half = COLS as f32 * T / 2.0 + 5.0;
            look.each(middle, half + 10.0, |q| {
                p.tag("bed", (f * ROWS + row) as u32);
                p.fill(edge, &rr(q.x - half, q.y - 23.0, half * 2.0, 51.0, 17.0));
                let body = rr(q.x - half + 3.0, q.y - 20.0, half * 2.0 - 6.0, 43.0, 14.0);
                p.fill(bed, &body);
                lamps_art::on_bed(w, p, lights, bed, &body, (middle, q, half));
            });
        }
    }
    // where the plow is to go, until it has been
    for k in 0..w.map().ring() {
        let i = PLOT * 2 + k;
        if !w.tiles[i].tilled {
            look.each(w.tile_at(i), 60.0, |q| {
                p.tag("furrow", i as u32);
                p.path(
                    &[q + vec2(-12.0, 0.0), q + vec2(12.0, 0.0)],
                    6.0,
                    land(w).dashes,
                );
            });
        }
    }
    // and one bed for as much as is plowed on end, as much of it as shows
    for s in w.stretches() {
        let long = s.n as f32 * T / 2.0;
        look.long(s.middle, long, |q, from, to| {
            p.tag("furrow", s.first as u32);
            let (l, r) = (from.max(-long), to.min(long));
            let round = if s.round { 0.0 } else { 12.0 };
            p.fill(edge, &rr(q.x + l, q.y - 23.0, r - l, 51.0, round));
            let body = rr(q.x + l + 3.0, q.y - 20.0, r - l - 6.0, 43.0, round - 2.0);
            p.fill(bed, &body);
            if lights.is_empty() {
                return;
            }
            let half = (r - l) / 2.0;
            let aside = vec2(l + half, 0.0);
            let middle = wrap.norm(s.middle + aside);
            lamps_art::on_bed(w, p, lights, bed, &body, (middle, q + aside, half));
        });
    }
    for (i, tile) in w.tiles.iter().enumerate() {
        if !tile.tilled {
            continue;
        }
        let at = w.tile_at(i);
        look.each(at, 40.0, |q| {
            let [wet, light] = if lights.is_empty() {
                [wet, light]
            } else {
                let lit = lamps_art::level(wrap, lights, at);
                [wet, light].map(|c| lamps_art::earthy(c, lit))
            };
            p.tag("tile", i as u32);
            if tile.wet > 0.0 {
                // it dries from its edges in
                let k = (tile.wet / (w.tuning.wet * 0.4)).min(1.0);
                p.fill(wet, &ell(q.x, q.y + 2.0, 12.0 + 12.5 * k, 9.0 + 10.5 * k));
            } else {
                p.path(&[q + vec2(-14.0, -9.0), q + vec2(12.0, -10.0)], 2.6, light);
                p.path(&[q + vec2(-12.0, 13.0), q + vec2(14.0, 12.0)], 2.6, light);
            }
        });
    }
}

/// The corners round the tile the farmer's hands are on.
fn mark(look: &Look, p: &mut Pen) {
    let w = look.w;
    if w.sits() {
        return;
    }
    let Ok(chore) = w.chore() else { return };
    let (Chore::Pick(i) | Chore::Plant(i) | Chore::Water(i)) = chore else {
        return;
    };
    let grow = trig::sin(w.clock as f32 * 0.12) * 1.5;
    look.each(w.tile_at(i as usize), 40.0, |q| {
        p.tag("mark", 0);
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let c = q + vec2(sx * (24.0 + grow), 1.0 + sy * (21.0 + grow));
            let points = [c + vec2(-sx * 11.0, 0.0), c, c + vec2(0.0, -sy * 10.0)];
            p.path(&points, 6.4, INK);
            p.path(&points, 3.2, GLOVE);
        }
    });
}

/// Where a fence or a path goes on to the next of its kind.
fn joins(w: &World, i: usize) -> Joins {
    let wrap = w.globe();
    let it = &w.decor.placed[i];
    if !it.piece.card().joins {
        return Joins::NONE;
    }
    let at = it.at(wrap);
    let mut out = Joins::NONE;
    let mut diagonal = false;
    for other in &w.decor.placed {
        let gate = other.piece == crate::Piece::Gate && !it.piece.flat();
        if other.piece != it.piece && !gate {
            continue;
        }
        let e = wrap.delta(at, other.at(wrap));
        diagonal |= (e.x - T).abs() < 1.0 && (e.y - T).abs() < 1.0;
        // to a gate it goes only as far as its post
        let far = if gate { 20.0 } else { T };
        if e.y.abs() < 1.0 && (e.x.abs() - T).abs() < 1.0 && !(gate && other.turn == 1) {
            if e.x > 0.0 {
                out.right = far;
            } else {
                out.left = far;
            }
        }
        if e.x.abs() < 1.0 && (e.y.abs() - T).abs() < 1.0 && !(gate && other.turn == 0) {
            if e.y > 0.0 {
                out.down = far;
            } else {
                out.up = far;
            }
        }
    }
    out.corner = diagonal && out.right > 0.0 && out.down > 0.0;
    out
}

/// Who is about a decoration: whether the farmer is near, and how far it leans aside.
fn about(w: &World, i: usize) -> About {
    let wrap = w.globe();
    let it = &w.decor.placed[i];
    let (at, r) = (it.at(wrap), it.half());
    let e = wrap.delta(at, w.farmer.pos + vec2(0.0, -20.0));
    let far = e.length();
    let mut near = ((130.0 - far) / 60.0).clamp(0.0, 1.0);
    let mut lean = 0.0;
    if it.piece.card().body == Body::Tall {
        let mut push = |from: Vec2, wide: f32| {
            let e = wrap.delta(from, at);
            let k = 1.0 - vec2(e.x / (r.x + wide), e.y / (r.y + 14.0)).length();
            if k > 0.0 {
                // whoever comes straight at it goes by on the left
                let way = if e.x < -0.5 { -1.0 } else { 1.0 };
                lean += way * ease(k * 1.8) * 0.42;
            }
        };
        if w.farmer.driving {
            push(w.tractor.pos, 60.0);
        } else {
            push(w.farmer.pos, 16.0);
        }
        for robot in &w.robots {
            if !robot.flies() && robot.here() {
                push(robot.pos, 14.0);
            }
        }
        for v in &w.town.folk {
            push(v.pos, 18.0);
        }
    }
    if it.piece == crate::Piece::Gate {
        // it swings for anybody, and leans for nobody
        let open = |from: Vec2| ((70.0 - wrap.distance(from, at)) / 26.0).clamp(0.0, 1.0);
        near = open(w.farmer.pos);
        for robot in &w.robots {
            if !robot.flies() && robot.here() {
                near = near.max(open(robot.pos));
            }
        }
        for v in &w.town.folk {
            near = near.max(open(v.pos));
        }
        lean = 0.0;
    }
    About {
        joins: joins(w, i),
        lean: lean.clamp(-0.5, 0.5),
        near,
        look: if far > 1.0 {
            (e.x / far * 0.9, e.y / far * 0.9)
        } else {
            (0.0, 0.0)
        },
        seed: i as u32,
        on_card: false,
    }
}

/// The paths and rugs, which run into each other.
fn laid(look: &Look, p: &mut Pen) {
    let w = look.w;
    let flat: Vec<(usize, Joins)> = (0..w.decor.placed.len())
        .filter(|&i| w.decor.placed[i].piece.flat())
        .map(|i| (i, joins(w, i)))
        .collect();
    let sun = p.sun;
    let lamps = if sun == Color::WHITE {
        Vec::new()
    } else {
        lamps(w)
    };
    for pass in 0..3 {
        for (i, joins) in &flat {
            let it = &w.decor.placed[*i];
            look.each(it.at(w.globe()), 60.0, |q| {
                p.sun = by_itself(it.piece, near_a_lamp(look, sun, &lamps, q));
                p.tag("path", *i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                    if pass < 2 {
                        decor_art::flat_under(p, it, joins, pass);
                    } else {
                        decor_art::flat_top(p, it, joins);
                    }
                });
            });
        }
    }
    p.sun = sun;
}

/// How far down onto a seat the farmer is when they are drawn with it.
const SEATED: f32 = 0.4;
/// The longest string of flags between two poles.
const STRING: f32 = 330.0;

enum Thing {
    Crop(usize),
    Stroller(usize),
    Rock(usize),
    Tree(usize),
    Flower(u32),
    Rocket,
    Crate(usize),
    Tractor,
    Robot(usize),
    House(usize),
    Prop(usize),
    Folk(usize),
    /// A decoration that stands.
    Decor(usize),
    Lost(usize),
    Find(usize),
    /// The long table of a supper.
    Table,
    /// The place kept for the farmer of an evening.
    Seat,
    Cave,
    Forge,
    /// Burr's pans, and a robot whose parts wait to be welded.
    Pans,
    Tray,
    Bell,
    /// Where the cart of the old mine tips its ore.
    Bin,
    /// The pump over the well, the tower, the reel by it, a tap, and a tumbleweed.
    Nodder,
    Tower,
    Reel,
    Tap(usize),
    /// At the head of a field of the farmer's own.
    Flag(u8),
    Weed(usize),
    /// One of the rocket's pups.
    Pup(usize),
    /// A lamp of the dark planet's, and the moth about it.
    Lamp(usize),
    Moth(usize),
    /// One of the young moths from the cave, with a lamp of its own.
    Young(usize),
    Farmer,
}

impl Thing {
    /// How far it goes toward the color of the night where no light falls.
    fn darkens(&self, w: &World) -> f32 {
        match *self {
            // what glows for itself, and what must be seen
            Thing::Tree(_)
            | Thing::Rock(_)
            | Thing::Flower(_)
            | Thing::Lamp(_)
            | Thing::Moth(_)
            | Thing::Young(_)
            | Thing::Lost(_)
            | Thing::Find(_)
            | Thing::Seat
            | Thing::Farmer => 0.0,
            Thing::Crop(i) if w.tiles[i].quirks.has(crate::Quirk::Glowing) => 0.0,
            // a ripe one is to be found in the dark too
            Thing::Crop(i) if w.tiles[i].stage >= RIPE => 0.24,
            Thing::Crop(_) | Thing::Stroller(_) => 0.5,
            Thing::Prop(i) => match w.map().props[i].0 {
                town_art::Prop::Lighthouse | town_art::Prop::Lamp => 0.1,
                town_art::Prop::Dozer => 0.2,
                _ => 0.34,
            },
            _ => 0.34,
        }
    }
}

fn things(look: &Look) -> Vec<(f32, Vec2, Thing)> {
    let w = look.w;
    let mut out = Vec::new();
    let mut add = |at: Vec2, margin: f32, lift: f32, make: &dyn Fn() -> Thing| {
        look.each(at, margin, |q| out.push((q.y + lift, q, make())));
    };
    for (i, tile) in w.tiles.iter().enumerate() {
        if tile.crop.is_some() {
            add(w.tile_at(i), 60.0, 0.0, &|| Thing::Crop(i));
        }
    }
    for (i, s) in w.strollers.iter().enumerate() {
        add(s.pos, 70.0, 0.0, &|| Thing::Stroller(i));
    }
    for (i, &(at, _, _)) in w.map().rocks.iter().enumerate() {
        add(at, 90.0, 0.0, &|| Thing::Rock(i));
    }
    for (i, at) in w.map().trees().enumerate() {
        add(at, 120.0, 0.0, &|| Thing::Tree(i));
    }
    // on the dry planet it is twigs, all over it
    let whole = vec2(w.globe().w, w.globe().h);
    let (n, wide) = match w.planet {
        DRY => (90, whole),
        DARK => (56, whole),
        YOURS => (80, whole),
        _ => (30, vec2(W, H)),
    };
    for i in 400..400 + n {
        let at = vec2(hash(i, 1) * wide.x, hash(i, 2) * wide.y);
        let wet = w.map().ponds.iter().any(|(c, r)| {
            vec2((at.x - c.x) / (r.x + 30.0), (at.y - c.y) / (r.y + 30.0)).length() < 1.0
        });
        // it makes room for a piece that is set on it
        let under = |(it, middle): (&crate::Placed, Vec2)| {
            let (e, r) = (w.globe().delta(middle, at), it.half());
            e.x.abs() < r.x + 12.0 && e.y.abs() < r.y + 12.0
        };
        if !in_field(look.w.map(), at, 26.0)
            && !w.on_own_soil(at, vec2(T / 2.0 + 10.0, 40.0))
            && !wet
            && !w.map().built(w.globe(), at, 26.0)
            && !w.pieces().any(under)
        {
            add(at, 30.0, 0.0, &|| Thing::Flower(i));
        }
    }
    add(HOME, 230.0, 0.0, &|| Thing::Rocket);
    add(w.forge_at(), 140.0, 0.0, &|| Thing::Forge);
    if w.pans.n > 0 {
        add(w.pans_at(), 60.0, 0.0, &|| Thing::Pans);
    }
    if !w.forge.trays.is_empty() {
        add(w.forge_front(), 60.0, -1.0, &|| Thing::Tray);
    }
    for (i, &(_, at)) in w.map().houses.iter().enumerate() {
        add(at, 250.0, 0.0, &|| Thing::House(i));
    }
    for (i, &(what, at)) in w.map().props.iter().enumerate() {
        add(at, what.tall(), 0.0, &|| Thing::Prop(i));
    }
    for (i, v) in w.town.folk.iter().enumerate() {
        if v.place == Where::Out {
            // on the bench, not behind it
            let lift = if v.seat > 0.0 && v.is_still() {
                14.0
            } else {
                0.0
            };
            add(v.pos, 140.0, lift, &|| Thing::Folk(i));
        }
    }
    for (i, &(_, at)) in w.lying().iter().enumerate() {
        add(at, 40.0, 0.0, &|| Thing::Find(i));
    }
    if let Some(day) = w.gathering() {
        if day == crate::Weekday::Fryday || w.birthday().is_some() {
            add(w.evening_middle() + vec2(0.0, 6.0), 200.0, 0.0, &|| {
                Thing::Table
            });
        }
        if let Some(at) = w.kept_seat()
            && !w.has_joined()
        {
            add(at, 60.0, -30.0, &|| Thing::Seat);
        }
    }
    for (i, it) in w.decor.placed.iter().enumerate() {
        if !it.piece.flat() {
            let card = it.piece.card();
            add(
                it.at(w.globe()),
                card.tall.max(it.half().x) + 30.0,
                0.0,
                &|| Thing::Decor(i),
            );
        }
    }
    if let Some((ask, places)) = w.finds() {
        for (i, &at) in places.iter().enumerate() {
            if w.town.told(ask).got & (1 << i) == 0 {
                add(at, 40.0, 0.0, &|| Thing::Lost(i));
            }
        }
    }
    if let Some(at) = w.map().cave {
        add(at, 270.0, 0.0, &|| Thing::Cave);
    }
    if let Some(well) = w.map().well {
        add(well.pump, 190.0, 0.0, &|| Thing::Nodder);
        add(well.tower, 190.0, 0.0, &|| Thing::Tower);
        add(well.tower + crate::water::REEL, 60.0, 0.0, &|| Thing::Reel);
        for tap in w.tap_ids() {
            add(w.source(tap), 50.0, 0.0, &|| Thing::Tap(tap.into()));
        }
        for (i, &(_, y, _)) in WEEDS.iter().enumerate() {
            let at = w.globe().norm(vec2(weed(w, i).0, y * T));
            add(at, 60.0, 0.0, &|| Thing::Weed(i));
        }
    }
    for field in w.own_fields() {
        if let Some(head) = w.head_of(field) {
            add(
                w.globe().norm(head + vec2(-T * 0.5 - 7.0, -12.0)),
                60.0,
                0.0,
                &|| Thing::Flag(field),
            );
        }
    }
    for (i, lamp) in w.night.works.lamps.iter().enumerate() {
        let at = w.lamp_hops(lamp).0;
        add(at, 110.0, 0.0, &|| Thing::Lamp(i));
        let (e, ..) = lamps_art::moth(w.clock as f32 / 60.0, i as u32);
        add(w.globe().norm(at + e), 110.0, 0.0, &|| Thing::Moth(i));
    }
    for (i, moth) in w.night.works.moths.iter().enumerate() {
        add(moth.at, 170.0, 30.0, &|| Thing::Young(i));
    }
    for (i, at) in w.map().crates.into_iter().enumerate() {
        add(at, 60.0, 0.0, &|| Thing::Crate(i));
    }
    if let Some(at) = w.map().bell {
        add(at, 90.0, 0.0, &|| Thing::Bell);
    }
    if let Some(at) = w.bin() {
        add(at, 70.0, 0.0, &|| Thing::Bin);
    }
    for i in 0..w.pups.len() {
        if let Some(up) = crate::pup_art::height(w, i) {
            add(w.ring(i), 100.0 + up, 0.0, &|| Thing::Pup(i));
        }
    }
    add(w.tractor.pos, 170.0, 6.0, &|| Thing::Tractor);
    // they are still aboard while the rocket comes down
    let aboard = if w.landing > 0 { 0 } else { usize::MAX };
    for (i, r) in w
        .robots
        .iter()
        .take(aboard)
        .enumerate()
        .filter(|(_, r)| r.here())
    {
        add(
            r.pos,
            130.0,
            // over what it flies over, and down among it at its work
            if r.flies() && (r.made.is_none() || r.work <= 0.0) {
                60.0
            } else if r.flies() {
                0.0
            } else {
                clear::wade(w, r)
            },
            &|| Thing::Robot(i),
        );
    }
    if !w.farmer.driving && !w.lifting() {
        // on a seat they are before its back, or behind it as they look the other way
        let (at, before) = match w.rest {
            Some(r) if r.down > SEATED => (r.at, if r.facing == Facing::Up { -30.0 } else { 14.0 }),
            _ => (w.farmer.pos, 0.0),
        };
        add(at, 120.0, before, &|| Thing::Farmer);
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// How far through something begun `spent` seconds ago, told 24 times a second.
fn through(spent: f32, lasts: f32) -> f32 {
    (spent * 24.0).floor() / 24.0 / lasts
}

pub(crate) fn farmer_pose(w: &World) -> Farmer {
    let f = &w.farmer;
    let u = through(f.spent, f.act.lasts());
    let act = if w.sits() {
        Act::Sit
    } else if f.act != Act::None && u < 1.3 {
        f.act
    } else if w.dances() && f.moving < 0.1 && w.scene == crate::Scene::Farm {
        Act::Dance
    } else if f.wave > 0.0 || w.round > 0 && w.round < 100 {
        Act::Wave
    } else {
        Act::None
    };
    // what is still in the air is not in the basket yet
    let mut basket = f.basket;
    for fx in &w.fx {
        if let Mote::Crop {
            crop,
            to: Fly::Farmer,
            ..
        } = fx.mote
        {
            basket[crop] = basket[crop].saturating_sub(1);
        }
    }
    if act == Act::Tip && u < 0.35 {
        basket = f.tipped;
    }
    Farmer {
        view: f.facing.view(),
        // feet go by the frame and not on twos, or they would skid
        phase: f.phase,
        moving: f.moving,
        stride: vec2(
            f.stride.x * if f.facing == Facing::Left { -1.0 } else { 1.0 },
            f.stride.y,
        ),
        act,
        // a sit has no end: its seconds
        u: if act == Act::Sit { f.spent } else { u },
        idle: f.idle,
        lamp: w.is_dark(),
        holds_lamp: w.night.held,
        big_can: f.big_can,
        ribbon: w.town.owns(crate::Good::Ribbon),
        overalls: w.town.wears.cloth(),
        still: f.still,
        basket,
        big_basket: f.big_basket,
    }
}

fn robot_pose(w: &World, r: &crate::Robot) -> Pose {
    let tile = r.job.is_some()
        || r.mate.is_some()
        || r.fix.is_some()
        || r.kind == Kind::Planter
        || r.kind == Kind::Picker && r.work >= 0.5 && !near_crate(w, r);
    let oiled = through(r.oiled, 0.9);
    Pose {
        phase: r.phase,
        stride: vec2(r.stride.x * r.face, r.stride.y) / SMALL,
        moving: if r.kind == Kind::Planter && r.made.is_none() {
            r.moving
        } else {
            r.run
        },
        work: r.work,
        away_job: !tile,
        load: r.showing(),
        full: match r.fix {
            // for who has the torch, how high it holds that
            Some(fix) => fix.high(w.pans.n),
            None => r.can as f32 / w.room_of(r).max(1) as f32,
        },
        seed: r.id,
        away: r.away,
        asleep: r.nap.is_some_and(|nap| nap != Nap::NoOrder),
        asks: r.nap == Some(Nap::NoOrder) && r.age > 70 && r.trip.is_none(),
        wear: r.wear,
        glad: through(r.glad, 0.95),
        oiled: if oiled < 0.0 { 1.0 } else { oiled },
        brawl: crate::fight_art::Brawl::NONE,
    }
}

/// A robot as it was built, or as it came.
pub(crate) fn figure(p: &mut Pen, r: &crate::Robot, pose: &Pose) {
    match &r.made {
        Some(make) => crate::build_art::built(p, make, r.kind, pose),
        None => robot_art::robot(p, r.kind, pose),
    }
}

/// A robot no higher than so much, for a sign or a card.
pub(crate) fn small_figure(p: &mut Pen, r: &crate::Robot, foot: Vec2, high: f32, pose: &Pose) {
    let tall = match (&r.made, r.kind) {
        (Some(make), _) => crate::build_art::tall(make),
        (None, Kind::Hauler) => 116.0,
        (None, _) => 78.0,
    };
    let k = high / tall;
    p.at(foot.x, foot.y, 0.0, k, k, |p| figure(p, r, pose));
}

/// How high over a robot's foot there is room for a word.
pub(crate) fn above(r: &crate::Robot) -> f32 {
    match &r.made {
        Some(make) => crate::build_art::tall(make) * SMALL + 14.0,
        None if r.flies() => 128.0,
        None => 62.0,
    }
}

fn near_crate(w: &World, r: &crate::Robot) -> bool {
    w.globe()
        .distance(r.pos, w.map().crates[r.told().crate_ as usize])
        < 60.0
}

/// The wind at a place, 0 to 1: gusts that roll round the planet from west to east.
pub fn gust(t: f32, x: f32) -> f32 {
    // two gusts to half the way round, so they meet over every edge
    let g = trig::sin(t * 1.1 - x / W * TAU * 4.0).max(0.0);
    g * g * g
}

/// How far a crop leans from who walks past it.
fn brushed(w: &World, at: Vec2) -> f32 {
    let push = |from: Vec2, k: f32| {
        let e = w.globe().delta(from, at);
        let near = 1.0 - vec2(e.x / 34.0, e.y / 24.0).length();
        if near > 0.0 {
            e.x.signum() * near.min(0.7) * k
        } else {
            0.0
        }
    };
    let mut lean = 0.0;
    if !w.farmer.driving {
        lean += push(w.farmer.pos, 0.2 + w.farmer.moving * 0.35);
    }
    for r in &w.robots {
        if !r.flies() && r.here() {
            lean += push(r.pos, r.run * 0.45);
        }
    }
    lean.clamp(-0.5, 0.5)
}

/// Tumbleweeds: from where, along which line in tiles, and how fast.
const WEEDS: [(f32, f32, f32); 4] = [
    (420.0, 5.4, 112.0),
    (1900.0, 23.1, 92.0),
    (900.0, 33.6, 118.0),
    (2500.0, 45.2, 104.0),
];

/// How far one has rolled by now, and how fast it goes.
fn weed(w: &World, i: usize) -> (f32, f32) {
    let (from, _, speed) = WEEDS[i];
    (from + w.clock as f32 / 60.0 * speed, speed)
}

/// Seconds the balloon is seen over the rock before its load is there.
const RISES: f32 = 5.0;

/// Which planet's trees and rocks stand here: on the farmer's own that goes by the patch, and
/// None is for its own.
fn land_there(w: &World, of: fn(&World, usize) -> Option<u32>, i: usize) -> Option<u32> {
    if w.on_own() { of(w, i) } else { Some(w.planet) }
}

fn draw_thing(look: &Look, p: &mut Pen, q: Vec2, thing: &Thing) {
    let w = look.w;
    match *thing {
        Thing::Cave => {
            let Some(at) = w.map().cave else { return };
            let e = w.globe().delta(at, w.farmer.pos).normalized();
            let gulp = w.den.as_ref().map_or(0.0, |den| den.gulp());
            p.tag("cave", 0)
                .at(q.x, q.y, 0.0, cave_art::WAY_IN, cave_art::WAY_IN, |p| {
                    cave_art::way_in(
                        p,
                        &cave_art::WayIn {
                            cleared: w.mine.cleared,
                            look: (e.x * 0.9, e.y * 0.9),
                            gulp,
                            // away from a field close by
                            sign: if w.planet == 1 { 1.0 } else { -1.0 },
                        },
                    )
                });
            if let Some(load) = &w.mine.balloon.up {
                // out at the top of the rock, and up
                let left = w.tuning.balloon_flight - load.spent;
                let u = 1.0 - left / RISES;
                if u > 0.0 {
                    let y = -crate::digs::RISE + 120.0 * (1.0 - u);
                    let k = (u * 6.0).min(1.0);
                    p.tag("balloon", 1).at(q.x, q.y + y, 0.0, k, k, |p| {
                        let ore = load.ore.colors()[0];
                        crate::later_art::flown_sack(p, Vec2::ZERO, ore, true);
                    });
                }
            }
        }
        Thing::Pup(i) => {
            crate::pup_art::on_farm(w, p, q, i);
            if w.pup_does(i) == crate::PupDoes::Rests {
                snores(p, q + vec2(14.0, -70.0));
            }
        }
        Thing::Nodder => {
            p.tag("pump", 0)
                .at(q.x, q.y, 0.0, 1.0, 1.0, crate::lands_art::pump);
        }
        Thing::Tower => {
            p.tag("tower", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                crate::lands_art::tower(p, w.tower_full())
            });
        }
        Thing::Reel => {
            let out = w.water.hose.as_ref();
            let bare = out.is_some_and(|h| h.from == crate::TOWER);
            p.tag("reel", 0)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| crate::lands_art::reel(p, bare));
        }
        Thing::Tap(i) => {
            use crate::lands_art::Tapped;
            let laid = w.is_laid(i);
            let does = match &w.water.hose {
                Some(h) if !laid => {
                    let far = w.globe().distance(w.source(h.from), w.source(i as u8));
                    if far < w.hose_reach() {
                        Tapped::Wants
                    } else {
                        Tapped::Dry
                    }
                }
                _ if laid && w.water.works.level >= 1.0 => Tapped::Drips,
                _ => Tapped::Dry,
            };
            p.tag("tap", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                let face = crate::water::taps(w.map())
                    .get(i)
                    .map_or(1.0, |tap| tap.face);
                crate::lands_art::tap(p, i as u32, face, does)
            });
        }
        Thing::Flag(field) => {
            let wind = gust(p.t, q.x + look.cam.x);
            p.tag("flag", field.into())
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                    crate::fields_art::flag(p, field, wind)
                });
        }
        Thing::Weed(i) => {
            let (gone, _) = weed(w, i);
            // it bounds
            let up = trig::sin((gone / 74.0).fract() * PI) * 20.0;
            p.tag("weed", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                crate::lands_art::weed(p, gone / 16.0, up)
            });
        }
        Thing::Bin => {
            let cart = &w.mine.cart;
            // it only hops when a load comes up, and not when one is taken on below
            let tipped = if cart.loaded() == 0 { cart.since } else { 9.0 };
            p.tag("bin", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                crate::pit_art::bin(p, w.mine.cleared && cart.brought > 0, tipped)
            });
        }
        Thing::Pans => {
            let welds = (w.robots.iter())
                .any(|r| r.fix == Some(crate::Fix::Pan) && r.work > 0.14 && r.work < 0.88);
            p.tag("pans", 0).at(q.x, q.y, 0.0, SMALL, SMALL, |p| {
                crate::mender_art::stack(p, w.pans.n, welds)
            });
        }
        Thing::Tray => {
            // it lies there with its eyes shut until its seam is closed
            let tray = w.forge.trays[0];
            let pose = Pose {
                asleep: true,
                ..Pose::STILL
            };
            p.tag("tray", 0).at(q.x, q.y, 0.0, SMALL, SMALL, |p| {
                crate::build_art::built(p, &tray.make(), tray.tool, &pose)
            });
        }
        Thing::Bell => {
            let rang = w.crew.out.as_ref().map_or(9.0, |t| t.age as f32 / 60.0);
            p.tag("bell", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                crate::deep_art::bell(
                    p,
                    if w.crew.out.as_ref().is_some_and(|t| t.rests) {
                        9.0
                    } else {
                        rang
                    },
                )
            });
        }
        Thing::Crop(i) => {
            let tile = &w.tiles[i];
            let Some(kind) = tile.crop else { return };
            let at = w.tile_at(i);
            let ripe = tile.stage >= RIPE;
            let e = w.globe().delta(at, w.farmer.pos);
            let look = if ripe && e.length() < 150.0 && !w.sleeps(i) {
                // it watches the farmer come
                let way = e.normalized();
                (way.x * 0.9, way.y * 0.9)
            } else {
                (0.0, 0.0)
            };
            let plant = Plant {
                kind,
                stage: tile.stage,
                into: if ripe {
                    0.0
                } else {
                    (tile.grown / w.stage_for(kind, tile.quirks)).min(1.0)
                },
                since: (tile.since * 24.0).floor() / 24.0,
                dry: tile.wet <= 0.0 && tile.stage > 0 && tile.thirsty(),
                asleep: w.sleeps(i),
                seed: (i as u32 * 7) % 45,
                look,
                quirks: tile.quirks,
                sang: tile.sang,
                full: (tile.wet / w.tuning.wet).min(1.0),
            };
            let lean = if tile.stage == 0 {
                0.0
            } else {
                gust(p.t, at.x) * 0.16 + brushed(w, at) + clear::peek(w, at)
            };
            p.tag("crop", i as u32)
                .at(q.x, q.y + 3.0, lean, 1.0, 1.0, |p| {
                    crop_art::crop(p, &plant)
                });
            if plant.asleep && i % 4 == 1 {
                lamps_art::sleeps(p, q + vec2(8.0, -14.0 - 9.0 * tile.stage as f32), 1.0);
            }
        }
        Thing::Lamp(i) => {
            p.tag("lamp", i as u32)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| lamps_art::lamp(w, p, i));
        }
        Thing::Moth(i) => {
            let (_, high, flap, face) = lamps_art::moth(w.clock as f32 / 60.0, i as u32);
            let high = high - clear::bow(w, i) * 44.0;
            p.tag("moth", i as u32)
                .at(q.x, q.y - high, 0.0, 0.8, 0.8, |p| {
                    crate::lands_art::moth(p, flap, face)
                });
        }
        Thing::Young(i) => {
            let moth = &w.night.works.moths[i];
            let to = w.globe().delta(moth.at, moth.to);
            p.tag("young", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                crate::moth_art::lamplighter(p, i as u32, to)
            });
        }
        Thing::Stroller(i) => {
            let s = &w.strollers[i];
            // it climbs out of its hole with a hop
            let out = (s.age / 0.45).min(1.0);
            let up = trig::sin(out * PI) * 16.0;
            p.tag("stroller", i as u32)
                .at(q.x, q.y + 3.0 - up, 0.0, s.face, 1.0, |p| {
                    crate::lab_art::stroller(
                        p,
                        &crate::lab_art::Walk {
                            crop: s.crop,
                            quirks: s.quirks,
                            phase: s.phase,
                            moving: if out < 1.0 { 0.0 } else { 1.0 },
                            stride: vec2(s.stride.x * s.face, s.stride.y),
                        },
                    )
                });
        }
        Thing::Forge => {
            let state = if w.forge.open { 1 + w.forge.mills } else { 0 };
            p.tag("forge", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                crate::forge_art::bench(p, state)
            });
        }
        Thing::Rock(i) => {
            let s = w.map().rocks[i].1;
            p.tag("rock", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                match land_there(w, quilt_art::rock, i) {
                    Some(DRY) => crate::lands_art::mesa(p, i as u32, s),
                    Some(DARK) => crate::lands_art::crystal(p, i as u32, s),
                    Some(_) => place::rock(p, i as u32, s),
                    None => quilt_art::buttons(p, i as u32, s),
                }
            });
        }
        Thing::Tree(i) => {
            let wind = gust(p.t, w.map().tree(i).x);
            // one that stands before a row has not grown yet
            let room = clear::room_before(w, w.map().tree(i), 24.0);
            let size = if w.is_dark() {
                lamps_art::shroom_size(i as u32)
            } else {
                1.0
            };
            let k = room.map_or(1.0, |high| (high / (122.0 * size)).min(1.0));
            p.tag("tree", i as u32).at(q.x, q.y, 0.0, k, k, |p| {
                match land_there(w, quilt_art::tree, i) {
                    Some(planet) => quilt_art::tall_tree(p, planet, i as u32, size, wind),
                    None => quilt_art::pin(p, i as u32, wind),
                }
            });
        }
        Thing::Flower(i) => {
            p.tag("flower", i).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                let wind = gust(p.t, hash(i, 1) * W);
                let at = vec2(hash(i, 1) * w.globe().w, hash(i, 2) * w.globe().h);
                let land = if w.on_own() {
                    w.quilt.land(crate::patch_at(at))
                } else {
                    Some(w.planet)
                };
                match land {
                    Some(DRY) => crate::lands_art::twig(p, i, wind),
                    Some(DARK) => crate::lands_art::bellcup(p, i),
                    Some(_) => place::star_flower(p, i, wind),
                    None => quilt_art::tuft(p, i, wind),
                }
            });
        }
        Thing::Rocket => {
            let fire = w.lifting();
            let up = w.height();
            let shake = if fire && up < 60.0 {
                trig::sin(w.clock as f32 * 1.9) * 2.5
            } else {
                0.0
            };
            let state = Rocket {
                gulp: w.gulp,
                fire,
                burn: if !fire {
                    0.0
                } else {
                    ease((up - 2.0) / 70.0).max(0.16 + trig::sin(w.scene_age as f32 * 0.9) * 0.08)
                },
                ready: w.full(),
                tall: if fire {
                    crate::launch::tall(w.scene_age)
                } else {
                    1.0
                },
                aboard: {
                    // one after another looks out of the window
                    let there: Vec<_> = w.cargo.iter().filter(|&(_, n)| n > 0).collect();
                    let turn = (p.t * 0.3) as usize % there.len().max(1);
                    there.get(turn).map(|it| it.0)
                },
            };
            if fire {
                trail(p, q, w.scene_age, up);
            }
            p.tag("rocket", 0)
                .at(q.x + shake, q.y - up, 0.0, 1.0, 1.0, |p| {
                    place::rocket(p, &state)
                });
            if fire {
                p.tag("billows", 0).at(q.x, q.y + 8.0, 0.0, 1.0, 1.0, |p| {
                    place::billows(p, w.scene_age as f32 / 230.0)
                });
            }
        }
        Thing::Crate(i) => {
            let stock = w.crates[i];
            let n = stock.sum();
            let crop = stock.most();
            // it gives as a load lands in it, and springs as one is lifted out
            let give = wobble(w.thuds[i] / 0.5, 1.5) * 0.3;
            p.tag("crate", i as u32).at(
                q.x,
                q.y,
                0.0,
                1.45 * (1.0 + give * 0.6),
                1.45 * (1.0 - give),
                |p| {
                    p.shadow(0.0, 0.0, 18.0, 5.0);
                    crate_of(p, crop, n, if i == 0 { Color::hex(0xd8694f) } else { BLUE });
                },
            );
            if n > 0 {
                p.sh1(CREAM, 2.0, rr(q.x - 17.0, q.y - 21.0, 34.0, 20.0, 8.0));
                letters::centered(p.d, Face::Loud, q.x, q.y - 5.0, 16.0, INK, &n.to_string());
            }
        }
        Thing::Tractor => {
            let k = &w.tractor;
            let pose = tractor_art::Pose {
                broken: k.broken(),
                welded: k.welds > 0,
                roll: k.roll,
                run: k.run,
                nose: k.nose,
                glad: k.glad,
                down: k.down,
                metal: w.tractor_iron(crate::Iron::Wheels) > 0.0,
            };
            let sows = w.tractor_iron(crate::Iron::Hopper) > 0.0;
            p.tag("tractor", 0).at(
                q.x,
                q.y - w.hop(k.pos) * 0.5,
                0.0,
                width(k.turn),
                1.0,
                |p| {
                    if k.welds > 0 {
                        p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| {
                            tractor_art::plow(p, k.down, k.roll, k.run, sows)
                        });
                    }
                    tractor_art::tractor(p, &pose, |p| {
                        if w.farmer.driving {
                            farmer(
                                p,
                                &Farmer {
                                    view: View::Side,
                                    act: Act::Drive,
                                    overalls: w.town.wears.cloth(),
                                    still: 1.0 - k.run,
                                    ..Farmer::STILL
                                },
                            );
                        }
                    });
                },
            );
        }
        Thing::Robot(i) => {
            let r = &w.robots[i];
            let q = q + vec2(r.over, 0.0);
            let pose = robot_pose(w, r);
            // out of the rocket's door with a pop, in an arc
            let out = r.age as f32 / 26.0;
            let (big, arc) = if out < 1.0 {
                (0.35 + 0.65 * pop(out), trig::sin(out * PI) * 24.0)
            } else {
                (1.0, 0.0)
            };
            let hop = if r.flies() { 0.0 } else { w.hop(r.pos) };
            p.tag("robot", r.id).at(
                q.x,
                q.y - arc - hop,
                0.0,
                width(r.turn) * SMALL * big,
                SMALL * big,
                |p| figure(p, r, &pose),
            );
            let top = q.y - above(r);
            if let Some((crop, n)) = r.lends.and_then(crate::bean::Lend::carries) {
                // on its head, where it keeps them from rolling off as it walks
                let sway = trig::sin(r.phase * PI * 2.0) * r.run.min(1.0);
                for (dx, up) in [(-9.0, 0.0), (9.0, 0.0), (0.0, 12.0)]
                    .into_iter()
                    .take(n.min(3) as usize)
                {
                    let x = q.x + dx + sway * (1.0 + up * 0.12);
                    p.at(
                        x,
                        top - arc - hop + 15.0 - up,
                        sway * 0.06,
                        0.62,
                        0.62,
                        |p| crate::crop_art::picked(p, crop),
                    );
                }
            }
            if r.trip.is_some() {
                // on its way, with no time for a word
            } else if r.nap == Some(Nap::NoOrder) {
                bubble(p, q.x, top - 6.0, "?");
            } else if r.nap.is_some() {
                snores(p, vec2(q.x + 10.0, top + 14.0));
            } else if r.wear > 0.55 {
                // a worn robot puffs
                for k in 0..2 {
                    let u = (p.t * 0.8 + k as f32 / 2.0).fract();
                    p.fill_a(
                        Color::hex(0x8a8078),
                        (1.0 - u) * 0.8,
                        &ell(
                            q.x - r.face * (14.0 + u * 14.0),
                            top + 14.0 - u * 18.0,
                            3.0 + u * 6.0,
                            3.0 + u * 5.0,
                        ),
                    );
                }
            }
        }
        Thing::House(i) => {
            let (what, _) = w.map().houses[i];
            let stand = Stand {
                // up while somebody has mail for you
                flag: if w.mail_is_out() || !w.robots.is_empty() && calls(w, Who::Dash).is_some() {
                    1.0
                } else {
                    0.0
                },
                potted: w.town.told(crate::Ask::Friend).stage == crate::Stage::Done,
                seed: i as u32,
            };
            p.tag("house", i as u32)
                .at(q.x, q.y, 0.0, crate::HOUSE, crate::HOUSE, |p| {
                    town_art::house(p, what, &stand)
                });
            // somebody at home who has something for you is called for over their roof
            let calls = w.town.folk.iter().find_map(|v| {
                let house = crate::life::rounds::house_of(v.who);
                let here = v.place == Where::Home && (house == what || what == House::Stop);
                calls(w, v.who).filter(|_| here)
            });
            if let Some(call) = calls
                && w.scene == crate::Scene::Farm
            {
                let up = bounce(p.t) * 3.0;
                call_bubble(p, q.x, q.y - roof(what) - 34.0 + up, call);
            }
        }
        Thing::Prop(i) => {
            let (what, _) = w.map().props[i];
            if what == town_art::Prop::Bean {
                p.tag("bean", 0);
                return crate::bean_art::on_farm(w, p, q);
            }
            p.tag("prop", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                let state = match what {
                    town_art::Prop::Mailbox => w.town.life.post.waiting.len() as u32,
                    town_art::Prop::Secret => w.town.life.secret,
                    town_art::Prop::Lab => crate::lab_art::state(w),
                    town_art::Prop::Boat => {
                        let mast = w.town.told(crate::Ask::Mast).stage == crate::Stage::Done;
                        u32::from(mast) + 2 * u32::from(w.lake() > 0.6)
                    }
                    town_art::Prop::Rack => w.racked(),
                    town_art::Prop::Machine => u32::from(w.sewn.iter().any(|&s| s < 1.6)),
                    town_art::Prop::Lighthouse => (w.beam().map_or(0.0, |b| b.0) * 1000.0) as u32,
                    town_art::Prop::Clock => (w.town.life.share(w.tuning.day) * 1000.0) as u32,
                    _ => 0,
                };
                town_art::prop(p, what, i as u32, w.planet, state)
            });
            if what == town_art::Prop::Rack && w.racked() > 0 {
                let words = w.racked().to_string();
                p.sh1(CREAM, 2.0, rr(q.x - 17.0, q.y - 21.0, 34.0, 20.0, 8.0));
                letters::centered(p.d, Face::Loud, q.x, q.y - 5.0, 16.0, INK, &words);
            }
        }
        Thing::Folk(i) => {
            let v = &w.town.folk[i];
            let speaks = w.talk.as_ref().is_some_and(|t| t.who == v.who)
                || w.town.hearing.is_some_and(|h| h.now().0 == v.who)
                || w.town.hearing.is_none() && chatters(w, i);
            let near = w.globe().delta(v.pos, w.farmer.pos);
            // down the picture they come toward you
            let toward = v.heading.y > 0.78 && v.who != Who::Dash;
            let side = v.moving > 0.3 && !toward;
            // only Dash has a left and a right as it stands: the rest face you
            let face = if side || v.who == Who::Dash {
                v.turn
            } else {
                1.0
            };
            let look = if near.length() < 170.0 {
                let e = near.normalized();
                (e.x * face.signum() * 0.9, e.y * 0.6)
            } else {
                (trig::sin(p.t * 0.7 + i as f32 * 2.0) * 0.6, 0.0)
            };
            let act = if v.is_still() { v.act } else { Doing::Own };
            let pose = Folk {
                who: v.who,
                side,
                phase: v.phase,
                moving: v.moving,
                stride: vec2(v.heading.x.abs(), v.heading.y) * crate::STRIDE,
                mood: v.mood,
                spent: (v.spent * 24.0).floor() / 24.0,
                talks: speaks,
                party: w.wears_a_hat(v.who),
                act,
                seat: if v.is_still() { v.seat } else { 0.0 },
                look,
            };
            let hop = if pose.seat > 0.0 { 0.0 } else { w.hop(v.pos) };
            p.tag("folk", v.who as u32)
                .at(q.x, q.y - hop, 0.0, width(face), 1.0, |p| folk(p, &pose));
            if act == Doing::Nap {
                snores(p, q + vec2(10.0, 12.0 - v.who.tall()));
            } else if act == Doing::Splash {
                for k in 0..3 {
                    let u = (p.t * 1.7 + k as f32 / 3.0).fract();
                    let x = (k as f32 - 1.0) * (18.0 + u * 14.0);
                    let y = -6.0 - trig::sin(u * PI) * 16.0;
                    p.sh1(WATER, 1.3, ell(q.x + x, q.y + y, 3.0, 3.8 * (1.2 - u)));
                }
            }
            if let Some(call) = calls(w, v.who)
                && w.scene != crate::Scene::Talk
                && w.town.hearing.is_none()
                && !w.lifting()
            {
                let hop = trig::sin(p.t * 5.0 + i as f32).abs() * 5.0;
                call_bubble(
                    p,
                    q.x + 8.0 * face.signum(),
                    q.y - v.who.tall() - 8.0 - hop,
                    call,
                );
            }
        }
        Thing::Decor(i) => {
            let it = &w.decor.placed[i];
            p.sun = by_itself(it.piece, p.sun);
            p.tag("decor", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                decor_art::piece(p, it, &about(w, i))
            });
        }
        Thing::Lost(i) => {
            let hop = (p.t * 0.6 + i as f32 * 0.37).fract();
            let up = if hop < 0.3 {
                trig::sin(hop / 0.3 * PI) * 12.0
            } else {
                0.0
            };
            p.tag("lost", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.shadow(0.0, 0.0, 9.0, 3.0);
                if w.planet == 0 {
                    let color = [RED, BLUE, LEAF, PLUM, GOLD][i % 5];
                    let ball = p.sh1(color, 2.0, ell(0.0, -9.0 - up, 9.0, 9.0));
                    p.shade(
                        GLOVE,
                        &ball,
                        &ell_r(0.0, -9.0 - up, 3.0, 11.0, 0.6 + up * 0.1),
                    );
                    p.fill(GLOVE, &ell(-3.6, -13.0 - up, 2.2, 1.6));
                } else if w.is_dark() {
                    lamps_art::lost_bulb(p, up, i as u32);
                } else {
                    crate::folk_art::letter(p, 0.0, -10.0 - up, trig::sin(p.t * 3.0) * 0.12, 1.0);
                }
                glint(p, 9.0, -20.0 - up, i as f32);
            });
        }
        Thing::Find(i) => {
            let (what, _) = w.lying()[i];
            p.tag("find", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.shadow(0.0, 0.0, 11.0, 3.4);
                let k = 1.0 + trig::sin(p.t * 2.4 + i as f32) * 0.04;
                p.at(0.0, 0.0, 0.0, 1.15 * (2.0 - k), 1.15 * k, |p| {
                    life_art::find(p, what)
                });
                glint(p, 11.0, -24.0, i as f32);
            });
        }
        Thing::Table => {
            p.tag("table", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                if let Some(who) = w.birthday() {
                    life_art::cake(p, who);
                } else {
                    life_art::supper(p);
                }
            });
        }
        Thing::Seat => {
            p.tag("seat", 0).at(q.x, q.y, 0.0, 1.0, 1.0, life_art::seat);
        }
        Thing::Farmer => {
            // what they sit on among everybody else is brought along
            if let Some(r) = w.rest.filter(|r| r.high == crate::CUSHION) {
                let e = w.globe().delta(w.farmer.pos, r.at);
                let at = if r.down > SEATED { q } else { q + e };
                p.tag("cushion", 0)
                    .at(at.x, at.y, 0.0, 1.0, 1.0, life_art::cushion);
            }
            let pose = farmer_pose(w);
            let flip = if w.farmer.facing == Facing::Left {
                -1.0
            } else {
                1.0
            };
            let mut feet = q - vec2(0.0, w.hop(w.farmer.pos));
            if let Some(r) = &w.rest {
                // `things` puts them at the seat once they are nearly down: from there on, the
                // way back is to where they stood
                let on = r.down > SEATED;
                let e = w.globe().delta(w.farmer.pos, r.at);
                let (stood, seat) = if on { (feet - e, q) } else { (feet, q + e) };
                let seat = seat - vec2(0.0, r.high - crate::farmer_art::SEAT);
                // a little spring onto it
                let up = trig::sin(r.down * PI) * 9.0;
                feet = stood + (seat - stood) * ease(r.down) - vec2(0.0, up);
            }
            p.tag("farmer", 0)
                .at(feet.x, feet.y, 0.0, flip, 1.0, |p| farmer(p, &pose));
        }
    }
}

/// A small thing that lies about glints now and then.
fn glint(p: &mut Pen, x: f32, y: f32, late: f32) {
    let g = (p.t * 0.9 + late * 0.3).fract();
    if g < 0.35 {
        let r = trig::sin(g / 0.35 * PI) * 8.0;
        for (dx, dy) in [(r, 0.0), (0.0, r)] {
            p.path(&[vec2(x - dx, y - dy), vec2(x + dx, y + dy)], 2.6, GLOVE);
        }
    }
}

/// Whether somebody is in the middle of a word with a friend beside them. From far off nobody
/// hears what it is.
fn chatters(w: &World, i: usize) -> bool {
    let v = &w.town.folk[i];
    let with = |a: &crate::Villager, b: Who| a.is_still() && a.spot == Spot::By(b);
    let Some(other) = w
        .about()
        .find(|o| o.is_still() && (with(v, o.who) || with(o, v.who)))
    else {
        return false;
    };
    let near = w.globe().distance(v.pos, other.pos) < 120.0;
    // turn about, a while each
    let turn = (w.clock / 100) % 4;
    v.is_still() && near && turn == if v.who < other.who { 0 } else { 2 }
}

/// Three letters on their way up from whoever sleeps.
pub(crate) fn snores(p: &mut Pen, at: Vec2) {
    for k in 0..3 {
        let u = (p.t * 0.4 + k as f32 / 3.0).fract();
        let a = ((1.0 - u) * 3.0).min(1.0);
        letters::text(
            p.d,
            Face::Loud,
            at.x + u * 16.0,
            at.y - u * 26.0,
            9.0 + u * 8.0,
            INK.with_alpha((a * 200.0) as u8),
            "z",
        );
    }
}

/// What two of them say to each other, over whoever says it.
fn overheard(look: &Look, p: &mut Pen) {
    let w = look.w;
    let Some(now) = w.town.hearing else { return };
    let (who, words) = now.now();
    let Some(v) = w.town.find(who) else { return };
    if v.place != Where::Out || w.scene != crate::Scene::Farm {
        return;
    }
    let lines = crate::talk::wrapped(words, 20.0, 330.0);
    let wide = lines
        .iter()
        .map(|l| letters::width(Face::Plain, l, 20.0))
        .fold(0.0, f32::max)
        + 28.0;
    let high = 14.0 + lines.len() as f32 * 23.0;
    let grow = pop((now.age * 7.0).min(1.0));
    let sat = if v.act == Doing::Sit { 12.0 } else { 0.0 };
    p.tag("heard", who as u32);
    look.each(v.pos, 220.0, |q| {
        // whole on the picture, wherever the speaker is
        let x = q.x.clamp(wide / 2.0 + 300.0, VIEW.x - wide / 2.0 - 12.0);
        let y = (q.y - who.tall() - 14.0 + sat).max(high + 12.0);
        if (x - q.x).abs() > 260.0 {
            return;
        }
        let tail = q.x.clamp(x - wide / 2.0 + 16.0, x + wide / 2.0 - 16.0);
        p.at(tail, y, 0.0, grow, grow, |p| {
            let x = x - tail;
            p.sh1(CREAM, 2.4, rr(x - wide / 2.0, -high, wide, high, 13.0));
            p.sh1(CREAM, 2.4, poly(&[(-6.0, -1.0), (6.0, -1.0), (0.0, 9.0)]));
            p.fill(CREAM, &rr(-9.0, -8.0, 18.0, 8.0, 0.0));
        });
        if now.age * 7.0 < 0.8 {
            return;
        }
        for (i, line) in lines.iter().enumerate() {
            let y = y - high + 25.0 + i as f32 * 23.0;
            letters::centered(p.d, Face::Plain, x, y, 20.0, INK, line);
        }
    });
}

/// The star that comes down on its night, and its trail.
fn falling(look: &Look, p: &mut Pen) {
    let Some((at, age)) = look.w.town.fell else {
        return;
    };
    let u = age / 0.9;
    if u > 1.0 {
        return;
    }
    p.tag("star", 0);
    look.each(at, 700.0, |q| {
        let way = vec2(-420.0, -560.0);
        let tip = q + way * (1.0 - u) + vec2(0.0, -14.0);
        let tail = tip + way.normalized() * 130.0;
        p.path(&[tail, tip], 7.0, GOLD);
        p.path(&[tail + (tip - tail) * 0.5, tip], 10.0, FLAME_L);
        let star: Vec<Vec2> = (0..10)
            .map(|i| {
                let r = if i % 2 == 0 { 17.0 } else { 8.0 };
                tip + Vec2::from_angle(i as f32 * PI / 5.0 + u * 5.0) * r
            })
            .collect();
        p.sh1(GOLD_L, 2.4, star);
    });
}

/// The smoke a rocket leaves, from the ground up to its flame.
pub(crate) fn trail(p: &mut Pen, q: Vec2, age: u32, up: f32) {
    p.tag("trail", 0);
    for pass in 0..2 {
        for i in 0..14 {
            // each puff is left where the flame was, then spreads
            let at = i as f32 * 34.0;
            if up < at + 70.0 {
                break;
            }
            let old = ((up - at - 70.0) / 420.0).min(1.0);
            let r = (24.0 + old * 20.0) * (1.0 - ease(old * 1.5 - 0.5) * 0.9);
            let x = q.x + trig::sin(i as f32 * 2.1 + age as f32 * 0.02) * (5.0 + old * 14.0);
            if pass == 0 {
                p.fill(INK, &ell(x, q.y - at, r + 2.4, r * 0.9 + 2.4));
            } else {
                p.fill(CREAM, &ell(x, q.y - at, r, r * 0.9));
            }
        }
    }
}

/// Why somebody in town calls the farmer over.
#[derive(Clone, Copy, PartialEq)]
pub enum Call {
    /// They have something to ask.
    New,
    /// What they asked is done, or there is mail for them.
    Bring,
}

pub fn calls(w: &World, who: Who) -> Option<Call> {
    if w.letter_for(who) {
        return Some(Call::Bring);
    }
    if let Some(ask) = w.open_ask(who) {
        let enough = match ask.card().need {
            Need::Crops(want) => (0..2)
                .all(|i| w.farmer.basket.of(w.planet)[i] + w.town.told(ask).given[i] >= want[i]),
            Need::Quirky(n) => w.farmer.odds.all() + w.town.told(ask).got >= n,
            _ => w.ready(ask),
        } || w.has_instead(ask);
        return enough.then_some(Call::Bring);
    }
    w.next_ask(who).map(|_| Call::New)
}

pub(crate) fn call_bubble(p: &mut Pen, x: f32, y: f32, call: Call) {
    let color = if call == Call::New { CREAM } else { GOLD_L };
    p.sh1(color, 2.4, ell(x, y - 17.0, 17.0, 16.0));
    p.sh1(
        color,
        2.4,
        poly(&[(x - 6.0, y - 4.0), (x + 6.0, y - 4.0), (x, y + 7.0)]),
    );
    p.fill(color, &ell(x, y - 13.0, 12.0, 10.4));
    if call == Call::New {
        p.sh1(
            RED,
            1.6,
            blob(
                &[
                    (x - 4.0, y - 29.0),
                    (x + 4.0, y - 29.0),
                    (x + 2.2, y - 15.0),
                    (x - 2.2, y - 15.0),
                ],
                0.1,
            ),
        );
        p.sh1(RED, 1.6, ell(x, y - 9.0, 2.8, 2.8));
    } else {
        crate::talk::tick(p, x, y - 16.0);
    }
}

pub fn bubble(p: &mut Pen, x: f32, y: f32, words: &str) {
    let w = letters::width(Face::Plain, words, 20.0) + 24.0;
    p.sh1(CREAM, 2.4, rr(x - w / 2.0, y - 32.0, w, 32.0, 12.0));
    p.sh1(
        CREAM,
        2.4,
        poly(&[(x - 6.0, y - 1.0), (x + 6.0, y - 1.0), (x, y + 9.0)]),
    );
    p.fill(CREAM, &rr(x - 8.0, y - 8.0, 16.0, 8.0, 0.0));
    letters::centered(p.d, Face::Plain, x, y - 9.0, 20.0, INK, words);
}

/// What gives light at night: where on the ground, and how far.
fn lamps(w: &World) -> Vec<(Vec2, f32)> {
    let props = w.map().props.iter();
    let mut out: Vec<(Vec2, f32)> = props
        .filter(|(what, _)| *what == town_art::Prop::Lamp)
        .map(|&(_, at)| (at + vec2(30.0, 4.0), 116.0))
        .collect();
    // the farmer's own, as far as they are in sight
    let wrap = w.globe();
    out.extend(
        (w.decor.placed.iter())
            .filter_map(|it| it.light(wrap))
            .filter(|&(at, r)| {
                let e = wrap.delta(w.cam, at);
                e.x.abs() < VIEW.x * 0.5 + r && e.y.abs() < VIEW.y * 0.5 + r + 60.0
            }),
    );
    // crops that glow
    let shines = |t: &crate::Tile| t.quirks.has(crate::Quirk::Glowing) && t.stage + 1 >= RIPE;
    out.extend(
        (0..w.tiles.len())
            .filter(|&i| shines(&w.tiles[i]))
            .map(|i| (w.tile_at(i), 62.0))
            .filter(|&(at, r)| {
                let e = wrap.delta(w.cam, at);
                e.x.abs() < VIEW.x * 0.5 + r && e.y.abs() < VIEW.y * 0.5 + r
            }),
    );
    if w.taste() == Some(crate::Quirk::Glowing) && w.inside.is_none() {
        out.push((w.farmer.pos, 130.0));
    }
    if w.gathering().is_some() {
        out.push((w.evening_middle() + vec2(0.0, 10.0), 225.0));
    }
    out
}

/// Some of the farmer's pieces are clear by night with no lamp near.
fn by_itself(piece: crate::Piece, sun: Color) -> Color {
    use crate::Piece::*;
    match piece {
        GlowPath | GlowCaps | StarPath | StarBowl | MoonSeat | GeodeSeat | Orrery => {
            mix(sun, Color::WHITE, 0.6)
        }
        _ => sun,
    }
}

/// The light that falls on what stands at `q` of the picture: warmer the nearer a lamp is.
fn near_a_lamp(look: &Look, sun: Color, lamps: &[(Vec2, f32)], q: Vec2) -> Color {
    const WARM: Color = Color::hex(0xfff0d4);
    let at = look.cam + q - VIEW * 0.5;
    let k = lamps.iter().fold(0.0f32, |k, &(lamp, r)| {
        let e = look.w.globe().delta(lamp, at);
        let far = vec2(e.x, e.y / 0.5).length() / r;
        k.max((1.15 - far) * 1.6)
    });
    if k <= 0.0 {
        sun
    } else {
        mix(sun, WARM, k.min(1.0) * 0.85)
    }
}

/// Lanterns between the two poles on the square, on an evening there.
fn lanterns(look: &Look, p: &mut Pen) {
    let w = look.w;
    if !matches!(w.gathering(), Some(day) if day.is_on_the_square()) {
        return;
    }
    let poles = w.map().props.iter().filter(|p| p.0 == town_art::Prop::Pole);
    let poles: Vec<Vec2> = poles.map(|p| p.1).collect();
    let &[a, b] = poles.as_slice() else { return };
    let up = vec2(0.0, 6.0 - town_art::POLE);
    look.each(a, 400.0, |q| {
        p.tag("lanterns", 0);
        town_art::lanterns(p, q + up, q + (b - a) + up, 8);
    });
}

/// How high a house is, as it stands in town.
fn roof(house: House) -> f32 {
    match house {
        House::Pies => 170.0,
        House::Tools => 176.0,
        House::Post => 172.0,
        House::Boiler => 130.0,
        House::Melon => 176.0,
        House::Stop => 118.0,
        House::Home => 172.0,
    }
}

/// The street's flags, up from roof to roof once everyone has had pie.
fn flags(look: &Look, p: &mut Pen) {
    if !look.w.street_is_glad() {
        return;
    }
    for (i, pair) in look.w.map().houses.windows(2).enumerate() {
        let [(one, a), (two, b)] = pair else { continue };
        let e = *b - *a;
        // along the street, and not to a house on its own
        if e.length() > 11.0 * T || [*one, *two].contains(&House::Home) {
            continue;
        }
        look.each(*a, 540.0, |q| {
            p.tag("flags", i as u32);
            town_art::bunting(
                p,
                q + vec2(20.0, -roof(*one)),
                q + e + vec2(-20.0, -roof(*two)),
                9,
            );
        });
    }
}

/// Strings of flags from pole to pole, wherever two stand near and no third between them.
fn strings(look: &Look, p: &mut Pen) {
    let w = look.w;
    let wrap = w.globe();
    let poles: Vec<Vec2> = w
        .pieces()
        .filter(|(it, _)| it.piece == crate::Piece::FlagPole)
        .map(|(_, at)| at)
        .collect();
    for (i, &a) in poles.iter().enumerate() {
        for &b in &poles[i + 1..] {
            let far = wrap.distance(a, b);
            let between = poles
                .iter()
                .any(|&c| wrap.distance(a, c).max(wrap.distance(b, c)) < far - 1.0);
            if !(40.0..STRING).contains(&far) || between {
                continue;
            }
            let e = wrap.delta(a, b);
            // one that runs away from you would hang down over its own poles
            if e.x.abs() < 60.0 {
                continue;
            }
            look.each(a, STRING + 60.0, |q| {
                let top = q - vec2(0.0, 86.0);
                p.tag("flags", i as u32);
                town_art::bunting(p, top, top + e, (far / 30.0) as usize);
            });
        }
    }
}

fn motes(look: &Look, p: &mut Pen) {
    let w = look.w;
    let wrap = w.globe();
    p.tag("mote", 0);
    for fx in &w.fx {
        if fx.age < 0.0 {
            continue;
        }
        let u = (fx.age / fx.life()).clamp(0.0, 1.0);
        match fx.mote {
            Mote::Crop {
                crop,
                late,
                rooted,
                quirks,
                ..
            } if fx.age < late => {
                if rooted {
                    // holding on: it stretches and shivers under the hand
                    let k = fx.age / late;
                    let shiver = trig::sin(fx.age * 95.0) * 0.05 * k;
                    look.each(fx.at, 50.0, |q| {
                        p.at(
                            q.x,
                            q.y + 3.0,
                            shiver,
                            1.0 - k * 0.16,
                            1.0 + k * 0.26,
                            |p| {
                                crop_art::crop(
                                    p,
                                    &Plant {
                                        look: (0.0, -0.9),
                                        quirks,
                                        ..Plant::ripe(crop, 0)
                                    },
                                )
                            },
                        )
                    });
                }
            }
            Mote::Crop {
                crop,
                to,
                late,
                quirks,
                ..
            } => {
                let u = (fx.age - late) / (fx.life() - late);
                let end = match to {
                    Fly::Farmer => w.farmer.pos + vec2(0.0, -112.0),
                    Fly::Rocket => HOPPER + vec2(0.0, -122.0),
                    Fly::Pup(i) => w.ring(i as usize) + vec2(0.0, -30.0),
                    Fly::Bean => w.bean_at().unwrap_or(HOPPER) + vec2(0.0, -22.0),
                    Fly::Crate(c) => w.map().crates[c as usize] + vec2(0.0, -26.0),
                    Fly::Folk(who) => {
                        w.town.find(who).map_or(w.farmer.pos, |v| v.pos) + vec2(0.0, -44.0)
                    }
                };
                let at = fx.at + wrap.delta(fx.at, end) * u + vec2(0.0, -trig::sin(u * PI) * 46.0);
                // long as it leaves and as it lands, round at the top
                let long = 1.0 + (trig::cos(u * TAU) * 0.5 + 0.5) * 0.34;
                look.each(wrap.norm(at), 40.0, |q| {
                    p.at(q.x, q.y, 0.0, 0.75 / long, 0.75 * long, |p| {
                        p.at(0.0, -9.0, u * TAU, 1.0, 1.0, |p| {
                            p.at(0.0, 9.0, 0.0, 1.0, 1.0, |p| {
                                crate::lab_art::picked(p, crop, quirks)
                            })
                        })
                    })
                });
            }
            _ => look.each(fx.at, 130.0, |q| speck(p, q, fx.mote, u, land(w).dust)),
        }
    }
}

/// One of the small things that fly, from where it began at `q` on the screen, `u` of its life
/// gone. A crop on its way somewhere is not one of them.
pub(crate) fn speck(p: &mut Pen, q: Vec2, mote: Mote, u: f32, dust: Color) {
    match mote {
        Mote::Crop { .. } => {}
        Mote::Drop { dx } => {
            let q = q + vec2(dx * u, -34.0 * u + 60.0 * u * u);
            // drawn out along its way
            let lean = -dx * 0.016 * (1.0 - u);
            p.sh1(
                WATER,
                1.3,
                ell_r(q.x, q.y, 2.7 * (1.2 - u), 4.6 * (1.2 - u), lean),
            );
        }
        Mote::Dust { dx, size } => {
            let q = q + vec2(dx * u * 2.0, -24.0 * u * size.max(0.5));
            let r = (6.0 + ease(u * 1.6) * 12.0) * size * (1.0 - ease(u * 2.0 - 1.0));
            p.fill(dust, &ell(q.x, q.y, r, r * 0.82));
        }
        Mote::Clod { dx, up } => {
            let q = q + vec2(dx * u * 1.6, -up * 4.0 * u * (1.0 - u) + 4.0);
            let r = 3.6 * (1.15 - u * 0.6);
            p.sh1(SOIL, 1.2, ell_r(q.x, q.y, r, r * 0.76, u * 7.0));
        }
        Mote::Steam { dx } => {
            let q = q + vec2(
                dx * ease(u * 1.5) + trig::sin(u * 6.0 + dx) * 3.0,
                -46.0 * u,
            );
            let r = (4.0 + ease(u * 2.0) * 8.0) * (1.0 - ease(u * 2.0 - 1.0));
            p.sh1(CREAM, 1.6, ell(q.x, q.y, r, r * 0.9));
        }
        Mote::Star { dx, dy } => {
            let go = 1.0 - (1.0 - u) * (1.0 - u);
            let q = q + vec2(dx, dy) * go;
            let r = 8.0 * (1.0 - ease(u * 1.6 - 0.6));
            let star: Vec<Vec2> = (0..8)
                .map(|i| {
                    q + Vec2::from_angle(i as f32 * PI / 4.0 + u)
                        * if i % 2 == 0 { r } else { r * 0.38 }
                })
                .collect();
            p.sh1(GOLD_L, 1.6, star);
        }
        Mote::Plus { n } => {
            let q = q + vec2(26.0, -80.0 - 46.0 * u);
            letters::inked(p.d, Face::Loud, q.x, q.y, 26.0, GOLD, 3.0, &format!("+{n}"));
        }
        Mote::Cogs { n } => {
            // it spins up out of the hopper, beside the count of the crops
            let q = q + vec2(-34.0, -74.0 - 58.0 * ease(u));
            let k = 1.25 * pop((u * 5.0).min(1.0));
            crate::folk_art::cog(p, q.x, q.y, u * 5.0, k);
            if n > 1 {
                let words = format!("+{n}");
                letters::inked(
                    p.d,
                    Face::Loud,
                    q.x - 32.0,
                    q.y + 8.0,
                    22.0,
                    GOLD_L,
                    3.0,
                    &words,
                );
            }
        }
    }
}

/// The glove that points at what the lesson asks for.
fn pointing(look: &Look, p: &mut Pen) {
    let w = look.w;
    let (Some(now), Some(Marker::Over(at))) = (
        w.lessons.now(crate::LESSONS),
        w.lessons.marker(crate::LESSONS, w),
    ) else {
        return;
    };
    if now.age < 20 {
        return;
    }
    let e = w.globe().delta(look.cam, at) + VIEW * 0.5;
    let (lo, hi) = (vec2(60.0, 150.0), VIEW - vec2(60.0, 120.0));
    let q = vec2(e.x.clamp(lo.x, hi.x), e.y.clamp(lo.y, hi.y));
    let off = e - q;
    let beat = trig::sin(w.clock as f32 * 0.14) * 5.0;
    let angle = if off.length() < 1.0 {
        PI / 2.0
    } else {
        off.angle()
    };
    let back = Vec2::from_angle(angle) * -(30.0 + beat);
    p.tag("point", 0)
        .at(q.x + back.x, q.y + back.y, angle, 1.35, 1.35, |p| {
            p.sh(
                GLOVE,
                2.0,
                &[
                    ell(0.0, 0.0, 9.0, 8.0),
                    rr(4.0, -7.0, 21.0, 7.0, 3.5),
                    ell(5.0, 4.0, 5.0, 4.4),
                    ell_r(-1.0, -8.0, 3.4, 5.0, 0.5),
                ],
            );
            p.sh1(RED, 1.8, ell(-9.0, 0.0, 3.4, 7.4));
        });
}

/// What is behind the words: the room the farmer is in, or the farm.
pub fn backdrop(w: &World, d: &mut DrawList) {
    if w.inside.is_some() {
        crate::room_art::draw(w, d);
    } else {
        farm(w, d);
        if w.iris < IRIS {
            let e = w.globe().delta(w.cam, w.farmer.pos) + VIEW * 0.5;
            let mut p = Pen::new(d, 0.0);
            opening(&mut p, e + vec2(0.0, -50.0), w.iris);
        }
    }
}

/// Steps the picture takes to open once the farmer is through a door.
const IRIS: u32 = 24;

/// The picture opening about a place, as cartoons did.
pub(crate) fn opening(p: &mut Pen, at: Vec2, age: u32) {
    if age < IRIS {
        let u = age as f32 / IRIS as f32;
        p.tag("iris", 0);
        crate::cave::iris(p, at, 20.0 + u * u * 1100.0);
    }
}

pub fn farm(w: &World, d: &mut DrawList) {
    lit(w, d, 0.0);
}

/// The farm as it lies dim behind a page: each color darker, which costs far less to draw than
/// a see-through sheet over all of it.
pub fn dim_farm(w: &World, d: &mut DrawList) {
    lit(w, d, 0.45);
}

fn lit(w: &World, d: &mut DrawList, gloom: f32) {
    let t = (w.clock / 5) as f32 / 12.0;
    let climb = w.height();
    // the camera leaves with the rocket
    let cam = if w.lifting() {
        let e = w.globe().delta(w.cam, HOME + vec2(0.0, -90.0));
        let k = (w.scene_age as f32 / 60.0).min(1.0);
        w.globe().norm(w.cam + e * k + vec2(0.0, -climb * 0.45))
    } else {
        // whole pixels, so the ground does not swim
        vec2(w.cam.x.round(), w.cam.y.round())
    };
    let look = Look { w, cam };
    let mut p = Pen::new(d, t);
    p.gloom = (INK, gloom);
    // evening and night turn every color a little: nothing more is drawn for it
    if !w.lifting() && !w.is_dark() {
        p.sun = daylight(w.town.life.share(w.tuning.day), w.tuning.night);
    }
    let lights = lamps_art::lights(w, look.cam, t);
    ground(&look, &mut p, &lights);
    crate::fields_art::yard(w, &mut p, look.cam, VIEW);
    soil(&look, &mut p, &lights);
    laid(&look, &mut p);
    crate::water_art::on_ground(w, &mut p, look.cam);
    let page = p.gloom;
    if w.is_dark() {
        let light = lamps_art::level(w.globe(), &lights, w.map().pad);
        p.gloom = lamps_art::gloom(page, light, 0.4);
    }
    look.each(w.map().pad, 90.0, |q| {
        p.tag("rings", 0).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
            crate::pup_art::rings(p, w.pups.len())
        });
    });
    p.gloom = page;
    if !w.lifting() {
        mark(&look, &mut p);
        crate::fields_art::bite(w, &mut p, look.cam, VIEW);
        lamps_art::spot(w, &mut p, look.cam);
    }
    let sun = p.sun;
    let lamps = lamps(w);
    lamps_art::shaft(w, &mut p, look.cam, true);
    for (_, q, thing) in things(&look) {
        if sun != Color::WHITE {
            p.sun = near_a_lamp(&look, sun, &lamps, q);
        }
        if w.is_dark() {
            let at = look.cam + q - VIEW * 0.5;
            let light = lamps_art::level(w.globe(), &lights, at);
            p.gloom = lamps_art::gloom(page, light, thing.darkens(w));
        }
        draw_thing(&look, &mut p, q, &thing);
    }
    p.sun = sun;
    p.gloom = page;
    lamps_art::shaft(w, &mut p, look.cam, false);
    lamps_art::fireflies(w, &mut p, look.cam);
    flags(&look, &mut p);
    lanterns(&look, &mut p);
    strings(&look, &mut p);
    motes(&look, &mut p);
    falling(&look, &mut p);
    // words are as clear by night as by day
    p.sun = Color::WHITE;
    overheard(&look, &mut p);
    if w.scene == crate::Scene::Farm && w.landing == 0 {
        // a robot that naps says why, when you are near
        let mut asked = false;
        for r in &w.robots {
            let Some(nap) = r.nap.filter(|_| r.trip.is_none()) else {
                continue;
            };
            let near = w.globe().distance(r.pos, w.farmer.pos) < 130.0;
            // of those near enough, one asks for all of them
            if near && !(nap == crate::Nap::NoOrder && std::mem::replace(&mut asked, true)) {
                let up = above(r) + 7.0;
                p.tag("says", r.id);
                look.each(r.pos, 60.0, |q| bubble(&mut p, q.x, q.y - up, nap.says()));
            }
        }
        // and so does one of the pups
        let does = (0..w.pups.len())
            .filter(|&i| w.globe().distance(w.ring(i), w.farmer.pos) < 130.0)
            .filter(|&i| w.pups[i].down_on() == Some(w.planet))
            .find_map(|i| Some((i, crate::pup_art::says(w.pup_does(i))?)));
        if let Some((i, words)) = does {
            p.tag("pup", 10 + i as u32);
            look.each(w.ring(i), 60.0, |q| bubble(&mut p, q.x, q.y - 88.0, words));
        }
        pointing(&look, &mut p);
    }
}

pub fn title(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.d.clear(NIGHT);
    p.tag("stars", 0);
    for i in 0..110 {
        let size = 1.2 + hash(i, 5) * 2.0 + trig::sin(t * 2.0 + i as f32) * 0.5;
        p.fill(
            if i % 7 == 0 { GOLD } else { CREAM },
            &ell(hash(i, 1) * 1280.0, hash(i, 2) * 720.0, size, size),
        );
    }
    crate::hud::planet_at(w, &mut p, vec2(640.0, 1010.0), 560.0, true);
    // who lives there, on the curve
    let mut on = |x: f32, k: f32, f: &mut dyn FnMut(&mut Pen)| {
        let e = (x - 640.0) / 560.0;
        let y = 1010.0 - 560.0 * (1.0 - e * e).max(0.0).sqrt() + 26.0;
        p.at(x, y, e * 0.8, k, k, |p| f(p));
    };
    on(900.0, 1.0, &mut |p| place::rocket(p, &Rocket::STILL));
    on(300.0, 1.1, &mut |p| place::curl_tree(p, 0, 0.0));
    on(1040.0, 1.0, &mut |p| place::curl_tree(p, 1, 0.0));
    on(470.0, 1.3, &mut |p| {
        crop_art::crop(p, &Plant::ripe(Crop::Melon, 3))
    });
    on(420.0, 1.3, &mut |p| {
        crop_art::crop(p, &Plant::ripe(Crop::Berry, 9))
    });
    for (i, (kind, x)) in [
        (Kind::Waterer, 540.0),
        (Kind::Picker, 365.0),
        (Kind::Planter, 745.0),
        (Kind::Hauler, 1130.0),
    ]
    .into_iter()
    .enumerate()
    {
        let walk = if i < 2 { 1.0 } else { 0.0 };
        let pose = Pose {
            phase: t * if i == 0 { 9.0 } else { 6.0 },
            moving: walk,
            seed: i as u32,
            ..Pose::STILL
        };
        on(x, 1.25, &mut |p| robot_art::robot(p, kind, &pose));
    }
    on(640.0, 1.5, &mut |p| {
        farmer(
            p,
            &Farmer {
                act: Act::Wave,
                ..Farmer::STILL
            },
        );
    });
    letters::inked(
        d,
        Face::Loud,
        640.0,
        190.0,
        128.0,
        GOLD,
        10.0,
        "Space Farmer",
    );
    letters::inked(
        d,
        Face::Plain,
        640.0,
        262.0,
        32.0,
        CREAM,
        4.0,
        "Press {a} to start",
    );
}
