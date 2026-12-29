//! What metal looks like: the page of what is made of it, the sheet with the chalk line on it,
//! a piece close up on what it is welded to, and the pieces on robots and on the tractor.

use crate::World;
use crate::build_art::{self, COATS, built};
use crate::forge::Told;
use crate::forge_art::{STAGE, done_pill, shown, welder, who_welds};
use crate::irons::{Iron, Piece, WHO, WHOSE};
use crate::letters::{self, Face as Type};
use crate::parts::{Body, Make, Mover};
use crate::pen::{pal::*, *};
use crate::robot_art::Pose;
use crate::talk::pill;
use crate::tractor_art;
use crate::weld::{BURNT, GAP, Weld};
use engine::prelude::*;
use std::f32::consts::TAU;

const CARD: Rect = Rect::new(36.0, 24.0, 1208.0, 672.0);
const LEFT: f32 = 392.0;
const SHEET: Color = Color::hex(0xb7c1d6);
const SHEET_S: Color = Color::hex(0x8c97b2);
const SHEET_L: Color = Color::hex(0xdfe6f3);
const KERF: Color = Color::hex(0x2b1c18);

/// Where each thing on the page is: the pieces, the tractor, and each robot.
pub fn place(i: u32) -> Rect {
    if i == WHO {
        Rect::new(56.0, 492.0, 312.0, 54.0)
    } else if i < WHO {
        Rect::new(LEFT, 112.0 + i as f32 * 122.0, 824.0, 112.0)
    } else {
        Rect::new(LEFT + (i - WHOSE) as f32 * 63.0, 526.0, 60.0, 82.0)
    }
}

fn told(w: &World) -> String {
    match w.forge.smith.said {
        Some(Told::Metal(1)) => "You're one bit of metal short.".into(),
        Some(Told::Metal(n)) => {
            format!("You're {n} metal short. There's more under Nightcap.")
        }
        Some(Told::Below) => {
            "It's in the cave with the crew. Ring the bell to call it home.".into()
        }
        Some(Told::Fits) => "That one couldn't fit any better.".into(),
        Some(Told::LeftIt) => format!("{} will make it.", welder(w)),
        Some(Told::ByItself) => format!("{} sees to that one without being asked.", welder(w)),
        Some(Told::NotShown(knack)) => shown(knack).into(),
        _ if w.pick == WHO && w.leaves_it() => {
            format!("{} makes them as well as your best.", welder(w))
        }
        _ if w.pick == WHO => "You make them yourself.".into(),
        _ if w.pick >= WHOSE => "Pick who gets a new piece, then what it is.".into(),
        _ => {
            let iron = w.smith_irons().get(w.pick as usize);
            if w.leaves_it() {
                format!(
                    "{} makes it. The metal is laid out for it at once.",
                    welder(w)
                )
            } else if iron.is_some_and(|&iron| w.has_iron(iron) > 0.0) {
                "It has one. Make another if you want it to fit better.".into()
            } else {
                "Cut it out, then weld it on. The cleaner, the more it does.".into()
            }
        }
    }
}

fn chosen(p: &mut Pen, at: Rect, here: bool) {
    if here {
        p.fill(
            INK,
            &rr(at.x - 3.0, at.y - 3.0, at.w + 6.0, at.h + 6.0, 20.0),
        );
        p.fill(GOLD, &rr(at.x, at.y, at.w, at.h, 18.0));
    }
}

/// So much metal: a heap of it, and how many.
pub fn heap(p: &mut Pen, x: f32, y: f32, size: f32, color: Color, n: u32) {
    let k = size / 62.0;
    p.at(x, y, 0.0, k, k, |p| cubes(p));
    letters::text(
        p.d,
        Type::Loud,
        x + size * 0.6,
        y,
        size,
        color,
        &n.to_string(),
    );
}

