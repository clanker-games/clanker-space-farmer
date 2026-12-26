//! The star map: the planets as balls, as large beside each other as they are, a card for the
//! load, and the little rocket on its way from one to the other.

use crate::flight::CROSSING;
use crate::hud::pill;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art::Rocket;
use crate::planet::*;
use crate::town_art::Prop;
use crate::{Crop, World};
use engine::prelude::*;
use std::f32::consts::PI;

const CARD: Rect = Rect::new(206.0, 398.0, 868.0, 238.0);
const ROW: f32 = 36.0;

/// Where a planet hangs on the map, and how large it is.
pub fn ball(planet: u32) -> (Vec2, f32) {
    [
        (vec2(236.0, 214.0), 56.0),
        (vec2(1052.0, 196.0), 82.0),
        (vec2(640.0, 226.0), 120.0),
    ][nth(planet)]
}

fn row(i: u32) -> f32 {
    CARD.y + 70.0 + i as f32 * (ROW - 7.0)
}

/// Fewer, and more, of the crop on a row.
pub fn knob(i: u32, k: u32) -> Rect {
    Rect::new(CARD.x + 412.0 + k as f32 * 116.0, row(i) - 13.0, 34.0, 27.0)
}

pub fn go_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.bottom() - 62.0, 190.0, 46.0)
}

/// To the page of the pups' routes.
pub fn routes_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.y + 74.0, 190.0, 40.0)
}

pub fn back_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.bottom() - 112.0, 190.0, 42.0)
}

/// A planet as it looks from outside: its ground, its water, its fields and its roofs.
pub(crate) fn planet(p: &mut Pen, planet: u32, c: Vec2, r: f32) {
    let (map, land) = (map(planet), crate::view::land_of(planet));
    let globe = map.globe(Wrap::Hexagon);
    let reach = globe.w * 0.5;
    let from = globe.norm(if planet == 2 {
        vec2(34.0 * T, 27.0 * T)
    } else {
        HOME + vec2(0.0, 4.0 * T)
    });
    let on = |at: Vec2| {
        let e = globe.delta(from, at);
        let d = e.length() / reach;
        if d > 0.94 {
            return None;
        }
        let k = if d < 0.001 {
            PI / 2.0
        } else {
            trig::sin(d * PI / 2.0) / d
        };
        Some(c + e * (k * r / reach))
    };
    let ball = p.sh1(land.ground, 4.0, ell_n(c.x, c.y, r, r, 0.0, 64));
    let dim = clipped(&ball, &ell_n(c.x + r * 0.5, c.y + r * 0.55, r, r, 0.0, 40));
    p.fill(land.dim, &dim);
    let k = r / reach * PI / 2.0;
    for road in map.roads.iter().chain(map.ways) {
        let line: Vec<Vec2> = road.iter().filter_map(|&at| on(at)).collect();
        if line.len() > 1 {
            p.path(&line, 1.6, land.path);
        }
    }
    for &(at, size) in map.ponds {
        if let Some(q) = on(at) {
            p.fill(NIGHT_2, &ell(q.x, q.y, size.x * k, size.y * k));
        }
    }
    for field in map.fields {
        if let Some(q) = on(field + vec2(2.5 * T, ROW_PITCH)) {
            let (hw, hh) = (3.1 * T * k, 2.0 * T * k);
            p.fill(SOIL, &rr(q.x - hw, q.y - hh, hw * 2.0, hh * 2.0, 2.0));
        }
    }
    for at in map.trees() {
        if let Some(q) = on(at) {
            p.fill(TEAL, &ell(q.x, q.y, 1.7, 1.7));
        }
    }
    let mut dot = |at: Vec2, color: Color, s: f32| {
        if let Some(q) = on(at) {
            p.sh1(color, 1.3, ell(q.x, q.y, s, s));
        }
    };
    for &(what, at) in map.props {
        if what.is_a_mark() || what == Prop::Clock {
            dot(at, GLOVE, 2.6);
        }
    }
    for &(house, at) in map.houses {
        dot(at, house.color(), 3.6);
    }
    dot(HOME, CREAM, 4.2);
}

