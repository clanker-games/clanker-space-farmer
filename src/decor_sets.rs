//! The pieces of the other sets: for stargazers, of tin, from the cavern, of a fair, and the
//! keepsakes. Each is drawn about the middle of its foot, as `decor_art.rs` has them.

use crate::Ore;
use crate::crop_art::{Crop, picked};
use crate::decor::Placed;
use crate::decor_art::{About, Joins, daisy, rays, wakes};
use crate::pen::{pal::*, *};
use crate::town_art::puffs;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

type Coat = (Color, Color);

pub const STONE: Color = Color::hex(0x5d6a8c);
pub const STONE_S: Color = Color::hex(0x414b6b);
pub const STONE_L: Color = Color::hex(0x8c9abb);

/// A star of `n` points about a place.
pub fn star(x: f32, y: f32, r: f32, n: usize, turn: f32) -> Out {
    (0..n * 2)
        .map(|i| {
            let a = turn - PI / 2.0 + i as f32 * PI / n as f32;
            vec2(x, y) + Vec2::from_angle(a) * if i % 2 == 0 { r } else { r * 0.52 }
        })
        .collect()
}

/// A moon that opens to the right, turned.
fn crescent(x: f32, y: f32, r: f32, turn: f32) -> Out {
    let mut out = Vec::with_capacity(44);
    // the horns end blunt, so the ink goes round them
    let open = 1.02;
    for i in 0..=24 {
        let a = open + (TAU - open * 2.0) * i as f32 / 24.0;
        out.push(Vec2::from_angle(a) * r);
    }
    for i in 0..=16 {
        let a = TAU - 1.6 - (TAU - 3.2) * i as f32 / 16.0;
        out.push(vec2(0.5, 0.0) * r + Vec2::from_angle(a) * (r * 0.78));
    }
    // a round end on each horn
    out.insert(25, vec2(0.57, -0.84) * r);
    out.push(vec2(0.57, 0.84) * r);
    let (s, c) = trig::sin_cos(turn);
    out.iter()
        .map(|q| vec2(x + q.x * c - q.y * s, y + q.x * s + q.y * c))
        .collect()
}

/// Round and round `times` after a touch, and then exactly as if it had not been.
fn whirl(it: &Placed, lasts: f32, times: f32) -> f32 {
    let u = (it.touched / lasts).clamp(0.0, 1.0);
    TAU * times * (1.0 - (1.0 - u) * (1.0 - u))
}

fn face(p: &mut Pen, x: f32, y: f32, r: f32, about: &About, open: f32) {
    for s in [-1.0, 1.0] {
        p.eye_ink(
            x + s * r * 1.05,
            y,
            r,
            r * 1.4,
            about.look,
            open * blink(p.t, about.seed),
            1.4,
        );
    }
}

/// A fence's post, and what runs to the next one and down to the one before you.
fn along(
    p: &mut Pen,
    joins: &Joins,
    right: impl Fn(&mut Pen, f32, f32),
    down: impl Fn(&mut Pen, f32),
) {
    if *joins == Joins::NONE {
        right(p, -17.0, 17.0);
        return;
    }
    if joins.left > 0.0 && joins.left < 48.0 {
        right(p, -joins.left, 0.0);
    }
    if joins.right > 0.0 {
        right(p, 0.0, joins.right);
    }
    if joins.down > 0.0 {
        down(p, joins.down);
    }
}

// ---- For stargazers ----------------------------------------------------------------------

pub fn star_fence(p: &mut Pen, (color, dim): Coat, about: &About) {
    p.shadow(
        about.joins.right * 0.5,
        1.0,
        9.0 + about.joins.right * 0.5,
        3.6,
    );
    let sway = trig::sin(p.t * 1.4 + about.seed as f32) * 1.2;
    along(
        p,
        &about.joins,
        |p, from, to| {
            let low = -14.0 + (48.0 - (to - from)).max(0.0) * 0.1;
            let mid = (from + to) / 2.0;
            let rope = [(from, -25.0), (mid + sway, low), (to, -25.0)];
            p.line(&rope, 5.0, INK);
            p.line(&rope, 2.0, GOLD);
            if to - from > 40.0 {
                for x in [-0.22, 0.22] {
                    let at = mid + (to - from) * x + sway * 0.6;
                    p.sh1(GOLD_L, 1.5, star(at, low + 0.4, 5.6, 5, sway * 0.08));
                }
            }
        },
        |p, far| {
            let rope = [
                (0.0, -25.0),
                (sway + 4.0, far * 0.5 - 14.0),
                (0.0, far - 25.0),
            ];
            p.line(&rope, 5.0, INK);
            p.line(&rope, 2.0, GOLD);
        },
    );
    p.path(&[vec2(0.0, 0.0), vec2(0.0, -26.0)], 10.4, INK);
    p.path(&[vec2(0.0, 0.0), vec2(0.0, -26.0)], 6.0, color);
    p.path(&[vec2(1.6, 0.0), vec2(1.6, -24.0)], 2.2, dim);
    p.sh1(GOLD_L, 2.0, star(0.0, -34.0, 12.0, 5, sway * 0.05));
    wakes(p, 0.0, -34.0, 2.5, about);
}

/// Small stars in the night of a path, and a line from one to the next.
pub fn night_pad(p: &mut Pen, seed: u32) {
    const SKIES: [[(f32, f32); 4]; 4] = [
        [(-14.0, -10.0), (-3.0, 3.0), (10.0, -6.0), (14.0, 12.0)],
        [(-13.0, 9.0), (-2.0, -9.0), (9.0, 4.0), (15.0, -13.0)],
        [(-15.0, 0.0), (-4.0, 12.0), (6.0, -2.0), (13.0, 9.0)],
        [(-10.0, -14.0), (3.0, -5.0), (-6.0, 9.0), (13.0, 13.0)],
    ];
    let sky = SKIES[(seed % 4) as usize];
    let points: Vec<Vec2> = sky.iter().map(|&(x, y)| vec2(x, y)).collect();
    p.path(&points, 1.4, Color::hex(0x5d86a4));
    for (i, (x, y)) in sky.into_iter().enumerate() {
        let r = if i as u32 == seed % 3 { 6.0 } else { 3.2 };
        let k = 1.0 + trig::sin(p.t * 2.0 + (seed + i as u32) as f32 * 1.7) * 0.14;
        p.fill(
            if r > 5.0 { GOLD_L } else { CREAM },
            &star(x, y, r * k, if r > 5.0 { 5 } else { 4 }, 0.0),
        );
    }
}

pub fn moon_lamp(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    if it.on && !about.on_card {
        p.fill_a(GOLD_L, 0.34, &ell(f * 8.0, 2.0, 54.0, 18.0));
    }
    p.shadow(1.0, 0.0, 15.0, 4.6);
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        p.path(&[vec2(0.0, -2.0), vec2(0.0, -64.0)], 9.4, INK);
        p.path(&[vec2(0.0, -2.0), vec2(0.0, -64.0)], 5.0, dim);
        let foot = p.sh1(
            color,
            2.1,
            blob(&[(-13.0, 2.0), (-7.0, -9.0), (7.0, -9.0), (13.0, 2.0)], 0.1),
        );
        p.shade(dim, &foot, &rr(-14.0, -2.0, 28.0, 6.0, 0.0));
        p.sh1(color, 1.8, ell(0.0, -34.0, 6.0, 3.4));
        let nod = trig::sin(p.t * 1.1 + about.seed as f32) * 0.05;
        p.at(-2.0, -82.0, nod - 0.25, 1.0, 1.0, |p| {
            let moon = p.sh1(
                if it.on { GOLD_L } else { STEEL },
                2.4,
                crescent(0.0, 0.0, 22.0, 0.0),
            );
            p.shade(
                if it.on { GOLD } else { STEEL_S },
                &moon,
                &ell(-8.0, 17.0, 20.0, 9.0),
            );
            // it looks after its star, and dozes when it is out
            let open = if it.on { blink(p.t, about.seed) } else { 0.0 };
            p.eye_ink(-11.0, -4.0, 3.4, 5.0, (0.8, 0.4), open, 1.4);
            p.line(&[(-13.0, 7.0), (-9.0, 9.6), (-4.6, 8.4)], 2.0, INK);
            let swing = trig::sin(p.t * 1.9 + about.seed as f32) * 0.12
                + wobble(it.touched / 1.2, 3.0) * 0.7;
            p.at(14.0, -16.0, swing + 0.25 - nod, 1.0, 1.0, |p| {
                p.path(&[vec2(0.0, 0.0), vec2(0.0, 13.0)], 1.8, INK);
                p.sh1(
                    if it.on { FLAME_L } else { GLOVE_S },
                    1.9,
                    star(0.0, 21.0, 9.4, 5, 0.0),
                );
                if it.on {
                    rays(p, 0.0, 21.0, 13.0, GOLD);
                }
            });
        });
    });
}

pub fn moon_seat(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    p.shadow(0.0, 1.0, 34.0, 7.0);
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    let rock =
        trig::sin(p.t * 1.3 + about.seed as f32) * 0.025 + wobble(it.touched / 1.4, 2.0) * 0.16;
    p.at(0.0, 0.0, rock, f, 1.0, |p| {
        let moon = p.sh1(color, 2.6, crescent(0.0, -36.0, 37.0, -PI / 2.0 + 0.16));
        p.shade(dim, &moon, &ell(6.0, -4.0, 38.0, 12.0));
        // asleep, on its long side
        p.line(&[(-31.0, -31.0), (-27.0, -28.6), (-23.6, -30.6)], 2.2, INK);
        p.line(&[(-28.0, -20.0), (-23.0, -17.4), (-18.6, -18.6)], 2.0, INK);
        p.fill(RED_L, &ell(-29.6, -23.6, 2.8, 2.0));
        // a cushion where one sits
        let cushion = p.sh1(RED, 2.0, ell(3.0, -16.0, 17.0, 5.6));
        p.shade(RED_S, &cushion, &ell(3.0, -11.0, 17.0, 4.0));
        // a star hangs from the horn
        let swing = trig::sin(p.t * 2.0) * 0.12;
        p.at(25.0, -57.0, swing - rock, 1.0, 1.0, |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, 9.0)], 1.8, INK);
            p.sh1(GOLD_L, 1.7, star(0.0, 16.0, 7.4, 5, 0.0));
        });
    });
}

pub fn telescope(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    p.shadow(0.0, 1.0, 22.0, 6.0);
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        for (x, y) in [(-3.0, -5.0), (-17.0, 2.0), (16.0, 2.0)] {
            p.path(&[vec2(0.0, -34.0), vec2(x, y)], 7.4, INK);
            p.path(&[vec2(0.0, -34.0), vec2(x, y)], 3.4, WOOD_S);
        }
        p.sh1(GOLD, 1.9, ell(0.0, -35.0, 6.0, 5.0));
        let look = wobble(it.touched / 2.4, 1.5) * 0.5;
        p.at(
            0.0,
            -38.0,
            -0.62 + trig::sin(p.t * 0.6) * 0.03 + look,
            1.0,
            1.0,
            |p| {
                p.sh1(GOLD, 2.0, rr(-30.0, -4.6, 14.0, 9.2, 2.6));
                let tube = p.sh1(color, 2.3, rr(-19.0, -7.4, 34.0, 14.8, 3.0));
                p.shade(dim, &tube, &rr(-20.0, 1.4, 40.0, 8.0, 0.0));
                p.sh1(color, 2.3, rr(12.0, -10.0, 17.0, 20.0, 3.0));
                p.sh1(GOLD, 1.9, rr(26.0, -11.4, 6.0, 22.8, 2.4));
                p.fill(GLASS, &ell(32.4, 0.0, 2.6, 8.4));
                for (x, y) in [(-10.0, -3.0), (1.0, 2.0), (18.0, -3.0)] {
                    p.fill(GOLD_L, &star(x, y, 3.0, 5, 0.0));
                }
                // what it saw comes by
                let u = (it.touched / 1.3) - 0.15;
                if (0.0..1.0).contains(&u) {
                    let at = vec2(46.0 + u * 34.0, trig::sin(u * PI) * -16.0);
                    let r = trig::sin(u * PI) * 8.0;
                    p.path(&[at - vec2(20.0 * u, -6.0 * u), at], 2.4, GOLD_L);
                    p.sh1(GOLD_L, 1.6, star(at.x, at.y, r, 5, u * 3.0));
                }
            },
        );
    });
    let _ = about;
}

