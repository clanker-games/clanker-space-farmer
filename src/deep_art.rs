//! What the crew brought into the game: the bell by the rock, the hole down from the cave and
//! the brute's bed.

use crate::pen::{pal::*, *};
use crate::view::hash;
use engine::prelude::*;

/// The bell between its posts, `rang` seconds after it was rung.
pub fn bell(p: &mut Pen, rang: f32) {
    p.shadow(0.0, 0.0, 34.0, 8.0);
    for x in [-22.0, 22.0] {
        p.path(&[vec2(x, 0.0), vec2(x * 0.86, -84.0)], 9.4, INK);
        p.path(&[vec2(x, 0.0), vec2(x * 0.86, -84.0)], 4.8, WOOD);
    }
    p.path(&[vec2(-30.0, -84.0), vec2(30.0, -84.0)], 10.4, INK);
    p.path(&[vec2(-30.0, -84.0), vec2(30.0, -84.0)], 5.6, WOOD_S);
    let swing = if rang < 3.0 {
        trig::sin(rang * 13.0) * 0.6 * (1.0 - rang / 3.0)
    } else {
        trig::sin(p.t * 1.7) * 0.035
    };
    p.at(0.0, -80.0, swing, 1.0, 1.0, |p| {
        p.sh1(BROWN, 1.8, ell(-trig::sin(swing) * 6.0, 42.0, 5.0, 5.0));
        let dome = p.sh1(
            GOLD,
            2.6,
            blob(
                &[
                    (0.0, 2.0),
                    (10.0, 6.0),
                    (13.0, 24.0),
                    (20.0, 38.0),
                    (0.0, 41.0),
                    (-20.0, 38.0),
                    (-13.0, 24.0),
                    (-10.0, 6.0),
                ],
                0.13,
            ),
        );
        p.shade(GOLD_S, &dome, &ell_r(14.0, 24.0, 8.0, 24.0, -0.2));
        p.fill(GOLD_L, &ell_r(-6.0, 15.0, 2.4, 7.0, 0.1));
        let look = (0.3, 0.2);
        p.eye(-5.0, 23.0, 4.0, 5.4, look, blink(p.t, 9));
        p.eye(5.0, 23.0, 4.0, 5.4, look, blink(p.t, 9));
        p.smile(0.0, 31.0, 5.0, 1.4);
    });
}

/// The way down to the next floor, flat on the ground: shut under boards at 0, open at 1.
pub fn hole(p: &mut Pen, open: f32) {
    // a ring of stones he dug out
    for i in 0..14 {
        let a = i as f32 / 14.0 * std::f32::consts::TAU + 0.1;
        let (s, c) = trig::sin_cos(a);
        let r = 7.0 + hash(i, 61) * 4.0;
        let at = vec2(c * 53.0, s * 30.0);
        let stone = p.sh1(ROCK, 2.2, ell_r(at.x, at.y, r * 1.25, r, c * 0.4));
        p.shade(
            ROCK_S,
            &stone,
            &ell(at.x + 3.0, at.y + r * 0.7, r * 1.2, r * 0.6),
        );
    }
    let pit = p.sh1(Color::hex(0x14101c), 3.0, ell(0.0, 0.0, 46.0, 25.0));
    p.shade(Color::hex(0x2c2436), &pit, &ell(0.0, -19.0, 44.0, 12.0));
    // and a little light from what grows down there
    let glow = 0.5 + trig::sin(p.t * 1.4) * 0.1;
    p.shade(
        TEAL.with_alpha((glow * 90.0) as u8),
        &pit,
        &ell(4.0, 16.0, 30.0, 12.0),
    );
    if open < 1.0 {
        // boards over it, which fly up
        for (i, x) in [-30.0, -10.0, 10.0, 30.0].into_iter().enumerate() {
            let go = ease((open * 1.6 - i as f32 * 0.15).clamp(0.0, 1.0));
            if go >= 1.0 {
                continue;
            }
            let turn = 0.04 * (i as f32 - 1.5) + go * (x * 0.06);
            p.at(
                x * (1.0 + go * 1.6),
                -go * 70.0 + go * go * 60.0,
                turn,
                1.0,
                1.0,
                |p| {
                    let board = p.sh1(WOOD, 2.4, rr(-10.0, -28.0, 20.0, 56.0, 3.0));
                    p.shade(WOOD_S, &board, &rr(4.0, -30.0, 9.0, 60.0, 0.0));
                    for y in [-20.0, 20.0] {
                        p.fill(INK, &ell(0.0, y, 1.9, 1.9));
                    }
                },
            );
        }
        return;
    }
    ladder(p);
}

/// The top of the ladder, out of the hole.
fn ladder(p: &mut Pen) {
    for (w, color) in [(8.0, INK), (3.8, WOOD)] {
        for x in [-13.0, 13.0] {
            p.path(&[vec2(x, 12.0), vec2(x * 1.08, -46.0)], w, color);
        }
    }
    for y in [-36.0, -20.0, -4.0] {
        p.path(&[vec2(-13.0, y), vec2(13.0, y)], 7.0, INK);
        p.path(&[vec2(-13.0, y), vec2(13.0, y)], 3.0, WOOD_S);
    }
}

