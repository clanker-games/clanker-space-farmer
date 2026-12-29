//! The light on the dark planet as it is drawn: a pool of it under every lamp, what stands in one
//! and what does not, the beam of the lighthouse, the lamps themselves and the rack they hang
//! in. Warm light is light that crops grow by, and its brightest ring is just as far as it
//! reaches; what glows teal, violet or orange glows for itself.

use crate::lab::Quirk;
use crate::lands_art as art;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::town_art::Prop;
use crate::view::{VIEW, hash, lump};
use crate::{Lamp, RIPE, World};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// What everything goes toward where no light falls.
const NIGHTFALL: Color = Color::hex(0x20264a);
/// And what the ground goes toward in the light.
const SANDY: Color = Color::hex(0xc9b48e);
const EARTHY: Color = Color::hex(0xb98a6a);

/// A light's color on the ground, in its outer ring and in its middle. Lamplight goes by way of
/// violet to a warm sand, since a plain mix of the two would be gray. A ring costs by its
/// height, and there are many, so two have to do.
type Glow = [Color; 2];
pub(crate) const WARM: Glow = [Color::hex(0x6f6294), Color::hex(0xc4a084)];
const COOL: [Glow; 3] = [
    [Color::hex(0x3a6c8b), Color::hex(0x55a5a6)],
    [Color::hex(0x594c98), Color::hex(0x8772c8)],
    [Color::hex(0x725074), Color::hex(0xb67d68)],
];
/// How large the two rings of a light are, one inside the other.
const WARM_RINGS: [f32; 2] = [1.28, 1.0];
const COOL_RINGS: [f32; 2] = [0.92, 0.56];

/// One light on the ground.
pub struct Lit {
    at: Vec2,
    /// How far a ring of 1 reaches.
    reach: Vec2,
    glow: &'static Glow,
    rings: [f32; 2],
    /// How much of its color the ground takes.
    strong: f32,
}

/// Every light there is near the view, on the planet where it is dark, and none on another.
pub fn lights(w: &World, cam: Vec2, t: f32) -> Vec<Lit> {
    if !w.is_dark() {
        return Vec::new();
    }
    let wrap = w.globe();
    let warm = |at: Vec2, reach: Vec2, strong: f32| Lit {
        at,
        reach,
        glow: &WARM,
        rings: WARM_RINGS,
        strong,
    };
    let cool = |at: Vec2, reach: Vec2, k: usize, strong: f32| Lit {
        at,
        reach,
        glow: &COOL[k % 3],
        rings: COOL_RINGS,
        strong,
    };
    let mut out: Vec<Lit> = w
        .pools()
        .into_iter()
        .map(|pool| warm(pool.at, pool.reach, 1.0))
        .collect();
    // a lamp that hops is drawn a little off from where it is
    for (i, lamp) in w.night.works.lamps.iter().enumerate() {
        out[i].at = w.lamp_hops(lamp).0;
    }
    for &(what, at) in w.map().props {
        match what {
            Prop::Lamp => out.push(warm(at + vec2(30.0, 4.0), vec2(104.0, 62.0), 0.9)),
            Prop::Lighthouse => out.push(warm(at, vec2(96.0, 56.0), 0.7)),
            _ => {}
        }
    }
    if w.gathering().is_some() {
        let at = w.evening_middle() + vec2(0.0, 10.0);
        out.push(warm(at, vec2(190.0, 104.0), 0.9));
    }
    if w.taste() == Some(Quirk::Glowing) && w.inside.is_none() {
        out.push(cool(w.farmer.pos, vec2(150.0, 92.0), 2, 0.8));
    }
    for (i, at) in w.map().trees().enumerate() {
        let breath = 1.0 + trig::sin(t * 1.1 + i as f32 * 3.0) * 0.025;
        let size = shroom_size(i as u32) * breath;
        out.push(cool(at, vec2(128.0, 82.0) * size, i, 0.9));
    }
    for (i, &(at, size, _)) in w.map().rocks.iter().enumerate() {
        out.push(cool(at, vec2(92.0, 56.0) * size, i + 1, 0.7));
    }
    for (i, tile) in w.tiles.iter().enumerate() {
        if tile.quirks.has(Quirk::Glowing) && tile.stage + 1 >= RIPE {
            out.push(cool(w.tile_at(i), vec2(62.0, 40.0), 2, 0.8));
        }
    }
    out.retain(|l| {
        let e = wrap.delta(cam, l.at);
        let r = l.reach * l.rings[0];
        e.x.abs() < VIEW.x * 0.5 + r.x + 60.0 && e.y.abs() < VIEW.y * 0.5 + r.y + 120.0
    });
    out
}

