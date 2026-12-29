//! What a closed planet looks like on the star map: a padlock asleep on it, a price over it, and
//! a card with the two ways in.

use crate::letters::{self, Face};
use crate::opens::SPRINGS;
use crate::pen::{pal::*, *};
use crate::place_art::Rocket;
use crate::stars_art::{CARD, back_button, go_button};
use crate::talk::purse;
use crate::{Crop, PlanetsAsk, World};
use engine::prelude::*;

/// A padlock about its middle, a head high of 60. It sleeps, wakes when it is looked at, and has
/// been off for `sprung` steps.
fn lock(p: &mut Pen, seed: u32, awake: bool, sprung: Option<u32>) {
    let u = sprung.map_or(0.0, |n| n as f32 / SPRINGS as f32);
    // the shackle jumps up out of one side
    let up = 9.0 * pop((u * 4.0).min(1.0)) * f32::from(u8::from(sprung.is_some()));
    let bow = [
        vec2(-13.0, -8.0 + up * 0.1),
        vec2(-13.0, -20.0 - up),
        vec2(-7.0, -29.0 - up),
        vec2(0.0, -31.0 - up),
        vec2(7.0, -29.0 - up),
        vec2(13.0, -20.0 - up),
        vec2(13.0, -8.0 - up * 1.3),
    ];
    p.path(&bow, 11.5, INK);
    p.path(&bow, 6.5, STEEL);
    let body = p.sh1(GOLD, 3.0, rr(-23.0, -13.0, 46.0, 37.0, 11.0));
    p.shade(GOLD_S, &body, &rr(-30.0, 14.0, 60.0, 20.0, 0.0));
    p.fill(GOLD_L, &rr(-17.0, -9.5, 15.0, 4.6, 2.3));
    let open = match sprung {
        Some(_) => 1.15,
        None if awake => blink(p.t, seed),
        None => 0.0,
    };
    let look = if sprung.is_some() {
        (0.0, -0.8)
    } else {
        (0.0, 0.5)
    };
    p.eye_ink(-8.5, 0.0, 5.4, 7.2, look, open, 1.6);
    p.eye_ink(8.5, 0.0, 5.4, 7.2, look, open, 1.6);
    if sprung.is_some() {
        p.oh(0.0, 14.5, 9.0, 8.0);
    } else {
        // a keyhole of a mouth, that breathes
        let breath = 1.0 + 0.16 * trig::sin(p.t * 2.2 + seed as f32);
        p.fill(INK, &ell(0.0, 12.6, 3.5 * breath, 3.5 * breath));
        p.fill(
            INK,
            &poly(&[(-1.6, 13.0), (1.6, 13.0), (3.0, 20.0), (-3.0, 20.0)]),
        );
    }
}

/// The lock on a planet that is closed, or the one that has just come off it.
pub(crate) fn on(w: &World, p: &mut Pen, planet: u32, c: Vec2, r: f32, looked_at: bool) {
    let k = (r / 62.0).clamp(0.85, 1.3);
    p.tag("lock", planet);
    if !w.is_open(planet) {
        let nod = trig::sin(p.t * 1.1 + planet as f32 * 1.7) * 0.05;
        let k = if looked_at { k * 1.12 } else { k };
        p.at(c.x, c.y + 4.0, nod, k, k, |p| {
            lock(p, planet, looked_at, None)
        });
        return;
    }
    let Some((_, n)) = w.sprung.filter(|s| s.0 == planet) else {
        return;
    };
    // it shakes, jumps off and falls out of the picture, and stars fly from where it hung
    let n = n as f32;
    let shake = if n < 14.0 {
        trig::sin(n * 2.4) * 3.0
    } else {
        0.0
    };
    let fall = (n - 14.0).max(0.0);
    let at = c + vec2(shake + fall * 1.7, 4.0 - fall * 6.4 + fall * fall * 0.36);
    for i in 0..9 {
        let far = r * 0.35 + fall * 3.0;
        let q = c + Vec2::from_angle(i as f32 * 0.698 + 0.3) * far;
        let size = (1.0 - fall / 40.0).max(0.0) * 6.0;
        if fall > 0.0 && size > 0.5 {
            p.sh1(GOLD_L, 1.6, ell(q.x, q.y, size, size));
        }
    }
    let off = if fall > 0.0 { Some(n as u32) } else { None };
    p.at(at.x, at.y, fall * 0.045, k, k, |p| {
        lock(p, planet, true, off)
    });
}

