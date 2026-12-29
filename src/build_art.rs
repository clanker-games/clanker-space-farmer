//! Robots built from parts, all facing right: any body on any way to move with any tool. The
//! way to move carries the body at a seat, and says how that sways; the tool bends it at its
//! work; and hands reach from the body to places counted from the ground, so every mix does its
//! chore where the chore is.

use crate::fight_art::{self, Bout};
use crate::irons_art;
use crate::lab_art::soft;
use crate::mender_art;
use crate::parts::{Body, Make, Mover};
use crate::pen::{pal::*, *};
use crate::robot_art::{Kind, Pose, SCURRY, crate_of, mouth};
use engine::prelude::*;
use std::f32::consts::PI;

/// The colors a body comes in: itself, its shade and its shine.
pub const COATS: [[Color; 3]; crate::parts::COATS as usize] = [
    [BLUE, Color::hex(0x35769f), Color::hex(0x9ccfea)],
    [GOLD, GOLD_S, GOLD_L],
    [LEAF, Color::hex(0x4f7b29), Color::hex(0xaed27f)],
    [RED, RED_S, RED_L],
    [PLUM, Color::hex(0x6b4b80), Color::hex(0xbda1cf)],
    [TEAL, TEAL_S, TEAL_L],
];

/// A body's shape: half its width, and its height.
pub(crate) struct Shape {
    pub w: f32,
    pub h: f32,
}

pub(crate) fn shape(body: Body) -> Shape {
    let (w, h) = match body {
        Body::Thimble => (12.0, 24.0),
        Body::Tin => (15.0, 33.0),
        Body::Barrel => (22.0, 37.0),
    };
    Shape { w, h }
}

/// How big a body's wheel is.
pub fn wheel(body: Body) -> f32 {
    match body {
        Body::Thimble => 8.0,
        Body::Tin => 10.0,
        Body::Barrel => 12.0,
    }
}

/// How long its legs are.
fn legs(body: Body) -> f32 {
    match body {
        Body::Thimble => 13.0,
        Body::Tin => 17.0,
        Body::Barrel => 16.0,
    }
}

/// How high a balloon hangs a body, and one with a crate under it.
const HOVER: f32 = 22.0;
const LOADED: f32 = 40.0;

/// How far before its foot a hand gets to the ground, in its own pixels.
pub(crate) fn arm(s: &Shape) -> f32 {
    s.w + 17.0
}

/// How far aside of its work a robot stands, on the map.
pub fn reach(make: &Make, kind: Kind) -> f32 {
    let s = shape(make.body);
    let own = match kind {
        // where the drops fall
        Kind::Waterer => (s.w + 14.0) * 0.9 + s.h * 0.36 + 9.0,
        Kind::Oiler => arm(&s) + 11.0,
        Kind::Mender => arm(&s) + 14.0,
        _ => arm(&s),
    };
    own * crate::view::SMALL
}

/// How high it stands, in its own pixels.
pub fn tall(make: &Make) -> f32 {
    let s = shape(make.body);
    match make.mover {
        Mover::Legs => legs(make.body) + s.h,
        Mover::Wheel => wheel(make.body) * 2.0 + 3.0 + s.h,
        Mover::Spring => 21.0 + s.h,
        Mover::Balloon => HOVER + s.h + 10.0 + (s.w * 0.9 + 10.0) * 2.3,
    }
}

/// Where the body sits and how it is bent, from the robot's foot.
#[derive(Clone, Copy)]
pub(crate) struct Seat {
    pub at: Vec2,
    pub turn: f32,
    pub sx: f32,
    pub sy: f32,
}

impl Seat {
    /// A place on the body, from the foot.
    pub(crate) fn on(&self, x: f32, y: f32) -> Vec2 {
        let (s, c) = trig::sin_cos(self.turn);
        let (x, y) = (x * self.sx, y * self.sy);
        self.at + vec2(x * c - y * s, x * s + y * c)
    }
}

/// What a robot of parts is at just now.
#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Nothing,
    /// Its chore, at a tile or at another robot.
    Chore,
    /// At a pond, a crate, the rocket or the bench.
    Errand,
}

/// How its work bends it: its lean, how low a balloon comes down from 0 to 1, and its stretch.
fn bend(kind: Kind, doing: Doing, w: f32, loaded: bool) -> [f32; 3] {
    match (kind, doing) {
        (_, Doing::Nothing) => [0.0, 0.0, 1.0],
        // lean back for it, tip, and shake the last drops off
        (Kind::Waterer, Doing::Chore) => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.18, [-0.24, 0.5, 1.05]),
                (0.38, [0.46, 0.8, 0.95]),
                (0.76, [0.42, 0.8, 0.95]),
                (0.88, [-0.12, 0.4, 1.04]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
        // bow to the pond and drink
        (Kind::Waterer, Doing::Errand) => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.25, [0.78, 1.0, 0.94]),
                (0.8, [0.74, 1.0, 1.08]),
                (0.92, [-0.14, 0.3, 1.1]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
        // reach, take hold, lean back on it, and it comes with a jerk
        (Kind::Picker, Doing::Chore) => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.2, [0.2, 1.0, 0.93]),
                (0.34, [0.14, 1.0, 0.9]),
                (0.5, [-0.2, 0.9, 1.06]),
                (0.62, [-0.14, 0.5, 1.12]),
                (0.82, [0.0, 0.2, 0.95]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
        // the drill goes in, shudders, and comes out with a hop
        (Kind::Planter, Doing::Chore) => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.16, [-0.1, 0.4, 1.07]),
                (0.34, [0.2, 1.0, 0.92]),
                (0.7, [0.22, 1.0, 0.9]),
                (0.84, [-0.08, 0.4, 1.08]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
        (Kind::Oiler, Doing::Chore) => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.25, [-0.06, 0.3, 1.04]),
                (0.42, [0.12, 0.5, 0.97]),
                (0.8, [0.12, 0.5, 0.97]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
        (Kind::Mender, Doing::Chore) => crate::mender_art::leans(w),
        // down for the crate, and up with it
        (Kind::Hauler, _) if !loaded => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.35, [0.3, 1.0, 0.86]),
                (0.62, [0.32, 1.0, 0.88]),
                (0.86, [-0.1, 0.0, 1.1]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
        // a bow, and what it carries goes over the edge
        _ => keys(
            w,
            &[
                (0.0, [0.0, 0.0, 1.0]),
                (0.2, [-0.18, 0.0, 1.07]),
                (0.45, [0.5, 0.5, 0.95]),
                (0.75, [0.48, 0.5, 0.97]),
                (1.0, [0.0, 0.0, 1.0]),
            ],
        ),
    }
}