/// How large a mushroom is, by its number.
pub fn shroom_size(i: u32) -> f32 {
    0.85 + hash(i, 811) * 0.5
}

/// How light it is somewhere, 0 to 1.
pub fn level(wrap: Globe, lights: &[Lit], at: Vec2) -> f32 {
    lights.iter().fold(0.0, |most: f32, l| {
        let e = wrap.delta(l.at, at);
        let r = l.reach * l.rings[0];
        let d = vec2(e.x / r.x, e.y / r.y).length();
        most.max((1.0 - ease(d - 0.3)) * l.strong)
    })
}

/// Something of the ground's own color, in so much light.
pub fn sandy(color: Color, light: f32) -> Color {
    mix(color, SANDY, light * 0.5)
}

/// Soil in so much light.
pub fn earthy(color: Color, light: f32) -> Color {
    mix(color, EARTHY, light * 0.45)
}

/// The gloom on what stands in so much light, over what the whole picture is dimmed by.
pub fn gloom(page: (Color, f32), light: f32, most: f32) -> (Color, f32) {
    let k = most * (1.0 - light);
    let all = 1.0 - (1.0 - k) * (1.0 - page.1);
    if all <= 0.0 {
        return page;
    }
    (mix(NIGHTFALL, page.0, page.1 / all), all)
}

fn each(w: &World, cam: Vec2, at: Vec2, margin: f32, mut f: impl FnMut(Vec2)) {
    let wrap = w.globe();
    for q in wrap.copies(wrap.norm(at), cam, VIEW, margin) {
        f(q);
    }
}

/// A pool of light: a large one has more corners than the pen gives, or they would show.
fn pool(q: Vec2, reach: Vec2) -> Out {
    let n = (reach.x as usize / 3).clamp(24, 80);
    ell_n(q.x, q.y, reach.x, reach.y, 0.0, n)
}

/// The light on open ground: every light's outer ring and then every middle, so that where two meet
/// they run together.
pub fn pools(w: &World, p: &mut Pen, cam: Vec2, lights: &[Lit], ground: Color) {
    p.tag("light", 0);
    for k in 0..2 {
        for l in lights {
            let r = l.reach * l.rings[k];
            each(w, cam, l.at, r.x + 4.0, |q| {
                p.fill(mix(ground, l.glow[k], l.strong), &pool(q, r));
            });
        }
    }
}

/// The light on a stretch of a bed: `body` is its outline on the screen, whose middle is `at`
/// on the map and `q` on the screen, `half` as wide.
pub fn on_bed(
    w: &World,
    p: &mut Pen,
    lights: &[Lit],
    soil: Color,
    body: &[Vec2],
    (at, q, half): (Vec2, Vec2, f32),
) {
    for (k, shine) in [0.38, 0.7].into_iter().enumerate() {
        for l in lights {
            let r = l.reach * l.rings[k];
            let e = w.globe().delta(at, l.at);
            if e.x.abs() < half + r.x && e.y.abs() < 24.0 + r.y {
                let shine = if l.glow == &WARM { shine } else { shine * 0.45 };
                let color = mix(soil, EARTHY, shine * l.strong);
                p.shade(color, body, &pool(q + e, r));
            }
        }
    }
}