pub fn fountain(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let t = p.t;
    p.shadow(0.0, 4.0, 52.0, 20.0);
    let wild = 1.0 + (1.0 - (it.touched / 1.6).min(1.0)) * 0.9;
    // the wall of the basin, its rim and the water in it
    p.sh1(dim, 2.5, ell(0.0, 1.0, 45.0, 18.5));
    p.fill(dim, &rr(-45.0, -11.0, 90.0, 12.0, 0.0));
    p.path(&[vec2(-46.2, -11.0), vec2(-46.2, 1.0)], 2.5, INK);
    p.path(&[vec2(46.2, -11.0), vec2(46.2, 1.0)], 2.5, INK);
    p.sh1(color, 2.5, ell(0.0, -11.0, 45.0, 18.5));
    p.sh1(WATER, 2.0, ell(0.0, -10.4, 38.0, 13.6));
    for (i, x) in [-19.0f32, 19.0].into_iter().enumerate() {
        let u = (t * 0.9 + i as f32 * 0.5).fract();
        let ring = ell(x, -8.0, 4.0 + u * 9.0, 1.6 + u * 3.4);
        p.path(
            &[ring.as_slice(), &ring[..1]].concat(),
            1.6 * (1.0 - u) + 0.2,
            GLOVE,
        );
    }
    let post = p.sh1(
        color,
        2.2,
        blob(
            &[
                (-8.0, -8.0),
                (-5.0, -26.0),
                (-6.0, -44.0),
                (6.0, -44.0),
                (5.0, -26.0),
                (8.0, -8.0),
            ],
            0.12,
        ),
    );
    p.shade(dim, &post, &rr(1.4, -50.0, 10.0, 44.0, 0.0));
    let bowl = p.sh1(
        color,
        2.2,
        blob(
            &[(-19.0, -49.0), (19.0, -49.0), (9.0, -39.0), (-9.0, -39.0)],
            0.12,
        ),
    );
    p.shade(dim, &bowl, &rr(-20.0, -43.0, 40.0, 8.0, 0.0));
    p.sh1(WATER, 1.8, ell(0.0, -49.0, 17.0, 4.2));
    // the water comes over the bowl in four strings of drops
    for (i, way) in [-1.0f32, 1.0, -0.62, 0.62].into_iter().enumerate() {
        let reach = 21.0 * way.signum() * if way.abs() < 1.0 { 0.72 } else { 1.0 };
        let near = if way.abs() < 1.0 { 7.0 } else { 0.0 };
        let arc = |u: f32| {
            (
                reach * (0.75 + u * 0.45 * wild.min(1.5)),
                -49.0 - 14.0 * wild * u * (1.0 - u) * 2.0 + u * u * (39.0 + near),
            )
        };
        let points: Vec<(f32, f32)> = (0..=5).map(|k| arc(k as f32 / 5.0)).collect();
        p.line(&points, 5.0, INK);
        p.line(&points, 2.6, WATER);
        let u = (t * 1.6 + i as f32 * 0.27).fract();
        let (x, y) = arc(u);
        p.fill(GLOVE, &ell(x, y, 1.6, 2.4));
    }
    // the comet on its nose, with its tail up behind it
    let bob = bounce(t * 0.6) * 1.2;
    p.at(
        0.0,
        -62.0 + bob,
        wobble(it.touched / 1.0, 2.0) * 0.4,
        1.0,
        1.0,
        |p| {
            for (dx, long, w) in [(9.0, 24.0, 7.0), (15.0, 17.0, 5.0), (3.0, 18.0, 5.0)] {
                let sway = trig::sin(t * 3.0 + dx) * 2.0;
                let tail = [
                    (dx * 0.4, -3.0),
                    (dx + 3.0, -long * 0.6),
                    (dx * 1.5 + sway + 4.0, -long),
                ];
                p.line(&tail, w + 3.4, INK);
                p.line(&tail, w, GOLD);
            }
            p.sh1(GOLD_L, 2.2, star(0.0, 0.0, 14.0, 5, 0.16));
            face(p, 0.0, -0.6, 2.7, about, 1.0);
            p.smile(0.0, 5.0, 2.6, 1.8);
        },
    );
}

pub fn orrery(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    p.shadow(0.0, 1.0, 20.0, 6.0);
    let foot = p.sh1(
        color,
        2.3,
        blob(
            &[(-17.0, 3.0), (-10.0, -10.0), (10.0, -10.0), (17.0, 3.0)],
            0.1,
        ),
    );
    p.shade(dim, &foot, &rr(-20.0, -2.0, 40.0, 8.0, 0.0));
    p.path(&[vec2(0.0, -8.0), vec2(0.0, -56.0)], 8.0, INK);
    p.path(&[vec2(0.0, -8.0), vec2(0.0, -56.0)], 3.8, GOLD);
    p.sh1(GOLD, 1.7, ell(0.0, -30.0, 5.4, 3.2));
    let round = whirl(it, 3.2, 2.0);
    let places = [
        (17.0, 5.0, 1.9, 0.0, 4.4, STEEL),
        (28.0, 8.0, 1.0, 2.2, 6.6, TEAL_L),
        (39.0, 11.0, 0.6, 4.4, 8.0, RED_L),
    ];
    const Y: f32 = -64.0;
    for front in [false, true] {
        if front {
            p.sh1(GOLD_L, 2.3, star(0.0, Y, 16.0, 8, p.t * 0.2));
            p.sh1(GOLD, 1.6, ell(0.0, Y, 9.4, 9.4));
            face(p, 0.0, Y - 1.0, 2.5, about, 1.0);
            p.smile(0.0, Y + 4.4, 2.4, 1.6);
        }
        for (i, (rx, ry, speed, first, r, ink)) in places.into_iter().enumerate() {
            let a = p.t * 0.7 * speed + first + round;
            let (s, c) = trig::sin_cos(a);
            if (s > 0.0) != front {
                continue;
            }
            let q = vec2(c * rx, Y + 4.0 + s * ry);
            p.path(&[vec2(0.0, Y + 8.0), q], 3.4, INK);
            p.path(&[vec2(0.0, Y + 8.0), q], 1.2, GOLD);
            let ball = p.sh1(ink, 1.8, ell(q.x, q.y, r, r));
            match i {
                0 => p.fill(STEEL_S, &ell(q.x + 1.4, q.y + 1.0, 1.4, 1.2)),
                1 => p.shade(TEAL, &ball, &rr(q.x - r, q.y, r * 2.0, 3.0, 0.0)),
                _ => {
                    let ring = [
                        (q.x - 13.0, q.y + 2.4),
                        (q.x, q.y + 4.4),
                        (q.x + 13.0, q.y - 2.4),
                    ];
                    p.line(&ring, 4.6, INK);
                    p.line(&ring, 1.8, GOLD_L);
                }
            }
        }
    }
}

pub fn star_bowl(p: &mut Pen, (color, dim): Coat, about: &About) {
    p.shadow(1.0, 1.0, 17.0, 5.0);
    for (i, (x, tall, r, petals)) in [
        (-9.0, 15.0, 7.0, CREAM),
        (9.0, 17.0, 7.0, Color::hex(0xef9a80)),
        (0.0, 24.0, 8.6, GOLD_L),
    ]
    .into_iter()
    .enumerate()
    {
        let sway = trig::sin(p.t * 1.5 + about.seed as f32 + i as f32 * 2.0) * 2.0;
        let top = (x * 1.2 + sway, -14.0 - tall);
        p.line(&[(x * 0.6, -14.0), (x, -14.0 - tall * 0.5), top], 4.6, INK);
        p.line(&[(x * 0.6, -14.0), (x, -14.0 - tall * 0.5), top], 2.0, TEAL);
        p.sh1(petals, 1.9, star(top.0, top.1, r, 5, sway * 0.07));
        p.fill(GOLD, &ell(top.0, top.1, r * 0.28, r * 0.28));
    }
    let bowl = p.sh1(
        color,
        2.3,
        blob(
            &[
                (-15.0, -16.0),
                (15.0, -16.0),
                (13.0, -5.0),
                (6.0, 1.0),
                (-6.0, 1.0),
                (-13.0, -5.0),
            ],
            0.13,
        ),
    );
    p.shade(dim, &bowl, &ell(3.0, 1.0, 14.0, 6.0));
    p.sh1(color, 1.9, rr(-17.0, -18.6, 34.0, 5.6, 2.6));
    p.fill(GOLD_L, &star(0.0, -7.0, 4.6, 5, 0.0));
}

// ---- Of tin ------------------------------------------------------------------------------

fn pipe(p: &mut Pen, a: Vec2, b: Vec2, w: f32, color: Color, dim: Color) {
    p.path(&[a, b], w + 4.0, INK);
    p.path(&[a, b], w, color);
    let e = (b - a).normalized();
    let n = if e.x.abs() > e.y.abs() {
        vec2(0.0, w * 0.26)
    } else {
        vec2(w * 0.26, 0.0)
    };
    p.path(&[a + n, b + n], w * 0.34, dim);
}

pub fn pipe_fence(p: &mut Pen, (color, dim): Coat, about: &About) {
    p.shadow(
        about.joins.right * 0.5,
        1.0,
        10.0 + about.joins.right * 0.5,
        4.0,
    );
    let turn = p.t * 1.2 * about.near;
    along(
        p,
        &about.joins,
        |p, from, to| {
            for y in [-10.0, -23.0] {
                pipe(p, vec2(from, y), vec2(to, y), 5.6, color, dim);
            }
            let mid = (from + to) / 2.0;
            if to - from > 30.0 {
                for y in [-10.0, -23.0] {
                    p.sh1(STEEL, 1.6, rr(mid - 3.4, y - 5.2, 6.8, 10.4, 1.6));
                }
                if about.seed.is_multiple_of(3) {
                    // a wheel to turn, which somebody ought to
                    p.at(mid, -23.0, turn, 1.0, 1.0, |p| {
                        p.sh1(RED, 1.9, ell(0.0, 0.0, 8.0, 8.0));
                        p.fill(INK, &ell(0.0, 0.0, 5.4, 5.4));
                        for a in [0.4, 0.4 + PI / 2.0] {
                            let e = Vec2::from_angle(a) * 6.4;
                            p.path(&[e * -1.0, e], 2.4, RED);
                        }
                        p.fill(GOLD, &ell(0.0, 0.0, 2.2, 2.2));
                    });
                }
            }
        },
        |p, far| {
            pipe(p, vec2(0.0, -23.0), vec2(0.0, far - 23.0), 5.6, color, dim);
        },
    );
    pipe(p, vec2(0.0, 0.0), vec2(0.0, -26.0), 7.6, color, dim);
    p.sh1(STEEL, 1.7, rr(-7.4, -5.0, 14.8, 5.6, 2.0));
    // a dial on top, that wakes
    p.sh1(GOLD, 1.9, ell(0.0, -29.0, 9.0, 9.0));
    p.fill(GLOVE, &ell(0.0, -29.0, 6.6, 6.6));
    if about.near > 0.05 {
        wakes(p, 0.0, -29.4, 2.4, about);
    } else {
        p.path(&[vec2(0.0, -29.0), vec2(-3.0, -32.6)], 1.8, RED);
    }
}