pub fn built(p: &mut Pen, make: &Make, kind: Kind, o: &Pose) {
    let s = shape(make.body);
    if o.brawl.bout != Bout::None {
        return fight_art::fights(p, make, kind, &s, o);
    }
    let doing = match (o.work > 0.0, o.away_job) {
        (false, _) => Doing::Nothing,
        (true, true) => Doing::Errand,
        (true, false) => Doing::Chore,
    };
    let [lean, low, stretch] = bend(kind, doing, o.work, o.load.is_some());
    let (hop, tall) = o.leap();
    let hop = hop - o.brawl.high;
    let sy = tall * stretch * if o.asleep { 0.97 } else { 1.0 };
    let seat = Seat {
        at: Vec2::ZERO,
        turn: lean,
        sx: 1.0 + (1.0 - sy) * 0.65,
        sy,
    };
    let seat = match make.mover {
        Mover::Legs => on_legs(p, make, &s, o, seat, hop),
        Mover::Wheel => on_a_wheel(p, make, &s, o, seat, hop),
        Mover::Spring => on_a_spring(p, make, &s, o, seat, hop),
        Mover::Balloon => on_a_balloon(p, make, &s, o, seat, hop, low, hat(kind)),
    };
    if o.brawl.sack > 0.0 {
        let swing = trig::sin(o.phase * 2.0) * 0.12 * o.moving;
        fight_art::sack(p, seat.on(-s.w, -s.h * 0.5), o.brawl.sack, swing);
    }
    tool(p, make, kind, &s, o, seat, doing);
    if make.irons[2] > 0.0 {
        let turn = if doing == Doing::Nothing {
            0.2
        } else {
            o.work * 9.0
        };
        irons_art::joint(p, seat.on(s.w + 1.0, -s.h * 0.4), turn);
    }
    if o.brawl.dizzy {
        fight_art::stars(p, seat.on(0.0, -s.h - 12.0), s.w + 6.0, o.seed);
    }
}

fn shoe(p: &mut Pen, at: Vec2, turn: f32, k: f32, color: Color) {
    p.at(at.x, at.y, turn, k, k, |p| {
        p.sh(
            color,
            1.6,
            &[ell(3.6, -3.4, 6.0, 3.9), rr(-5.4, -6.4, 9.0, 6.4, 2.6)],
        );
    });
}

pub(crate) fn on_legs(p: &mut Pen, make: &Make, s: &Shape, o: &Pose, seat: Seat, hop: f32) -> Seat {
    let (a, long) = (o.moving, legs(make.body));
    let wide = s.w * 0.44;
    let k = 0.86 + s.w * 0.01;
    p.shadow(0.0, 0.0, s.w * 1.15 + hop * 0.3, 5.5 + hop * 0.1);
    let up = trig::sin(o.phase - 0.6).abs();
    let bob = -(up - 0.3) * long * 0.27 * a + o.beat(p.t) * (1.0 - a) + hop;
    for i in [0.0, 1.0] {
        let foot = step(o.phase + i * PI, SCURRY);
        let hx = (i * 2.0 - 1.0) * wide;
        let tip = trig::sin(foot.roll.abs()) * if foot.roll > 0.0 { 8.0 } else { 4.0 } * k;
        let at = vec2(
            hx + foot.ahead * o.stride.x * a,
            (foot.ahead * o.stride.y - foot.lift * 7.5 * k - tip) * a + hop * 0.75,
        );
        p.hose(
            (hx, -long - 1.0 + bob),
            (at.x, at.y - 5.0),
            long + 2.0,
            -1.0,
            5.4 * k,
            None,
        );
        shoe(p, at, foot.roll * a - hop * 0.02, k, irons_art::shoe(make));
    }
    let waddle = trig::sin(o.phase) * 0.09 * a + o.wear * 0.06;
    Seat {
        at: vec2(0.0, -long + 1.0 + bob),
        turn: seat.turn + waddle,
        sy: seat.sy * (1.0 + (up - 0.5) * 0.09 * a),
        ..seat
    }
}

pub(crate) fn on_a_wheel(
    p: &mut Pen,
    make: &Make,
    s: &Shape,
    o: &Pose,
    seat: Seat,
    hop: f32,
) -> Seat {
    let r = wheel(make.body);
    p.shadow(0.0, 0.0, r * 1.5 + hop * 0.25, 5.0 + hop * 0.1);
    // the fork, from the axle up
    let balance = trig::sin(p.t * 7.0 + o.seed as f32) * if o.asleep { 0.012 } else { 0.035 }
        + o.moving * 0.13
        + o.wear * 0.08;
    let turn = seat.turn * 0.8 + balance;
    let (sn, c) = trig::sin_cos(turn);
    let rise = (r + 4.0 + o.beat(p.t) * 0.5) * seat.sy;
    let hub = vec2(0.0, -r + hop);
    let at = hub + vec2(sn, -c) * rise;
    let side = vec2(c, sn) * (r * 0.62 + 3.0);
    let give = 1.0 + (1.0 - seat.sy) * 0.3;
    let [tire, lug] = irons_art::tire(make.irons[1] > 0.0);
    p.at(0.0, hop, 0.0, give, 1.0 / give, |p| {
        p.sh1(tire, 2.0, ell(0.0, -r, r, r));
        p.at(0.0, -r, o.phase, 1.0, 1.0, |p| {
            for i in 0..3 {
                let (s, c) = trig::sin_cos(i as f32 * 1.05);
                let q = r * 0.7;
                p.line(&[(-q * c, -q * s), (q * c, q * s)], r * 0.16, lug);
            }
        });
    });
    for f in [-1.0, 1.0] {
        p.path(&[hub, hub + side * (f * 0.5), at + side * f], 4.4, INK);
    }
    p.sh1(GOLD, 1.6, ell(hub.x, hub.y, r * 0.34, r * 0.34));
    let _ = s;
    Seat {
        at,
        turn: seat.turn + balance,
        ..seat
    }
}