/// Still water with a moon in it.
pub fn moon_pond(p: &mut Pen, r: Vec2, bank: Color) {
    let (x, y) = (r.x, r.y);
    p.fill(bank, &ell(0.0, 6.0, x + 16.0, y + 15.0));
    let water = p.sh1(
        Color::hex(0x3d6fb0),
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
        Color::hex(0x2f5794),
        &water,
        &ell(0.0, 14.0, x * 0.95, y * 0.9),
    );
    let w = trig::sin(p.t * 1.1);
    // the moon breaks into bars at its foot
    let moon = Color::hex(0xfdf1c4);
    p.fill(Color::hex(0x6a8dbb), &ell(-10.0, -6.0, 62.0, 40.0));
    p.fill(moon, &ell(-10.0, -10.0, 42.0, 27.0));
    p.fill(Color::hex(0xe9d596), &ell(-22.0, -15.0, 9.0, 5.0));
    p.fill(Color::hex(0xe9d596), &ell(4.0, -3.0, 6.4, 3.6));
    p.fill(Color::hex(0xe9d596), &ell(2.0, -21.0, 5.0, 2.8));
    for (i, (y, half)) in [(23.0, 32.0), (32.0, 21.0), (40.0, 11.0)]
        .into_iter()
        .enumerate()
    {
        let x = -10.0 + w * [4.0, -5.0, 6.0][i];
        p.path(&[vec2(x - half, y), vec2(x + half, y)], 4.6, moon);
    }
    for i in 0..9 {
        let (s, c) = trig::sin_cos(i as f32 * 2.4);
        let k = 0.55 + (i % 4) as f32 * 0.1;
        let size = 1.8 + trig::sin(p.t * 2.0 + i as f32 * 1.7) * 0.8;
        p.fill(CREAM, &ell(c * k * x, s * k * y, size, size));
    }
    for (a, b) in [(-0.72, 0.36), (0.6, 0.3), (0.44, -0.5)] {
        let x = a * x + w * 4.0;
        p.line(
            &[(x, b * y), (x + 14.0, b * y + 3.0), (x + 28.0, b * y)],
            3.0,
            Color::hex(0x86b6e6),
        );
    }
}

// ---- the lamps ----

/// Where in a hop a strolling lamp is.
pub struct Hop {
    /// How far of the way, 0 to 1, and how high, 0 to 1.
    pub gone: f32,
    pub up: f32,
    /// How far through its rest on the ground, 1 while it is in the air.
    rests: f32,
}

impl Hop {
    /// On the ground, for good.
    const STILL: Hop = Hop {
        gone: 0.0,
        up: 0.0,
        rests: 1.0,
    };

    /// `u` of the way through one: it rests first, and then it leaps.
    pub fn at(u: f32) -> Hop {
        let leap = ((u - RESTS) / (1.0 - RESTS)).max(0.0);
        Hop {
            gone: ease(leap),
            up: trig::sin(leap * PI),
            rests: (u / RESTS).min(1.0),
        }
    }
}

/// The share of a hop it stands on the ground.
const RESTS: f32 = 0.4;

/// A lamp that stands or strolls, about the ground under it.
pub fn lamp(w: &World, p: &mut Pen, i: usize) {
    let lamp = &w.night.works.lamps[i];
    let (_, way, _) = w.lamp_hops(lamp);
    let since = w.night.works.turn.wrapping_sub(lamp.since) as f32 * DT;
    // it springs open as it is let go of
    let open = pop((since / 0.35).min(1.0)).max(0.1);
    let hop = if lamp.strolls {
        Hop::at((w.strolled(lamp) / crate::HOP).fract())
    } else {
        Hop::STILL
    };
    standing(p, i as u32 + 3, open, way, &hop, crate::clear::bow(w, i));
}

/// One as it stands or leaps, facing the way it goes.
pub fn standing(p: &mut Pen, seed: u32, open: f32, way: f32, hop: &Hop, bow: f32) {
    let up = hop.up;
    // it draws itself in before a leap, is long in the air, and gives as it lands
    let give = wobble(hop.rests, 1.0) * 0.12 - up * 0.09;
    let face = if way < 0.0 { -1.0 } else { 1.0 };
    p.shadow(0.0, 0.0, 19.0 - up * 5.0, 5.6 - up * 1.4);
    p.at(
        0.0,
        -up * 15.0,
        way * up * 0.12,
        1.15 * (1.0 + give) * face,
        1.15 * (1.0 - give),
        |p| crate::cave_art::lamp_alone(p, open, seed, bow),
    );
}