/// Three bits of it.
fn cubes(p: &mut Pen) {
    for (x, y, turn) in [
        (-15.0, -11.0, -0.12),
        (15.0, -11.0, 0.16),
        (0.0, -32.0, 0.3),
    ] {
        p.at(x, y, turn, 1.0, 1.0, |p| {
            let side = p.sh1(SHEET, 3.4, rr(-14.0, -12.0, 28.0, 25.0, 4.0));
            p.shade(SHEET_S, &side, &rr(3.0, -16.0, 16.0, 34.0, 0.0));
            p.shade(SHEET_L, &side, &rr(-16.0, -14.0, 32.0, 8.0, 0.0));
        });
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("bench", 0)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    letters::text(
        p.d,
        Type::Loud,
        CARD.x + 30.0,
        CARD.y + 54.0,
        34.0,
        INK,
        "Metal work",
    );
    letters::text(
        p.d,
        Type::Plain,
        LEFT + 4.0,
        CARD.y + 52.0,
        21.0,
        BROWN_S,
        "Pieces for the robots you built, and for the tractor.",
    );
    heap(
        &mut p,
        CARD.right() - 106.0,
        CARD.y + 54.0,
        26.0,
        INK,
        w.metal_left(),
    );
    stage(w, &mut p);
    let robot = w.smith_robot().and_then(|r| r.made);
    let name = robot.map_or("The tractor", |make| make.name());
    letters::centered(
        p.d,
        Type::Loud,
        STAGE.center().x,
        STAGE.bottom() + 36.0,
        26.0,
        INK,
        name,
    );
    for (i, &iron) in w.smith_irons().iter().enumerate() {
        card(w, &mut p, i as u32, iron, robot.map(|m| m.mover));
    }
    whose(w, &mut p);
    if w.mender().is_some() {
        letters::text(
            p.d,
            Type::Plain,
            STAGE.x + 4.0,
            482.0,
            20.0,
            BROWN_S,
            "Who makes them",
        );
        who_welds(w, &mut p, place(WHO), w.pick == WHO);
    }
    letters::text(p.d, Type::Plain, LEFT + 4.0, 654.0, 22.0, INK, &told(w));
    pill(&mut p, done_pill(), LEAF, "Back {b}");
}

/// Whom it is about, with what it has on already.
fn stage(w: &World, p: &mut Pen) {
    p.tag("stage", 0);
    let sky = p.sh1(
        Color::hex(0xcfe3d6),
        2.8,
        rr(STAGE.x, STAGE.y, STAGE.w, STAGE.h, 20.0),
    );
    let y = STAGE.bottom() - 58.0;
    p.shade(
        GROUND,
        &sky,
        &rr(STAGE.x - 10.0, y - 14.0, STAGE.w + 20.0, 100.0, 0.0),
    );
    let pop = 1.0 + wobble(w.forge.smith.age as f32 / 30.0, 1.5) * 0.12;
    let x = STAGE.center().x;
    let secs = w.clock as f32 / 60.0;
    if let Some(r) = w.smith_robot()
        && let Some(make) = r.made
    {
        let k = (220.0 / build_art::tall(&make)).min(3.2);
        let speed = w.speed_on(&make, false) / crate::view::SMALL;
        let rate = crate::robots::beat(make, speed * crate::view::SMALL, 1.0);
        let pose = Pose {
            phase: secs * rate,
            moving: 1.0,
            stride: vec2(speed / rate, 0.0),
            ..Pose::STILL
        };
        for i in 0..4 {
            let at = (i as f32 * 83.0 - secs * speed * k).rem_euclid(332.0) - 16.0;
            if at > 10.0 && at < STAGE.w - 10.0 {
                let y = y + 16.0 + (i % 2) as f32 * 18.0;
                p.fill(PATH, &ell(STAGE.x + at, y, 9.0, 3.4));
            }
        }
        p.at(x, y + 6.0, 0.0, k * pop, k / pop, |p| {
            built(p, &make, r.kind, &pose)
        });
        return;
    }
    let irons = [Iron::Wheels, Iron::Hopper].map(|iron| w.tractor_iron(iron) > 0.0);
    p.at(x + 26.0, y + 10.0, 0.0, 1.28 * pop, 1.28 / pop, |p| {
        p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| {
            tractor_art::plow(p, false, secs * 2.0, 0.0, irons[1])
        });
        let pose = tractor_art::Pose {
            broken: w.tractor.broken(),
            welded: w.tractor.welds > 0,
            roll: 0.0,
            run: 0.0,
            nose: 0.0,
            glad: 9.0,
            down: false,
            metal: irons[0],
        };
        tractor_art::tractor(p, &pose, |_| {});
    });
}