pub(crate) fn on_a_spring(
    p: &mut Pen,
    make: &Make,
    s: &Shape,
    o: &Pose,
    seat: Seat,
    hop: f32,
) -> Seat {
    let u = o.phase.rem_euclid(1.0);
    // it lands with the hop it is in, however short its way
    let h = trig::sin(u * PI) * o.moving;
    let up = h * 26.0 - hop;
    let rise = trig::cos(u * PI) * o.moving;
    let squash = if o.moving < 0.2 {
        o.beat(p.t) * 0.05 + if o.asleep { 0.2 } else { 0.0 } + o.wear * 0.08
    } else if h < 0.34 {
        (0.34 - h) * 1.25 * o.moving
    } else {
        -(h - 0.34) * 0.2
    } + (1.0 - seat.sy) * 1.6;
    p.shadow(0.0, 0.0, s.w * 1.1 - up * 0.2, 5.0 - up * 0.06);
    let lean = o.moving * 0.16 * rise;
    let (sn, c) = trig::sin_cos(lean);
    let long = 21.0 * (1.0 - squash * 1.1);
    let place = |x: f32, y: f32| vec2(x * c - y * sn, x * sn + y * c - up);
    let wide = (s.w * 0.42).min(8.0) * (1.0 + squash * 0.5);
    let coil: Vec<Vec2> = (0..=6)
        .map(|i| {
            let x = if i % 2 == 1 { wide } else { -wide };
            place(x, -4.0 - (long - 4.0) * i as f32 / 6.0)
        })
        .collect();
    p.path(&[place(0.0, -3.0), place(0.0, -long)], 2.6, INK);
    p.path(&coil, 5.2, INK);
    p.path(&coil, 2.0, STEEL);
    let foot = place(0.0, 0.0);
    p.at(foot.x, foot.y, lean, 1.0, 1.0, |p| {
        let [sole, _] = irons_art::tire(make.irons[1] > 0.0);
        p.sh1(sole, 1.8, soft(-s.w * 0.55, -5.0, s.w * 1.1, 5.0, 2.4));
    });
    Seat {
        at: place(0.0, -long + 1.0),
        turn: seat.turn + lean * 0.4,
        sx: seat.sx * (1.0 + squash * 0.3),
        sy: seat.sy * (1.0 - squash * 0.34),
    }
}