/// The lamp in the farmer's hand, hung from the origin.
pub fn in_hand(p: &mut Pen) {
    let sway = trig::sin(p.t * 3.1) * 0.08;
    p.at(0.0, 0.0, sway, 1.1, 1.1, |p| {
        // its legs folded away over it
        for x in [-3.0, 0.0, 3.0] {
            p.path(&[vec2(x, -3.0), vec2(x * 1.6, -13.0)], 4.6, INK);
            p.path(&[vec2(x, -3.0), vec2(x * 1.6, -13.0)], 1.6, STEEL);
        }
        crate::cave_art::bulb(p, true, 5);
    });
}

/// Where the lamps hang that nobody has taken: `n` of them, asleep.
pub fn rack(p: &mut Pen, n: u32) {
    let t = p.t;
    p.shadow(2.0, 0.0, 52.0, 8.0);
    for x in [-42.0, 42.0] {
        p.path(&[vec2(x, -1.0), vec2(x, -66.0)], 11.0, INK);
        p.path(&[vec2(x, -1.0), vec2(x, -66.0)], 5.6, WOOD_S);
    }
    p.sh1(WOOD, 2.4, rr(-54.0, -74.0, 108.0, 11.0, 5.0));
    // a small roof, with a star on it
    let roof = p.sh1(
        TEAL,
        2.6,
        poly(&[(-60.0, -76.0), (-44.0, -94.0), (44.0, -94.0), (60.0, -76.0)]),
    );
    p.shade(TEAL_S, &roof, &rr(-70.0, -82.0, 140.0, 10.0, 0.0));
    p.sh1(GOLD, 2.0, star(vec2(0.0, -97.0), 11.0, 0.0));
    let shown = n.min(4);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 22.0;
        p.path(&[vec2(x, -64.0), vec2(x, -57.0)], 3.0, INK);
        if i < shown {
            let sway = trig::sin(t * 1.3 + i as f32 * 1.9) * 0.07;
            p.at(x, -53.0, sway, 0.82, 0.82, |p| {
                crate::cave_art::bulb(p, false, i)
            });
        }
    }
}

fn star(c: Vec2, r: f32, turn: f32) -> Out {
    (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { r } else { r * 0.46 };
            c + Vec2::from_angle(i as f32 * PI / 5.0 - PI / 2.0 + turn) * r
        })
        .collect()
}