pub fn cog_pad(p: &mut Pen, seed: u32) {
    let teeth: Vec<Vec2> = (0..36)
        .map(|i| {
            let r = if i % 4 < 2 { 17.4 } else { 13.6 };
            Vec2::from_angle(i as f32 * TAU / 36.0 + seed as f32 * 0.09) * r
        })
        .collect();
    p.fill(STEEL_S, &grown(&teeth, 1.4));
    p.fill(
        if seed % 5 == 2 {
            GOLD
        } else {
            Color::hex(0xc3c4bf)
        },
        &teeth,
    );
    p.fill(STEEL_S, &ell(0.0, 0.0, 6.4, 6.4));
    for (x, y) in [(-18.0, -18.0), (18.0, -18.0), (18.0, 18.0), (-18.0, 18.0)] {
        p.fill(STEEL_S, &ell(x, y, 2.0, 2.0));
    }
}

/// A coil that stands on its end, from `y` up to `top`.
fn coil(p: &mut Pen, y: f32, top: f32, w: f32, bow: f32, turns: usize) {
    let n = turns * 2;
    let points: Vec<Vec2> = (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let side = if i % 2 == 0 { -w } else { w };
            vec2(side + bow * u * u, y + (top - y) * u)
        })
        .collect();
    p.path(&points, 6.6, INK);
    p.path(&points, 2.8, STEEL);
}

pub fn tin_lamp(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let wake = if it.on {
        pop(it.touched / 0.3)
    } else {
        1.0 - ease(it.touched / 0.4)
    };
    if it.on && !about.on_card {
        p.fill_a(GOLD_L, 0.34, &ell(0.0, 2.0, 50.0, 17.0));
    }
    p.shadow(1.0, 0.0, 16.0, 5.0);
    let foot = p.sh1(
        dim,
        2.2,
        blob(&[(-14.0, 2.0), (-9.0, -7.0), (9.0, -7.0), (14.0, 2.0)], 0.1),
    );
    p.shade(color, &foot, &rr(-16.0, -8.0, 32.0, 6.0, 0.0));
    let nod = trig::sin(p.t * 1.7 + about.seed as f32) * 1.6;
    let (bow, top) = (
        nod + (1.0 - wake) * 14.0,
        -50.0 + (1.0 - wake) * 14.0 + wobble(it.touched / 0.8, 2.5) * 6.0,
    );
    coil(p, -7.0, top, 5.4, bow, 5);
    p.at(bow, top, nod * 0.02 + (1.0 - wake) * 0.5, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, -20.0), vec2(0.0, -30.0)], 3.4, INK);
        p.sh1(
            if it.on { FLAME_L } else { STEEL },
            2.0,
            ell(0.0, -33.0, 6.0, 6.0),
        );
        if it.on {
            rays(p, 0.0, -33.0, 9.6, GOLD);
        }
        for s in [-1.0, 1.0] {
            p.sh1(STEEL, 1.7, rr(s * 17.0 - 3.0, -15.0, 6.0, 9.0, 2.0));
        }
        let head = p.sh1(color, 2.4, rr(-16.0, -22.0, 32.0, 23.0, 8.0));
        p.shade(dim, &head, &rr(-18.0, -5.0, 36.0, 8.0, 0.0));
        let open = if it.on { blink(p.t, about.seed) } else { 0.0 };
        for s in [-1.0, 1.0] {
            p.eye_ink(s * 6.6, -12.0, 5.2, 6.2, about.look, open, 1.7);
        }
        if it.on {
            p.smile(0.0, -3.6, 4.4, 2.4);
        }
    });
}

pub fn spinner(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    p.shadow(1.0, 0.0, 12.0, 4.0);
    let sway = trig::sin(p.t * 1.3 + about.seed as f32) * 2.0;
    let stalk = [(0.0, 0.0), (-sway, -26.0), (sway, -54.0)];
    p.line(&stalk, 7.4, INK);
    p.line(&stalk, 3.4, STEEL);
    for (y, f) in [(-14.0, 1.0), (-24.0, -1.0)] {
        let leaf = p.sh1(STEEL, 1.8, ell_r(f * 11.0, y - 3.0, 10.0, 4.4, f * -0.5));
        p.shade(STEEL_S, &leaf, &ell_r(f * 12.0, y, 10.0, 3.4, f * -0.5));
    }
    p.at(sway, -56.0, 0.0, 1.0, 1.0, |p| {
        p.at(
            0.0,
            0.0,
            p.t * 1.1 + about.seed as f32 + whirl(it, 3.0, 4.0),
            1.0,
            1.0,
            |p| {
                for i in 0..6 {
                    p.at(0.0, 0.0, i as f32 * TAU / 6.0, 1.0, 1.0, |p| {
                        let petal = p.sh1(
                            if i % 2 == 0 { color } else { CREAM },
                            2.0,
                            blob(
                                &[
                                    (-3.0, -5.0),
                                    (-7.0, -17.0),
                                    (3.0, -22.0),
                                    (8.0, -12.0),
                                    (4.0, -4.0),
                                ],
                                0.12,
                            ),
                        );
                        if i % 2 == 0 {
                            p.shade(dim, &petal, &ell(7.0, -12.0, 5.0, 9.0));
                        }
                    });
                }
            },
        );
        p.sh1(GOLD, 2.0, ell(0.0, 0.0, 8.0, 8.0));
        face(
            p,
            0.0,
            -1.2,
            2.2,
            about,
            if it.touched < 2.0 { 0.0 } else { 1.0 },
        );
        p.smile(0.0, 3.4, 2.4, 1.4);
    });
}

pub fn stove(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let t = p.t;
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    p.shadow(0.0, 1.0, 25.0, 6.0);
    let hot = it.touched < 5.0;
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        // its pipe up and over
        let chimney = [(15.0, -30.0), (15.0, -58.0), (17.0, -64.0), (26.0, -66.0)];
        p.line(&chimney, 13.0, INK);
        p.line(&chimney, 8.6, STEEL_S);
        for s in [-1.0, 1.0] {
            p.line(&[(s * 13.0, -8.0), (s * 17.0, 0.0)], 7.0, INK);
            p.line(&[(s * 13.0, -8.0), (s * 17.0, 0.0)], 3.0, GOLD);
        }
        let hum = if hot { trig::sin(t * 30.0) * 0.5 } else { 0.0 };
        let body = p.sh1(
            color,
            2.6,
            blob(
                &[
                    (-15.0 + hum, -44.0),
                    (15.0 + hum, -44.0),
                    (22.0, -24.0),
                    (15.0, -5.0),
                    (-15.0, -5.0),
                    (-22.0, -24.0),
                ],
                0.13,
            ),
        );
        p.shade(dim, &body, &ell(14.0, -20.0, 10.0, 26.0));
        // the door is its mouth, with the fire in it
        p.sh1(dim, 1.9, rr(-10.0, -23.0, 20.0, 13.0, 6.0));
        let fire = 1.0 + trig::sin(t * 9.0) * 0.15 + if hot { 0.3 } else { 0.0 };
        p.fill(MOUTH, &rr(-8.0, -21.0, 16.0, 9.6, 4.6));
        p.fill(
            FLAME,
            &blob(
                &[
                    (-6.0, -12.0),
                    (-3.0, -12.0 - 6.0 * fire),
                    (0.0, -13.6),
                    (3.0, -12.0 - 7.0 * fire),
                    (6.0, -12.0),
                ],
                0.1,
            ),
        );
        for x in [-4.0, 4.0] {
            p.path(&[vec2(x, -21.0), vec2(x, -11.6)], 1.8, INK);
        }
        for s in [-1.0, 1.0] {
            p.eye_ink(
                s * 5.8,
                -32.0,
                4.4,
                5.8,
                (about.look.0 * f, about.look.1),
                blink(t, about.seed),
                1.6,
            );
        }
        p.sh1(STEEL, 2.0, rr(-19.0, -48.0, 38.0, 5.6, 2.6));
        // the kettle, whose lid dances
        p.at(
            -5.0,
            -49.0,
            if hot { trig::sin(t * 21.0) * 0.05 } else { 0.0 },
            1.0,
            1.0,
            |p| {
                p.line(&[(8.0, -5.0), (15.0, -8.0), (17.0, -13.0)], 6.4, INK);
                p.line(&[(8.0, -5.0), (15.0, -8.0), (17.0, -13.0)], 2.8, GOLD);
                p.line(&[(-7.0, -10.0), (0.0, -22.0), (7.0, -10.0)], 3.4, INK);
                let pot = p.sh1(
                    GOLD,
                    2.0,
                    blob(
                        &[(-10.0, 0.0), (-8.0, -11.0), (8.0, -11.0), (10.0, 0.0)],
                        0.12,
                    ),
                );
                p.shade(GOLD_S, &pot, &rr(-12.0, -3.6, 24.0, 5.0, 0.0));
                let hop = if hot {
                    trig::sin(t * 13.0).abs() * 4.0
                } else {
                    0.0
                };
                p.sh1(GOLD_L, 1.7, rr(-6.0, -13.6 - hop, 12.0, 3.6, 1.8));
                p.sh1(RED, 1.4, ell(0.0, -15.4 - hop, 2.0, 2.0));
                if hot {
                    puffs(p, 18.0, -14.0, 3, 5.0, 26.0);
                }
            },
        );
        puffs(p, 29.0, -67.0, 2, 4.6, 20.0);
    });
}

/// A note of a tune, on its way up.
fn note(p: &mut Pen, x: f32, y: f32, s: f32, color: Color) {
    p.at(x, y, 0.0, s, s, |p| {
        p.path(
            &[vec2(3.0, 0.0), vec2(3.0, -13.0), vec2(8.0, -10.0)],
            2.6,
            INK,
        );
        p.sh1(color, 1.4, ell_r(0.0, 0.0, 4.0, 3.0, -0.4));
    });
}

pub fn gramophone(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let t = p.t;
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    let plays = it.touched < 8.0;
    p.shadow(0.0, 1.0, 26.0, 6.0);
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        let neck = [(-12.0, -23.0), (-17.0, -34.0), (-8.0, -42.0)];
        p.line(&neck, 8.4, INK);
        p.line(&neck, 4.2, GOLD);
        let box_ = p.sh1(WOOD, 2.4, rr(-22.0, -21.0, 44.0, 20.0, 3.0));
        p.shade(WOOD_S, &box_, &rr(-24.0, -7.0, 48.0, 8.0, 0.0));
        p.sh1(WOOD, 2.0, rr(-24.0, -23.0, 48.0, 5.0, 2.0));
        p.sh1(TIRE, 1.7, ell(4.0, -24.0, 15.0, 3.8));
        p.fill(RED, &ell(4.0, -24.0, 5.0, 1.4));
        let a = if plays { t * 7.0 } else { 0.6 };
        let e = Vec2::from_angle(a) * 6.0;
        let hub = vec2(24.0, -12.0);
        p.path(&[hub, hub + e], 4.8, INK);
        p.sh1(RED, 1.4, ell(hub.x + e.x, hub.y + e.y, 2.8, 2.8));
        for x in [-14.0, -6.0] {
            p.fill(GOLD, &ell(x, -12.0, 2.0, 2.0));
        }
        // the horn sings along
        let beat = if plays { bounce(t * 1.25) } else { 0.0 };
        let k = 1.0 + beat * 0.08;
        p.at(-8.0, -42.0, beat * 0.09 - 0.1, k, k, |p| {
            let horn = p.sh1(
                color,
                2.4,
                blob(
                    &[
                        (-3.0, 3.0),
                        (4.0, -4.0),
                        (14.0, -26.0),
                        (31.0, -16.0),
                        (28.0, 6.0),
                        (6.0, 4.0),
                    ],
                    0.1,
                ),
            );
            p.shade(dim, &horn, &ell(14.0, 6.0, 18.0, 7.0));
            p.at(23.0, -11.0, 0.42, 1.0, 1.0, |p| {
                p.sh1(color, 2.3, {
                    let points: Vec<(f32, f32)> = (0..16)
                        .map(|i| {
                            let (s, c) = trig::sin_cos(i as f32 * TAU / 16.0);
                            let r = if i % 2 == 0 { 1.0 } else { 0.86 };
                            (c * 11.0 * r, s * 18.0 * r)
                        })
                        .collect();
                    blob(&points, 0.2)
                });
                p.fill(MOUTH, &ell(1.0, 0.0, 6.6, 12.0));
            });
        });
        if plays {
            for i in 0..3 {
                let u = (t * 0.5 + i as f32 / 3.0).fract();
                let fade = (u * 5.0).min(1.0).min((1.0 - u) * 4.0);
                note(
                    p,
                    26.0 + u * 20.0 + trig::sin(u * 7.0 + i as f32) * 5.0,
                    -58.0 - u * 34.0,
                    fade,
                    [GOLD, RED_L, TEAL_L][i],
                );
            }
        }
    });
    let _ = about;
}

