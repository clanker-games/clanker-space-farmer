//! What a robot with a torch looks like at its work: the gas on its back, the torch, the mask
//! that comes down over its face, and the sparks. And Burr's pans, as they wait by the bench.

use crate::build_art::{Shape, arm};
use crate::pen::{pal::*, *};
use crate::robot_art::Pose;
use engine::prelude::*;
use std::f32::consts::PI;

const GLASS_DARK: Color = Color::hex(0x2f4a55);
/// How far the torch reaches from the hand that holds it.
const NOZZLE: f32 = 17.0;

/// How far down the mask is while it works, from 0 to 1.
fn mask_down(w: f32) -> f32 {
    keys(
        w,
        &[
            (0.0, [0.0]),
            (0.05, [-0.12]),
            (0.1, [1.08]),
            (0.13, [1.0]),
            (0.9, [1.0]),
            (0.96, [-0.1]),
            (1.0, [0.0]),
        ],
    )[0]
}

/// Whether the flame is on: it dabs, and looks at what it did in between.
fn burns(w: f32) -> bool {
    (0.14..0.88).contains(&w) && (w * 6.3).fract() > 0.16
}

/// The bottle on its back, about the middle of its body's foot.
pub(crate) fn bottle(p: &mut Pen, s: &Shape) {
    let (x, high) = (-s.w - 3.0, s.h * 0.62);
    p.sh1(GOLD, 1.8, rr(x - 3.0, -s.h * 0.9, 6.0, 7.0, 2.0));
    let out = p.sh1(RED, 2.2, rr(x - 5.5, -s.h * 0.78, 11.0, high, 5.0));
    p.shade(
        RED_S,
        &out,
        &rr(x - 6.0, -s.h * 0.78 + high * 0.7, 14.0, high, 0.0),
    );
    p.fill(RED_L, &ell(x - 2.4, -s.h * 0.62, 1.3, high * 0.18));
}

/// The mask on its head, pushed up out of the way or down before its face.
pub(crate) fn mask(p: &mut Pen, s: &Shape, down: f32, glows: bool) {
    let half = s.w * 0.86;
    let high = 7.0 + (s.h * 0.29 - 4.0) * down.clamp(0.0, 1.0);
    let y = -s.h - 3.5 + (s.h * 0.46 + 3.5) * down;
    let x = 1.5 + down * 1.5;
    // the strap it turns on
    p.path(
        &[vec2(-s.w * 0.9, -s.h * 0.84), vec2(s.w * 0.9, -s.h * 0.84)],
        3.4,
        INK,
    );
    let out = p.sh1(
        STEEL_S,
        2.2,
        blob(
            &[
                (x - half, y - high),
                (x, y - high - 1.5),
                (x + half, y - high),
                (x + half * 0.94, y + high * 0.4),
                (x + half * 0.5, y + high),
                (x - half * 0.5, y + high),
                (x - half * 0.94, y + high * 0.4),
            ],
            0.12,
        ),
    );
    p.shade(
        STEEL,
        &out,
        &rr(x - half - 2.0, y - high - 3.0, half * 1.1, high * 0.8, 0.0),
    );
    // its window, bright while it welds
    let (wide, tall) = (half * 0.62, (high * 0.42).max(2.6));
    let glass = p.sh1(
        if glows { FLAME_L } else { GLASS_DARK },
        1.7,
        rr(x - wide + 1.0, y - high * 0.42, wide * 2.0, tall, 1.8),
    );
    if !glows {
        p.shade(
            GLASS,
            &glass,
            &rr(x - wide + 3.0, y - high * 0.42, 2.6, tall, 0.0),
        );
    }
    p.sh1(GOLD, 1.5, ell(-s.w * 0.86, -s.h * 0.84, 2.8, 2.8));
}

/// The torch by its handle, with its flame along `turn`.
pub(crate) fn torch(p: &mut Pen, at: Vec2, turn: f32, k: f32, lit: bool) {
    p.at(at.x, at.y, turn, k, k, |p| {
        let rod = [(1.0, -1.0), (8.0, -3.4), (NOZZLE, 0.0)];
        p.line(&rod, 5.2, INK);
        p.line(&rod, 2.2, STEEL);
        p.sh1(GOLD, 1.7, rr(-7.0, -3.4, 10.0, 5.6, 2.4));
        p.sh1(COPPER, 1.4, rr(NOZZLE - 3.0, -2.6, 5.0, 5.2, 1.4));
        if lit {
            let q = 1.0 + trig::sin(p.t * 31.0) * 0.16;
            let tip = NOZZLE + 2.0;
            p.fill(
                FLAME,
                &poly(&[
                    (tip, -2.6),
                    (tip + 5.0, -3.2),
                    (tip + 12.0 * q, 0.0),
                    (tip + 5.0, 3.2),
                    (tip, 2.6),
                ]),
            );
            p.fill(
                FLAME_L,
                &poly(&[(tip, -1.4), (tip + 6.0 * q, 0.0), (tip, 1.4)]),
            );
        }
    });
}

const COPPER: Color = crate::town_art::COPPER;