/// A hill that went to sleep with its cap on.
pub fn dozer(p: &mut Pen) {
    const HILL: Color = Color::hex(0x6f7cc0);
    const HILL_S: Color = Color::hex(0x525d9a);
    const HILL_L: Color = Color::hex(0x95a1dc);
    let t = p.t;
    let breath = trig::sin(t * 1.2);
    p.shadow(6.0, 2.0, 132.0, 18.0);
    let q = 1.0 + breath * 0.018;
    p.at(0.0, 0.0, 0.0, 2.0 - q, q, |p| {
        let hill = p.sh1(
            HILL,
            3.2,
            blob(
                &[
                    (-122.0, 4.0),
                    (-112.0, -44.0),
                    (-74.0, -92.0),
                    (-14.0, -112.0),
                    (48.0, -98.0),
                    (98.0, -54.0),
                    (122.0, 2.0),
                    (60.0, 12.0),
                    (-60.0, 12.0),
                ],
                0.16,
            ),
        );
        p.shade(HILL_S, &hill, &ell_r(96.0, -20.0, 40.0, 88.0, -0.35));
        p.shade(HILL_L, &hill, &ell_r(-74.0, -74.0, 24.0, 9.0, -0.7));
        // two hands on its middle, which rise and fall
        for (x, lean) in [(-34.0, 0.25), (26.0, -0.25)] {
            p.at(x, -9.0, lean, 1.0, 1.0, |p| {
                p.sh1(HILL_L, 2.4, ell(0.0, 0.0, 19.0, 9.0));
                for k in [-7.0, 1.0, 9.0] {
                    p.path(&[vec2(k, 1.0), vec2(k + 1.0, 6.0)], 1.8, HILL_S);
                }
            });
        }
        // shut eyes with lashes, a round nose and a mouth that puffs
        for x in [-36.0, 14.0] {
            p.line(
                &[(x - 11.0, -57.0), (x, -50.0), (x + 11.0, -57.0)],
                3.6,
                INK,
            );
            for k in [-7.0, 0.0, 7.0] {
                let y = -52.0 - (k * k) * 0.06;
                p.path(&[vec2(x + k, y), vec2(x + k * 1.3, y + 6.0)], 2.2, INK);
            }
        }
        for x in [-54.0, 32.0] {
            p.fill(Color::hex(0xb58fc4), &ell(x, -42.0, 10.0, 6.0));
        }
        p.sh1(HILL_L, 2.4, ell(-11.0, -44.0, 11.0, 9.0));
        let puff = 3.4 + breath * 1.6;
        p.sh1(MOUTH, 2.0, ell(-10.0, -26.0, puff * 1.3, puff));
        cap(p, breath);
    });
    sleeps(p, vec2(26.0, -138.0), 1.7);
}

/// Its cap: red and cream, over one eye nearly, with a bobble at the end.
fn cap(p: &mut Pen, breath: f32) {
    let end = vec2(116.0 + breath * 2.0, -58.0 + breath * 3.0);
    let cloth = p.sh1(
        RED,
        3.0,
        blob(
            &[
                (-60.0, -92.0),
                (-44.0, -128.0),
                (-6.0, -152.0),
                (44.0, -146.0),
                (90.0, -108.0),
                (end.x + 5.0, end.y - 12.0),
                (end.x - 6.0, end.y - 4.0),
                (76.0, -88.0),
                (46.0, -106.0),
                (42.0, -92.0),
            ],
            0.15,
        ),
    );
    for (x, y, wide, lean) in [
        (-22.0, -128.0, 9.0, 0.5),
        (18.0, -136.0, 9.0, 0.15),
        (58.0, -122.0, 8.0, -0.5),
        (92.0, -92.0, 6.0, -0.75),
    ] {
        p.shade(CREAM, &cloth, &ell_r(x, y, wide, 44.0, lean));
    }
    p.at(0.0, 0.0, 0.0, 1.0, 1.0, |p| {
        let hem = blob(
            &[
                (-70.0, -92.0),
                (-52.0, -106.0),
                (-8.0, -114.0),
                (36.0, -108.0),
                (52.0, -94.0),
                (40.0, -82.0),
                (-8.0, -94.0),
                (-56.0, -78.0),
            ],
            0.15,
        );
        p.sh1(GLOVE, 3.0, hem);
    });
    p.sh1(GLOVE, 2.6, ell(end.x, end.y, 13.0, 12.0));
    p.fill(GLOVE_S, &ell(end.x + 3.0, end.y + 4.0, 7.0, 5.0));
}

/// Letters on their way up from whatever sleeps, light on the dark.
pub fn sleeps(p: &mut Pen, at: Vec2, size: f32) {
    for k in 0..2 {
        let u = (p.t * 0.3 + k as f32 / 2.0 + at.x * 0.013).fract();
        let s = (3.4 + u * 3.0) * size;
        let q = at + vec2(u * 11.0, -u * 22.0) * size;
        if u > 0.85 {
            continue;
        }
        p.path(
            &[
                q,
                q + vec2(s, 0.0),
                q + vec2(0.0, s * 1.15),
                q + vec2(s, s * 1.15),
            ],
            1.9 * size.sqrt(),
            Color::hex(0xb9c4f2),
        );
    }
}

