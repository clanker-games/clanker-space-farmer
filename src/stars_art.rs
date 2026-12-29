//! The star map: the planets as balls, as large beside each other as they are, a card for the
//! load, and the little rocket on its way from one to the other.

use crate::flight::CROSSING;
use crate::hud::pill;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art::Rocket;
use crate::planet::*;
use crate::robot_art::Pose;
use crate::{Crop, Fares, World};
use engine::prelude::*;
use std::f32::consts::PI;

pub(crate) const CARD: Rect = Rect::new(206.0, 350.0, 868.0, 288.0);

/// Where a planet hangs on the map, and how large it is.
pub fn ball(planet: u32) -> (Vec2, f32) {
    [
        (vec2(107.0, 206.0), 47.0),
        (vec2(322.0, 190.0), 69.0),
        (vec2(591.0, 184.0), 101.0),
        (vec2(877.0, 192.0), 86.0),
        (vec2(1140.0, 194.0), 78.0),
        // beside the card, where nothing hung before
        (vec2(1172.0, 500.0), 62.0),
    ][nth(planet)]
}

/// How far apart the rows are, of `n`: closer once there is a crop from every planet.
fn pitch(n: usize) -> f32 {
    if n > 8 { 22.6 } else { 27.0 }
}

/// The middle of a row, of `n`.
fn row(i: u32, n: usize) -> f32 {
    CARD.y + 55.5 + pitch(n) * 0.5 + i as f32 * pitch(n)
}

/// Fewer, and more, of the crop on a row, of `n`.
pub fn knob(i: u32, k: u32, n: usize) -> Rect {
    let high = pitch(n);
    let x = CARD.x + 412.0 + k as f32 * 116.0;
    Rect::new(x, row(i, n) - high * 0.5, 34.0, high)
}

pub fn go_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.bottom() - 62.0, 190.0, 46.0)
}

/// To the page of the pups' routes.
pub fn routes_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.y + 74.0, 190.0, 40.0)
}

/// To the page that asks who stays here.
pub fn who_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.y + 122.0, 190.0, 40.0)
}

pub fn back_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.bottom() - 112.0, 190.0, 42.0)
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
                aboard: Some(w.pair()[0]),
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
    for planet_ in w.there_are() {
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
        let shut = !w.is_open(planet_);
        if shut {
            // nobody has a light on there yet
            p.gloom = (NIGHT, 0.5);
        }
        crate::space_art::planet(&mut p, w, planet_, c, r);
        p.gloom.1 = 0.0;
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
            match (to, shut) {
                (true, _) => GOLD_L,
                (_, true) => GLOVE_S,
                _ => CREAM,
            },
            5.0,
            w.name_of(planet_),
        );
        crate::opens_art::on(w, &mut p, planet_, c, r, to);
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
        } else if let Some(left) = w.left(planet_) {
            fares(w, &mut p, left, c - vec2(0.0, r + 34.0));
        } else if shut {
            crate::opens_art::tag(w, &mut p, planet_, c - vec2(0.0, r + 30.0));
        } else {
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
    if !w.is_open(s.to) {
        let words = match w.may_open(s.to) {
            Ok(_) => "Arrows look at the others    {a} Open it    {b} Stay",
            Err(_) => "Arrows look at the others    {b} Stay",
        };
        pill(&mut p, 640.0, words);
        return;
    }
    pill(
        &mut p,
        640.0,
        if s.row == 0 {
            "Arrows choose where to, and the load    {a} Fly    {b} Stay"
        } else if s.row as usize == w.loadable().len() + 1 && !w.pups.is_empty() && !s.up {
            "{a} See your rocket pups' routes    {b} Stay"
        } else if s.row as usize > w.loadable().len() {
            "{a} Choose which robots stay here    {b} Stay"
        } else {
            "Arrows for fewer or more    {a} Fly    {b} Stay"
        },
    );
}

