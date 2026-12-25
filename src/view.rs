//! The farm as it looks: the ground, the soil, and everything that stands on it, back to front.

use crate::crop_art::{self, Crop};
use crate::farm::{Chore, Facing};
use crate::farmer_art::{Act, farmer};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art as place;
use crate::planet::*;
use crate::robot_art::{self, Kind, Pose, crate_of};
use crate::robots::Nap;
use crate::{Fly, Mote, RIPE, World, tractor_art};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

pub const VIEW: Vec2 = vec2(1280.0, 720.0);
/// The robots are small.
const SMALL: f32 = 0.86;

/// A number from 0 to 1 that is always the same for the same two.
fn hash(i: u32, k: u32) -> f32 {
    let mut a = i.wrapping_mul(0x9e37_79b1) ^ k.wrapping_mul(0x85eb_ca77).wrapping_add(0x6d2b_79f5);
    a = (a ^ (a >> 15)).wrapping_mul(0x2c1b_3c6d);
    a = (a ^ (a >> 12)).wrapping_mul(0x297a_2d39);
    ((a ^ (a >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

struct Look<'w> {
    w: &'w World,
    cam: Vec2,
}

impl Look<'_> {
    fn each(&self, at: Vec2, margin: f32, mut f: impl FnMut(Vec2)) {
        for q in self.w.tuning.wrap.copies(at, self.cam, VIEW, margin) {
            f(q);
        }
    }
}

fn lump(i: u32, size: f32) -> Out {
    let points: Vec<(f32, f32)> = (0..8)
        .map(|k| {
            let (s, c) = trig::sin_cos(k as f32 * TAU / 8.0);
            let q = size * (0.7 + hash(i, 40 + k) * 0.55);
            (c * q * 1.35, s * q * 0.8)
        })
        .collect();
    blob(&points, 0.18)
}

fn in_field(at: Vec2, margin: f32) -> bool {
    FIELDS.iter().any(|f| {
        at.x > f.x - 24.0 - margin
            && at.x < f.x + (COLS as f32 - 0.5) * T + margin
            && at.y > f.y - 24.0 - margin
            && at.y < f.y + ROW_PITCH * 2.0 + 24.0 + margin
    }) || (at.y - RING_Y).abs() < 24.0 + margin
}

fn ground(look: &Look, p: &mut Pen) {
    p.d.clear(GROUND);
    p.tag("ground", 0);
    for i in 0..30 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        let size = 50.0 + hash(i, 3) * 90.0;
        // mixed with the ground already: a see-through patch this large costs more to draw
        let color = [
            Color::hex(0xdec48e),
            Color::hex(0xecd9ac),
            Color::hex(0xcfc591),
        ][(i % 3) as usize];
        look.each(at, size * 1.8, |q| {
            let out = lump(i, size);
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| p.fill(color, &out));
        });
    }
    for i in 100..117 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        let s = 14.0 + hash(i, 3) * 30.0;
        if in_field(at, s * 1.4) {
            continue;
        }
        look.each(at, s * 1.5, |q| {
            p.at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                p.fill(Color::hex(0xc9ab74), &ell(0.0, 0.0, s * 1.3, s * 0.72));
                p.fill(PATH, &ell(1.5, s * 0.12, s * 1.12, s * 0.55));
                p.line(
                    &[(-s * 1.1, s * 0.42), (0.0, s * 0.74), (s * 1.1, s * 0.42)],
                    3.0,
                    Color::hex(0xf3e4bd),
                );
            });
        });
    }
    for i in 200..350 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        if in_field(at, 10.0) {
            continue;
        }
        let k = hash(i, 3);
        look.each(at, 12.0, |q| {
            if k < 0.6 {
                for x in [-4.0f32, 0.0, 4.0] {
                    p.path(
                        &[q + vec2(x * 0.5, 0.0), q + vec2(x, -7.0 + x.abs() * 0.4)],
                        2.0,
                        Color::hex(0xa9a468),
                    );
                }
            } else {
                p.fill(
                    Color::hex(0xbda06c),
                    &ell(q.x, q.y, 3.0 + k * 3.0, 2.0 + k * 1.4),
                );
            }
        });
    }
    // the ways worn between the door, the fields and the tractor
    let (h, c) = (HOME + vec2(0.0, 14.0), CRATES[0]);
    let ways: [&[Vec2]; 3] = [
        &[
            h,
            h + vec2(-60.0, 36.0),
            c + vec2(-10.0, 34.0),
            vec2(12.4 * T, 10.6 * T),
        ],
        &[
            h,
            h + vec2(-70.0, 44.0),
            vec2(12.8 * T, 15.0 * T),
            vec2(12.3 * T, 16.4 * T),
        ],
        &[
            h,
            h + vec2(70.0, 50.0),
            vec2(20.0 * T, 14.6 * T),
            TRACTOR + vec2(0.0, 14.0),
        ],
    ];
    for way in ways {
        look.each(Vec2::ZERO, W, |q| {
            let points: Vec<Vec2> = spline(way).iter().map(|&w| w + q).collect();
            p.path(&points, 28.0, PATH);
        });
    }
    for (i, (at, r)) in PONDS.into_iter().enumerate() {
        look.each(at, r.x + 30.0, |q| pond(p, q, r, i == 0));
    }
}