/// A moth, one to each lamp: where it is just now from the lamp's foot, how high, how its wings
/// are, and which way it goes.
pub fn moth(now: f32, seed: u32) -> (Vec2, f32, f32, f32) {
    let f = seed as f32;
    let (sin, cos) = trig::sin_cos(now * 1.7 + f * 2.1);
    let high = 84.0 + trig::sin(now * 2.9 + f) * 14.0;
    let face = if sin > 0.0 { -1.0 } else { 1.0 };
    (
        vec2(17.0 + cos * 36.0, sin * 13.0),
        high,
        now * 24.0 + f,
        face,
    )
}

/// The light out of the lighthouse, from its lamp to where it falls. It is drawn before what
/// stands about if it looks away, and after it if it looks this way.
pub fn shaft(w: &World, p: &mut Pen, cam: Vec2, before: bool) {
    let (Some((way, falls)), Some(foot)) = (w.beam(), w.lighthouse()) else {
        return;
    };
    if !w.is_dark() || (trig::sin(way) < 0.0) != before {
        return;
    }
    let (sin, cos) = trig::sin_cos(way);
    let ring = crate::lamps::RING_OF_LIGHT;
    each(w, cam, foot, 760.0, |q| {
        let lamp = q + vec2(cos * 0.03 * art::LANTERN + cos * 9.0, -art::LANTERN + 7.0);
        let fall = q + vec2(cos * ring.x, sin * ring.y);
        // from the lamp to the two sides of the pool it makes, seen from here
        let e = (fall - lamp).normalized();
        let side = vec2(-e.y, e.x);
        let mut out = vec![lamp + side * 5.0];
        let a = side.angle();
        out.extend((0..=16).map(|i| {
            let (s, c) = trig::sin_cos(a - PI * i as f32 / 16.0);
            fall + vec2(c * falls.reach.x, s * falls.reach.y) * 0.86
        }));
        out.push(lamp - side * 5.0);
        p.tag("beam", 0).fill_a(FLAME_L, 0.13, &out);
    });
}

pub fn fireflies(w: &World, p: &mut Pen, cam: Vec2) {
    if !w.is_dark() {
        return;
    }
    p.tag("firefly", 0);
    let globe = w.globe();
    let t = w.clock as f32 / 60.0;
    for i in 600..636u32 {
        let k = |n| hash(i, n);
        let at = vec2(k(1) * globe.w, k(2) * globe.h)
            + vec2(
                trig::sin(t * (0.5 + k(4) * 0.4) + k(5) * TAU) * 46.0,
                trig::sin(t * (0.7 + k(6) * 0.5) + k(7) * TAU) * 26.0,
            );
        // it goes out now and then
        let on = ease(trig::sin(t * 1.3 + k(8) * TAU) * 1.6 + 0.9);
        if on > 0.05 {
            each(w, cam, at, 20.0, |q| {
                p.fill_a(Color::hex(0xf5f08a), 0.2 * on, &ell(q.x, q.y, 8.0, 8.0));
                p.fill(Color::hex(0xfbf7b0), &ell(q.x, q.y, 2.8 * on, 2.8 * on));
            });
        }
    }
}

/// Where the lamp in hand would stand, how far it would shine, and how far it would stroll.
pub fn spot(w: &World, p: &mut Pen, cam: Vec2) {
    if !w.night.held {
        return;
    }
    let Some(at) = w.lamp_spot() else { return };
    let (reach, [left, right]) = (w.lamp_reach(), w.stroll_from(at));
    let turn = w.clock as f32 * 0.008;
    each(w, cam, at, 420.0, |q| {
        p.tag("spot", 0);
        let n = 30;
        for i in 0..n {
            let (s, c) = trig::sin_cos(i as f32 * TAU / n as f32 + turn);
            let at = q + vec2(c * reach.x, s * reach.y);
            p.fill(GOLD_L, &ell(at.x, at.y, 3.4, 2.6));
        }
        for (far, way) in [(left, -1.0), (right, 1.0)] {
            if far < crate::HOP {
                continue;
            }
            // little arrows as far as it would go
            let mut x = 34.0;
            while x <= far {
                let c = q + vec2(way * x, 0.0);
                p.path(
                    &[
                        c + vec2(-way * 5.0, -6.0),
                        c + vec2(way * 2.0, 0.0),
                        c + vec2(-way * 5.0, 6.0),
                    ],
                    3.2,
                    CREAM,
                );
                x += 26.0;
            }
        }
        p.sh1(CREAM, 2.0, ell(q.x, q.y, 9.0, 5.4));
    });
}

