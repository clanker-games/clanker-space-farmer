//! Sheets of what stands on the dry planet and on the dark one: `sheet:lands` each thing alone,
//! `sheet:darkcrop` the dark one's crops up close, by lamplight and without it, and
//! `sheet:lamps` a lamp's stroll, a hop at a time.

use crate::crop_art::{self, Crop, Plant};
use crate::lands_art as art;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::town_art::{Prop, prop};
use crate::view::land_of;
use crate::{RIPE, cave_art, lamps_art};
use engine::prelude::*;

pub fn sheet(name: &str, clock: u32, d: &mut DrawList) {
    let now = clock as f32 / 60.0;
    match name {
        "lands" => pieces(d, now),
        "lamps" => hops(d, now),
        _ => close(d, now),
    }
}

/// The planet's two crops up close on its own soil, from seed to ripe, then picked, and a last
/// one ripe with no lamp near, asleep.
fn close(d: &mut DrawList, now: f32) {
    const BIG: f32 = 2.7;
    let t = (now * 12.0 + 0.01).floor() / 12.0;
    let land = land_of(DARK);
    let mut pen = Pen::new(d, t);
    let p = &mut pen;
    p.d.clear(land.ground);
    // two lamps light the six first columns; the last lies out of their reach
    let lit = [
        (vec2(330.0, 396.0), vec2(380.0, 270.0)),
        (vec2(760.0, 396.0), vec2(290.0, 270.0)),
    ];
    lamps_art::sheet_ground(p, land.patches, &lit);
    let [edge, soil, wet, _] = land.soil;
    let column = |c: usize| 230.0 + c as f32 * 152.0;
    for (r, kind) in Crop::PAIRS[DARK as usize].into_iter().enumerate() {
        let y = 270.0 + r as f32 * 300.0;
        let bed = |p: &mut Pen, a: f32, b: f32, light: f32| {
            let m = |c: Color| lamps_art::earthy(c, light);
            p.fill(m(edge), &rr(a, y - 44.0, b - a, 100.0, 36.0));
            p.fill(m(soil), &rr(a + 6.0, y - 38.0, b - a - 12.0, 86.0, 30.0));
        };
        bed(p, column(0) - 74.0, column(4) + 80.0, 0.9);
        bed(p, column(6) - 74.0, column(6) + 74.0, 0.0);
        for c in 0..7 {
            let (x, asleep) = (column(c), c == 6);
            let stage = if c > 4 { RIPE } else { c as u8 };
            if c == 5 {
                p.at(x, y + 12.0, 0.0, BIG, BIG, |p| {
                    p.shadow(0.0, 0.0, 17.0, 4.6);
                    crop_art::picked(p, kind)
                });
                continue;
            }
            let light = if asleep { 0.0 } else { 0.7 };
            p.fill(lamps_art::earthy(wet, light), &ell(x, y + 5.0, 62.0, 36.0));
            if asleep {
                p.gloom = lamps_art::in_the_dark();
            }
            let plant = Plant {
                stage,
                asleep,
                into: if stage == RIPE { 0.0 } else { 0.4 },
                ..Plant::ripe(kind, c as u32 * 5 + r as u32)
            };
            p.at(x, y + 8.0, 0.0, BIG, BIG, |p| crop_art::crop(p, &plant));
            p.gloom.1 = 0.0;
            if asleep {
                lamps_art::sleeps(p, vec2(x + 24.0, y - 130.0), 2.4);
            }
        }
    }
    let ink = |d: &mut DrawList, x: f32, y: f32, size: f32, words: &str| {
        letters::inked(d, Face::Plain, x, y, size, CREAM, 3.0, words);
    };
    for (r, kind) in Crop::PAIRS[DARK as usize].iter().enumerate() {
        ink(d, 82.0, 280.0 + r as f32 * 300.0, 25.0, kind.one());
    }
    for (c, words) in [
        "Seeds", "Sprout", "Leaves", "Fruits", "Ripe", "Picked", "No lamp",
    ]
    .into_iter()
    .enumerate()
    {
        ink(d, column(c), 60.0, 22.0, words);
    }
}