fn little_rocket(w: &World, p: &mut Pen, at: Vec2, turn: f32, k: f32) {
    p.tag("rocket", 0).at(at.x, at.y, turn, k, k, |p| {
        crate::place_art::rocket(
            p,
            &Rocket {
                fire: true,
                burn: 1.0,
                ready: true,
                tall: 1.05,
                aboard: Some(w.crops()[0]),
                ..Rocket::STILL
            },
        )
    });
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let Some(s) = &w.stars else { return };
    crate::launch::stars(&mut p, w.clock as f32 * 0.08);
    let flies = s.flies > 0;
    if !flies {
        crate::pups_page::lines(w, &mut p, &ball);
    }
    for planet_ in 0..PLANETS as u32 {
        let (c, r) = ball(planet_);
        let bob = trig::sin(t * 0.7 + planet_ as f32 * 2.0) * 2.5;
        let c = c + vec2(0.0, bob);
        let here = planet_ == w.planet;
        let to = planet_ == s.to;
        p.tag("planet", planet_);
        if to && !flies {
            // a ring round where it goes, that turns
            for i in 0..14 {
                let (s, co) = trig::sin_cos(i as f32 * PI / 7.0 + t * 0.4);
                let q = c + vec2(co, s) * (r + 15.0);
                p.sh1(GOLD, 1.8, ell(q.x, q.y, 4.6, 4.6));
            }
        }
        planet(&mut p, planet_, c, r);
        if flies {
            continue;
        }
        let y = c.y + r + if to { 48.0 } else { 40.0 };
        letters::inked(
            p.d,
            Face::Loud,
            c.x,
            y,
            if to { 32.0 } else { 26.0 },
            if to { GOLD_L } else { CREAM },
            5.0,
            planet_name(planet_),
        );
        if here {
            // the rocket stands where it is
            little_rocket(w, &mut p, c + vec2(0.0, -r - 2.0), 0.0, 0.2);
            letters::inked(
                p.d,
                Face::Plain,
                c.x,
                c.y - r - 62.0,
                22.0,
                GLOVE,
                4.0,
                "You are here",
            );
        } else if !w.been(planet_) {
            letters::inked(
                p.d,
                Face::Plain,
                c.x,
                c.y - r - 24.0,
                22.0,
                GLOVE,
                4.0,
                "New!",
            );
        }
    }
    if flies {
        crosses(w, &mut p, s);
        return;
    }
    crate::pups_page::fleet(w, &mut p, &ball, 0.6);
    load(w, &mut p, s);
    pill(
        &mut p,
        640.0,
        if s.row == 0 {
            "Arrows choose where to, and the load    {a} Fly    {b} Stay"
        } else if s.row as usize > w.loadable().len() {
            "{a} See your rocket pups' routes    {b} Stay"
        } else {
            "Arrows for fewer or more    {a} Fly    {b} Stay"
        },
    );
}

/// From one planet to the other in a high curve, nose first.
fn crosses(w: &World, p: &mut Pen, s: &crate::Stars) {
    let u = (s.flies as f32 / CROSSING as f32).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    let ((a, ra), (b, rb)) = (ball(w.planet), ball(s.to));
    let (a, b) = (a - vec2(0.0, ra), b - vec2(0.0, rb));
    let over = vec2((a.x + b.x) * 0.5, a.y.min(b.y) - 10.0) + vec2(0.0, 330.0);
    let on = |u: f32| {
        let v = 1.0 - u;
        a * (v * v) + over * (2.0 * u * v) + b * (u * u)
    };
    // the way it has come, in puffs
    for i in 0..18 {
        let back = u - i as f32 * 0.024;
        if back <= 0.0 {
            break;
        }
        let q = on(back);
        let size = 3.0 + i as f32 * 0.55;
        p.fill_a(CREAM, 0.5 - i as f32 * 0.026, &ell(q.x, q.y, size, size));
    }
    let way = on((u + 0.01).min(1.0)) - on((u - 0.01).max(0.0));
    let turn = vec2(-way.y, way.x).angle();
    let k = 0.24 + trig::sin(u * PI) * 0.2;
    little_rocket(w, p, on(u), turn, k);
    letters::inked(
        p.d,
        Face::Loud,
        640.0,
        620.0,
        44.0,
        GOLD_L,
        6.0,
        &format!("To {}!", planet_name(s.to)),
    );
}