/// A bulb that rolled away and glows wherever it came to a stop.
pub fn lost_bulb(p: &mut Pen, up: f32, seed: u32) {
    p.fill_a(FLAME_L, 0.24, &ell(0.0, -11.0 - up, 21.0, 19.0));
    p.at(0.0, -11.0 - up, 0.5 + up * 0.05, 1.0, 1.0, |p| {
        p.sh1(STEEL, 1.8, rr(-4.6, -15.0, 9.2, 8.0, 2.0));
        p.path(&[vec2(-4.0, -11.0), vec2(4.0, -11.0)], 1.4, INK);
        p.sh1(FLAME_L, 2.0, ell(0.0, 0.0, 9.0, 9.0));
        p.eye_ink(-3.0, 0.0, 2.2, 3.0, (0.3, 0.2), blink(p.t, seed), 1.1);
        p.eye_ink(3.6, 0.0, 2.2, 3.0, (0.3, 0.2), blink(p.t, seed), 1.1);
    });
}

/// Over the purse: how many lamps hang in the rack, and how many crops are asleep.
pub fn gauge(w: &World, p: &mut Pen) {
    if w.rack().is_none() || w.inside.is_some() {
        return;
    }
    let (y, racked, asleep) = (494.0, w.racked(), w.asleep());
    let words = asleep.to_string();
    let aside = letters::width(Face::Loud, &words, 24.0);
    let wide = if asleep > 0 { 144.0 + aside } else { 100.0 };
    p.tag("gauge", 0)
        .sh1(CREAM, 3.0, rr(18.0, y, wide, 68.0, 16.0));
    p.at(46.0, y + 19.0, 0.0, 1.05, 1.05, |p| {
        crate::cave_art::bulb(p, racked > 0, 4)
    });
    let words = racked.to_string();
    letters::centered(p.d, Face::Loud, 86.0, y + 44.0, 24.0, INK, &words);
    if asleep > 0 {
        let q = vec2(114.0, y + 24.0);
        for (k, s) in [(0.0, 9.0), (1.0, 13.0)] {
            let q = q + vec2(k * 9.0, 14.0 - k * 17.0);
            let z = [
                q,
                q + vec2(s, 0.0),
                q + vec2(0.0, s * 1.15),
                q + vec2(s, s * 1.15),
            ];
            p.path(&z, 3.2, Color::hex(0x6f7cc0));
        }
        letters::text(p.d, Face::Loud, 147.0, y + 44.0, 24.0, INK, &words);
    }
}

/// A patch of ground up close, for a sheet: its lumps, and two pools of lamplight on it.
pub(crate) fn sheet_ground(p: &mut Pen, patches: [Color; 3], lit: &[(Vec2, Vec2)]) {
    for i in 0..14 {
        let at = vec2(hash(i, 11) * VIEW.x, hash(i, 12) * VIEW.y);
        p.at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
            let out = lump(i, 80.0 + hash(i, 13) * 80.0);
            p.fill(patches[(i % 3) as usize], &out)
        });
    }
    for (k, ring) in WARM_RINGS.into_iter().enumerate() {
        for &(at, reach) in lit {
            p.fill(WARM[k], &pool(at, reach * ring));
        }
    }
}

/// What is asleep where no light falls.
pub(crate) fn in_the_dark() -> (Color, f32) {
    (NIGHTFALL, 0.5)
}

impl Lamp {
    /// Whether it hops just now, or stands between two hops.
    pub fn is_up(&self, w: &World) -> bool {
        w.lamp_hops(self).2 > 0.0
    }
}