/// One hop of a strolling lamp, twelfth by twelfth from left to right, over marks on the ground:
/// while its feet are down they stay where they are.
fn hops(d: &mut DrawList, now: f32) {
    let mut pen = Pen::new(d, now);
    let p = &mut pen;
    p.d.clear(land_of(DARK).ground);
    for (r, way) in [1.0, -1.0].into_iter().enumerate() {
        let y = 260.0 + r as f32 * 330.0;
        for i in 0..12 {
            let hop = lamps_art::Hop::at(i as f32 / 12.0);
            let x = 60.0 + i as f32 * 104.0;
            for k in 0..=1 {
                let mark = x + k as f32 * crate::HOP * way;
                p.path(&[vec2(mark, y + 8.0), vec2(mark, y + 22.0)], 2.4, GOLD_L);
            }
            p.at(x + hop.gone * crate::HOP * way, y, 0.0, 1.0, 1.0, |p| {
                lamps_art::standing(p, 3, 1.0, way, &hop, 0.0)
            });
        }
    }
    p.at(620.0, 700.0, 0.0, 1.0, 1.0, |p| lamps_art::rack(p, 3));
}

/// What stands on the dry planet and on the dark one, alone.
fn pieces(d: &mut DrawList, now: f32) {
    let t = (now * 12.0 + 0.01).floor() / 12.0;
    let mut pen = Pen::new(d, t);
    let p = &mut pen;
    p.d.clear(land_of(DRY).ground);
    p.fill(land_of(DARK).ground, &rr(0.0, 372.0, 1280.0, 348.0, 0.0));
    let mut on = |x: f32, y: f32, f: &dyn Fn(&mut Pen)| {
        p.at(x, y, 0.0, 1.2, 1.2, |p| f(p));
    };
    on(120.0, 222.0, &|p| art::pump(p));
    on(390.0, 222.0, &|p| art::tower(p, 0.6));
    on(620.0, 236.0, &|p| art::arch(p));
    on(860.0, 222.0, &|p| art::boat(p, false, false));
    on(1010.0, 222.0, &|p| art::mesa(p, 2, 1.0));
    on(1110.0, 222.0, &|p| art::cactus(p, 3, 0.0));
    on(1210.0, 222.0, &|p| art::cactus(p, 4, 0.0));
    on(80.0, 340.0, &|p| art::barrel(p, 1));
    on(170.0, 340.0, &|p| art::tap(p, 1, 1.0, art::Tapped::Drips));
    on(490.0, 340.0, &|p| art::reel(p, false));
    on(250.0, 340.0, &|p| art::weed(p, now * 7.0, 0.0));
    on(330.0, 340.0, &|p| art::twig(p, 3, 0.0));
    on(400.0, 340.0, &|p| art::twig(p, 4, 0.0));
    on(90.0, 690.0, &|p| art::lighthouse(p, now * 0.62 + 1.0));
    on(330.0, 690.0, &|p| prop(p, Prop::Dozer, 0, DARK, 0));
    on(600.0, 690.0, &|p| prop(p, Prop::Rack, 0, DARK, 3));
    for i in 0..3 {
        on(740.0 + i as f32 * 110.0, 690.0, &|p| {
            art::shroom(p, i + 3, 0.9)
        });
        on(1010.0 + i as f32 * 95.0, 690.0, &|p| {
            art::crystal(p, i + 1, 0.8)
        });
        on(1090.0 + i as f32 * 50.0, 560.0, &|p| art::bellcup(p, i));
    }
    on(740.0, 520.0, &|p| cave_art::lamp(p, 1.0, 2));
    on(860.0, 480.0, &|p| art::moth(p, now * 24.0, 1.0));
    on(960.0, 520.0, &|p| lamps_art::lost_bulb(p, 0.0, 2));
}