fn pond(p: &mut Pen, q: Vec2, r: Vec2, starry: bool) {
    p.tag("pond", u32::from(!starry))
        .at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
            let (x, y) = (r.x, r.y);
            p.fill(Color::hex(0xc7aa73), &ell(0.0, 6.0, x + 16.0, y + 15.0));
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

fn soil(look: &Look, p: &mut Pen) {
    let w = look.w;
    // one long bed for each row
    for f in 0..2 {
        for row in 0..ROWS {
            let first = tile_at(f * PLOT + row * COLS);
            let middle = first + vec2((COLS as f32 - 1.0) * T / 2.0, 0.0);
            let half = COLS as f32 * T / 2.0 + 5.0;
            look.each(middle, half + 10.0, |q| {
                p.tag("bed", (f * ROWS + row) as u32);
                p.fill(
                    SOIL_EDGE,
                    &rr(q.x - half, q.y - 23.0, half * 2.0, 51.0, 17.0),
                );
                p.fill(
                    SOIL,
                    &rr(q.x - half + 3.0, q.y - 20.0, half * 2.0 - 6.0, 43.0, 14.0),
                );
            });
        }
    }
    // where the plow is to go, until it has been
    for k in 0..RING {
        let i = PLOT * 2 + k;
        let at = tile_at(i);
        let tilled = w.tiles[i].tilled;
        let (left, right) = (
            w.tiles[PLOT * 2 + (k + RING - 1) % RING].tilled,
            w.tiles[PLOT * 2 + (k + 1) % RING].tilled,
        );
        look.each(at, 60.0, |q| {
            p.tag("furrow", i as u32);
            if !tilled {
                p.path(
                    &[q + vec2(-12.0, 0.0), q + vec2(12.0, 0.0)],
                    6.0,
                    Color::hex(0xb99a62),
                );
                return;
            }
            let (l, r) = (
                if left { 27.0 } else { 24.0 },
                if right { 27.0 } else { 24.0 },
            );
            let round = if left && right { 0.0 } else { 12.0 };
            p.fill(SOIL_EDGE, &rr(q.x - l, q.y - 23.0, l + r, 51.0, round));
            p.fill(SOIL, &rr(q.x - l, q.y - 20.0, l + r, 43.0, round));
        });
    }
    for (i, tile) in w.tiles.iter().enumerate() {
        if !tile.tilled {
            continue;
        }
        look.each(tile_at(i), 40.0, |q| {
            p.tag("tile", i as u32);
            if tile.wet > 0.0 {
                // it dries from its edges in
                let k = (tile.wet / (w.tuning.wet * 0.4)).min(1.0);
                p.fill(
                    SOIL_WET,
                    &ell(q.x, q.y + 2.0, 12.0 + 12.5 * k, 9.0 + 10.5 * k),
                );
            } else {
                p.path(
                    &[q + vec2(-14.0, -9.0), q + vec2(12.0, -10.0)],
                    2.6,
                    SOIL_HI,
                );
                p.path(&[q + vec2(-12.0, 13.0), q + vec2(14.0, 12.0)], 2.6, SOIL_HI);
            }
        });
    }
}

/// The corners round the tile the farmer's hands are on.
fn mark(look: &Look, p: &mut Pen) {
    let w = look.w;
    let Ok(chore) = w.chore() else { return };
    let (Chore::Pick(i) | Chore::Plant(i) | Chore::Water(i)) = chore else {
        return;
    };
    let grow = trig::sin(w.clock as f32 * 0.12) * 1.5;
    look.each(tile_at(i as usize), 40.0, |q| {
        p.tag("mark", 0);
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let c = q + vec2(sx * (24.0 + grow), 1.0 + sy * (21.0 + grow));
            let points = [c + vec2(-sx * 11.0, 0.0), c, c + vec2(0.0, -sy * 10.0)];
            p.path(&points, 6.4, INK);
            p.path(&points, 3.2, GLOVE);
        }
    });
}