pub fn stool(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    p.shadow(0.0, 1.0, 14.0, 4.6);
    p.sh1(STEEL_S, 1.9, rr(-12.0, -4.0, 24.0, 5.0, 2.4));
    let down = wobble(it.touched / 1.0, 3.0) * 5.0;
    coil(p, -4.0, -18.0 + down, 7.0, 0.0, 3);
    let seat = p.sh1(color, 2.2, rr(-15.0, -26.0 + down, 30.0, 9.0, 4.4));
    p.shade(dim, &seat, &rr(-16.0, -20.6 + down, 32.0, 5.0, 0.0));
    p.fill(GOLD, &ell(0.0, -22.0 + down, 2.0, 1.6));
    let _ = about;
}

pub fn garden_bot(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let t = p.t;
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    let hello = it.touched < 1.8;
    p.shadow(0.0, 0.0, 15.0, 4.6);
    let bob = bounce(t * 0.5 + about.seed as f32) * 0.8
        - if hello {
            trig::sin(it.touched * 9.0).abs() * 4.0
        } else {
            0.0
        };
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        for s in [-1.0, 1.0] {
            p.hose(
                (s * 5.0, -16.0 + bob),
                (s * 7.0, -4.0),
                13.0,
                s * 0.8,
                5.4,
                None,
            );
            p.sh1(RED, 1.7, ell(s * 8.4, -2.6, 6.4, 3.6));
        }
        // the hand with a flower for whoever comes by
        p.hose((9.0, -26.0 + bob), (19.0, -25.0), 13.0, 0.8, 4.6, None);
        daisy(p, (20.0, -24.0), 14.0, 6.4, GLOVE, None, about.seed);
        p.glove(17.0, -25.0, 0.2, 0.62, false, Hand::Fist, RED);
        let body = p.sh1(color, 2.3, rr(-11.0, -34.0 + bob, 22.0, 20.0, 5.0));
        p.shade(dim, &body, &rr(-12.0, -20.0 + bob, 24.0, 7.0, 0.0));
        p.sh1(GLOVE, 1.4, ell(0.0, -25.0 + bob, 5.0, 5.0));
        p.path(&[vec2(0.0, -25.0 + bob), vec2(2.4, -27.6 + bob)], 1.7, RED);
        let (hx, hy, an) = if hello {
            let w = trig::sin(t * 13.0);
            (-19.0 + w * 3.0, -46.0, -PI / 2.0 + w * 0.5)
        } else {
            (-16.0, -20.0 + bob, 1.9)
        };
        p.hose((-9.0, -28.0 + bob), (hx, hy), 17.0, 0.8, 4.6, None);
        p.glove(hx, hy, an, 0.62, true, Hand::Open, RED);
        // a colander for a hat
        let head = p.sh1(GLASS, 2.2, ell(0.0, -43.0 + bob, 13.0, 11.0));
        p.shade(STEEL, &head, &rr(-14.0, -38.0 + bob, 28.0, 8.0, 0.0));
        for s in [-1.0, 1.0] {
            p.eye_ink(
                s * 4.6,
                -44.0 + bob,
                3.7,
                5.0,
                (about.look.0 * f, about.look.1),
                if hello { 0.0 } else { blink(t, about.seed) },
                1.5,
            );
        }
        p.sh1(STEEL, 2.0, {
            let mut dome: Vec<Vec2> = (0..=12)
                .map(|i| {
                    let (s, c) = trig::sin_cos(PI + PI * i as f32 / 12.0);
                    vec2(c * 13.0, -49.0 + bob + s * 9.0)
                })
                .collect();
            dome.push(vec2(16.0, -48.0 + bob));
            dome.insert(0, vec2(-16.0, -48.0 + bob));
            dome
        });
        for x in [-6.0f32, 0.0, 6.0] {
            p.fill(STEEL_S, &ell(x, -53.0 + bob + x.abs() * 0.2, 1.4, 1.4));
        }
        p.sh1(RED, 1.5, ell(0.0, -59.4 + bob, 2.8, 2.8));
    });
}

// ---- From the cavern ---------------------------------------------------------------------

fn tooth(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    let out = p.sh1(
        STONE,
        2.0,
        blob(
            &[
                (x - w, y),
                (x - w * 0.7, y - h * 0.55),
                (x + w * 0.1, y - h),
                (x + w * 0.72, y - h * 0.5),
                (x + w, y),
            ],
            0.1,
        ),
    );
    p.shade(
        STONE_S,
        &out,
        &ell(x + w * 0.9, y - h * 0.3, w * 0.8, h * 0.7),
    );
    p.path(
        &[
            vec2(x - w * 0.36, y - h * 0.3),
            vec2(x - w * 0.12, y - h * 0.62),
        ],
        2.0,
        STONE_L,
    );
}

pub fn tooth_fence(p: &mut Pen, about: &About) {
    p.shadow(
        about.joins.right * 0.5,
        1.0,
        12.0 + about.joins.right * 0.5,
        4.4,
    );
    along(
        p,
        &about.joins,
        |p, from, to| {
            let mut x = if from < 0.0 { from + 6.0 } else { 14.0 };
            while x < to - 5.0 {
                if x.abs() > 8.0 {
                    let k = trig::sin(x * 1.7 + about.seed as f32 * 2.1);
                    tooth(p, x, 0.0, 6.4, 22.0 + k * 5.0);
                }
                x += 11.0;
            }
        },
        |p, far| {
            let mut y = 12.0;
            while y < far - 6.0 {
                tooth(p, 0.0, y, 6.0, 22.0 + trig::sin(y) * 4.0);
                y += 12.0;
            }
        },
    );
    tooth(p, 0.0, 1.0, 9.4, 38.0);
    wakes(p, -0.4, -15.0, 2.8, about);
}

/// Cracks with light in them.
pub fn glow_pad(p: &mut Pen, seed: u32) {
    const CRACKS: [[(f32, f32); 4]; 3] = [
        [(-16.0, -7.0), (-5.0, -3.0), (2.0, 7.0), (15.0, 9.0)],
        [(-12.0, 14.0), (-6.0, 2.0), (6.0, -2.0), (11.0, -15.0)],
        [(-15.0, 4.0), (-2.0, 6.0), (5.0, -7.0), (16.0, -5.0)],
    ];
    let crack = CRACKS[(seed % 3) as usize];
    let points: Vec<Vec2> = crack.iter().map(|&(x, y)| vec2(x, y)).collect();
    let glow = 0.5 + 0.5 * trig::sin(p.t * 1.6 + seed as f32 * 1.3);
    let [color, dark, shine] = Ore::Shard.colors();
    p.path(&points, 7.0, dark);
    p.path(&points, 3.4, mix(color, shine, glow));
    let k = if seed & 4 == 0 { 1.0 } else { -1.0 };
    for (x, y) in [(-9.0 * k, -14.0 * k), (12.0 * k, 1.0), (-4.0, 15.0 * k)] {
        p.fill(STONE_L, &ell(x, y, 3.0, 2.0));
    }
}

fn shard(p: &mut Pen, x: f32, y: f32, lean: f32, h: f32, w: f32, [color, dark, shine]: [Color; 3]) {
    p.at(x, y, lean, 1.0, 1.0, |p| {
        let out = p.sh1(
            color,
            2.0,
            poly(&[
                (-w, 2.0),
                (-w, -h * 0.72),
                (-w * 0.1, -h),
                (w, -h * 0.66),
                (w, 2.0),
                (0.0, 5.0),
            ]),
        );
        p.shade(dark, &out, &rr(w * 0.24, -h, w, h * 1.2, 0.0));
        p.path(
            &[vec2(-w * 0.5, -h * 0.2), vec2(-w * 0.5, -h * 0.62)],
            2.2,
            shine,
        );
    });
}

pub fn shard_lamp(p: &mut Pen, it: &Placed, about: &About) {
    let colors = Ore::Shard.colors();
    let lit = if it.on {
        colors.map(|c| mix(c, colors[2], 0.3))
    } else {
        [
            mix(colors[0], INK, 0.35),
            mix(colors[1], INK, 0.3),
            colors[0],
        ]
    };
    if it.on && !about.on_card {
        p.fill_a(colors[2], 0.4, &ell(0.0, 2.0, 48.0, 17.0));
    }
    p.shadow(1.0, 0.0, 17.0, 5.0);
    let k = 1.0 + trig::sin(p.t * 1.8 + about.seed as f32) * 0.02;
    p.at(0.0, -14.0, 0.0, 1.0, k, |p| {
        shard(p, -8.0, 0.0, -0.4, 24.0, 5.0, lit);
        shard(p, 8.0, 0.0, 0.42, 26.0, 5.4, lit);
        shard(p, 0.0, 0.0, 0.02, 44.0, 8.0, lit);
        let open = if it.on { blink(p.t, about.seed) } else { 0.0 };
        for s in [-1.0, 1.0] {
            p.eye_ink(s * 3.4, -17.0, 3.0, 4.2, about.look, open, 1.4);
        }
    });
    if it.on {
        rays(p, 0.0, -38.0, 27.0, colors[0]);
    }
    let cup = p.sh1(
        STONE,
        2.2,
        blob(
            &[(-15.0, -16.0), (15.0, -16.0), (12.0, 1.0), (-12.0, 1.0)],
            0.1,
        ),
    );
    p.shade(STONE_S, &cup, &rr(-16.0, -6.0, 32.0, 8.0, 0.0));
    for x in [-8.0, 0.0, 8.0] {
        p.fill(STONE_L, &ell(x, -11.0, 2.0, 1.4));
    }
}