/// One piece: what it looks like, what it does, and what it costs or how well it fits.
fn card(w: &World, p: &mut Pen, i: u32, iron: Iron, mover: Option<Mover>) {
    let at = place(i);
    let here = w.pick == i;
    p.tag("iron", i);
    chosen(p, at, here);
    let has = w.has_iron(iron);
    p.sh1(
        if has > 0.0 { GOLD_L } else { GROUND_3 },
        2.0,
        rr(at.x + 5.0, at.y + 5.0, at.w - 10.0, at.h - 10.0, 14.0),
    );
    let hop = if here { bounce(p.t).abs() * 4.0 } else { 0.0 };
    p.at(at.x + 88.0, at.center().y - hop, 0.0, 0.31, 0.31, |p| {
        plate(p, iron, &iron.outline(mover), vec2(-640.0, -400.0), 6.0)
    });
    letters::text(
        p.d,
        Type::Loud,
        at.x + 176.0,
        at.y + 42.0,
        25.0,
        INK,
        iron.name(mover),
    );
    let does = iron.does(&w.tuning);
    letters::text(
        p.d,
        Type::Plain,
        at.x + 176.0,
        at.y + 78.0,
        21.0,
        BROWN_S,
        &does.join(" "),
    );
    let costs = w.tuning.iron_costs(iron);
    let color = if costs <= w.metal_left() { INK } else { BROWN };
    heap(p, at.right() - 92.0, at.y + 44.0, 25.0, color, costs);
    if has > 0.0 || w.wants_iron(iron) {
        let words = if has > 0.0 {
            format!("Fits {:.0}%", has * 100.0)
        } else {
            "On its way".into()
        };
        let wide = letters::width(Type::Plain, &words, 20.0);
        let x = at.right() - 128.0 - wide;
        crate::talk::tick(p, x - 16.0, at.y + 34.0);
        letters::text(p.d, Type::Plain, x, at.y + 41.0, 20.0, LEAF, &words);
    }
}

/// The tractor and the robots, to pick from.
fn whose(w: &World, p: &mut Pen) {
    p.tag("whose", 0);
    letters::text(
        p.d,
        Type::Plain,
        LEFT + 4.0,
        512.0,
        20.0,
        BROWN_S,
        "It goes on",
    );
    let robots = w.crew().map(Some);
    for (i, r) in std::iter::once(None).chain(robots).enumerate() {
        let at = place(WHOSE + i as u32);
        let on = w.forge.smith.on == r.map(|r| r.id);
        p.tag("whose", 1 + i as u32);
        chosen(p, at, w.pick == WHOSE + i as u32);
        p.sh1(
            if on { GOLD_L } else { Color::hex(0xcfe3d6) },
            1.8,
            rr(at.x + 4.0, at.y + 4.0, at.w - 8.0, at.h - 8.0, 11.0),
        );
        let foot = vec2(at.center().x, at.bottom() - 16.0);
        match r.and_then(|r| Some((r, r.made?))) {
            Some((r, make)) => {
                let k = (52.0 / build_art::tall(&make)).min(0.95);
                let pose = Pose {
                    seed: r.id,
                    ..Pose::STILL
                };
                p.at(foot.x, foot.y, 0.0, k, k, |p| {
                    built(p, &make, r.kind, &pose)
                });
            }
            None => {
                let pose = tractor_art::Pose {
                    broken: false,
                    welded: false,
                    roll: 0.0,
                    run: 0.0,
                    nose: 0.0,
                    glad: 9.0,
                    down: false,
                    metal: w.tractor_iron(Iron::Wheels) > 0.0,
                };
                p.at(foot.x + 4.0, foot.y - 6.0, 0.0, 0.3, 0.3, |p| {
                    tractor_art::tractor(p, &pose, |_| {})
                });
            }
        }
    }
}

/// The place on the robot bench that leads here.
pub fn way_in(w: &World, p: &mut Pen, at: Rect, here: bool) {
    p.tag("metal", 0);
    chosen(p, at, here);
    let card = p.sh1(
        SHEET,
        2.0,
        rr(at.x + 5.0, at.y + 5.0, at.w - 10.0, at.h - 10.0, 14.0),
    );
    p.shade(SHEET_L, &card, &rr(at.x, at.y, at.w, 14.0, 0.0));
    let hop = if here { bounce(p.t).abs() * 4.0 } else { 0.0 };
    p.at(at.x + 50.0, at.y + 66.0 - hop, 0.0, 0.92, 0.92, cubes);
    letters::text(
        p.d,
        Type::Loud,
        at.x + 88.0,
        at.y + 52.0,
        24.0,
        INK,
        &w.metal_left().to_string(),
    );
    letters::text(
        p.d,
        Type::Plain,
        at.x + 14.0,
        at.bottom() - 13.0,
        18.0,
        INK,
        "Metal work",
    );
}