enum Thing {
    Crop(usize),
    Rock(usize),
    Tree(usize),
    Flower(u32),
    Rocket,
    Crate(usize),
    Tractor,
    Robot(usize),
    Farmer,
}

fn things(look: &Look) -> Vec<(f32, Vec2, Thing)> {
    let w = look.w;
    let mut out = Vec::new();
    let mut add = |at: Vec2, margin: f32, lift: f32, make: &dyn Fn() -> Thing| {
        look.each(at, margin, |q| out.push((q.y + lift, q, make())));
    };
    for (i, tile) in w.tiles.iter().enumerate() {
        if tile.crop.is_some() {
            add(tile_at(i), 60.0, 0.0, &|| Thing::Crop(i));
        }
    }
    for (i, (at, _, _)) in ROCKS.into_iter().enumerate() {
        add(at, 90.0, 0.0, &|| Thing::Rock(i));
    }
    for i in 0..TREES.len() {
        add(tree(i), 120.0, 0.0, &|| Thing::Tree(i));
    }
    for i in 400..430 {
        let at = vec2(hash(i, 1) * W, hash(i, 2) * H);
        let wet = PONDS.iter().any(|(c, r)| {
            vec2((at.x - c.x) / (r.x + 30.0), (at.y - c.y) / (r.y + 30.0)).length() < 1.0
        });
        if !in_field(at, 26.0) && !wet {
            add(at, 30.0, 0.0, &|| Thing::Flower(i));
        }
    }
    add(HOME, 230.0, 0.0, &|| Thing::Rocket);
    for (i, at) in CRATES.into_iter().enumerate() {
        add(at, 60.0, 0.0, &|| Thing::Crate(i));
    }
    add(w.tractor.pos, 170.0, 6.0, &|| Thing::Tractor);
    for (i, r) in w.robots.iter().enumerate() {
        add(
            r.pos,
            130.0,
            if r.kind == Kind::Hauler { 60.0 } else { 0.0 },
            &|| Thing::Robot(i),
        );
    }
    if !w.farmer.driving && !w.lifting() {
        add(w.farmer.pos, 120.0, 0.0, &|| Thing::Farmer);
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn farmer_pose(w: &World) -> crate::farmer_art::Farmer {
    let f = &w.farmer;
    let act = if f.busy > w.tuning.chore * 0.3 {
        Act::Work
    } else if f.wave > 0.0 || w.round > 0 && w.round < 100 {
        Act::Wave
    } else if f.carries() > 0 {
        Act::Carry
    } else {
        Act::None
    };
    crate::farmer_art::Farmer {
        view: f.facing.view(),
        phase: (f.phase * 1.6).floor() / 1.6,
        moving: f.moving,
        act,
    }
}

/// What the farmer carries, over the head.
fn armful(p: &mut Pen, basket: [u32; 2]) {
    let n = basket[0] + basket[1];
    for i in 0..n.min(5) {
        let crop = if i < (basket[0] * 5).div_ceil(n).min(basket[0]) {
            Crop::Melon
        } else {
            Crop::Berry
        };
        p.at(
            -14.0 + i as f32 * 7.0,
            -111.0 - if i % 2 == 1 { 4.0 } else { 0.0 },
            (i as f32 - 2.0) * 0.22,
            0.68,
            0.68,
            |p| crop_art::picked(p, crop),
        );
    }
    p.sh1(
        WOOD,
        2.2,
        poly(&[
            (-23.0, -117.0),
            (23.0, -117.0),
            (18.0, -99.0),
            (-18.0, -99.0),
        ]),
    );
    for i in 0..5 {
        let x = -16.0 + i as f32 * 8.0;
        p.line(&[(x, -115.0), (x * 0.82, -101.0)], 1.4, WOOD_S);
    }
    p.line(&[(-23.0, -117.0), (23.0, -117.0)], 5.4, INK);
    p.line(&[(-23.0, -117.0), (23.0, -117.0)], 2.2, GOLD_L);
}

fn draw_thing(look: &Look, p: &mut Pen, q: Vec2, thing: &Thing) {
    let w = look.w;
    match *thing {
        Thing::Crop(i) => {
            let tile = &w.tiles[i];
            let Some(kind) = tile.crop else { return };
            // it pops as it grows, and droops when it is dry
            let pop = if tile.stage > 0 && tile.grown < 0.35 {
                1.0 + trig::sin(tile.grown / 0.35 * PI) * 0.28
            } else {
                1.0
            };
            let dry = tile.wet <= 0.0 && tile.stage > 0 && tile.stage < RIPE;
            let (lean, low) = if dry { (0.16, 0.88) } else { (0.0, 1.0) };
            p.tag("crop", i as u32)
                .at(q.x, q.y + 3.0, lean, 2.0 - pop, pop * low, |p| {
                    crop_art::crop(p, kind, tile.stage, (i as u32 * 7) % 45);
                });
        }
        Thing::Rock(i) => {
            p.tag("rock", i as u32).at(q.x, q.y, 0.0, 1.0, 1.0, |p| {
                place::rock(p, i as u32, ROCKS[i].1)
            });
        }
        Thing::Tree(i) => {
            p.tag("tree", i as u32)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| place::curl_tree(p, i as u32));
        }
        Thing::Flower(i) => {
            p.tag("flower", i)
                .at(q.x, q.y, 0.0, 1.0, 1.0, |p| place::star_flower(p, i));
        }
        Thing::Rocket => {
            let fire = w.lifting();
            let shake = if fire && w.height() < 60.0 {
                trig::sin(w.clock as f32 * 1.9) * 2.5
            } else {
                0.0
            };
            p.tag("rocket", 0)
                .at(q.x + shake, q.y - w.height(), 0.0, 1.0, 1.0, |p| {
                    place::rocket(p, w.gulp, fire, w.full())
                });
        }
        Thing::Crate(i) => {
            let stock = w.crates[i];
            let n: u32 = stock.iter().sum();
            let crop = if stock[0] >= stock[1] {
                Crop::Melon
            } else {
                Crop::Berry
            };
            p.tag("crate", i as u32).at(q.x, q.y, 0.0, 1.45, 1.45, |p| {
                p.shadow(0.0, 0.0, 18.0, 5.0);
                crate_of(
                    p,
                    (n > 0).then_some(crop),
                    n,
                    if i == 0 { Color::hex(0xd8694f) } else { BLUE },
                );
            });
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
                moving: k.moving,
            };
            p.tag("tractor", 0).at(q.x, q.y, 0.0, k.face, 1.0, |p| {
                if k.welds > 0 {
                    p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| tractor_art::plow(p, k.down));
                }
                tractor_art::tractor(p, &pose, |p| {
                    if w.farmer.driving {
                        farmer(
                            p,
                            &crate::farmer_art::Farmer {
                                view: crate::farmer_art::View::Side,
                                phase: 0.0,
                                moving: 0.0,
                                act: Act::Drive,
                            },
                        );
                    }
                });
            });
        }
        Thing::Robot(i) => {
            let r = &w.robots[i];
            let pose = Pose {
                phase: if r.kind == Kind::Planter {
                    r.phase
                } else {
                    (r.phase * 1.1).floor() / 1.1
                },
                moving: r.moving,
                work: r.work,
                load: r.showing(),
                seed: r.id,
                away: r.away,
                asleep: r.nap.is_some_and(|nap| nap != Nap::NoOrder),
            };
            p.tag("robot", r.id)
                .at(q.x, q.y, 0.0, r.face * SMALL, SMALL, |p| {
                    robot_art::robot(p, r.kind, &pose)
                });
            let top = q.y - if r.kind == Kind::Hauler { 128.0 } else { 62.0 };
            if r.nap == Some(Nap::NoOrder) {
                bubble(p, q.x, top - 6.0, "?");
            } else if r.nap.is_some() {
                for k in 0..3 {
                    let u = (p.t * 0.4 + k as f32 / 3.0).fract();
                    let a = ((1.0 - u) * 3.0).min(1.0);
                    let color = INK.with_alpha((a * 200.0) as u8);
                    letters::text(
                        p.d,
                        Face::Loud,
                        q.x + 10.0 + u * 16.0,
                        top + 14.0 - u * 26.0,
                        9.0 + u * 8.0,
                        color,
                        "z",
                    );
                }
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
        Thing::Farmer => {
            let pose = farmer_pose(w);
            let flip = if w.farmer.facing == Facing::Left {
                -1.0
            } else {
                1.0
            };
            let bob = if pose.act == Act::Carry {
                -trig::sin(pose.phase).abs() * 4.0 * pose.moving
            } else {
                0.0
            };
            p.tag("farmer", 0).at(q.x, q.y, 0.0, flip, 1.0, |p| {
                farmer(p, &pose);
                if w.farmer.carries() > 0 {
                    p.at(
                        0.0,
                        bob + if pose.act == Act::Work { 8.0 } else { 0.0 },
                        0.0,
                        1.0,
                        1.0,
                        |p| armful(p, w.farmer.basket),
                    );
                }
            });
        }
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

fn motes(look: &Look, p: &mut Pen) {
    let w = look.w;
    let wrap = w.tuning.wrap;
    p.tag("mote", 0);
    for fx in &w.fx {
        let u = (fx.age / fx.life()).clamp(0.0, 1.0);
        match fx.mote {
            Mote::Crop { crop, to, late } => {
                if fx.age < late {
                    continue;
                }
                let u = (fx.age - late) / (fx.life() - late);
                let end = match to {
                    Fly::Farmer => w.farmer.pos + vec2(0.0, -112.0),
                    Fly::Rocket => HOPPER + vec2(0.0, -122.0),
                    Fly::Crate(c) => CRATES[c as usize] + vec2(0.0, -26.0),
                };
                let at = fx.at + wrap.delta(fx.at, end) * u + vec2(0.0, -trig::sin(u * PI) * 46.0);
                look.each(wrap.norm(at), 40.0, |q| {
                    p.at(q.x, q.y, u * 5.0, 0.75, 0.75, |p| crop_art::picked(p, crop))
                });
            }
            Mote::Drop { dx } => {
                let at = fx.at + vec2(dx * u, -34.0 * u + 60.0 * u * u);
                look.each(wrap.norm(at), 20.0, |q| {
                    p.sh1(WATER, 1.3, ell(q.x, q.y, 3.0 * (1.2 - u), 4.0 * (1.2 - u)));
                });
            }
            Mote::Dust { dx } => {
                let at = fx.at + vec2(dx * u * 2.0, -24.0 * u);
                look.each(wrap.norm(at), 30.0, |q| {
                    p.fill_a(
                        GROUND_3,
                        0.8 * (1.0 - u),
                        &ell(q.x, q.y, 6.0 + u * 14.0, 5.0 + u * 11.0),
                    )
                });
            }
            Mote::Plus { n } => {
                look.each(wrap.norm(fx.at + vec2(26.0, -80.0 - 46.0 * u)), 40.0, |q| {
                    letters::inked(p.d, Face::Loud, q.x, q.y, 26.0, GOLD, 3.0, &format!("+{n}"));
                });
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
    let e = w.tuning.wrap.delta(look.cam, at) + VIEW * 0.5;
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

pub fn farm(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let climb = w.height();
    // the camera leaves with the rocket
    let cam = if w.lifting() {
        let e = w.tuning.wrap.delta(w.cam, HOME + vec2(0.0, -90.0));
        let k = (w.scene_age as f32 / 60.0).min(1.0);
        w.tuning.wrap.norm(w.cam + e * k + vec2(0.0, -climb * 0.45))
    } else {
        // whole pixels, so the ground does not swim
        vec2(w.cam.x.round(), w.cam.y.round())
    };
    let look = Look { w, cam };
    let mut p = Pen::new(d, t);
    ground(&look, &mut p);
    soil(&look, &mut p);
    if !w.lifting() {
        mark(&look, &mut p);
    }
    for (_, q, thing) in things(&look) {
        draw_thing(&look, &mut p, q, &thing);
    }
    motes(&look, &mut p);
    if w.scene == crate::Scene::Farm {
        // a robot that naps says why, when you are near
        for r in &w.robots {
            let Some(nap) = r.nap else { continue };
            if w.tuning.wrap.distance(r.pos, w.farmer.pos) < 130.0 {
                let up = if r.kind == Kind::Hauler { 134.0 } else { 70.0 };
                p.tag("says", r.id);
                look.each(r.pos, 60.0, |q| bubble(&mut p, q.x, q.y - up, nap.says()));
            }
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
    on(900.0, 1.0, &mut |p| place::rocket(p, 0.0, false, false));
    on(300.0, 1.1, &mut |p| place::curl_tree(p, 0));
    on(1040.0, 1.0, &mut |p| place::curl_tree(p, 1));
    on(470.0, 1.3, &mut |p| crop_art::crop(p, Crop::Melon, RIPE, 3));
    on(420.0, 1.3, &mut |p| crop_art::crop(p, Crop::Berry, RIPE, 9));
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
            &crate::farmer_art::Farmer {
                view: crate::farmer_art::View::Front,
                phase: 0.0,
                moving: 0.0,
                act: Act::Wave,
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