pub fn brazier(p: &mut Pen, it: &Placed, about: &About) {
    let t = p.t;
    if it.on && !about.on_card {
        p.fill_a(FLAME, 0.26, &ell(0.0, 2.0, 50.0, 18.0));
    }
    p.shadow(1.0, 0.0, 16.0, 5.0);
    for x in [-1.0, 1.0] {
        p.line(
            &[(x * 7.0, -16.0), (x * 11.0, -8.0), (x * 14.0, 0.0)],
            7.0,
            INK,
        );
        p.line(
            &[(x * 7.0, -16.0), (x * 11.0, -8.0), (x * 14.0, 0.0)],
            3.0,
            STEEL_S,
        );
    }
    if it.on {
        let tall = pop(it.touched / 0.35) * (1.0 + trig::sin(t * 11.0) * 0.07);
        let lick = trig::sin(t * 7.0) * 3.0;
        p.at(0.0, -24.0, 0.0, 1.0, tall, |p| {
            p.sh1(
                FLAME,
                2.2,
                blob(
                    &[
                        (-13.0, 0.0),
                        (-12.0, -13.0),
                        (-6.0 + lick * 0.4, -20.0),
                        (lick, -34.0),
                        (6.0 + lick * 0.4, -20.0),
                        (12.0, -12.0),
                        (13.0, 0.0),
                    ],
                    0.13,
                ),
            );
            p.fill(
                FLAME_L,
                &blob(
                    &[
                        (-7.0, 0.0),
                        (-6.0, -9.0),
                        (lick * 0.6, -21.0),
                        (6.0, -9.0),
                        (7.0, 0.0),
                    ],
                    0.13,
                ),
            );
            face(p, 0.0, -10.0, 2.7, about, 1.0);
        });
    } else if it.touched < 3.0 {
        puffs(p, 0.0, -30.0, 2, 5.0, 24.0);
    }
    for (x, r) in [(-8.0, 6.0), (8.0, 6.0), (0.0, 7.0)] {
        let [color, dark, _] = Ore::Ember.colors();
        p.sh1(
            if it.on { color } else { dark },
            1.7,
            ell(x, -24.0, r, r * 0.8),
        );
    }
    let bowl = p.sh1(
        STEEL_S,
        2.3,
        blob(
            &[(-18.0, -23.0), (18.0, -23.0), (10.0, -11.0), (-10.0, -11.0)],
            0.14,
        ),
    );
    p.shade(STONE_S, &bowl, &rr(-20.0, -16.0, 40.0, 8.0, 0.0));
    p.sh1(STEEL, 1.8, rr(-20.0, -25.0, 40.0, 5.0, 2.4));
}

pub fn glow_caps(p: &mut Pen, it: &Placed, about: &About) {
    let giggle = wobble(it.touched / 1.6, 5.0) * 0.16;
    p.at(0.0, 0.0, giggle, 0.86, 0.86, |p| {
        crate::cave_art::mushrooms(p, about.seed)
    });
    if it.touched < 1.4 {
        for i in 0..6 {
            let u = (it.touched / 1.4).min(1.0);
            let a = -PI * (0.12 + 0.152 * i as f32);
            let at = vec2(0.0, -40.0) + Vec2::from_angle(a) * (16.0 + 34.0 * ease(u));
            let r = 3.4 * (1.0 - u);
            p.fill(Color::hex(0xb8f0d8), &ell(at.x, at.y, r, r));
        }
    }
}

pub fn curl_spring(p: &mut Pen, it: &Placed, about: &About) {
    let [color, dark, shine] = Ore::Curl.colors();
    p.shadow(1.0, 0.0, 16.0, 5.0);
    let rock = p.sh1(
        STONE,
        2.1,
        blob(
            &[(-14.0, 1.0), (-11.0, -9.0), (10.0, -10.0), (14.0, 1.0)],
            0.13,
        ),
    );
    p.shade(STONE_S, &rock, &rr(-16.0, -3.0, 32.0, 6.0, 0.0));
    let boing = wobble(it.touched / 2.0, 5.0);
    let top = -36.0 + boing * 22.0 + trig::sin(p.t * 1.9 + about.seed as f32) * 1.4;
    let bow = trig::sin(p.t * 1.2 + about.seed as f32) * 2.0;
    let n = 8;
    let points: Vec<Vec2> = (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            vec2(
                if i % 2 == 0 { -6.0 } else { 6.0 } * (1.0 - u * 0.3) + bow * u,
                -9.0 + (top + 9.0) * u,
            )
        })
        .collect();
    p.path(&points, 8.4, INK);
    p.path(&points, 4.4, dark);
    p.at(bow, top - 14.0, boing * 0.3, 1.0, 1.0, |p| {
        let ball = p.sh1(color, 2.3, ell(0.0, 0.0, 16.0, 16.0));
        p.shade(dark, &ball, &ell(8.0, 11.0, 14.0, 8.0));
        let swirl: Vec<(f32, f32)> = (0..9)
            .map(|i| {
                let a = 0.4 + i as f32 * 0.62;
                let (s, c) = trig::sin_cos(a);
                let r = 14.4 - i as f32 * 0.9;
                (c * r, s * r)
            })
            .collect();
        p.line(&swirl, 2.6, dark);
        p.fill(shine, &ell_r(-7.4, -9.0, 4.4, 2.4, -0.7));
        let open = if it.touched < 1.2 { 0.0 } else { 1.0 };
        face(p, 0.0, -1.0, 3.2, about, open);
        if it.touched < 1.2 {
            p.grin(0.0, 5.0, 4.0, 1.4);
        } else {
            p.smile(0.0, 6.6, 3.0, 1.8);
        }
    });
}

pub fn geode_seat(p: &mut Pen, it: &Placed, about: &About) {
    let [color, dark, shine] = Ore::Curl.colors();
    p.shadow(0.0, 1.0, 28.0, 7.0);
    let shell = p.sh1(
        STONE,
        2.6,
        blob(
            &[
                (-26.0, 0.0),
                (-29.0, -20.0),
                (-20.0, -42.0),
                (0.0, -50.0),
                (20.0, -42.0),
                (29.0, -20.0),
                (26.0, 0.0),
            ],
            0.15,
        ),
    );
    p.shade(STONE_S, &shell, &ell(24.0, -14.0, 14.0, 26.0));
    // lined with pink splinters that all point to whoever sits there
    p.sh1(dark, 1.8, ell(0.0, -22.0, 21.0, 21.0));
    for i in 0..9 {
        let a = -PI * (0.02 + 0.12 * i as f32);
        let way = Vec2::from_angle(a);
        let at = vec2(0.0, -21.0) + way * 20.0;
        let glint = trig::sin(p.t * 2.0 + i as f32 * 1.9) > 0.8;
        let side = vec2(-way.y, way.x) * 3.6;
        p.fill(
            if glint { shine } else { color },
            &[at + side, at - way * 9.0, at - side],
        );
    }
    let seat = p.sh1(
        PLUM,
        2.2,
        rr(
            -21.0,
            -20.0 + wobble(it.touched / 0.8, 2.0) * 3.0,
            42.0,
            12.0,
            6.0,
        ),
    );
    p.shade(
        Color::hex(0x6d4c84),
        &seat,
        &rr(-22.0, -13.0, 44.0, 6.0, 0.0),
    );
    let front = p.sh1(
        STONE,
        2.2,
        blob(
            &[(-27.0, -9.0), (27.0, -9.0), (24.0, 2.0), (-24.0, 2.0)],
            0.1,
        ),
    );
    p.shade(STONE_S, &front, &rr(-28.0, -3.0, 56.0, 6.0, 0.0));
    let _ = about;
}

pub fn gong(p: &mut Pen, it: &Placed, about: &About) {
    let [color, dark, shine] = Ore::Shard.colors();
    p.shadow(0.0, 1.0, 28.0, 6.0);
    p.sh1(STONE, 2.3, rr(-27.0, -72.0, 54.0, 9.0, 4.0));
    p.fill(STONE_L, &rr(-22.0, -70.4, 26.0, 2.4, 1.2));
    let swing = wobble(it.touched / 2.4, 5.0);
    p.at(0.0, -64.0, swing * 0.22, 1.0 + swing * 0.06, 1.0, |p| {
        for x in [-9.0, 9.0] {
            p.path(&[vec2(x, 0.0), vec2(x * 1.2, 12.0)], 2.6, INK);
        }
        let disk = p.sh1(color, 2.6, ell(0.0, 27.0, 19.0, 19.0));
        p.shade(dark, &disk, &ell(8.0, 40.0, 20.0, 9.0));
        p.fill(dark, &ell(0.0, 27.0, 13.4, 13.4));
        p.fill(color, &ell(0.0, 27.0, 11.6, 11.6));
        p.fill(shine, &ell_r(-10.0, 15.6, 5.0, 2.4, -0.7));
        let open = if it.touched < 1.4 { 0.0 } else { 1.0 };
        face(p, 0.0, 25.0, 3.2, about, open);
        if it.touched < 1.4 {
            p.oh(0.0, 32.0, 6.0, 3.0);
        } else {
            p.smile(0.0, 33.0, 3.4, 1.8);
        }
    });
    for x in [-24.0, 24.0] {
        let post = p.sh1(STONE, 2.2, rr(x - 5.0, -72.0, 10.0, 72.0, 4.0));
        p.shade(STONE_S, &post, &rr(x + 0.6, -72.0, 6.0, 74.0, 0.0));
        p.sh1(STONE, 2.0, rr(x - 8.0, -5.0, 16.0, 7.0, 3.0));
    }
    if it.touched < 1.2 {
        // it can be seen as well as heard
        let u = it.touched / 1.2;
        for i in 0..3 {
            let r = 26.0 + (u * 30.0 + i as f32 * 9.0);
            for s in [0.0, PI] {
                let arc: Vec<Vec2> = (0..=6)
                    .map(|k| vec2(0.0, -37.0) + Vec2::from_angle(s - 0.45 + 0.15 * k as f32) * r)
                    .collect();
                p.path(&arc, 3.0 * (1.0 - u), color);
            }
        }
    }
}

// ---- Of a fair ---------------------------------------------------------------------------

/// A pole with a stripe that winds up it.
fn candy_pole(p: &mut Pen, x: f32, y: f32, h: f32, w: f32, color: Color) {
    let pole = p.sh1(GLOVE, 2.0, rr(x - w, y - h, w * 2.0, h, w * 0.6));
    let mut k = 4.0;
    while k < h + w * 2.0 {
        let c = y - k;
        p.shade(
            color,
            &pole,
            &poly(&[
                (x - w, c + w),
                (x + w, c - w),
                (x + w, c - w + 4.6),
                (x - w, c + w + 4.6),
            ]),
        );
        k += 11.0;
    }
}

pub fn candy_fence(p: &mut Pen, (color, dim): Coat, about: &About) {
    p.shadow(
        about.joins.right * 0.5,
        1.0,
        9.0 + about.joins.right * 0.5,
        3.6,
    );
    along(
        p,
        &about.joins,
        |p, from, to| {
            let n = if to - from > 40.0 { 3 } else { 2 };
            let wide = (to - from) / n as f32;
            for i in 0..n {
                // a ribbon hung in bows
                let (a, b) = (from + wide * i as f32, from + wide * (i + 1) as f32);
                let flap = trig::sin(p.t * 2.0 + i as f32 + about.seed as f32) * 0.8;
                let cloth = p.sh1(
                    if i % 2 == 0 { color } else { GLOVE },
                    1.8,
                    blob(
                        &[
                            (a, -26.0),
                            (b, -26.0),
                            (b - 2.0, -19.0),
                            ((a + b) / 2.0, -10.0 + flap),
                            (a + 2.0, -19.0),
                        ],
                        0.1,
                    ),
                );
                if i % 2 == 0 {
                    p.shade(dim, &cloth, &ell((a + b) / 2.0, -9.0, wide * 0.4, 4.6));
                }
            }
            p.path(&[vec2(from, -26.0), vec2(to, -26.0)], 5.0, INK);
            p.path(&[vec2(from, -26.0), vec2(to, -26.0)], 1.9, GOLD);
        },
        |p, far| {
            p.path(&[vec2(0.0, -26.0), vec2(0.0, far - 26.0)], 7.4, INK);
            p.path(&[vec2(0.0, -26.0), vec2(0.0, far - 26.0)], 3.6, color);
        },
    );
    candy_pole(p, 0.0, 1.0, 31.0, 4.4, color);
    p.sh1(GOLD, 1.9, ell(0.0, -33.0, 6.0, 6.0));
    if about.near > 0.05 {
        wakes(p, 0.0, -33.4, 2.2, about);
    }
}