/// What a piece has on it: rivets, holes and ribs, about its middle.
fn plate(p: &mut Pen, iron: Iron, edge: &[Vec2], off: Vec2, rim: f32) {
    let out: Vec<Vec2> = edge.iter().map(|&q| q + off).collect();
    let mid = vec2(640.0, 400.0) + off;
    p.sh1(SHEET, rim, out.clone());
    p.shade(
        SHEET_S,
        &out,
        &ell(mid.x + 60.0, mid.y + 120.0, 260.0, 74.0),
    );
    p.line(
        &[
            (mid.x - 90.0, mid.y - 56.0),
            (mid.x - 20.0, mid.y - 66.0),
            (mid.x + 40.0, mid.y - 62.0),
        ],
        11.0,
        SHEET_L,
    );
    let rivets: &[(f32, f32)] = match iron {
        Iron::Belly => &[
            (-150.0, -40.0),
            (150.0, -40.0),
            (-104.0, 82.0),
            (104.0, 82.0),
        ],
        Iron::Feet => &[(-120.0, 56.0), (0.0, 62.0), (118.0, 50.0)],
        Iron::Grip => &[(-120.0, -40.0), (-130.0, 40.0), (-30.0, 90.0)],
        Iron::Wheels => &[(-76.0, 0.0), (76.0, 0.0), (0.0, -76.0), (0.0, 76.0)],
        Iron::Hopper => &[(-150.0, -88.0), (150.0, -88.0), (0.0, 108.0)],
    };
    for &(x, y) in rivets {
        p.sh1(SHEET_L, rim * 0.6, ell(mid.x + x, mid.y + y, 11.0, 11.0));
    }
    if iron == Iron::Wheels {
        p.sh1(GOLD, rim * 0.8, ell(mid.x, mid.y, 36.0, 36.0));
    }
}

fn bench_top(p: &mut Pen) {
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
}

/// The sheet on the bench, and what the flame has done to it.
pub fn sheet(p: &mut Pen, k: &Weld, piece: &Piece) {
    bench_top(p);
    let out = p.sh1(SHEET, 7.0, rr(250.0, -60.0, 780.0, 660.0, 26.0));
    p.shade(SHEET_S, &out, &rr(240.0, 560.0, 800.0, 60.0, 0.0));
    for (x, y, long) in [
        (300.0, 250.0, 60.0),
        (930.0, 300.0, 70.0),
        (310.0, 520.0, 80.0),
    ] {
        // it was rolled out, and shines along that
        p.path(&[vec2(x, y), vec2(x + long, y - 4.0)], 7.0, SHEET_L);
    }
    for (x, y) in [(286.0, 566.0), (994.0, 566.0)] {
        p.sh1(STEEL_S, 5.0, ell(x, y, 14.0, 14.0));
    }
    if k.done > 0 {
        // it jumps out of its hole
        p.sh1(KERF, 5.0, piece.edge.clone());
        let u = (k.done as f32 / 34.0).min(1.0);
        let up = trig::sin(u * std::f32::consts::PI) * 46.0 + ease(u) * 16.0;
        let turn = trig::sin(u * 9.0) * 0.06 * (1.0 - u);
        p.at(640.0, 400.0 - up, turn, 1.0, 1.0, |p| {
            plate(p, piece.iron, &piece.edge, vec2(-640.0, -400.0), 7.0)
        });
        return;
    }
    p.tag("chalk", 0);
    let n = k.points.len();
    for i in 0..n {
        // chalk, a dash and a gap
        if i % 4 < 2 && k.metal[i] < GAP {
            p.path(&[k.points[i], k.points[(i + 1) % n]], 7.0, GLOVE);
        }
    }
    // where it went through: the cut, brighter where it is still hot
    for pass in 0..2 {
        for i in 0..n {
            let next = (i + 1) % n;
            let (a, b) = (k.metal[i], k.metal[next]);
            if a <= GAP || b <= GAP {
                continue;
            }
            let ragged = a.max(b) > BURNT;
            let (from, to) = (piece.edge[i], piece.edge[next]);
            if pass == 0 {
                p.path(&[from, to], if ragged { 34.0 } else { 15.0 }, INK);
            } else {
                let hot = match k.near {
                    Some(near) if k.on => {
                        let far = (i as i32 - near as i32).unsigned_abs() as usize;
                        1.0 - far.min(n - far) as f32 / 10.0
                    }
                    _ => 0.0,
                };
                let color = mix(KERF, FLAME, hot.clamp(0.0, 1.0));
                p.path(&[from, to], if ragged { 24.0 } else { 7.0 }, color);
            }
        }
    }
    // a start is seen too
    for i in 0..n {
        if (0.12..=GAP).contains(&k.metal[i]) {
            let q = k.points[i];
            p.fill(mix(SHEET_S, FLAME, 0.4), &ell(q.x, q.y, 7.0, 7.0));
        }
    }
}