/// What a closed planet costs, over it.
pub(crate) fn tag(w: &World, p: &mut Pen, planet: u32, at: Vec2) {
    let Some(price) = w.planet_price(planet) else {
        return;
    };
    let words = price.to_string();
    let wide = letters::width(Face::Loud, &words, 20.0) + 46.0;
    let x = at.x - wide / 2.0;
    let color = if w.may_open(planet).is_ok() {
        GOLD_L
    } else {
        CREAM
    };
    p.tag("price", planet)
        .sh1(color, 2.6, rr(x, at.y - 15.0, wide, 31.0, 13.0));
    purse(p, x + 18.0, at.y + 7.5, 20.0, INK, &words);
}

/// A bar that is full at `n` of `all`.
fn bar(p: &mut Pen, at: Rect, n: u32, all: u32, color: Color) {
    p.sh1(GLOVE_S, 2.0, rr(at.x, at.y, at.w, at.h, 7.0));
    let full = at.w * (n as f32 / all.max(1) as f32).min(1.0);
    if full > 8.0 {
        p.fill(color, &rr(at.x, at.y, full, at.h, 7.0));
    }
}

/// The card for a planet that is closed: what is there, and what opens it.
pub(crate) fn card(w: &World, p: &mut Pen, to: u32) {
    let name = w.name_of(to);
    let price = w.planet_price(to).unwrap_or(0);
    let (left, top) = (CARD.x + 28.0, CARD.y);
    p.tag("shut", to);
    let words = format!("{name} is closed");
    letters::text(p.d, Face::Loud, left, top + 40.0, 27.0, INK, &words);
    let x = left + letters::width(Face::Loud, &words, 27.0) + 26.0;
    let grow = Crop::pair(to);
    for (i, crop) in grow.into_iter().enumerate() {
        let x = x + i as f32 * 32.0;
        p.at(x + 6.0, top + 41.0, 0.0, 0.72, 0.72, |p| {
            crate::crop_art::picked(p, crop)
        });
    }
    letters::text(
        p.d,
        Face::Plain,
        left,
        top + 72.0,
        22.0,
        BROWN_S,
        crate::hud::planet_says(to),
    );
    // the two ways in, side by side, or both of them asked for
    let both = w.tuning.planets_ask == PlanetsAsk::RocketAndCogs;
    let wide = 286.0;
    let place = |k: f32| Rect::new(left + k * (wide + 22.0), top + 92.0, wide, 172.0);
    for k in [0.0, 1.0] {
        let at = place(k);
        p.sh1(GROUND_3, 2.4, rr(at.x, at.y, at.w, at.h, 16.0));
    }
    let at = place(0.0);
    let (x, y) = (at.x + 70.0, at.y);
    p.at(at.x + 33.0, y + 108.0, 0.08, 0.33, 0.33, |p| {
        crate::place_art::rocket(p, &Rocket::STILL)
    });
    let (head, lines) = if both {
        if w.has_a_rocket_for_it() {
            (
                "A full rocket",
                ["You filled one, so you", "may pick a planet."],
            )
        } else {
            (
                "Fill a rocket",
                ["Each full one lets you", "pick one more planet."],
            )
        }
    } else {
        match w.rockets_to(to).unwrap_or(1) {
            1 => (
                "Fill one rocket",
                ["and it opens by itself,", "for nothing."],
            ),
            n => (
                [
                    "",
                    "",
                    "Fill two rockets",
                    "Fill three rockets",
                    "Fill four rockets",
                ][n.min(4) as usize],
                [
                    [
                        "",
                        "",
                        "One other opens first,",
                        "Two others open first,",
                        "Three others open first,",
                    ][n.min(4) as usize],
                    "and it costs nothing.",
                ],
            ),
        }
    };
    letters::text(p.d, Face::Loud, x, y + 32.0, 17.0, INK, head);
    for (i, line) in lines.into_iter().enumerate() {
        let y = y + 58.0 + i as f32 * 24.0;
        letters::text(p.d, Face::Plain, x, y, 21.0, BROWN_S, line);
    }
    if both && w.has_a_rocket_for_it() {
        crate::talk::tick(p, at.x + 26.0, y + 142.0);
        letters::text(p.d, Face::Plain, at.x + 46.0, y + 149.0, 21.0, LEAF, "Done");
    } else if let Some((planet, n, all)) = w.nearest_rocket() {
        let words = format!("{}'s: {n} of {all} crops", w.name_of(planet));
        letters::text(p.d, Face::Plain, at.x + 18.0, y + 138.0, 21.0, INK, &words);
        bar(
            p,
            Rect::new(at.x + 18.0, y + 148.0, wide - 36.0, 12.0),
            n,
            all,
            LEAF,
        );
    }
    let at = place(1.0);
    let (x, y) = (at.x + 70.0, at.y);
    let turn = p.t * 0.3;
    crate::folk_art::cog(p, at.x + 38.0, y + 66.0, turn, 2.3);
    let head = format!("{} {price} cogs", if both { "And pay" } else { "Or pay" });
    letters::text(p.d, Face::Loud, x, y + 32.0, 17.0, INK, &head);
    let every = format!("{} crops in a rocket", w.tuning.crops_a_cog);
    let lacks = w.town.cogs < price;
    let lines = match w.closed().next() {
        // where to get the rest
        _ if both && lacks && w.is_paid_for_crops() => [every.as_str(), "earn one. Favors too."],
        _ if both && lacks => ["Favors and the market", "bring them in."],
        _ if both => ["The farther ahead,", "the more it costs."],
        Some(next) if next != to => ["to go out of turn. The", "farther, the more."],
        _ => ["and it opens now, with", "no rocket to fill."],
    };
    for (i, line) in lines.into_iter().enumerate() {
        let y = y + 58.0 + i as f32 * 24.0;
        letters::text(p.d, Face::Plain, x, y, 21.0, BROWN_S, line);
    }
    let words = match price.saturating_sub(w.town.cogs) {
        0 => format!("You have {}", w.town.cogs),
        lacks => format!("You have {}: {lacks} to go", w.town.cogs),
    };
    letters::text(p.d, Face::Plain, at.x + 18.0, y + 138.0, 21.0, INK, &words);
    bar(
        p,
        Rect::new(at.x + 18.0, y + 148.0, wide - 36.0, 12.0),
        w.town.cogs,
        price,
        GOLD,
    );
    // and what to press
    let may = w.may_open(to).is_ok();
    let at = go_button();
    p.tag("open", 0).sh1(
        if may { GOLD } else { GLOVE_S },
        2.8,
        rr(at.x, at.y, at.w, at.h, 14.0),
    );
    let ink = if may { INK } else { STEEL_S };
    let words = format!("{{a}} Open: {price}");
    let wide = letters::width(Face::Plain, &words, 25.0);
    let (x, y) = (at.center().x - wide * 0.5 - 13.0, at.center().y + 9.0);
    letters::text(p.d, Face::Plain, x, y, 25.0, ink, &words);
    crate::folk_art::cog(p, x + wide + 17.0, at.center().y, 0.2, 1.05);
    let at = back_button();
    p.sh1(GLOVE_S, 2.8, rr(at.x, at.y, at.w, at.h, 14.0));
    let y = at.center().y + 9.0;
    letters::centered(
        p.d,
        Face::Plain,
        at.center().x,
        y,
        25.0,
        INK,
        "{b} Stay here",
    );
}