pub fn checker_pad(p: &mut Pen, color: Color) {
    for (x, y) in [(-21.0, -21.0), (0.0, 0.0)] {
        p.fill(color, &rr(x, y, 21.0, 21.0, 3.0));
    }
}

pub fn flag_pole(p: &mut Pen, (color, dim): Coat, about: &About) {
    p.shadow(1.0, 0.0, 12.0, 4.0);
    p.sh1(
        dim,
        2.0,
        blob(&[(-11.0, 2.0), (-6.0, -7.0), (6.0, -7.0), (11.0, 2.0)], 0.1),
    );
    candy_pole(p, 0.0, -3.0, 84.0, 3.6, color);
    let t = p.t * 3.0 + about.seed as f32;
    let wave = |x: f32| trig::sin(t - x * 0.16) * x * 0.1;
    let mut flag = Vec::new();
    for x in [0.0, 8.0, 16.0, 24.0] {
        flag.push(vec2(4.0 + x, -86.0 + x * 0.14 + wave(x)));
    }
    flag.push(vec2(34.0, -79.0 + wave(30.0)));
    for x in [24.0, 16.0, 8.0, 0.0] {
        flag.push(vec2(4.0 + x, -70.0 - x * 0.2 + wave(x)));
    }
    p.sh1(color, 2.0, flag);
    p.fill(CREAM, &star(12.0, -78.0 + wave(9.0), 4.6, 5, 0.0));
    p.sh1(GOLD, 1.9, ell(0.0, -90.0, 5.4, 5.4));
}

pub fn parasol(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    p.shadow(0.0, 2.0, 40.0, 12.0);
    for s in [-1.0, 1.0] {
        p.sh1(dim, 2.0, rr(s * 29.0 - 8.0, -13.0, 16.0, 15.0, 3.0));
        p.sh1(color, 2.0, ell(s * 29.0, -14.0, 10.0, 4.6));
    }
    p.path(&[vec2(0.0, 4.0), vec2(0.0, -92.0)], 8.0, INK);
    p.path(&[vec2(0.0, 4.0), vec2(0.0, -92.0)], 4.0, WOOD);
    // the cloth hangs in folds
    let mut cloth: Vec<(f32, f32)> = vec![(-25.0, -26.0), (25.0, -26.0)];
    for i in 0..=8 {
        let x = 24.0 - i as f32 * 6.0;
        cloth.push((
            x,
            if i % 2 == 0 { -7.0 } else { -11.0 } + (1.0 - (x / 24.0) * (x / 24.0)) * 6.0,
        ));
    }
    let out = p.sh1(GLOVE, 2.2, blob(&cloth, 0.08));
    p.shade(GLOVE_S, &out, &rr(-30.0, -13.0, 60.0, 14.0, 0.0));
    p.sh1(GLOVE, 2.2, ell(0.0, -26.0, 25.0, 9.0));
    p.path(&[vec2(0.0, -26.0), vec2(0.0, -40.0)], 8.0, INK);
    p.path(&[vec2(0.0, -26.0), vec2(0.0, -40.0)], 4.0, WOOD);
    let pour = if it.touched < 1.8 {
        ease(it.touched * 3.0) * (1.0 - ease((it.touched - 1.3) * 2.4))
    } else {
        0.0
    };
    // two cups, and the pot
    for x in [-14.0, 15.0] {
        p.sh1(
            RED_L,
            1.6,
            blob(
                &[
                    (x - 4.6, -31.0),
                    (x + 4.6, -31.0),
                    (x + 3.0, -24.6),
                    (x - 3.0, -24.6),
                ],
                0.1,
            ),
        );
        if it.touched < 6.0 || about.near > 0.3 {
            let u = (p.t * 0.7 + x).rem_euclid(1.0);
            p.line(
                &[
                    (x, -33.0 - u * 4.0),
                    (x + 2.0, -37.0 - u * 5.0),
                    (x, -41.0 - u * 6.0),
                ],
                2.0 * (1.0 - u),
                GLOVE,
            );
        }
    }
    p.at(
        7.0 - pour * 10.0,
        -28.0 - pour * 10.0,
        -pour * 0.6,
        0.8,
        0.8,
        |p| {
            p.line(&[(-8.0, -5.0), (-14.0, -8.0), (-16.0, -12.0)], 5.4, INK);
            p.line(&[(-8.0, -5.0), (-14.0, -8.0), (-16.0, -12.0)], 2.2, color);
            p.line(&[(8.0, -9.0), (14.0, -7.0), (8.0, -3.0)], 3.4, INK);
            let pot = p.sh1(color, 2.0, ell(0.0, -6.0, 9.4, 7.6));
            p.shade(dim, &pot, &ell(2.0, -1.0, 9.0, 4.0));
            p.sh1(GOLD, 1.4, ell(0.0, -14.4, 2.2, 2.0));
        },
    );
    // the canopy, one gore after the other
    let sway = trig::sin(p.t * 0.9 + about.seed as f32) * 0.03 + about.lean;
    p.at(0.0, -88.0, sway, 1.0, 1.0, |p| {
        const N: usize = 6;
        let edge = |i: usize| -44.0 + 88.0 * i as f32 / N as f32;
        let mut rim: Vec<Vec2> = (0..=16)
            .map(|i| {
                let u = i as f32 / 16.0;
                vec2(-44.0 + 88.0 * u, 16.0 - 26.0 * trig::sin(u * PI))
            })
            .collect();
        for i in (0..N).rev() {
            for k in 1..=4 {
                let u = k as f32 / 4.0;
                let x = edge(i + 1) + (edge(i) - edge(i + 1)) * u;
                rim.push(vec2(x, 16.0 + trig::sin(u * PI) * 6.0));
            }
        }
        p.fill(INK, &grown(&rim, 2.4));
        for i in 0..N {
            let ink = if i % 2 == 0 { color } else { GLOVE };
            let curve = |k: usize, u: f32| {
                let x = edge(k) * trig::sin(u * PI / 2.0);
                vec2(x, -10.0 + 26.0 * (1.0 - trig::cos(u * PI / 2.0)))
            };
            let mut gore: Vec<Vec2> = (0..=5).map(|k| curve(i, k as f32 / 5.0)).collect();
            for k in 1..4 {
                let u = k as f32 / 4.0;
                let x = edge(i) + (edge(i + 1) - edge(i)) * u;
                gore.push(vec2(x, 16.0 + trig::sin(u * PI) * 6.0));
            }
            gore.extend((0..=5).rev().map(|k| curve(i + 1, k as f32 / 5.0)));
            p.fill(ink, &gore);
        }
        p.sh1(GOLD, 1.9, ell(0.0, -13.0, 4.6, 4.6));
    });
}

pub fn balloons(p: &mut Pen, (color, _): Coat, it: &Placed, about: &About) {
    let t = p.t + about.seed as f32 * 0.7;
    p.shadow(0.0, 0.0, 10.0, 3.6);
    let boop = wobble(it.touched / 1.6, 3.0);
    let knot = vec2(0.0, -12.0);
    let places = [
        (-17.0, -72.0, GOLD),
        (18.0, -76.0, TEAL_L),
        (0.0, -92.0, color),
    ];
    let float = |i: usize| {
        let sway = trig::sin(t * 1.1 + i as f32 * 2.0) * 3.0;
        let up = trig::sin(t * 1.7 + i as f32) * 1.6 + boop * if i == 2 { 12.0 } else { -5.0 };
        (sway, up, sway * 0.03 + boop * 0.3)
    };
    for (i, &(x, y, _)) in places.iter().enumerate() {
        // up to the balloon's own knot, however it leans
        let (sway, up, lean) = float(i);
        let (s, c) = trig::sin_cos(lean);
        let end = (x + sway - s * 16.0, y + up + c * 16.0 * (1.0 - boop * 0.14));
        p.line(
            &[(knot.x, knot.y), (x * 0.4 - sway, y * 0.5), end],
            1.9,
            INK,
        );
    }
    for (i, (x, y, ink)) in places.into_iter().enumerate() {
        let (sway, up, lean) = float(i);
        p.at(
            x + sway,
            y + up,
            lean,
            1.0 + boop * 0.14,
            1.0 - boop * 0.14,
            |p| {
                p.sh1(ink, 1.7, poly(&[(-3.6, 19.0), (3.6, 19.0), (0.0, 14.0)]));
                let ball = p.sh1(
                    ink,
                    2.2,
                    blob(
                        &[
                            (0.0, -17.0),
                            (14.0, -5.0),
                            (8.0, 11.0),
                            (0.0, 15.6),
                            (-8.0, 11.0),
                            (-14.0, -5.0),
                        ],
                        0.18,
                    ),
                );
                p.shade(mix(ink, INK, 0.16), &ball, &ell(8.0, 8.0, 9.0, 10.0));
                p.fill(GLOVE, &ell_r(-6.0, -8.6, 2.6, 4.6, 0.5));
                let glad = it.touched < 1.2;
                face(p, 1.0, 0.0, 2.6, about, if glad { 0.0 } else { 1.0 });
                p.smile(1.0, 6.0, 2.8, if glad { 3.0 } else { 1.6 });
            },
        );
    }
    crate::folk_art::cog(p, 0.0, -7.0, 0.1, 0.92);
}

pub fn popcorn(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    let t = p.t;
    p.shadow(0.0, 1.0, 38.0, 7.0);
    let pops = it.touched < 3.0;
    let shiver = if pops { trig::sin(t * 36.0) * 0.6 } else { 0.0 };
    p.at(shiver, 0.0, 0.0, f, 1.0, |p| {
        p.line(&[(24.0, -28.0), (36.0, -31.0), (40.0, -30.0)], 6.4, INK);
        p.line(&[(24.0, -28.0), (36.0, -31.0), (40.0, -30.0)], 2.8, WOOD);
        p.path(&[vec2(20.0, -8.0), vec2(20.0, 0.0)], 6.6, INK);
        for x in [-23.0, 23.0] {
            p.path(&[vec2(x, -30.0), vec2(x, -72.0)], 6.0, INK);
            p.path(&[vec2(x, -30.0), vec2(x, -72.0)], 2.4, GOLD);
        }
        // the glass, and what is piled up in it
        p.sh1(GLASS, 2.0, rr(-20.0, -62.0, 40.0, 32.0, 3.0));
        let heap = [
            (-14.0, -34.0),
            (-5.0, -35.0),
            (5.0, -34.0),
            (14.0, -35.0),
            (-9.0, -41.0),
            (1.0, -42.0),
            (10.0, -41.0),
            (-3.0, -47.0),
            (5.0, -46.0),
        ];
        for (i, (x, y)) in heap.into_iter().enumerate() {
            let hop = if pops {
                trig::sin(t * 17.0 + i as f32 * 2.3).max(0.0) * 5.0
            } else {
                0.0
            };
            kernel(p, x, y - hop, 1.0, i as u32);
        }
        let body = p.sh1(color, 2.4, rr(-25.0, -31.0, 50.0, 25.0, 4.0));
        for i in 0..3 {
            p.shade(
                GLOVE,
                &body,
                &rr(-17.0 + i as f32 * 14.0, -31.0, 7.0, 26.0, 0.0),
            );
        }
        p.shade(dim, &body, &rr(-26.0, -10.0, 52.0, 6.0, 0.0));
        p.sh1(TIRE, 2.0, ell(-14.0, -8.0, 9.6, 9.6));
        p.fill(GOLD, &ell(-14.0, -8.0, 6.6, 6.6));
        for i in 0..4 {
            let e = Vec2::from_angle(i as f32 * PI / 4.0) * 7.0;
            p.path(&[vec2(-14.0, -8.0) - e, vec2(-14.0, -8.0) + e], 1.7, INK);
        }
        crate::town_art::awning(p, 0.0, -80.0, 58.0, 14.0, color, GLOVE);
        if pops {
            for i in 0..5 {
                let u = (it.touched * 0.9 + i as f32 * 0.2).fract();
                let way = (i as f32 - 2.0) * 15.0;
                kernel(
                    p,
                    way * u * 1.4,
                    -72.0 - trig::sin(u * PI) * 40.0 + u * 40.0,
                    1.1 * (1.0 - u * 0.4),
                    i,
                );
            }
        }
    });
    let _ = about;
}

