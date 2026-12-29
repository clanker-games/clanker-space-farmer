//! The weld, close up, with the tractor looking on.

use crate::irons_art;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::town_art::{COPPER, COPPER_L, COPPER_S};
use crate::weld::{BURNT, GAP};
use crate::{World, weld::Weld};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const DEEP: Color = Color::hex(0x2b1c18);

pub fn draw(world: &World, d: &mut DrawList) {
    let Some(k) = &world.weld else { return };
    let t = (world.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("weld", 0);
    if let Some(piece) = &k.piece {
        if k.cutting() {
            irons_art::sheet(&mut p, k, piece);
        } else {
            irons_art::on_it(&mut p, k, piece);
        }
    } else if let Some(make) = &k.robot {
        crate::forge_art::close_up(&mut p, k, make);
    } else if k.hoop {
        crate::bean_art::close_up(&mut p, t);
    } else if k.pan {
        frying_pan(&mut p, t);
    } else {
        hood(&mut p);
    }
    watches(&mut p, k, t);
    if !k.cutting() {
        seam(&mut p, k);
    }
    steam(&mut p, k, t);
    for pass in 0..2 {
        for s in &k.sparks {
            let tail = s.pos - s.vel * 0.03;
            let color = if s.left > 0.3 {
                Color::hex(0xfff3c4)
            } else {
                FLAME
            };
            p.path(
                &[s.pos, tail],
                if pass == 0 { 7.0 } else { 3.6 },
                if pass == 0 { INK } else { color },
            );
        }
    }
    torch(&mut p, k, t);
    gauge(world, &mut p, k);
}

/// One of Burr's pans, face down on the bench: it is as worried as the tractor.
fn frying_pan(p: &mut Pen, t: f32) {
    p.d.clear(WOOD);
    for (i, y) in [92.0, 268.0, 452.0, 628.0].into_iter().enumerate() {
        let x = i as f32 * 90.0;
        p.path(&[vec2(-20.0, y), vec2(1300.0, y + 6.0)], 6.0, WOOD_S);
        p.line(
            &[
                (x + 60.0, y + 60.0),
                (x + 160.0, y + 48.0),
                (x + 270.0, y + 62.0),
            ],
            5.0,
            WOOD_S,
        );
    }
    // the handle, off to the corner
    p.path(&[vec2(1010.0, 160.0), vec2(1400.0, -60.0)], 112.0, INK);
    p.path(&[vec2(1010.0, 160.0), vec2(1400.0, -60.0)], 96.0, BROWN);
    p.path(&[vec2(1040.0, 126.0), vec2(1400.0, -78.0)], 14.0, WOOD);
    let rim = p.sh1(COPPER, 7.0, ell_n(640.0, 372.0, 590.0, 420.0, 0.0, 90));
    p.shade(COPPER_S, &rim, &ell_n(690.0, 560.0, 600.0, 300.0, 0.0, 60));
    p.sh1(COPPER_L, 6.0, ell_n(640.0, 372.0, 520.0, 356.0, 0.0, 90));
    // a shine that slides as the bench is leaned on
    let slip = trig::sin(t * 1.2) * 8.0;
    p.line(
        &[
            (196.0 + slip, 330.0),
            (232.0 + slip, 236.0),
            (320.0 + slip, 150.0),
        ],
        20.0,
        GLOVE,
    );
}

fn hood(p: &mut Pen) {
    p.d.clear(RED);
    p.fill_a(
        Color::hex(0xe8745c),
        0.5,
        &blob(
            &[
                (-60.0, 60.0),
                (420.0, 30.0),
                (900.0, 90.0),
                (1360.0, 40.0),
                (1360.0, 130.0),
                (820.0, 165.0),
                (300.0, 120.0),
                (-60.0, 170.0),
            ],
            0.17,
        ),
    );
    p.fill(
        RED_S,
        &blob(
            &[
                (-60.0, 610.0),
                (320.0, 640.0),
                (760.0, 590.0),
                (1340.0, 640.0),
                (1340.0, 820.0),
                (-60.0, 820.0),
            ],
            0.17,
        ),
    );
    for x in [60.0, 200.0, 1080.0, 1220.0] {
        for y in [232.0, 566.0] {
            p.sh1(Color::hex(0xb94330), 5.0, ell(x, y, 19.0, 19.0));
            p.fill(
                Color::hex(0xf0927b),
                &ell_r(x - 6.0, y - 6.0, 6.0, 4.0, -0.6),
            );
        }
    }
    p.line(
        &[
            (-20.0, 200.0),
            (300.0, 214.0),
            (640.0, 208.0),
            (980.0, 214.0),
            (1300.0, 200.0),
        ],
        7.0,
        INK,
    );
    p.line(
        &[
            (-20.0, 610.0),
            (320.0, 640.0),
            (760.0, 596.0),
            (1300.0, 640.0),
        ],
        7.0,
        INK,
    );
}

/// The eyes of what is welded: it watches, and does not like it.
fn watches(p: &mut Pen, k: &Weld, t: f32) {
    let look = ((k.torch.x - 640.0) / 420.0).clamp(-1.0, 1.0);
    let happy = k.done > 0;
    // mended, it jumps for joy
    let joy = wobble(k.done as f32 / 70.0, 3.0) * if happy { 1.0 } else { 0.0 };
    // and until then it winces whenever the flame is on it
    let wince = if k.on { trig::sin(t * 60.0) * 2.0 } else { 0.0 };
    for x in [548.0, 734.0] {
        let x = x + wince;
        p.eye_ink(
            x,
            74.0 - joy * 26.0,
            84.0 * (1.0 - joy * 0.22),
            108.0 * (1.0 + joy * 0.3),
            (look, 0.75),
            if happy { 1.0 } else { 0.86 },
            8.0,
        );
        if !happy {
            // a worried lid
            let lid = clipped(&ell(x, 74.0, 88.0, 99.0), &ell(x, -46.0, 130.0, 88.0));
            p.fill(
                INK,
                &clipped(&ell(x, 74.0, 88.0, 99.0), &ell(x, -40.0, 130.0, 90.0)),
            );
            let color = match &k.robot {
                _ if k.piece.is_some() => k.piece.as_ref().map_or(STEEL_S, irons_art::lid),
                Some(make) => crate::build_art::COATS[make.coat as usize][1],
                None if k.pan => COPPER_S,
                None if k.hoop => crate::bean_art::SKIN_S,
                None => RED_S,
            };
            p.fill(color, &lid);
        }
    }
    if !happy {
        for (i, x) in [380.0, 900.0].into_iter().enumerate() {
            let y = 40.0 + (t * 0.6 + i as f32 * 0.5).fract() * 80.0;
            p.sh1(
                Color::hex(0xa7dbea),
                5.0,
                blob(
                    &[
                        (x, y),
                        (x + 15.0, y + 32.0),
                        (x, y + 48.0),
                        (x - 15.0, y + 32.0),
                    ],
                    0.2,
                ),
            );
        }
    }
}

fn seam(p: &mut Pen, k: &Weld) {
    p.tag("seam", 0);
    let last = k.points.len() as f32 - 1.0;
    let open = |i: usize| 14.0 * trig::sin(i as f32 / last * PI).abs().sqrt();
    // the ends of a hoop lie side by side, and all else one over the other
    let gap = |i: usize| {
        if k.hoop {
            vec2(open(i), 0.0)
        } else {
            vec2(0.0, open(i))
        }
    };
    let up: Vec<Vec2> = k
        .points
        .iter()
        .enumerate()
        .map(|(i, &q)| q - gap(i))
        .collect();
    let mut crack = up.clone();
    crack.extend(k.points.iter().enumerate().rev().map(|(i, &q)| q + gap(i)));
    let mut rim = crack.clone();
    rim.push(rim[0]);
    p.path(&rim, 10.0, INK);
    p.fill(DEEP, &crack);
    let off = if k.hoop {
        vec2(9.0, 0.0)
    } else {
        vec2(0.0, 9.0)
    };
    let shine: Vec<Vec2> = up.iter().map(|&q| q - off).collect();
    let lit = if k.pan || k.hoop || k.robot.is_some() || k.piece.is_some() {
        GLOVE
    } else {
        Color::hex(0xf0927b)
    };
    p.path(&shine, 4.0, lit);
    let size = |m: f32| (9.0 + m.sqrt() * 9.0).min(24.0);
    let color = |m: f32| {
        if m < GAP {
            Color::hex(0x9a8f88)
        } else {
            Color::hex(0xb9bdbb)
        }
    };
    for (q, &m) in k.points.iter().zip(&k.metal) {
        if m >= 0.12 {
            let r = size(m);
            if m > BURNT {
                p.sh1(DEEP, 5.0, ell(q.x, q.y, r * 1.08, r));
            } else {
                p.sh1(color(m), 4.5, ell(q.x, q.y, r * 0.82, r));
            }
        }
    }
    for (i, (q, &m)) in k.points.iter().zip(&k.metal).enumerate() {
        if !(0.12..=BURNT).contains(&m) {
            continue;
        }
        let r = size(m);
        let hot = match k.near {
            Some(near) if k.on => (1.0 - (i as f32 - near as f32).abs() / 9.0).max(0.0),
            _ => 0.0,
        };
        p.fill(color(m), &ell(q.x, q.y, r * 0.84, r));
        if hot > 0.0 {
            p.fill_a(FLAME, hot, &ell(q.x, q.y, r * 0.84, r));
            p.fill_a(FLAME_L, hot, &ell(q.x, q.y, r * 0.5 * hot, r * 0.5 * hot));
        }
        p.line(
            &[
                (q.x - 2.0, q.y - r * 0.8),
                (q.x + r * 0.42, q.y),
                (q.x - 2.0, q.y + r * 0.8),
            ],
            2.4,
            Color::hex(0x8b908e),
        );
        p.fill(
            Color::hex(0xe8ebe9),
            &ell_r(q.x - 1.0, q.y - r * 0.5, 4.0, 2.4, -0.4),
        );
    }
}

/// Hot metal smokes: at the flame, and all along the seam as it is done.
fn steam(p: &mut Pen, k: &Weld, t: f32) {
    p.tag("steam", 0);
    let puff = |p: &mut Pen, at: Vec2, u: f32, big: f32| {
        let r = (6.0 + ease(u * 2.0) * big) * (1.0 - ease(u * 2.0 - 1.0));
        if r > 1.0 {
            let x = at.x + trig::sin(u * 7.0 + at.x) * 9.0;
            p.sh1(CREAM, 4.0, ell(x, at.y - 24.0 - u * 110.0, r, r * 0.9));
        }
    };
    if k.on {
        for i in 0..3 {
            let u = (t * 1.1 + i as f32 / 3.0).fract();
            puff(p, k.torch + vec2(-26.0, 0.0), u, 13.0);
        }
    }
    if (1..70).contains(&k.done) {
        for (i, &at) in k.points.iter().step_by(9).enumerate() {
            let u = k.done as f32 / 56.0 - (i % 3) as f32 * 0.12;
            if (0.0..1.0).contains(&u) {
                puff(p, at, u, 20.0);
            }
        }
    }
}

fn torch(p: &mut Pen, k: &Weld, t: f32) {
    p.tag("torch", 0);
    let c = k.torch + vec2(if k.on { trig::sin(t * 90.0) * 1.4 } else { 0.0 }, 0.0);
    if k.on {
        let glow = 92.0 + trig::sin(t * 50.0) * 9.0;
        p.fill_a(Color::hex(0xffe9a8), 0.3, &ell(c.x, c.y, glow, glow));
        let flash: Vec<Vec2> = (0..16)
            .map(|i| {
                let (s, co) = trig::sin_cos(i as f32 * TAU / 16.0 + t * 3.0);
                let r = if i % 2 == 1 {
                    20.0
                } else {
                    42.0 + (i * 7 % 5) as f32 * 3.0
                };
                c + vec2(co * r, s * r)
            })
            .collect();
        p.sh1(Color::hex(0xfff6d6), 4.0, flash);
    }
    const LEAN: f32 = 0.62;
    let along = Vec2::from_angle(LEAN);
    p.at(c.x, c.y, LEAN, 1.0, 1.0, |p| {
        if k.on {
            p.sh1(
                WATER,
                4.0,
                blob(
                    &[
                        (0.0, 0.0),
                        (16.0, -13.0),
                        (52.0, -11.0),
                        (52.0, 11.0),
                        (16.0, 13.0),
                    ],
                    0.16,
                ),
            );
            p.fill(Color::hex(0xe6f7fb), &ell(28.0, 0.0, 20.0, 5.0));
        }
        let tip = p.sh1(
            GOLD,
            5.0,
            poly(&[(48.0, -9.0), (96.0, -15.0), (96.0, 15.0), (48.0, 9.0)]),
        );
        p.shade(GOLD_S, &tip, &rr(40.0, 4.0, 70.0, 16.0, 0.0));
        let neck = p.sh1(STEEL, 5.0, rr(92.0, -20.0, 74.0, 40.0, 10.0));
        p.shade(STEEL_S, &neck, &rr(90.0, 6.0, 80.0, 20.0, 0.0));
        let grip = p.sh1(TEAL, 5.0, rr(160.0, -24.0, 150.0, 48.0, 16.0));
        p.shade(TEAL_S, &grip, &rr(150.0, 6.0, 170.0, 24.0, 0.0));
        for x in [190.0, 216.0, 242.0, 268.0] {
            p.line(&[(x, -14.0), (x, 14.0)], 5.0, TEAL_S);
        }
    });
    let hand = c + along * 232.0;
    let end = c + along * 305.0;
    p.hose((end.x, end.y), (1330.0, 560.0), 420.0, -0.45, 26.0, None);
    // the arm comes up from below
    let from = vec2(1000.0, 830.0);
    let wrist = hand + vec2(50.0, 30.0);
    let mut arm = vec![wrist];
    let e = from - wrist;
    let bow = vec2(e.y, -e.x).normalized() * if wrist.x > 850.0 { 60.0 } else { -60.0 };
    for i in 1..=8 {
        let u = i as f32 / 8.0;
        arm.push(wrist + e * u + bow * (4.0 * u * (1.0 - u)));
    }
    p.path(&arm, 80.0, INK);
    p.path(&arm, 66.0, SUIT);
    p.at(hand.x, hand.y, LEAN - 1.5, 1.0, 1.0, |p| {
        let palm = ell(-30.0, 0.0, 44.0, 46.0);
        p.sh(
            GLOVE,
            7.0,
            &[
                palm.clone(),
                ell(16.0, -34.0, 25.0, 15.0),
                ell(24.0, -3.0, 27.0, 15.0),
                ell(15.0, 27.0, 25.0, 15.0),
                ell_r(-22.0, -50.0, 16.0, 24.0, 0.5),
            ],
        );
        p.shade(GLOVE_S, &palm, &ell(-34.0, 36.0, 70.0, 22.0));
        for y in [-20.0, 11.0] {
            p.line(&[(-4.0, y + 1.0), (26.0, y - 1.0)], 5.0, INK);
        }
    });
    p.at(hand.x + 34.0, hand.y + 22.0, 0.55, 1.0, 1.0, |p| {
        let cuff = p.sh1(RED, 7.0, rr(-14.0, -46.0, 32.0, 92.0, 15.0));
        p.shade(RED_S, &cuff, &rr(6.0, -50.0, 20.0, 100.0, 0.0));
    });
}

/// How fast is right, and what to do.
fn gauge(world: &World, p: &mut Pen, k: &Weld) {
    let (x, y, w) = (48.0, 622.0, 290.0);
    p.tag("gauge", 0)
        .sh1(CREAM, 4.0, rr(28.0, y, 330.0, 78.0, 16.0));
    let marks = if k.cutting() {
        [("Cold", 0.09), ("Good", 0.47), ("Ragged", 0.88)]
    } else {
        [("Gap", 0.08), ("Good", 0.47), ("Burnt", 0.89)]
    };
    for (words, u) in marks {
        letters::centered(p.d, Face::Loud, x + w * u, y + 28.0, 16.0, INK, words);
    }
    let (gap, good) = (GAP / 4.3, BURNT / 4.3);
    p.fill(Color::hex(0x9fb7c4), &rr(x, y + 42.0, w * gap, 18.0, 5.0));
    p.fill(
        LEAF,
        &rr(x + w * gap, y + 42.0, w * (good - gap), 18.0, 5.0),
    );
    p.fill(
        RED,
        &rr(x + w * good, y + 42.0, w * (1.0 - good), 18.0, 5.0),
    );
    let m = k.near.map_or(0.0, |near| k.metal[near as usize]);
    let at = x + (m / 4.3).min(1.0) * w;
    p.sh1(
        GOLD,
        3.0,
        poly(&[(at - 9.0, y + 30.0), (at + 9.0, y + 30.0), (at, y + 50.0)]),
    );
    if k.done > 0 {
        letters::inked(
            p.d,
            Face::Loud,
            640.0,
            270.0,
            58.0,
            CREAM,
            8.0,
            &format!(
                "{} {:.0}% clean",
                if k.cutting() { "Cut out!" } else { "Welded!" },
                k.clean() * 100.0
            ),
        );
        let tiles = world.tractor.strength;
        letters::inked(
            p.d,
            Face::Plain,
            640.0,
            318.0,
            30.0,
            CREAM,
            5.0,
            &if let Some(piece) = &k.piece {
                match piece.cut {
                    None => "Now it wants welding on.".into(),
                    Some(cut) => {
                        let fit = crate::irons::fits(cut, k.clean()) * 100.0;
                        let name = piece.iron.name(piece.make.map(|m| m.mover));
                        format!("{name}: it fits {fit:.0}%.")
                    }
                }
            } else if k.robot.is_some() {
                let new = world.robots.last();
                let name = new.and_then(|r| r.made).map_or("It", |make| make.name());
                let life = new.map_or(0.0, |r| world.lasts(r)) / 60.0;
                if new.is_some_and(|r| r.kind == crate::Kind::Oiler) {
                    format!("{name} holds together, and never wants for oil.")
                } else {
                    format!("{name} goes {life:.0} minutes between oilings.")
                }
            } else if k.hoop {
                if k.clean() < 0.7 {
                    "It holds. With a plaster on it.".into()
                } else {
                    "A hoop to grow in. Stand back!".into()
                }
            } else if k.pan {
                let pay = world.pan_pays(k.clean());
                format!("Good for a hundred breakfasts. Burr pays {pay} cogs.")
            } else {
                format!(
                    "It will hold for {tiles} tiles of plowing. Once round is {}.",
                    world.map().ring()
                )
            },
        );
        return;
    }
    let words = if k.cutting() {
        "Hold {a} and follow the chalk all the way round, with the arrows or the mouse"
    } else if k.hoop {
        "Hold {a} and follow the gap with the arrows, or hold the mouse button"
    } else {
        "Hold {a} and follow the crack with the arrows, or hold the mouse button"
    };
    let width = letters::width(Face::Plain, words, 23.0) + 40.0;
    p.sh1(CREAM, 3.0, rr(1252.0 - width, 652.0, width, 48.0, 16.0));
    letters::text(p.d, Face::Plain, 1272.0 - width, 684.0, 23.0, INK, words);
}