fn load(w: &World, p: &mut Pen, s: &crate::Stars) {
    p.tag("load", 0)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 24.0));
    let words = format!("To {}", planet_name(s.to));
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 28.0,
        CARD.y + 40.0,
        27.0,
        INK,
        &words,
    );
    let all: u32 = s.load.iter().sum();
    let hold = w.hold();
    // how full it is
    let (x, y, wide) = (CARD.right() - 214.0, CARD.y + 52.0, 190.0);
    let words = format!("{all} of {hold} aboard");
    letters::text(p.d, Face::Plain, x, CARD.y + 40.0, 23.0, INK, &words);
    p.sh1(GLOVE_S, 2.0, rr(x, y, wide, 14.0, 7.0));
    let full = wide * all as f32 / hold.max(1) as f32;
    if full > 8.0 {
        p.fill(LEAF, &rr(x, y, full, 14.0, 7.0));
    }
    let crops = w.loadable();
    if crops.is_empty() {
        letters::text(
            p.d,
            Face::Plain,
            CARD.x + 28.0,
            row(1),
            24.0,
            BROWN,
            "There are no crops here to take along.",
        );
    }
    if !w.pups.is_empty() && !s.up {
        let at = routes_button();
        if s.row as usize > crops.len() {
            p.sh1(
                GOLD,
                2.6,
                rr(at.x - 5.0, at.y - 5.0, at.w + 10.0, at.h + 10.0, 18.0),
            );
        }
        p.sh1(TEAL_L, 2.6, rr(at.x, at.y, at.w, at.h, 14.0));
        let y = at.center().y + 8.0;
        letters::centered(
            p.d,
            Face::Plain,
            at.center().x,
            y,
            22.0,
            INK,
            "Pups' routes",
        );
    }
    let wanted = w.wanted_on(s.to);
    for (i, crop) in crops.into_iter().enumerate() {
        line(w, p, s, i as u32, crop, wanted[crop as usize]);
    }
    for (at, words, color, ink) in [
        (go_button(), "{a} Fly", LEAF, GLOVE),
        (back_button(), "{b} Stay here", GLOVE_S, INK),
    ] {
        p.sh1(color, 2.8, rr(at.x, at.y, at.w, at.h, 14.0));
        let y = at.center().y + 9.0;
        letters::centered(p.d, Face::Plain, at.center().x, y, 25.0, ink, words);
    }
}

fn line(w: &World, p: &mut Pen, s: &crate::Stars, i: u32, crop: Crop, wanted: u32) {
    let y = row(i);
    let here = s.row == i + 1;
    p.tag("line", i);
    if here {
        p.fill(GOLD_L, &rr(CARD.x + 16.0, y - 15.0, 612.0, ROW - 5.0, 12.0));
    }
    p.at(CARD.x + 42.0, y + 11.0, 0.0, 0.82, 0.82, |p| {
        crate::crop_art::picked(p, crop)
    });
    let size = 21.0;
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 66.0,
        y + 7.0,
        size,
        INK,
        crop.plural(),
    );
    let there = format!("{} here", w.stored(crop));
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 214.0,
        y + 7.0,
        size,
        BROWN,
        &there,
    );
    if wanted > 0 {
        // somebody there asks for these
        let words = format!("{wanted} wanted");
        letters::text(p.d, Face::Plain, CARD.x + 304.0, y + 7.0, size, RED, &words);
    }
    for (k, words) in [(0, "-"), (1, "+")] {
        let at = knob(i, k);
        p.sh1(GLOVE, 2.2, rr(at.x, at.y, at.w, at.h, 9.0));
        letters::centered(
            p.d,
            Face::Loud,
            at.center().x,
            at.y + 21.0,
            22.0,
            INK,
            words,
        );
    }
    letters::centered(
        p.d,
        Face::Loud,
        (knob(i, 0).right() + knob(i, 1).x) / 2.0,
        y + 8.0,
        23.0,
        INK,
        &s.load[crop as usize].to_string(),
    );
}