fn kernel(p: &mut Pen, x: f32, y: f32, s: f32, seed: u32) {
    let k = seed as f32;
    let out: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let (sn, c) = trig::sin_cos(i as f32 * TAU / 6.0 + k);
            let r = if i % 2 == 0 { 5.6 } else { 3.8 } * s;
            (x + c * r, y + sn * r)
        })
        .collect();
    p.sh1(
        if seed.is_multiple_of(3) {
            GOLD_L
        } else {
            GLOVE
        },
        1.4,
        blob(&out, 0.22),
    );
}

pub fn striker(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    p.shadow(0.0, 1.0, 26.0, 6.0);
    let u = it.touched;
    // the hammer comes down, the puck goes up, rings the bell and drops
    let swing = keys(
        u,
        &[
            (0.0, [0.0]),
            (0.16, [-0.7]),
            (0.3, [1.15]),
            (0.8, [1.15]),
            (1.3, [0.0]),
        ],
    )[0];
    let high = keys(
        u,
        &[(0.28, [0.0]), (0.72, [1.0]), (0.8, [1.0]), (1.5, [0.0])],
    )[0];
    let rings = if u > 0.7 {
        wobble((u - 0.7) / 1.4, 7.0)
    } else {
        0.0
    };
    let board = p.sh1(color, 2.6, rr(-11.0, -112.0, 22.0, 108.0, 5.0));
    p.shade(dim, &board, &rr(5.0, -112.0, 8.0, 110.0, 0.0));
    p.sh1(NIGHT, 1.6, rr(-3.4, -104.0, 6.8, 92.0, 3.0));
    for i in 0..5 {
        let y = -26.0 - i as f32 * 18.0;
        let lit = high * 92.0 > -12.0 - y;
        p.fill(
            if lit { GOLD_L } else { GLOVE },
            &star(-7.0, y, 3.0, 5, 0.0),
        );
        p.fill(if lit { GOLD_L } else { GLOVE }, &star(7.4, y, 3.0, 5, 0.0));
    }
    p.sh1(RED, 1.8, rr(-7.0, -20.0 - high * 82.0, 14.0, 8.0, 3.0));
    // the bell, whose face is glad of it
    p.at(0.0, -112.0, rings * 0.4, 1.0, 1.0, |p| {
        p.sh1(GOLD_S, 1.6, ell(rings * 6.0, 3.0, 3.6, 3.6));
        let bell = p.sh1(
            GOLD,
            2.3,
            blob(
                &[
                    (-15.0, 1.0),
                    (-10.0, -14.0),
                    (0.0, -20.0),
                    (10.0, -14.0),
                    (15.0, 1.0),
                ],
                0.12,
            ),
        );
        p.shade(GOLD_S, &bell, &ell(8.0, -3.0, 9.0, 9.0));
        let glad = (0.7..2.2).contains(&u);
        face(p, 0.0, -9.0, 2.7, about, if glad { 0.0 } else { 1.0 });
        p.smile(0.0, -3.4, 2.6, if glad { 2.6 } else { 1.4 });
    });
    if (0.7..1.3).contains(&u) {
        rays(p, 0.0, -120.0, 24.0, GOLD);
    }
    let base = p.sh1(dim, 2.3, rr(-24.0, -12.0, 48.0, 13.0, 4.0));
    p.shade(color, &base, &rr(-25.0, -13.0, 50.0, 6.0, 0.0));
    p.sh1(
        GOLD_L,
        1.8,
        rr(
            9.0,
            -16.0 + if (0.3..0.5).contains(&u) { 3.0 } else { 0.0 },
            15.0,
            5.0,
            2.0,
        ),
    );
    p.at(35.0, -4.0, -0.3 - swing, 1.0, 1.0, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -28.0)], 6.4, INK);
        p.path(&[vec2(0.0, 0.0), vec2(0.0, -28.0)], 2.8, WOOD);
        let head = p.sh1(WOOD, 2.0, rr(-11.0, -38.0, 22.0, 12.0, 3.0));
        p.shade(WOOD_S, &head, &rr(-12.0, -31.0, 24.0, 6.0, 0.0));
        p.fill(RED, &rr(-9.0, -37.4, 3.4, 11.0, 0.6));
        p.fill(RED, &rr(5.6, -37.4, 3.4, 11.0, 0.6));
    });
}