/// The piece where it goes, with its foot still to be welded.
pub fn on_it(p: &mut Pen, k: &Weld, piece: &Piece) {
    let (color, shade, shine) = match &piece.make {
        Some(make) => {
            let [a, b, c] = COATS[make.coat as usize % COATS.len()];
            (a, b, c)
        }
        None => (RED, RED_S, RED_L),
    };
    bench_top(p);
    let wide = match piece.make.map(|m| m.body) {
        Some(Body::Thimble) => 470.0,
        Some(Body::Tin) => 520.0,
        Some(Body::Barrel) => 600.0,
        None => 760.0,
    };
    let out = p.sh1(
        color,
        8.0,
        rr(640.0 - wide, -80.0, wide * 2.0, 700.0, 120.0),
    );
    p.shade(
        shade,
        &out,
        &rr(640.0 + wide * 0.74, -90.0, wide, 800.0, 0.0),
    );
    p.shade(shade, &out, &ell(640.0, 640.0, wide * 1.1, 60.0));
    let slip = trig::sin(p.t * 1.2) * 6.0;
    p.line(
        &[
            (640.0 - wide * 0.84 + slip, 130.0),
            (640.0 - wide * 0.86 + slip, 240.0),
            (640.0 - wide * 0.83 + slip, 330.0),
        ],
        20.0,
        shine,
    );
    let joy = if k.done > 0 {
        wobble(k.done as f32 / 70.0, 3.0) * 0.05
    } else {
        0.0
    };
    p.at(640.0, 400.0, 0.0, 1.0 + joy, 1.0 - joy, |p| {
        plate(p, piece.iron, &piece.edge, vec2(-640.0, -400.0), 7.0)
    });
}

/// The lids of whoever looks on.
pub fn lid(piece: &Piece) -> Color {
    match (&piece.make, piece.cut) {
        (_, None) => SHEET_S,
        (Some(make), _) => COATS[make.coat as usize % COATS.len()][1],
        (None, _) => RED_S,
    }
}

// ---- on a robot and on the tractor ----

/// A belly of metal, over the lower part of a body, about the middle of its foot.
pub fn belly(p: &mut Pen, w: f32, h: f32) {
    let out = p.sh1(
        SHEET,
        1.9,
        blob(
            &[
                (-w * 0.98, -h * 0.29),
                (0.0, -h * 0.17),
                (w * 0.98, -h * 0.29),
                (w * 0.94, -2.0),
                (0.0, 1.4),
                (-w * 0.94, -2.0),
            ],
            0.12,
        ),
    );
    p.shade(SHEET_S, &out, &rr(w * 0.5, -h, w, h * 1.2, 0.0));
    p.fill(SHEET_L, &ell(-w * 0.62, -h * 0.17, w * 0.16, 1.2));
    for x in [-0.74, -0.1, 0.56] {
        p.fill(INK, &ell(x * w, -h * 0.07, 1.2, 1.2));
    }
}

/// The joint of a metal grip, where the arm begins.
pub fn joint(p: &mut Pen, at: Vec2, turn: f32) {
    p.at(at.x, at.y, turn, 0.72, 0.72, |p| {
        let n = 6;
        let cog: Vec<Vec2> = (0..n * 4)
            .map(|i| {
                let (s, c) = trig::sin_cos(i as f32 * TAU / (n * 4) as f32);
                let r = if i % 4 < 2 { 6.6 } else { 5.0 };
                vec2(c * r, s * r)
            })
            .collect();
        p.sh1(SHEET, 1.7, cog);
        p.fill(INK, &ell(0.0, 0.0, 1.7, 1.7));
    });
}

/// What drives a balloon, at its back.
pub fn propeller(p: &mut Pen, at: Vec2, t: f32) {
    p.at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
        p.path(&[vec2(6.0, 0.0), vec2(0.0, 0.0)], 5.0, INK);
        for f in [0.0, 1.0] {
            let c = trig::cos(t * 23.0 + f * 1.57);
            let long = 3.0 + 10.0 * c.abs();
            let y = long * 0.55 * c.signum();
            p.sh1(SHEET, 1.6, ell(-2.0, y, 2.6, long * 0.5));
        }
        p.sh1(GOLD, 1.6, ell(-2.4, 0.0, 2.6, 2.8));
    });
}

/// The colors of a shoe, a tire and its lugs, plain or of metal.
pub fn shoe(make: &Make) -> Color {
    if make.irons[1] > 0.0 { SHEET } else { BROWN }
}

pub fn tire(metal: bool) -> [Color; 2] {
    if metal { [SHEET, SHEET_S] } else { [TIRE, LUG] }
}