/// How far what it wears on its head holds a balloon off.
pub(crate) fn hat(kind: Kind) -> f32 {
    match kind {
        Kind::Picker => 15.0,
        Kind::Planter => 9.0,
        Kind::Mender => 8.0,
        _ => 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn on_a_balloon(
    p: &mut Pen,
    make: &Make,
    s: &Shape,
    o: &Pose,
    seat: Seat,
    hop: f32,
    low: f32,
    hat: f32,
) -> Seat {
    let t = p.t;
    let ride = trig::sin(t * 2.6 + o.seed as f32) * if o.asleep { 0.8 } else { 2.4 } * (1.0 - low);
    let hover = if o.load.is_some() { LOADED } else { HOVER };
    let hover = hover - if o.asleep { 9.0 } else { 0.0 } - o.wear * 5.0;
    // down to where its hands get at the ground
    let base = if o.load.is_some() { 24.0 } else { 7.0 };
    let y = -(hover + (base - hover) * low) + ride + hop * 0.6;
    let sway = trig::sin(t * 2.6 + o.seed as f32 + 0.8) * 0.05 + o.moving * 0.13;
    let [color, _, shine] = COATS[make.coat as usize % COATS.len()];
    p.shadow(0.0, 0.0, s.w * 0.95 + low * 3.0, 4.6);
    let at = vec2(0.0, y);
    let seat = Seat {
        at,
        turn: seat.turn * 0.7 - sway * 0.5,
        ..seat
    };
    // the feet dangle, and trail as it goes
    for f in [-1.0, 1.0] {
        let hip = seat.on(f * s.w * 0.44, -1.0);
        let kick = trig::sin(t * 3.1 + f) * 1.5;
        let foot = hip + vec2(-o.moving * 7.0 + kick, 9.0 - o.moving * 1.5);
        let foot = vec2(foot.x, foot.y.min(1.0));
        p.hose((hip.x, hip.y), (foot.x, foot.y - 3.0), 10.0, -f, 4.2, None);
        shoe(p, foot, o.moving * 0.5 + kick * 0.05, 0.66, BROWN);
    }
    if make.irons[1] > 0.0 {
        irons_art::propeller(p, seat.on(-s.w - 5.0, -s.h * 0.3), t);
    }
    // the bag, over it on three cords, leads the way
    let r = s.w * 0.9 + 10.0;
    let head = seat.on(0.0, -s.h + 2.0);
    let neck = head
        + vec2(
            o.moving * 5.0 + trig::sin(t * 2.6 + o.seed as f32) * 1.6,
            -12.0 - hat,
        );
    for f in [-1.0, 0.0, 1.0] {
        let from = seat.on(f * s.w * 0.7, -s.h + 4.0);
        p.path(&[from, neck + vec2(f * r * 0.34, 0.0)], 2.2, INK);
    }
    let puff = 1.0 + trig::sin(t * 5.0 + o.seed as f32).max(0.0) * 0.03;
    let slack = if o.asleep { 0.93 } else { 1.0 };
    p.at(
        neck.x,
        neck.y,
        sway,
        2.0 - puff * slack,
        puff * slack,
        |p| {
            let bag = p.sh1(
                CREAM,
                2.4,
                blob(
                    &[
                        (0.0, -r * 2.16),
                        (r * 0.7, -r * 1.93),
                        (r, -r * 1.22),
                        (r * 0.76, -r * 0.5),
                        (r * 0.3, 0.0),
                        (-r * 0.3, 0.0),
                        (-r * 0.76, -r * 0.5),
                        (-r, -r * 1.22),
                        (-r * 0.7, -r * 1.93),
                    ],
                    0.165,
                ),
            );
            for x in [-0.62, 0.62] {
                let gore = poly(&[
                    (x * r * 0.5, -r * 2.3),
                    (x * r * 1.3, -r * 1.9),
                    (x * r * 1.5, -r * 1.2),
                    (x * r * 1.1, -r * 0.45),
                    (x * r * 0.4, r * 0.1),
                    (x * r * 0.2, r * 0.1),
                    (x * r * 0.45, -r * 0.45),
                    (x * r * 0.62, -r * 1.2),
                    (x * r * 0.5, -r * 1.9),
                ]);
                p.shade(color, &bag, &gore);
            }
            p.fill(
                if color == GOLD { CREAM } else { shine },
                &ell_r(-r * 0.62, -r * 1.5, r * 0.1, r * 0.26, 0.3),
            );
            let dim = clipped(&bag, &ell_r(r * 0.86, -r * 0.9, r * 0.42, r * 1.5, 0.2));
            p.fill_a(INK, 0.2, &dim);
        },
    );
    seat
}

/// The body itself, about the middle of its bottom.
pub(crate) fn shell(p: &mut Pen, make: &Make, s: &Shape) {
    let (w, h) = (s.w, s.h);
    let [color, shade, shine] = COATS[make.coat as usize % COATS.len()];
    match make.body {
        Body::Thimble => {
            let out = p.sh1(
                color,
                2.3,
                blob(
                    &[
                        (-w, 0.0),
                        (-w * 0.96, -h * 0.45),
                        (-w * 0.72, -h * 0.86),
                        (0.0, -h),
                        (w * 0.72, -h * 0.86),
                        (w * 0.96, -h * 0.45),
                        (w, 0.0),
                        (0.0, 1.5),
                    ],
                    0.15,
                ),
            );
            p.shade(
                shade,
                &out,
                &ell_r(w * 0.98, -h * 0.4, w * 0.36, h * 0.7, 0.0),
            );
            // a thimble's dimples
            for (x, y) in [(-0.34, 0.9), (0.06, 0.93), (0.4, 0.87)] {
                p.fill(shade, &ell(x * w, -y * h, 1.5, 1.1));
            }
            p.fill(shine, &ell_r(-w * 0.7, -h * 0.5, 1.6, h * 0.17, 0.12));
            p.sh1(STEEL, 1.9, soft(-w - 1.6, -4.0, w * 2.0 + 3.2, 5.4, 2.6));
        }
        Body::Tin => {
            let out = p.sh1(color, 2.4, soft(-w, -h, w * 2.0, h + 0.5, 6.5));
            p.shade(shade, &out, &rr(w * 0.56, -h - 2.0, w, h + 6.0, 0.0));
            p.fill(shine, &ell(-w * 0.72, -h * 0.55, 1.8, h * 0.2));
            // its lid, and the ribs of a tin
            p.sh1(
                STEEL,
                2.0,
                soft(-w - 1.0, -h - 2.0, w * 2.0 + 2.0, 5.6, 2.6),
            );
            p.path(&[vec2(-w, -5.8), vec2(w, -5.8)], 1.5, INK);
        }
        Body::Barrel => {
            let out = p.sh1(
                color,
                2.5,
                blob(
                    &[
                        (-w * 0.76, 0.0),
                        (-w, -h * 0.3),
                        (-w, -h * 0.7),
                        (-w * 0.76, -h),
                        (w * 0.76, -h),
                        (w, -h * 0.7),
                        (w, -h * 0.3),
                        (w * 0.76, 0.0),
                    ],
                    0.11,
                ),
            );
            p.shade(
                shade,
                &out,
                &ell_r(w * 0.98, -h * 0.5, w * 0.32, h * 0.9, 0.0),
            );
            p.fill(shine, &ell(-w * 0.76, -h * 0.55, 2.0, h * 0.17));
            // two hoops
            for (y, k) in [(-h * 0.11, 0.88), (-h * 0.9, 0.86)] {
                let hoop = [vec2(-w * k, y), vec2(0.0, y + 1.4), vec2(w * k, y)];
                p.path(&hoop, 5.6, INK);
                p.path(&hoop, 2.6, STEEL);
            }
        }
    }
    if make.irons[0] > 0.0 {
        irons_art::belly(p, w, h);
    }
    // the weld all round its foot: a neat one hardly shows, and a poor one is kept shut with a
    // plaster
    if make.clean < 0.75 {
        let x = w * 0.5;
        p.at(-x, -h * 0.2, 0.5, 1.0, 1.0, |p| {
            p.sh1(SKIN, 1.3, rr(-5.0, -2.0, 10.0, 4.0, 1.8));
            p.fill(CREAM, &rr(-1.7, -2.0, 3.4, 4.0, 0.0));
        });
    }
}

fn face(p: &mut Pen, s: &Shape, o: &Pose, kind: Kind, doing: Doing) {
    if o.away {
        return;
    }
    let k = 0.72 + s.w * 0.019;
    let y = -s.h * 0.6;
    let work = o.work;
    let look = match doing {
        Doing::Chore if kind == Kind::Picker && work > 0.5 => (0.4, -0.6),
        Doing::Chore if matches!(kind, Kind::Oiler | Kind::Mender) => (0.6, -0.1),
        Doing::Chore | Doing::Errand => (0.5, 0.6),
        Doing::Nothing if o.asks => (0.1, -0.6),
        Doing::Nothing => (0.5, 0.0),
    };
    let open = o.open(p.t);
    p.eye(-3.4 * k, y, 4.6 * k, 6.6 * k, look, open);
    p.eye(5.8 * k, y, 4.2 * k, 6.4 * k, look, open);
    let (mx, my, mw) = (1.4 * k, y + 9.8 * k, 5.6 * k);
    if o.oiled < 1.0 || doing == Doing::Chore && kind != Kind::Picker {
        p.oh(mx, my, mw, 1.5);
    } else if doing == Doing::Chore && work < 0.62 {
        // teeth set
        p.smile(mx, my + 1.6, mw * 0.7, -1.3);
    } else {
        mouth(p, o, mx, my, mw, 1.4 * k);
    }
}

/// A steel hook at the end of an arm, hanging down along `turn`.
pub(crate) fn hook(p: &mut Pen, at: Vec2, turn: f32) {
    p.at(at.x, at.y, turn, 1.0, 1.0, |p| {
        let bow = [(0.0, 0.0), (0.0, 5.0), (3.6, 9.0), (7.4, 6.4), (7.0, 3.0)];
        p.line(&bow, 5.4, INK);
        p.line(&bow, 2.2, STEEL);
        p.sh1(GOLD, 1.6, ell(0.0, -0.6, 3.2, 2.6));
    });
}

/// The oil can by its handle, spout ahead.
pub fn oil_can(p: &mut Pen, at: Vec2, turn: f32, k: f32) {
    p.at(at.x, at.y, turn, k, k, |p| {
        let spout = [(4.0, -5.0), (12.0, -9.0), (21.0, -9.6)];
        p.line(&spout, 4.6, INK);
        p.line(&spout, 1.6, GOLD_L);
        let handle = [(-6.0, -7.0), (-12.0, -5.0), (-7.0, 1.0)];
        p.line(&handle, 3.4, INK);
        p.sh1(
            COPPER,
            1.8,
            poly(&[(-8.0, 5.0), (-3.4, -7.0), (4.4, -7.0), (9.0, 5.0)]),
        );
        p.fill(crate::town_art::COPPER_L, &ell_r(-2.6, -1.0, 1.2, 3.6, 0.3));
    });
}

const COPPER: Color = crate::town_art::COPPER;

#[allow(clippy::too_many_arguments)]
fn tool(p: &mut Pen, make: &Make, kind: Kind, s: &Shape, o: &Pose, seat: Seat, doing: Doing) {
    let (t, w) = (p.t, o.work);
    let (a, sway) = (
        o.moving,
        trig::sin(o.phase * if make.mover == Mover::Legs { 1.0 } else { 0.45 }),
    );
    let far = arm(s);
    let front = seat.on(s.w - 1.0, -s.h * 0.44);
    let back = seat.on(-s.w + 1.0, -s.h * 0.44);
    let overhead = kind == Kind::Hauler && make.mover != Mover::Balloon;
    // what is behind the body
    let rest_back = back + vec2(-6.0 + a * 2.0 - sway * 4.0 * a, 11.0 + o.beat(t) * 0.6);
    let cheer = o.asks || o.glad < 1.0;
    match kind {
        Kind::Waterer => {
            p.at(seat.at.x, seat.at.y, seat.turn, seat.sx, seat.sy, |p| {
                let lag = trig::sin(o.phase * 2.0 - 1.0) * 1.6 * a;
                let handle = [
                    (-s.w + 2.0, -s.h * 0.86),
                    (-s.w - 9.0, -s.h * 0.72 + lag),
                    (-s.w - 8.0, -s.h * 0.3 + lag),
                    (-s.w + 2.0, -s.h * 0.18),
                ];
                p.line(&handle, 6.8, INK);
                p.line(&handle, 2.8, STEEL);
            });
        }
        Kind::Hauler => {
            let (at, turn) = if o.load.is_some() && overhead {
                (seat.on(-f32::max(s.w + 2.0, 17.0), -s.h - 5.0), PI + 0.5)
            } else if o.load.is_some() {
                (vec2(-12.0, seat.at.y + 7.0), 0.0)
            } else if doing != Doing::Nothing {
                let [x, y] = lift(w, far, seat.at.y);
                (vec2(x - 13.0, y), 0.0)
            } else {
                (rest_back, 0.2)
            };
            let long = (at - back).length().max(19.0);
            p.hose((back.x, back.y), (at.x, at.y), long, 1.0, 5.0, None);
            hook(p, at, turn);
        }
        _ => {
            let (at, turn) = if cheer {
                (back + vec2(-9.0, -14.0), -PI * 0.62)
            } else if doing == Doing::Chore {
                (back + vec2(-10.0, -7.0), PI + 0.5)
            } else {
                (rest_back, 1.7)
            };
            p.hose((back.x, back.y), (at.x, at.y), 17.0, 1.0, 5.0, None);
            p.glove(at.x, at.y, turn, 0.7, true, Hand::Open, GLOVE);
        }
    }
    // a crate over its head is behind nothing, one under a balloon is under it all
    if let (Kind::Hauler, false, Some((crop, n))) = (kind, overhead, o.load) {
        let lag = -a * 6.0;
        p.at(lag, seat.at.y + 26.0, -seat.turn, 0.86, 0.86, |p| {
            crate_of(p, Some(crop), n, WOOD)
        });
    }
    p.at(seat.at.x, seat.at.y, seat.turn, seat.sx, seat.sy, |p| {
        match kind {
            Kind::Waterer => {
                let nose = -seat.turn * 4.0 + trig::sin(o.phase * 2.0 - 1.0) * a;
                let spout = [
                    (s.w - 3.0, -s.h * 0.28),
                    (s.w + 6.0, -s.h * 0.44 + nose * 0.4),
                    (s.w + 13.0, -s.h * 0.78 + nose),
                ];
                p.line(&spout, 8.0, INK);
                p.line(&spout, 4.0, STEEL);
                p.sh1(
                    GOLD,
                    1.9,
                    ell_r(s.w + 14.0, -s.h * 0.82 + nose, 3.2, 6.6, 0.55),
                );
            }
            Kind::Planter => {
                // seeds in a funnel, which jump as it lands
                let jump = trig::sin(o.phase * 2.0).max(0.0) * a * 2.6
                    + if o.oiled < 1.0 {
                        wobble(o.oiled, 6.0).abs() * 7.0
                    } else {
                        0.0
                    };
                let k = s.w * 0.8;
                for i in 0..4 {
                    let x = (i as f32 - 1.5) * k * 0.46;
                    p.sh1(
                        if i % 2 == 0 { SEED_S } else { SEED },
                        1.1,
                        ell_r(
                            x,
                            -s.h - 11.0 - (i % 2) as f32 * 1.8 - jump,
                            3.0,
                            2.3,
                            i as f32,
                        ),
                    );
                }
                p.sh1(
                    STEEL,
                    2.0,
                    poly(&[
                        (-k - 3.0, -s.h - 11.0),
                        (k + 3.0, -s.h - 11.0),
                        (k * 0.4, -s.h + 1.0),
                        (-k * 0.4, -s.h + 1.0),
                    ]),
                );
            }
            Kind::Mender => mender_art::bottle(p, s),
            _ => {}
        }
        shell(p, make, s);
        face(p, s, o, kind, doing);
        if kind == Kind::Mender {
            mender_art::mask_of(p, s, o, doing == Doing::Chore);
        }
    });
    match kind {
        Kind::Waterer => {
            if doing == Doing::Chore && (0.3..0.92).contains(&w) {
                let rose = seat.on(s.w + 15.0, -s.h * 0.8);
                let fall = -rose.y;
                let thin = if w > 0.76 { 3 } else { 6 };
                for i in 0..thin {
                    let q = (t * 2.3 + i as f32 / thin as f32).fract();
                    let d = (i % 3) as f32 - 1.0;
                    let at = rose + vec2(2.0 + q * (6.0 + d * 5.0), q * q * fall);
                    p.sh1(
                        WATER,
                        1.1,
                        ell_r(at.x, at.y, 1.9 - q * 0.4, 2.4 + q * 1.6, -0.3 * (1.0 - q)),
                    );
                }
            }
        }
        Kind::Picker => picks(p, make, s, o, seat, doing, front),
        Kind::Planter => {
            let hand = if doing == Doing::Chore {
                let shake = if (0.34..0.7).contains(&w) {
                    trig::sin(t * 70.0) * 0.9
                } else {
                    0.0
                };
                let [x, y] = keys(
                    w,
                    &[
                        (0.0, [front.x + 9.0, front.y + 5.0]),
                        (0.16, [far - 3.0, front.y - 8.0]),
                        (0.34, [far, -9.0]),
                        (0.7, [far, -7.0]),
                        (0.84, [far - 4.0, front.y - 4.0]),
                        (1.0, [front.x + 9.0, front.y + 5.0]),
                    ],
                );
                vec2(x + shake, y)
            } else if cheer {
                front + vec2(9.0, -13.0)
            } else {
                front + vec2(9.0 + sway * 2.0 * a, 5.0 + o.beat(t) * 0.6)
            };
            let up = if cheer { PI } else { 0.0 };
            let long = (hand - front).length().max(18.0);
            p.hose((front.x, front.y), (hand.x, hand.y), long, -1.0, 5.0, None);
            p.at(hand.x, hand.y, up, 1.0, 1.0, |p| {
                p.sh1(STEEL, 1.9, poly(&[(-5.4, 0.0), (5.4, 0.0), (0.0, 13.0)]));
                let spin = if doing == Doing::Chore { t * 40.0 } else { 0.4 };
                let groove = trig::sin(spin) * 2.4;
                p.path(
                    &[vec2(groove - 1.4, 2.4), vec2(groove * 0.5 + 0.8, 7.4)],
                    1.3,
                    INK,
                );
                p.sh1(GOLD, 1.7, rr(-6.4, -4.4, 12.8, 5.4, 2.4));
            });
        }
        Kind::Hauler => {
            let (at, turn) = match o.load {
                Some((crop, n)) if overhead => {
                    // the crate rides on its head, and lags behind it
                    let lag = -trig::sin(o.phase * 2.0 - 0.7) * 1.4 * a;
                    let head = seat.on(0.0, -s.h - 1.0);
                    p.at(head.x, head.y + lag, seat.turn * 1.2, 0.86, 0.86, |p| {
                        crate_of(p, Some(crop), n, WOOD)
                    });
                    (seat.on(f32::max(s.w + 2.0, 17.0), -s.h - 5.0), PI + 0.2)
                }
                Some(_) => (vec2(9.0 - a * 6.0, seat.at.y + 7.0), 0.0),
                None if doing != Doing::Nothing => {
                    let [x, y] = lift(w, far, seat.at.y);
                    (vec2(x, y), 0.0)
                }
                None if cheer => (front + vec2(8.0, -15.0), PI),
                None => (
                    front + vec2(5.0 + sway * 4.0 * a, 11.0 + o.beat(t) * 0.6),
                    -0.1,
                ),
            };
            let up = at.y < front.y;
            let long = (at - front).length().max(19.0) * if up { 1.12 } else { 1.0 };
            let bow = if up { 1.0 } else { -1.0 };
            p.hose((front.x, front.y), (at.x, at.y), long, bow, 5.0, None);
            hook(p, at, turn);
        }
        Kind::Mender if doing == Doing::Chore => mender_art::at_work(p, s, o, front),
        Kind::Mender => {
            let (hand, turn) = match doing {
                // held up to the bench, for more rods
                Doing::Errand => {
                    let u = trig::sin((w * PI).min(PI));
                    (front + vec2(7.0 + u * 5.0, 4.0 - u * 16.0), -0.2 - u * 0.4)
                }
                _ if cheer => (front + vec2(7.0, -12.0), -0.9),
                _ => (
                    front + vec2(6.0, 6.0 + o.beat(t) * 0.6 + sway * 1.5 * a),
                    0.35 + sway * 0.12 * a,
                ),
            };
            mender_art::held(p, front, hand, turn, false);
        }
        Kind::Oiler => {
            let (hand, turn) = match doing {
                Doing::Chore => {
                    let [x, y, turn] = keys(
                        w,
                        &[
                            (0.0, [front.x + 7.0, front.y + 4.0, -0.2]),
                            (0.25, [front.x + 4.0, front.y - 14.0, -0.7]),
                            (0.42, [far - 6.0, front.y - 12.0, 0.75]),
                            (0.8, [far - 6.0, front.y - 12.0, 0.7]),
                            (1.0, [front.x + 7.0, front.y + 4.0, -0.2]),
                        ],
                    );
                    (vec2(x, y), turn)
                }
                Doing::Errand => {
                    // held up under the bench's tap
                    let u = trig::sin((w * PI).min(PI));
                    (front + vec2(7.0 + u * 5.0, 4.0 - u * 16.0), -0.2)
                }
                Doing::Nothing if cheer => (front + vec2(7.0, -12.0), -0.5),
                Doing::Nothing => (
                    front + vec2(7.0, 4.0 + o.beat(t) * 0.6 + sway * 1.5 * a),
                    -0.15 + sway * 0.12 * a,
                ),
            };
            let long = (hand - front).length().max(16.0);
            p.hose((front.x, front.y), (hand.x, hand.y), long, -1.0, 5.0, None);
            let drips = doing == Doing::Chore && (0.44..0.84).contains(&w);
            oil_can(p, hand + vec2(3.0, 0.0), turn, 0.92);
            p.glove(
                hand.x - 3.0,
                hand.y,
                turn * 0.5,
                0.6,
                false,
                Hand::Hold,
                GLOVE,
            );
            if drips {
                let tip = hand + vec2(3.0, 0.0) + Vec2::from_angle(turn - 0.42) * 22.0;
                for i in 0..2 {
                    let q = (t * 2.6 + i as f32 * 0.5).fract();
                    p.sh1(
                        GOLD,
                        1.1,
                        ell(tip.x + 1.0, tip.y + 2.0 + q * q * 17.0, 1.7, 2.2 + q),
                    );
                }
            }
        }
    }
}

/// Where the hooks go for a crate: out and down to it, and home over the head.
fn lift(w: f32, far: f32, y: f32) -> [f32; 2] {
    keys(
        w,
        &[
            (0.0, [far - 9.0, y - 4.0]),
            (0.35, [far + 5.0, -18.0]),
            (0.62, [far + 5.0, -16.0]),
            (0.86, [far - 6.0, y - 34.0]),
            (1.0, [14.0, y - 30.0]),
        ],
    )
}

/// The basket on its head, and the hand that fills it.
fn picks(p: &mut Pen, make: &Make, s: &Shape, o: &Pose, seat: Seat, doing: Doing, front: Vec2) {
    let (w, a) = (o.work, o.moving);
    let far = arm(s);
    let k = 0.62 + s.w * 0.021;
    let (chore, tips) = (doing == Doing::Chore, doing == Doing::Errand);
    let slip = if tips {
        keys(
            w,
            &[(0.0, [0.0]), (0.45, [0.3]), (0.75, [0.3]), (1.0, [0.0])],
        )[0]
    } else {
        -seat.turn * 0.4 + trig::sin(o.phase * 0.45 - 0.8) * 0.05 * a
    };
    let jump = if chore {
        keys(
            w,
            &[(0.5, [0.0]), (0.62, [5.0]), (0.8, [-1.5]), (1.0, [0.0])],
        )[0]
    } else if make.mover == Mover::Spring {
        // it leaves the head at the top of a hop
        (trig::sin(o.phase.rem_euclid(1.0) * PI) - 0.55).max(0.0) * 6.0 * a
    } else {
        0.0
    };
    let head = seat.on(0.0, -s.h + 1.0);
    p.at(head.x, head.y - jump, seat.turn + slip, k, k, |p| {
        if let Some((crop, n)) = o.load {
            let held = u32::from(chore && (0.5..0.84).contains(&w));
            for i in 0..(n - held.min(n)).min(4) {
                let x = -11.0 + i as f32 * 7.4;
                p.at(
                    x,
                    -10.0 - jump * 0.8 - (i % 2) as f32 * 3.0,
                    ((i % 3) as f32 - 1.0) * 0.45,
                    0.62,
                    0.62,
                    |p| crate::crop_art::picked(p, crop),
                );
            }
        }
        p.sh1(
            WOOD,
            2.2,
            poly(&[(-19.0, -13.0), (19.0, -13.0), (15.0, 0.0), (-15.0, 0.0)]),
        );
        for i in 0..3 {
            let x = -9.5 + i as f32 * 9.5;
            p.line(&[(x, -12.0), (x * 0.82, -1.0)], 1.3, WOOD_S);
        }
        p.line(&[(-19.0, -13.0), (19.0, -13.0)], 5.0, INK);
        p.line(&[(-19.0, -13.0), (19.0, -13.0)], 2.0, GOLD_L);
    });
    let top = head.y - 14.0 * k;
    let rest = front + vec2(8.0, 10.0);
    let [x, y, turn] = if chore {
        keys(
            w,
            &[
                (0.0, [rest.x, rest.y, 1.2]),
                (0.2, [far, -4.0, 1.2]),
                (0.34, [far, -2.0, 1.2]),
                (0.5, [far - 3.0, -7.0, 1.0]),
                (0.62, [far - 4.0, (top - 4.0).min(-30.0), -0.6]),
                (0.82, [8.0, top - 11.0, -1.6]),
                (1.0, [rest.x, rest.y, 1.2]),
            ],
        )
    } else if tips {
        let hold = seat.on(s.w * 0.9, -s.h - 5.0);
        let u = keys(w, &[(0.0, [0.0]), (0.2, [1.0]), (0.8, [1.0]), (1.0, [0.0])])[0];
        let at = rest + (hold - rest) * u;
        [at.x, at.y, 1.2 - u * 1.6]
    } else if o.asks || o.glad < 1.0 {
        let wave = o.beat(p.t);
        [
            front.x + 9.0,
            front.y - 14.0 + wave * 2.0,
            -1.3 + wave * 0.2,
        ]
    } else {
        let sway = trig::sin(o.phase * if make.mover == Mover::Legs { 1.0 } else { 0.45 }) * a;
        [
            rest.x - a * 2.0 - sway * 5.0,
            rest.y + o.beat(p.t) * 0.6 - a * 2.0,
            1.4 + sway * 0.4,
        ]
    };
    let hand = vec2(x, y);
    let long = (hand - front).length().max(20.0);
    let bow = if chore && w >= 0.55 || o.asks {
        1.0
    } else {
        -1.0
    };
    p.hose((front.x, front.y), (x, y), long, bow, 5.2, None);
    if chore
        && (0.5..0.84).contains(&w)
        && let Some((crop, _)) = o.load
    {
        // pulled long, then round again
        let long = keys(
            w,
            &[(0.5, [1.35]), (0.62, [1.2]), (0.74, [0.9]), (0.84, [1.0])],
        )[0];
        p.at(
            x + 2.0,
            y + 6.0,
            turn * 0.2,
            0.62 / long,
            0.62 * long,
            |p| crate::crop_art::picked(p, crop),
        );
    }
    let hand = if chore && (0.12..0.86).contains(&w) || tips {
        Hand::Hold
    } else {
        Hand::Open
    };
    p.glove(x, y, turn, 0.76, false, hand, GLOVE);
}

/// One part by itself, about the middle of its foot, for its drawer.
pub fn part(p: &mut Pen, part: crate::parts::Part, coat: u8) {
    use crate::parts::Part;
    let make = |body, mover| Make {
        body,
        mover,
        coat,
        name: 0,
        clean: 1.0,
        irons: [0.0; 3],
    };
    match part {
        Part::Body(body) => {
            let s = shape(body);
            shell(p, &make(body, Mover::Legs), &s);
            face(p, &s, &Pose::STILL, Kind::Waterer, Doing::Nothing);
        }
        Part::Mover(mover) => {
            let s = shape(Body::Tin);
            let seat = Seat {
                at: Vec2::ZERO,
                turn: 0.0,
                sx: 1.0,
                sy: 1.0,
            };
            let made = make(Body::Tin, mover);
            let o = Pose::STILL;
            match mover {
                Mover::Legs => {
                    let seat = on_legs(p, &made, &s, &o, seat, 0.0);
                    p.sh1(STEEL, 2.0, rr(-12.0, seat.at.y - 7.0, 24.0, 8.0, 3.0));
                }
                Mover::Wheel => {
                    let seat = on_a_wheel(p, &made, &s, &o, seat, 0.0);
                    p.sh1(STEEL, 2.0, rr(-12.0, seat.at.y - 7.0, 24.0, 8.0, 3.0));
                }
                Mover::Spring => {
                    let seat = on_a_spring(p, &made, &s, &o, seat, 0.0);
                    p.sh1(STEEL, 2.0, rr(-12.0, seat.at.y - 7.0, 24.0, 8.0, 3.0));
                }
                Mover::Balloon => {
                    let low = Shape { w: 13.0, h: 0.0 };
                    let o = Pose { asleep: false, ..o };
                    p.at(0.0, 13.0, 0.0, 0.84, 0.84, |p| {
                        on_a_balloon(p, &made, &low, &o, seat, 0.0, 0.0, 0.0);
                    });
                }
            }
        }
        Part::Tool(kind) => match kind {
            Kind::Waterer => {
                let spout = [(-15.0, -5.0), (0.0, -11.0), (10.0, -28.0)];
                p.line(&spout, 10.0, INK);
                p.line(&spout, 5.4, STEEL);
                p.sh1(GOLD, 2.0, ell_r(11.6, -31.0, 4.0, 8.4, 0.55));
                p.sh1(STEEL_S, 2.0, rr(-20.0, -12.0, 7.0, 13.0, 2.5));
            }
            Kind::Picker => {
                p.hose((-14.0, 0.0), (-9.0, -20.0), 24.0, -1.0, 5.4, None);
                p.glove(-9.0, -20.0, -PI * 0.55, 0.9, true, Hand::Open, GLOVE);
                p.hose((14.0, 0.0), (9.0, -20.0), 24.0, 1.0, 5.4, None);
                p.glove(9.0, -20.0, -PI * 0.45, 0.9, false, Hand::Open, GLOVE);
            }
            Kind::Planter => {
                p.sh1(
                    STEEL,
                    2.2,
                    poly(&[(-10.0, -20.0), (10.0, -20.0), (0.0, 1.0)]),
                );
                p.path(&[vec2(-5.0, -15.0), vec2(4.0, -10.0)], 1.8, INK);
                p.path(&[vec2(-3.0, -9.0), vec2(2.0, -5.0)], 1.8, INK);
                p.sh1(GOLD, 2.0, rr(-12.0, -29.0, 24.0, 9.0, 4.0));
                p.hose((0.0, -29.0), (0.0, -38.0), 10.0, 1.0, 5.4, None);
            }
            Kind::Hauler => {
                for f in [-1.0, 1.0] {
                    p.hose((f * 12.0, -33.0), (f * 9.0, -13.0), 22.0, f, 5.4, None);
                    p.at(f * 9.0, -13.0, 0.0, f * 1.25, 1.25, |p| {
                        hook(p, Vec2::ZERO, 0.0)
                    });
                }
            }
            Kind::Oiler => oil_can(p, vec2(-4.0, -10.0), -0.1, 1.55),
            Kind::Mender => mender_art::part(p),
        },
    }
}

/// A windmill on the bench's roof, turning.
pub fn mill(p: &mut Pen, seed: f32, tall: f32) {
    p.path(&[vec2(0.0, 0.0), vec2(0.0, -tall)], 5.0, INK);
    p.path(&[vec2(0.0, 0.0), vec2(0.0, -tall)], 2.0, WOOD);
    let turn = p.t * (1.6 + seed * 0.23) + seed;
    p.at(0.0, -tall, turn, 1.0, 1.0, |p| {
        for i in 0..4 {
            p.at(0.0, 0.0, i as f32 * PI * 0.5, 1.0, 1.0, |p| {
                p.sh1(
                    if i % 2 == 0 { RED } else { CREAM },
                    1.6,
                    poly(&[(1.0, 0.0), (6.0, -5.4), (14.0, -4.0), (13.0, 1.0)]),
                );
            });
        }
        p.sh1(GOLD, 1.5, ell(0.0, 0.0, 2.6, 2.6));
    });
}