/// How a farm the farmer is not on fares, over its planet: who stayed, what came in since, and
/// what stops it.
fn fares(w: &World, p: &mut Pen, left: &crate::Left, at: Vec2) {
    let how = w.fares(left);
    if how == Fares::Alone {
        return;
    }
    let came: u32 = left.came_in().sum();
    let words = match how {
        Fares::Works => format!("+{came}"),
        _ => how.says().to_string(),
    };
    let n = left.robots.len();
    let wide = letters::width(Face::Plain, &words, 20.0) + if n > 0 { 84.0 } else { 24.0 };
    let x = at.x - wide / 2.0;
    p.tag("fares", left.planet)
        .sh1(CREAM, 2.6, rr(x, at.y - 15.0, wide, 31.0, 13.0));
    let mut text = x + 12.0;
    if n > 0 {
        // a small head, and how many of them there are
        let r = &left.robots[(w.clock / 90) as usize % n];
        let pose = Pose {
            asks: !matches!(how, Fares::Works | Fares::Full),
            ..Pose::STILL
        };
        crate::view::small_figure(p, r, vec2(x + 24.0, at.y + 12.0), 25.0, &pose);
        letters::text(
            p.d,
            Face::Loud,
            x + 45.0,
            at.y + 7.0,
            17.0,
            BROWN_S,
            &n.to_string(),
        );
        text = x + 45.0 + letters::width(Face::Loud, &n.to_string(), 17.0) + 9.0;
    }
    let ink = match how {
        Fares::Works => LEAF,
        Fares::Full => GOLD_S,
        _ => RED,
    };
    letters::text(p.d, Face::Plain, text, at.y + 7.0, 20.0, ink, &words);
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
        &format!("To {}!", w.name_of(s.to)),
    );
}

fn load(w: &World, p: &mut Pen, s: &crate::Stars) {
    p.tag("load", 0)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 24.0));
    if !w.is_open(s.to) {
        return crate::opens_art::card(w, p, s.to);
    }
    let words = format!("To {}", w.name_of(s.to));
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
            row(1, 1),
            24.0,
            BROWN,
            "There are no crops here to take along.",
        );
    }
    if !w.pups.is_empty() && !s.up {
        let at = routes_button();
        if s.row as usize == crops.len() + 1 {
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
    if !w.robots.is_empty() {
        let at = who_button();
        if s.row > 0 && s.row as usize == crops.len() + 1 + usize::from(!w.pups.is_empty() && !s.up)
        {
            p.sh1(
                GOLD,
                2.6,
                rr(at.x - 5.0, at.y - 5.0, at.w + 10.0, at.h + 10.0, 18.0),
            );
        }
        p.tag("who", 0)
            .sh1(TEAL_L, 2.6, rr(at.x, at.y, at.w, at.h, 14.0));
        let stay = w.robots.iter().filter(|r| r.stays).count();
        let words = match (stay, w.robots.len() - stay) {
            (0, _) => "All robots come".to_string(),
            (_, 0) => "All robots stay".to_string(),
            (n, m) => format!("{n} stay, {m} come"),
        };
        let y = at.center().y + 8.0;
        letters::centered(p.d, Face::Plain, at.center().x, y, 22.0, INK, &words);
    }
    let wanted = w.wanted_on(s.to);
    let n = crops.len();
    for (i, crop) in crops.into_iter().enumerate() {
        line(w, p, s, (i as u32, n), crop, wanted[crop as usize]);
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

fn line(w: &World, p: &mut Pen, s: &crate::Stars, (i, n): (u32, usize), crop: Crop, wanted: u32) {
    let (y, high) = (row(i, n), pitch(n));
    let here = s.row == i + 1;
    p.tag("line", i);
    if here {
        p.fill(
            GOLD_L,
            &rr(CARD.x + 16.0, y - high * 0.5 - 1.0, 612.0, high + 2.0, 11.0),
        );
    }
    let small = high / 27.0;
    p.at(
        CARD.x + 42.0,
        y + 9.0 * small,
        0.0,
        0.64 * small,
        0.64 * small,
        |p| crate::crop_art::picked(p, crop),
    );
    let size = 21.0 * small.sqrt();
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
        let at = knob(i, k, n);
        p.sh1(GLOVE, 2.2, rr(at.x, at.y, at.w, at.h, 9.0));
        letters::centered(
            p.d,
            Face::Loud,
            at.center().x,
            at.center().y + 7.5,
            22.0 * small,
            INK,
            words,
        );
    }
    letters::centered(
        p.d,
        Face::Loud,
        (knob(i, 0, n).right() + knob(i, 1, n).x) / 2.0,
        y + 8.0 * small,
        23.0 * small,
        INK,
        &s.load[crop as usize].to_string(),
    );
}