/// The brute's bed, far too small for him: a quilt with a dent in it, a night cap on the post
/// and a bear that has seen better days.
pub fn bed(p: &mut Pen) {
    p.shadow(0.0, 4.0, 116.0, 15.0);
    for x in [-98.0, 98.0] {
        p.sh1(WOOD_S, 2.4, rr(x - 7.0, -22.0, 14.0, 27.0, 4.0));
    }
    // the head of it, with a moon cut out
    let head = p.sh1(
        WOOD,
        3.0,
        blob(
            &[
                (-112.0, -12.0),
                (-112.0, -84.0),
                (-98.0, -108.0),
                (-78.0, -100.0),
                (-72.0, -70.0),
                (-72.0, -12.0),
            ],
            0.1,
        ),
    );
    p.shade(WOOD_S, &head, &rr(-82.0, -112.0, 16.0, 110.0, 0.0));
    let moon = ell(-93.0, -78.0, 9.0, 11.0);
    p.fill(INK, &moon);
    p.shade(WOOD, &moon, &ell(-88.0, -81.0, 8.0, 10.0));
    let sheet = p.sh1(CREAM, 2.8, rr(-84.0, -48.0, 182.0, 38.0, 13.0));
    p.shade(GLOVE_S, &sheet, &rr(-90.0, -20.0, 200.0, 14.0, 0.0));
    let pillow = p.sh1(GLOVE, 2.6, ell_r(-56.0, -54.0, 28.0, 14.0, -0.12));
    p.shade(GLOVE_S, &pillow, &ell(-50.0, -46.0, 24.0, 6.0));
    // the bear, one eye gone
    p.at(-46.0, -64.0, 0.24, 1.0, 1.0, |p| {
        for x in [-8.0, 8.0] {
            p.sh1(SEED_S, 1.9, ell(x, -23.0, 4.6, 4.6));
        }
        p.sh1(SEED_S, 2.0, ell(0.0, -3.0, 10.0, 10.0));
        let face = p.sh1(SEED_S, 2.0, ell(0.0, -15.0, 11.5, 10.0));
        p.shade(SEED, &face, &ell(6.0, -8.0, 9.0, 4.0));
        p.fill(INK, &ell(-4.0, -17.0, 1.7, 2.2));
        p.path(&[vec2(2.6, -19.0), vec2(6.4, -15.4)], 1.7, INK);
        p.path(&[vec2(6.4, -19.0), vec2(2.6, -15.4)], 1.7, INK);
        p.fill(INK, &ell(0.0, -12.6, 2.0, 1.5));
        p.smile(0.0, -9.6, 3.6, 1.0);
    });
    let quilt = p.sh1(
        PLUM,
        3.0,
        blob(
            &[
                (-24.0, -57.0),
                (6.0, -50.0),
                (40.0, -49.0),
                (78.0, -60.0),
                (103.0, -48.0),
                (106.0, -14.0),
                (70.0, -5.0),
                (20.0, -7.0),
                (-26.0, -5.0),
                (-33.0, -30.0),
            ],
            0.13,
        ),
    );
    // patches of everything he ever tore
    for (x, y, w, h, turn, color) in [
        (-14.0, -30.0, 28.0, 24.0, 0.06, TEAL),
        (18.0, -36.0, 26.0, 22.0, -0.05, GOLD),
        (18.0, -13.0, 28.0, 16.0, 0.03, RED),
        (50.0, -28.0, 28.0, 26.0, 0.08, LEAF),
        (82.0, -42.0, 26.0, 22.0, -0.1, WATER),
        (82.0, -16.0, 30.0, 18.0, 0.04, GOLD),
    ] {
        let patch: Vec<Vec2> = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
            .iter()
            .map(|&(a, b)| {
                vec2(x, y) + {
                    let (s, c) = trig::sin_cos(turn);
                    let (x, y) = (a * w, b * h);
                    vec2(x * c - y * s, x * s + y * c)
                }
            })
            .collect();
        p.shade(color, &quilt, &patch);
        for k in 0..4 {
            let (a, b) = (patch[k], patch[(k + 1) % 4]);
            for q in [0.25, 0.5, 0.75] {
                let at = a + (b - a) * q;
                let n = vec2(b.y - a.y, a.x - b.x).normalized() * 2.6;
                p.path(&[at - n, at + n], 1.2, CREAM);
            }
        }
    }
    p.shade(
        INK.with_alpha(46),
        &quilt,
        &rr(-40.0, -13.0, 160.0, 14.0, 0.0),
    );
    for (w, color) in [(13.0, INK), (7.6, WOOD)] {
        p.path(&[vec2(104.0, 0.0), vec2(104.0, -66.0)], w, color);
    }
    // his night cap, swinging from the post
    let swing = trig::sin(p.t * 1.5) * 0.1;
    p.at(104.0, -66.0, swing, 1.0, 1.0, |p| {
        let cap = p.sh1(
            DENIM,
            2.4,
            blob(
                &[
                    (-15.0, 2.0),
                    (-10.0, -13.0),
                    (4.0, -20.0),
                    (18.0, -11.0),
                    (25.0, 7.0),
                    (20.0, 12.0),
                    (13.0, -1.0),
                    (12.0, 3.0),
                ],
                0.13,
            ),
        );
        p.shade(CREAM, &cap, &ell_r(1.0, -10.0, 22.0, 3.0, 0.1));
        p.shade(DENIM_S, &cap, &ell_r(17.0, 1.0, 6.0, 12.0, -0.4));
        p.sh1(CREAM, 2.0, rr(-17.0, -2.0, 31.0, 8.0, 4.0));
        p.sh1(CREAM, 1.8, ell(23.0, 13.0, 5.4, 5.4));
    });
}