pub fn carousel(p: &mut Pen, (color, dim): Coat, it: &Placed, about: &About) {
    let t = p.t;
    p.shadow(0.0, 5.0, 53.0, 20.0);
    p.sh1(dim, 2.5, ell(0.0, 3.0, 47.0, 18.0));
    let floor = p.sh1(color, 2.5, ell(0.0, -4.0, 47.0, 18.0));
    p.shade(GLOVE, &floor, &ell(0.0, -5.0, 40.0, 14.0));
    for i in 0..8 {
        let (s, c) = trig::sin_cos(i as f32 * TAU / 8.0 + 0.3);
        if s > 0.1 {
            p.fill(GOLD_L, &ell(c * 45.0, 4.0 + s * 15.4, 2.2, 2.2));
        }
    }
    let turn = t * 0.45 + whirl(it, 5.0, 2.0);
    let riders = [
        Crop::Melon,
        Crop::Berry,
        Crop::Vine,
        Crop::Root,
        Crop::Melon,
        Crop::Berry,
    ];
    let mut order: Vec<(f32, usize)> = (0..riders.len())
        .map(|i| {
            let a = turn + i as f32 * TAU / riders.len() as f32;
            (trig::sin(a), i)
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ride = |p: &mut Pen, (s, i): (f32, usize)| {
        let c = trig::cos(turn + i as f32 * TAU / riders.len() as f32);
        let (x, y) = (c * 34.0, -4.0 + s * 11.0);
        let up = trig::sin(turn * 4.0 + i as f32 * 2.1) * 5.0;
        let k = 0.86 + s * 0.1;
        p.path(&[vec2(x, y), vec2(x, -78.0 + s * 4.0)], 4.8, INK);
        p.path(&[vec2(x, y), vec2(x, -78.0 + s * 4.0)], 2.0, GOLD);
        p.at(x, y - 16.0 - up, 0.0, k, k, |p| {
            picked(p, riders[i]);
            face(p, 0.0, -10.0, 2.4, about, 1.0);
        });
    };
    for &it in order.iter().filter(|o| o.0 <= 0.0) {
        ride(p, it);
    }
    let pole = p.sh1(CREAM, 2.2, rr(-8.0, -80.0, 16.0, 76.0, 3.0));
    p.shade(GLOVE_S, &pole, &rr(2.0, -80.0, 8.0, 78.0, 0.0));
    for y in [-58.0, -30.0] {
        p.sh1(GOLD_L, 1.7, star(0.0, y, 6.4, 5, 0.0));
    }
    for &it in order.iter().filter(|o| o.0 > 0.0) {
        ride(p, it);
    }
    // the roof: a cone of eight gores that go round with the rest
    const N: usize = 8;
    let rim = |a: f32| {
        let (s, c) = trig::sin_cos(a);
        vec2(c * 48.0, -78.0 + s * 12.0)
    };
    let top = vec2(0.0, -106.0);
    let mut roof: Vec<Vec2> = (0..=16).map(|i| rim(PI * i as f32 / 16.0)).collect();
    roof.push(top);
    p.fill(INK, &grown(&roof, 2.6));
    p.fill(dim, &roof);
    for i in 0..N * 2 {
        let a = (turn + i as f32 * TAU / (N * 2) as f32).rem_euclid(TAU);
        let b = (a + TAU / (N * 2) as f32).min(PI);
        if a >= PI {
            // one that comes in at the right end shows its last bit
            let b = a + TAU / (N * 2) as f32 - TAU;
            if b > 0.0 {
                let ink = if i % 2 == 0 { color } else { GLOVE };
                p.fill(ink, &[top, rim(b), rim(0.0)]);
            }
            continue;
        }
        let ink = if i % 2 == 0 { color } else { GLOVE };
        p.fill(ink, &[top, rim(b), rim((a + b) / 2.0), rim(a)]);
    }
    for i in 0..=10 {
        let q = rim(PI * i as f32 / 10.0);
        p.sh1(GOLD, 1.5, ell(q.x, q.y + 2.0, 3.6, 3.6));
    }
    p.path(&[top, top - vec2(0.0, 9.0)], 3.4, INK);
    let flap = trig::sin(t * 4.0) * 2.0;
    p.sh1(
        RED,
        1.6,
        poly(&[(0.0, -115.0), (14.0, -111.0 + flap), (0.0, -107.0)]),
    );
}

// ---- Keepsakes ---------------------------------------------------------------------------

/// A stone to stand something fine on.
fn plinth(p: &mut Pen, w: f32, h: f32) {
    p.shadow(1.0, 1.0, w + 4.0, 5.0);
    let block = p.sh1(ROCK, 2.3, rr(-w, -h, w * 2.0, h, 3.0));
    p.shade(
        ROCK_S,
        &block,
        &rr(-w - 1.0, -h * 0.4, w * 2.0 + 2.0, h, 0.0),
    );
    p.sh1(ROCK, 2.0, rr(-w - 3.0, -h - 3.0, w * 2.0 + 6.0, 6.0, 2.4));
}

fn glint(p: &mut Pen, x: f32, y: f32, seed: u32) {
    let u = (p.t * 0.4 + seed as f32 * 0.37).fract() * 5.0;
    if u < 1.0 {
        let r = trig::sin(u * PI) * 9.0;
        let out: Vec<Vec2> = (0..8)
            .map(|i| {
                vec2(x, y)
                    + Vec2::from_angle(i as f32 * PI / 4.0) * if i % 2 == 0 { r } else { r * 0.24 }
            })
            .collect();
        p.fill(GLOVE, &out);
    }
}

pub fn gold_plow(p: &mut Pen, it: &Placed, about: &About) {
    plinth(p, 23.0, 14.0);
    p.sh1(GOLD_L, 1.4, rr(-10.0, -10.0, 20.0, 7.0, 2.0));
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    let ring = wobble(it.touched / 1.0, 3.0) * 0.07;
    p.at(0.0, -15.0, ring, f, 1.0, |p| {
        // two handles to walk behind
        for (dx, dy, color) in [(5.0, -3.0, WOOD_S), (0.0, 0.0, WOOD)] {
            let bar = [
                (-4.0 + dx, -8.0 + dy),
                (-18.0 + dx, -24.0 + dy),
                (-31.0 + dx, -34.0 + dy),
            ];
            p.line(&bar, 8.0, INK);
            p.line(&bar, 4.0, color);
            let grip = [bar[2], (-37.0 + dx, -35.0 + dy)];
            p.line(&grip, 9.0, INK);
            p.line(&grip, 5.0, RED);
        }
        // the beam out in front, with its hook
        let beam = [(-8.0, -12.0), (8.0, -27.0), (31.0, -24.0)];
        p.line(&beam, 9.0, INK);
        p.line(&beam, 5.0, WOOD);
        p.path(&[vec2(31.0, -24.0), vec2(35.0, -18.0)], 3.4, INK);
        // one big golden blade
        let blade = p.sh1(
            GOLD,
            2.4,
            blob(
                &[
                    (-15.0, -19.0),
                    (-1.0, -21.0),
                    (9.0, -11.0),
                    (25.0, 0.0),
                    (4.0, 1.0),
                    (-9.0, -4.0),
                ],
                0.12,
            ),
        );
        p.shade(GOLD_S, &blade, &rr(-20.0, -5.0, 50.0, 10.0, 0.0));
        p.line(&[(-9.0, -15.0), (0.0, -14.0), (8.0, -6.4)], 2.6, GOLD_L);
    });
    glint(p, 6.0 * f, -30.0, about.seed);
}

pub fn pie_stand(p: &mut Pen, it: &Placed, about: &About) {
    plinth(p, 13.0, 12.0);
    let post = p.sh1(
        CREAM,
        2.1,
        blob(
            &[(-7.0, -13.0), (-4.0, -24.0), (4.0, -24.0), (7.0, -13.0)],
            0.1,
        ),
    );
    p.shade(GLOVE_S, &post, &rr(1.0, -26.0, 10.0, 16.0, 0.0));
    p.sh1(CREAM, 2.1, ell(0.0, -25.0, 20.0, 5.0));
    let hop = wobble(it.touched / 0.9, 2.0) * 6.0;
    p.at(0.0, -26.0 - hop.max(0.0), hop * 0.02, 0.86, 0.86, |p| {
        crate::room_art::pie(p, 0)
    });
    puffs(
        p,
        0.0,
        -46.0,
        if it.touched < 3.0 { 4 } else { 2 },
        4.4,
        22.0,
    );
    glint(p, 14.0, -40.0, about.seed + 1);
}

pub fn stone_grump(p: &mut Pen, it: &Placed, about: &About) {
    let huff = wobble(it.touched / 1.0, 4.0) * 1.8;
    plinth(p, 23.0, 14.0);
    p.at(huff, -16.0, 0.0, 1.0, 1.0, |p| {
        for s in [-1.0, 1.0] {
            p.sh1(
                STEEL,
                1.9,
                poly(&[(s * 12.0, -50.0), (s * 24.0, -62.0), (s * 21.0, -44.0)]),
            );
            p.sh1(
                STEEL,
                1.7,
                poly(&[(s * 4.0, -53.0), (s * 9.0, -65.0), (s * 12.0, -52.0)]),
            );
        }
        let body = p.sh1(
            ROCK,
            2.6,
            blob(
                &[
                    (-23.0, 0.0),
                    (-27.0, -30.0),
                    (-18.0, -51.0),
                    (0.0, -56.0),
                    (18.0, -51.0),
                    (27.0, -30.0),
                    (23.0, 0.0),
                ],
                0.15,
            ),
        );
        p.shade(ROCK_S, &body, &ell(22.0, -14.0, 14.0, 30.0));
        // moss has found him
        p.shade(LEAF, &body, &ell(-16.0, -55.0, 13.0, 8.0));
        p.fill(Color::hex(0x9db7c4), &ell(0.0, -31.0, 17.0, 15.0));
        let cross = it.touched < 1.6;
        for s in [-1.0, 1.0] {
            p.eye_ink(
                s * 6.0,
                -34.0,
                4.4,
                4.8,
                about.look,
                if cross || about.near > 0.2 {
                    blink(p.t, about.seed).min(0.8)
                } else {
                    0.0
                },
                1.6,
            );
            let dip = if cross { 5.0 } else { 3.4 };
            p.path(
                &[
                    vec2(s * 11.6, -41.0 - dip * 0.4),
                    vec2(s * 2.0, -41.0 + dip * 0.6),
                ],
                3.6,
                INK,
            );
        }
        p.line(&[(-6.0, -23.0), (0.0, -26.0), (6.0, -23.0)], 2.4, INK);
        for s in [-1.0, 1.0] {
            p.fill(
                GLOVE,
                &poly(&[(s * 5.4, -24.0), (s * 2.0, -25.6), (s * 3.6, -29.6)]),
            );
        }
        // his arms are crossed
        for (s, y) in [(1.0, -11.0), (-1.0, -8.0)] {
            let arm = [(s * 22.0, -22.0), (s * 16.0, y + 1.0), (-s * 10.0, y)];
            p.line(&arm, 13.0, INK);
            p.line(&arm, 8.6, if s > 0.0 { ROCK_S } else { ROCK });
        }
        for k in 0..3 {
            p.sh1(GLOVE, 1.2, ell(8.0 + k as f32 * 4.4, -6.0, 2.0, 3.2));
        }
        if cross {
            puffs(p, 0.0, -58.0, 3, 5.0, 16.0);
        }
    });
}

pub fn weathervane(p: &mut Pen, it: &Placed, about: &About) {
    p.shadow(1.0, 0.0, 14.0, 4.6);
    p.sh1(
        WOOD_S,
        2.0,
        blob(
            &[(-13.0, 2.0), (-7.0, -11.0), (7.0, -11.0), (13.0, 2.0)],
            0.08,
        ),
    );
    p.path(&[vec2(0.0, -9.0), vec2(0.0, -78.0)], 7.0, INK);
    p.path(&[vec2(0.0, -9.0), vec2(0.0, -78.0)], 3.0, STEEL);
    p.path(&[vec2(-15.0, -52.0), vec2(15.0, -52.0)], 5.4, INK);
    for (x, color) in [(-16.0, TEAL_L), (16.0, RED_L)] {
        p.sh1(color, 1.7, ell(x, -52.0, 4.4, 4.4));
    }
    p.sh1(GOLD, 1.7, ell(0.0, -66.0, 5.0, 4.0));
    // it turns with the wind: seen flat it is wide, and edge on it is thin
    let turn = trig::sin(p.t * 0.7 + about.seed as f32) * 0.5 + whirl(it, 2.6, 3.0);
    let wide = trig::cos(turn);
    let wide = if wide.abs() < 0.12 { 0.12 } else { wide };
    p.at(0.0, -80.0, 0.0, wide, 1.0, |p| {
        p.path(&[vec2(-28.0, 0.0), vec2(28.0, 0.0)], 6.0, INK);
        p.path(&[vec2(-28.0, 0.0), vec2(28.0, 0.0)], 2.4, GOLD);
        p.sh1(RED, 1.8, poly(&[(26.0, -7.0), (37.0, 0.0), (26.0, 7.0)]));
        p.sh1(
            RED,
            1.8,
            poly(&[
                (-34.0, -8.0),
                (-24.0, -5.0),
                (-24.0, 5.0),
                (-34.0, 8.0),
                (-30.0, 0.0),
            ]),
        );
        // the picker rolls along it, cut from tin
        p.at(0.0, -2.0, 0.0, 1.0, 1.0, |p| {
            p.sh1(GOLD, 1.8, ell(0.0, -6.0, 5.0, 5.0));
            p.sh1(
                RED,
                2.0,
                blob(
                    &[(-10.0, -26.0), (10.0, -26.0), (8.0, -10.0), (-8.0, -10.0)],
                    0.12,
                ),
            );
            p.sh1(
                WOOD,
                1.8,
                poly(&[(-14.0, -34.0), (14.0, -34.0), (10.0, -26.0), (-10.0, -26.0)]),
            );
            for s in [-1.0, 1.0] {
                p.eye_ink(s * 3.8, -18.0, 3.1, 4.4, (0.6, 0.0), blink(p.t, 3), 1.4);
            }
        });
    });
}

pub fn kite(p: &mut Pen, it: &Placed, about: &About) {
    let t = p.t;
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    p.shadow(0.0, 0.0, 9.0, 3.4);
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        p.path(&[vec2(0.0, 0.0), vec2(3.0, -17.0)], 8.0, INK);
        p.path(&[vec2(0.0, 0.0), vec2(3.0, -17.0)], 4.0, WOOD);
        p.sh1(RED, 1.8, rr(-5.0, -14.0, 14.0, 6.0, 2.6));
        let tug = wobble(it.touched / 1.8, 3.0);
        let (x, y) = (
            20.0 + trig::sin(t * 0.8) * 7.0 + tug * 12.0,
            -112.0 + trig::sin(t * 1.3 + 1.0) * 6.0 + tug * 16.0,
        );
        p.line(&[(3.0, -14.0), (4.0, -60.0), (x, y + 6.0)], 1.8, INK);
        let bank = 0.22 + trig::sin(t * 0.8 + 0.6) * 0.16 + tug * 0.5;
        let (s, c) = trig::sin_cos(bank);
        // the tail, with its bows, from the kite's lowest corner
        let tail: Vec<(f32, f32)> = (0..=6)
            .map(|i| {
                let u = i as f32 / 6.0;
                (
                    x - s * 22.0 - 6.0 * u + trig::sin(t * 2.6 - u * 5.0) * 7.0 * u,
                    y + c * 22.0 + u * 36.0,
                )
            })
            .collect();
        p.line(&tail, 2.0, INK);
        for (i, k) in [2, 4, 6].into_iter().enumerate() {
            let (bx, by) = tail[k];
            for s in [-1.0, 1.0] {
                p.sh1(
                    [GOLD, TEAL_L, PLUM][i],
                    1.4,
                    poly(&[(bx, by), (bx + s * 7.0, by - 4.0), (bx + s * 7.0, by + 4.0)]),
                );
            }
        }
        p.at(x, y, bank, 1.0, 1.0, |p| {
            let cloth = p.sh1(
                RED,
                2.3,
                poly(&[(0.0, -24.0), (17.0, -4.0), (0.0, 24.0), (-17.0, -4.0)]),
            );
            p.shade(GOLD_L, &cloth, &rr(0.0, -30.0, 24.0, 26.0, 0.0));
            p.shade(GOLD_L, &cloth, &rr(-24.0, -4.0, 24.0, 32.0, 0.0));
            p.path(&[vec2(0.0, -23.0), vec2(0.0, 23.0)], 2.0, INK);
            p.path(&[vec2(-16.0, -4.0), vec2(16.0, -4.0)], 2.0, INK);
            face(
                p,
                0.0,
                -3.0,
                3.4,
                about,
                if it.touched < 1.0 { 0.0 } else { 1.0 },
            );
            p.smile(0.0, 6.0, 3.6, 2.6);
        });
    });
}

pub fn little_rocket(p: &mut Pen, it: &Placed, about: &About) {
    plinth(p, 14.0, 9.0);
    // three, two, one, and a hop
    let u = it.touched;
    let shake = if u < 0.9 {
        trig::sin(u * 90.0) * 1.2 * u
    } else {
        0.0
    };
    let up = if (0.9..2.3).contains(&u) {
        trig::sin((u - 0.9) / 1.4 * PI) * 46.0
    } else {
        0.0
    };
    let burn = if u < 0.9 {
        u * 0.3
    } else if u < 2.3 {
        0.9
    } else {
        0.0
    };
    let land = if u > 2.3 {
        wobble((u - 2.3) / 0.6, 1.5) * 0.2
    } else {
        0.0
    };
    p.at(
        shake,
        -11.0 - up,
        0.0,
        0.32 * (1.0 + land),
        0.32 * (1.0 - land),
        |p| {
            crate::place_art::rocket(
                p,
                &crate::place_art::Rocket {
                    fire: burn > 0.0,
                    burn,
                    aboard: Some(Crop::Berry),
                    ..crate::place_art::Rocket::STILL
                },
            )
        },
    );
    if u < 0.9 {
        puffs(p, 0.0, -8.0, 3, 6.0, 6.0);
    }
    glint(p, 9.0, -46.0, about.seed + 2);
}