/// Sparks off a weld, all the way round it and down.
pub(crate) fn sparks(p: &mut Pen, at: Vec2, seed: u32) {
    let flick = 1.0 + trig::sin(p.t * 47.0) * 0.18;
    p.fill_a(FLAME, 0.26, &ell(at.x, at.y, 15.0 * flick, 13.0 * flick));
    p.fill(
        FLAME_L,
        &crate::decor_sets::star(at.x, at.y, 6.6 * flick, 6, p.t * 5.0),
    );
    for i in 0..7 {
        let life = p.t * 2.4 + i as f32 / 7.0;
        let (q, round) = (life.fract(), life.floor() as u32 + seed);
        let a = -PI * (0.08 + 0.84 * crate::view::hash(i + round * 7, 83));
        let fast = 30.0 + 34.0 * crate::view::hash(i + round * 7, 84);
        let place = |q: f32| {
            let e = Vec2::from_angle(a) * (fast * q);
            at + vec2(e.x, e.y + q * q * 44.0)
        };
        let hot = if i % 2 == 0 { FLAME_L } else { FLAME };
        p.path(&[place(q), place(q + 0.16)], 3.4 * (1.15 - q), hot);
    }
}

/// The torch and both hands of a robot at a weld, before its body.
pub(crate) fn at_work(p: &mut Pen, s: &Shape, o: &Pose, front: Vec2) {
    let w = o.work;
    // where the seam is: a hand's breadth beyond its reach, and as high as what it welds
    let seam = vec2(arm(s) + 14.0, -4.0 - 40.0 * o.full);
    // along it, dab by dab
    let high = o.full.min(1.0);
    let along = trig::sin(w * 9.0) * 3.0 + (0.5 - w) * 26.0 * high;
    let lit = burns(w);
    let shake = if lit {
        trig::sin(p.t * 60.0) * 0.5
    } else {
        0.0
    };
    let flat = ((seam.y - front.y) / 30.0).clamp(-0.5, 0.8);
    let turn = 0.25 + flat;
    let tip = Vec2::from_angle(turn) * (NOZZLE + 6.0);
    let there = seam + vec2(along * 0.4, along) - tip;
    let rest = front + vec2(7.0, 4.0);
    let q = keys(
        w,
        &[
            (0.0, [0.0]),
            (0.08, [0.0]),
            (0.15, [1.0]),
            (0.88, [1.0]),
            (1.0, [0.0]),
        ],
    )[0];
    let back_off = if lit || w < 0.14 || w > 0.88 {
        0.0
    } else {
        4.0
    };
    let hand = rest + (there - rest) * q + vec2(shake - back_off, shake);
    held(p, front, hand, 0.1 + (turn - 0.1) * q, lit);
    if lit {
        sparks(p, seam + vec2(along * 0.4, along), o.seed);
    }
}

/// The torch in its hand, at the end of its arm.
pub(crate) fn held(p: &mut Pen, front: Vec2, hand: Vec2, turn: f32, lit: bool) {
    let long = (hand - front).length().max(16.0);
    p.hose((front.x, front.y), (hand.x, hand.y), long, -1.0, 5.0, None);
    torch(p, hand, turn, 0.92, lit);
    p.glove(
        hand.x - 2.0,
        hand.y,
        turn * 0.6,
        0.6,
        false,
        Hand::Hold,
        GLOVE,
    );
}

/// The mask as it is while a robot does whatever it does.
pub(crate) fn mask_of(p: &mut Pen, s: &Shape, o: &Pose, welds: bool) {
    let down = if welds { mask_down(o.work) } else { 0.0 };
    // it slaps up and down a little at every step
    let flap = trig::sin(o.phase * 2.0).max(0.0) * 0.05 * o.moving;
    mask(p, s, down - flap, welds && burns(o.work));
}

/// The bend of its body while it welds.
pub(crate) fn leans(w: f32) -> [f32; 3] {
    keys(
        w,
        &[
            (0.0, [0.0, 0.0, 1.0]),
            (0.07, [-0.12, 0.4, 1.05]),
            (0.14, [0.13, 0.9, 0.95]),
            (0.5, [0.17, 0.9, 0.96]),
            (0.88, [0.13, 0.9, 0.95]),
            (0.95, [-0.1, 0.4, 1.05]),
            (1.0, [0.0, 0.0, 1.0]),
        ],
    )
}

/// One of Burr's pans, on its side with the crack to the front, or whole.
fn pan(p: &mut Pen, cracked: bool) {
    let handle = [(9.0, -6.0), (24.0, -9.0)];
    p.line(&handle, 6.4, INK);
    p.line(&handle, 2.8, WOOD);
    let out = p.sh1(
        STEEL_S,
        2.0,
        poly(&[(-15.0, -11.0), (13.0, -11.0), (10.0, 0.0), (-12.0, 0.0)]),
    );
    p.shade(STEEL, &out, &rr(-16.0, -12.0, 32.0, 4.0, 0.0));
    if cracked {
        p.line(
            &[(-5.0, -11.0), (-2.0, -7.0), (-6.0, -4.0), (-3.0, 0.0)],
            1.9,
            INK,
        );
    }
}

/// So many of them in a stack, the first of them under the torch.
pub(crate) fn stack(p: &mut Pen, n: u32, welds: bool) {
    p.shadow(0.0, 0.0, 19.0, 5.0);
    // the crate they came in
    let out = p.sh1(WOOD, 2.2, rr(-17.0, -11.0, 34.0, 11.0, 2.4));
    p.shade(WOOD_S, &out, &rr(-18.0, -5.0, 36.0, 3.0, 0.0));
    for i in 0..n {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let shake = if welds && i + 1 == n {
            trig::sin(p.t * 50.0) * 0.02
        } else {
            0.0
        };
        p.at(
            -2.0 * side,
            -11.0 - i as f32 * 9.0,
            side * 0.05 + shake,
            side,
            1.0,
            |p| pan(p, true),
        );
    }
}

/// The torch by itself, about the middle of its foot, for its drawer.
pub(crate) fn part(p: &mut Pen) {
    p.at(-11.0, -9.0, -0.35, 1.3, 1.3, |p| {
        torch(p, Vec2::ZERO, 0.0, 1.0, true)
    });
}
