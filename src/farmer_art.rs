//! The farmer: a white space suit under denim overalls, a straw hat on a glass helmet.

use crate::crop_art::picked;
use crate::crops::Crops;
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::PI;

const HAIR: Color = Color::hex(0x8a5230);
const HAIR_S: Color = Color::hex(0x6b3d22);
const BOOT: Color = Color::hex(0x6b4a3a);
const BOOT_S: Color = Color::hex(0x4c3327);

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Front,
    Back,
    /// Facing right; mirror it for left.
    Side,
}

/// What the farmer is at. Each chore is a few key poses: a wind-up, the act, a follow-through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    None,
    Plant,
    Water,
    /// Dipping the can in a pond.
    Fill,
    Pick,
    /// Tipping the basket out.
    Tip,
    /// Taking a load up, or setting one down.
    Load,
    Oil,
    Wave,
    /// At the tractor's handlebars.
    Drive,
    /// On a bench, legs dangling. The figure's place is the ground under the seat, for a seat
    /// `SEAT` high.
    Sit,
    /// The wrench, up over the shoulder and down.
    Swing,
    /// A blow lands on the farmer.
    Hurt,
    /// Flat on their back, seeing stars, and up again at the end of it.
    Down,
    /// On the spot, to the band's beat.
    Dance,
}

/// The share of the walk a foot stands, seen from the side, and up or down the screen where a
/// long step looks longer: under half, so for a moment neither does.
const STANCE: [f32; 2] = [0.42, 0.33];

/// How high over the ground a body sits that is drawn where it would stand.
pub const SEAT: f32 = 20.0;

pub struct Farmer {
    pub view: View,
    /// The walk's phase, in radians, and how much of a walk it is, 0 to 1.
    pub phase: f32,
    pub moving: f32,
    /// How far the walk goes in a radian of its phase, as the figure is drawn: +x is ahead in a
    /// side view, +y toward you.
    pub stride: Vec2,
    pub act: Act,
    /// How far through the act: past 1 it is done and the arms fall back.
    pub u: f32,
    /// Seconds with nothing to do.
    pub idle: f32,
    /// Seconds since the walk stopped or turned round.
    pub still: f32,
    /// A lamp on the hat, for the caves.
    pub lamp: bool,
    /// A lamp in the hand, to be stood somewhere.
    pub holds_lamp: bool,
    /// The can is the big gold one.
    pub big_can: bool,
    /// The blue ribbon on the hat.
    pub ribbon: bool,
    /// The cloth of the overalls, and its shaded side.
    pub overalls: (Color, Color),
    /// The crops overhead.
    pub basket: Crops,
    /// Which crops those are.
    pub big_basket: bool,
}

impl Farmer {
    pub const STILL: Farmer = Farmer {
        view: View::Front,
        phase: 0.0,
        moving: 0.0,
        stride: vec2(14.8, 0.0),
        act: Act::None,
        u: 0.0,
        idle: 0.0,
        still: 9.0,
        lamp: false,
        holds_lamp: false,
        big_can: false,
        ribbon: false,
        overalls: (DENIM, DENIM_S),
        basket: Crops::NONE,
        big_basket: false,
    };
}

/// A hand: where it is from the shoulder, which way it points, what it does.
#[derive(Clone, Copy)]
struct Grip {
    x: f32,
    y: f32,
    turn: f32,
    hand: Hand,
}

/// How a body holds itself in an act: down, stretched, leaning, and how the hands are.
struct Hold {
    down: f32,
    tall: f32,
    lean: f32,
    /// The near hand, and the far one if it is in the act too.
    near: Grip,
    far: Option<Grip>,
    /// How far the act has the body, 1 to 0 as it lets go.
    has: f32,
}

/// The key poses of a chore, seen from the side.
fn hold(act: Act, u: f32, t: f32) -> Option<Hold> {
    let has = 1.0 - ease((u - 0.8) / 0.5);
    let grip = |x, y, turn, hand| Grip { x, y, turn, hand };
    let make = |body: [f32; 3], near, far| {
        Some(Hold {
            down: body[0],
            tall: body[1],
            lean: body[2],
            near,
            far,
            has,
        })
    };
    match act {
        // an underhand fling: up and back, then down along the row
        Act::Plant => {
            let body = keys(
                u,
                &[
                    (0.0, [-3.0, 1.07, -0.12]),
                    (0.35, [8.0, 0.88, 0.2]),
                    (0.6, [6.0, 0.94, 0.16]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y, turn] = keys(
                u,
                &[
                    (0.0, [-15.0, -16.0, -2.3]),
                    (0.3, [25.0, 14.0, 0.5]),
                    (0.55, [29.0, 27.0, 1.1]),
                    (1.0, [8.0, 22.0, 1.2]),
                ],
            );
            make(
                body,
                grip(x, y, turn, if u < 0.25 { Hand::Fist } else { Hand::Open }),
                None,
            )
        }
        // lean back and let it pour
        Act::Water => {
            let body = keys(
                u,
                &[
                    (0.0, [2.0, 0.97, 0.08]),
                    (0.3, [-1.0, 1.04, -0.14]),
                    (0.75, [0.0, 1.03, -0.12]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y, turn] = keys(
                u,
                &[
                    (0.0, [15.0, 20.0, 0.1]),
                    (0.3, [25.0, 8.0, 0.85]),
                    (0.75, [25.0, 10.0, 0.95]),
                    (1.0, [12.0, 22.0, 0.2]),
                ],
            );
            let jig = trig::sin(t * 40.0) * 0.05;
            make(
                body,
                grip(x, y, turn + jig, Hand::Fist),
                Some(grip(x - 8.0, y + 5.0, 0.4, Hand::Hold)),
            )
        }
        Act::Fill => {
            let body = keys(
                u,
                &[
                    (0.0, [-3.0, 1.06, -0.05]),
                    (0.3, [12.0, 0.84, 0.28]),
                    (0.62, [11.0, 0.86, 0.26]),
                    (0.85, [-3.0, 1.07, -0.08]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y, turn] = keys(
                u,
                &[
                    (0.0, [14.0, 2.0, 0.0]),
                    (0.3, [28.0, 34.0, 0.9]),
                    (0.62, [27.0, 33.0, 0.5]),
                    (0.85, [18.0, 2.0, -0.2]),
                    (1.0, [12.0, 20.0, 0.0]),
                ],
            );
            make(body, grip(x, y, turn, Hand::Fist), None)
        }
        // down, a tug against the roots, and up it comes
        Act::Pick => {
            let body = keys(
                u,
                &[
                    (0.0, [7.0, 0.92, 0.12]),
                    (0.22, [13.0, 0.83, 0.26]),
                    (0.4, [14.0, 0.8, 0.2]),
                    (0.58, [-9.0, 1.17, -0.16]),
                    (0.8, [2.0, 0.96, -0.04]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y] = keys(
                u,
                &[
                    (0.0, [22.0, 24.0]),
                    (0.22, [27.0, 33.0]),
                    (0.4, [25.0, 31.0]),
                    (0.58, [15.0, -14.0]),
                    (0.8, [8.0, -42.0]),
                    (1.0, [8.0, -44.0]),
                ],
            );
            let turn = if u < 0.45 { 1.2 } else { -1.0 };
            make(
                body,
                grip(x, y, turn, Hand::Hold),
                Some(grip(x - 7.0, y + 3.0, turn, Hand::Hold)),
            )
        }
        Act::Tip => {
            let body = keys(
                u,
                &[
                    (0.0, [5.0, 0.92, -0.1]),
                    (0.3, [-8.0, 1.14, 0.14]),
                    (0.75, [-6.0, 1.1, 0.12]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y] = keys(
                u,
                &[
                    (0.0, [4.0, -44.0]),
                    (0.3, [20.0, -47.0]),
                    (0.75, [20.0, -45.0]),
                    (1.0, [8.0, -20.0]),
                ],
            );
            make(
                body,
                grip(x, y, -0.9, Hand::Hold),
                Some(grip(x - 14.0, y - 2.0, -1.4, Hand::Hold)),
            )
        }
        Act::Load => {
            let body = keys(
                u,
                &[
                    (0.0, [2.0, 0.97, 0.05]),
                    (0.35, [12.0, 0.85, 0.24]),
                    (0.7, [-5.0, 1.09, -0.08]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y] = keys(
                u,
                &[
                    (0.0, [16.0, 10.0]),
                    (0.35, [27.0, 24.0]),
                    (0.7, [16.0, -18.0]),
                    (1.0, [8.0, -40.0]),
                ],
            );
            make(
                body,
                grip(x, y, 0.2, Hand::Hold),
                Some(grip(x - 8.0, y, 0.2, Hand::Hold)),
            )
        }
        // three squeezes
        Act::Oil => {
            let squeeze = trig::sin(u * 3.0 * std::f32::consts::TAU);
            let body = keys(
                u,
                &[
                    (0.0, [0.0, 1.0, 0.0]),
                    (0.25, [6.0, 0.92, 0.2]),
                    (0.8, [6.0, 0.92, 0.2]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            make(
                [body[0] + squeeze * 1.2, body[1], body[2]],
                grip(25.0, 12.0 + squeeze, 0.3, Hand::Fist),
                None,
            )
        }
        // up over the shoulder, down past the feet, and the weight of it pulls the body after
        Act::Swing => {
            let body = keys(
                u,
                &[
                    (0.0, [2.0, 0.96, -0.1]),
                    (0.2, [-6.0, 1.12, -0.26]),
                    (0.36, [9.0, 0.88, 0.32]),
                    (0.62, [8.0, 0.9, 0.28]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y, turn] = keys(
                u,
                &[
                    (0.0, [4.0, -6.0, -1.2]),
                    (0.2, [-15.0, -31.0, -2.7]),
                    (0.36, [29.0, 9.0, 0.55]),
                    (0.62, [25.0, 20.0, 1.0]),
                    (1.0, [9.0, 22.0, 0.9]),
                ],
            );
            make(
                body,
                grip(x, y, turn, Hand::Fist),
                Some(grip(x - 7.0, y + 3.0, turn, Hand::Fist)),
            )
        }
        // thrown back, arms and all
        Act::Hurt => {
            let body = keys(
                u,
                &[
                    (0.0, [4.0, 0.8, -0.1]),
                    (0.2, [-7.0, 1.1, -0.42]),
                    (0.55, [-2.0, 1.02, -0.3]),
                    (1.0, [0.0, 1.0, 0.0]),
                ],
            );
            let [x, y] = keys(
                u,
                &[
                    (0.0, [10.0, 6.0]),
                    (0.2, [25.0, -20.0]),
                    (0.55, [23.0, -12.0]),
                    (1.0, [8.0, 20.0]),
                ],
            );
            make(
                body,
                grip(x, y, -0.7, Hand::Open),
                Some(grip(x - 4.0, y + 12.0, -0.2, Hand::Open)),
            )
        }
        Act::None | Act::Wave | Act::Drive | Act::Sit | Act::Down | Act::Dance => None,
    }
}

fn shoe(p: &mut Pen, x: f32, y: f32, side: bool, front: bool, rot: f32) {
    p.at(x, y, rot, 1.0, 1.0, |p| {
        if side {
            p.sh(
                BOOT,
                2.0,
                &[
                    ell(6.0, -4.4, 8.0, 5.2),
                    ell(-2.0, -5.0, 6.0, 5.4),
                    rr(-7.4, -4.6, 21.0, 4.6, 2.0),
                ],
            );
            p.fill(BOOT_S, &rr(-7.4, -2.4, 21.0, 2.4, 1.2));
            p.fill(CREAM, &ell_r(8.0, -7.0, 2.6, 1.3, 0.2));
        } else {
            let out = p.sh1(BOOT, 2.0, ell(0.0, -4.6, 7.6, 5.6));
            p.shade(BOOT_S, &out, &rr(-10.0, -2.4, 24.0, 6.0, 0.0));
            if front {
                p.fill(CREAM, &ell(-1.8, -7.0, 2.4, 1.3));
            }
        }
    });
}

pub fn farmer(p: &mut Pen, f: &Farmer) {
    if f.act != Act::Down {
        figure(p, f);
        return;
    }
    // over backwards with a bounce, and up again at the end
    let up = ease((f.u - 0.86) / 0.14);
    let k = (ease(f.u / 0.13) + wobble((f.u - 0.13) / 0.16, 1.0) * 0.12) * (1.0 - up);
    p.shadow(-34.0 * k, 0.0, 21.0 + 26.0 * k, 7.0);
    p.at(0.0, -9.0 * k, -1.5 * k, 1.0, 1.0, |p| figure(p, f));
    if f.u > 0.13 && up < 0.3 {
        for i in 0..3 {
            let (s, c) = trig::sin_cos(p.t * 3.6 + i as f32 * std::f32::consts::TAU / 3.0);
            let q = vec2(-72.0 + c * 27.0, -44.0 + s * 8.0);
            let star: Vec<Vec2> = (0..10)
                .map(|j| {
                    q + Vec2::from_angle(j as f32 * PI / 5.0 + p.t)
                        * if j % 2 == 0 { 7.0 } else { 3.0 }
                })
                .collect();
            p.sh1(GOLD_L, 1.7, star);
        }
    }
}

fn figure(p: &mut Pen, f: &Farmer) {
    let t = p.t;
    let (side, back) = (f.view == View::Side, f.view == View::Back);
    let (ph, a) = (f.phase, f.moving);
    // foot 0 stands while this is above 0, foot 1 while it is below
    let s = trig::sin(ph);
    // the body is lowest just after a foot lands, and highest before the next one does
    let up = trig::sin(ph - 0.6).abs();
    let sg = bounce(t) * (1.0 - a);
    let driving = f.act == Act::Drive;
    let held = hold(f.act, f.u, t);
    let has = held.as_ref().map_or(0.0, |h| h.has);
    // a stop rocks the body back and the hat after it
    let rock = wobble(f.still / 0.55, 2.0) * (1.0 - a);
    // nothing to do for a while: a look round, a tug at the hat, a tapping foot
    let bored = (f.idle - 3.0).max(0.0) % 9.0;
    let bored = if f.idle < 3.0 || f.act != Act::None || !f.basket.is_none() {
        -1.0
    } else {
        bored
    };
    let looks = if (0.4..2.6).contains(&bored) {
        if bored < 1.4 { -1.0 } else { 1.0 }
    } else {
        0.0
    };
    let tug = if (3.4..4.8).contains(&bored) {
        ease((bored - 3.4) * 4.0) * ease((4.8 - bored) * 4.0)
    } else {
        0.0
    };
    let tap = if (5.6..8.0).contains(&bored) {
        (trig::sin((bored - 5.6) * 15.7)).max(0.0)
    } else {
        0.0
    };
    let sits = f.act == Act::Sit;
    if !driving && !sits && f.act != Act::Down {
        // the shadow draws in as both feet leave the ground
        p.shadow(0.0, 0.0, 21.0 - up * 3.0 * a, 6.5 - up * a);
    }
    let (down, tall, tilt) = held.as_ref().map_or((0.0, 1.0, 0.0), |h| {
        (h.down * h.has, 1.0 + (h.tall - 1.0) * h.has, h.lean * h.has)
    });
    // sinks into the seat, and comes up a little again
    let sunk = if sits {
        wobble(f.u / 0.7, 1.5) * 5.0 + 1.0
    } else {
        0.0
    };
    // one hand up as the other goes down, and the foot under it
    let sway = if f.act == Act::Dance {
        trig::sin(t * PI * crate::folk_art::BEAT)
    } else {
        0.0
    };
    let bob = sunk - sway.abs() * 4.5 - (up - 0.25) * 6.5 * a + sg * 1.1 + down - tug * 1.5;
    let sq = (1.0 + (up - 0.5) * 0.12 * a - sg * 0.022 + rock * 0.05) * tall;
    let stance = STANCE[usize::from(!side)];
    let steps = [0.0, PI].map(|late| step(ph + late, stance));
    let feet = [0, 1].map(|i| {
        let (o, k) = (&steps[i], if i == 0 { -1.0 } else { 1.0 });
        let rest = if side {
            -1.0 + k * 5.5 * (1.0 - a)
        } else {
            k * 8.5
        };
        // up on its toe or back on its heel, the shoe turns about what touches the ground
        let tip = if side {
            trig::sin(o.roll.abs()) * if o.roll > 0.0 { 11.0 } else { 5.0 }
        } else {
            0.0
        };
        (
            rest + o.ahead * f.stride.x * a,
            (o.ahead * f.stride.y - o.lift * 11.0 - tip - if side { 0.0 } else { 3.0 }) * a
                - (sway * k).max(0.0) * 7.0,
        )
    });
    let hip = -25.0 + bob * 0.8;
    let sho = -49.0 * sq + bob;
    let leg = |p: &mut Pen, i: usize| {
        let (fx, fy) = feet[i];
        let sign = if i == 1 { 1.0 } else { -1.0 };
        if sits {
            // from the knee down they swing, one and then the other
            let swing = trig::sin(t * 2.6 + if i == 1 { 0.0 } else { PI * 0.8 }) * 0.5;
            if side {
                let knee = vec2(14.0 + sign * 1.5, hip + 3.0);
                let foot = knee + vec2(2.0 + swing * 10.0, 18.0 - swing.abs() * 2.0);
                p.line(
                    &[
                        (-1.0, hip + 1.0),
                        (knee.x - 2.0, knee.y - 1.0),
                        (knee.x + 1.4, knee.y + 4.0),
                        (foot.x, foot.y - 4.0),
                    ],
                    11.4,
                    INK,
                );
                p.line(
                    &[
                        (-1.0, hip + 1.0),
                        (knee.x - 2.0, knee.y - 1.0),
                        (knee.x + 1.4, knee.y + 4.0),
                        (foot.x, foot.y - 4.0),
                    ],
                    7.4,
                    SUIT,
                );
                shoe(p, foot.x, foot.y + 3.0, true, true, -0.1 - swing * 0.5);
            } else {
                // the thighs come toward you, so all there is of them is the knees
                let foot = vec2(sign * 9.5, hip + 26.0 + swing * 4.0);
                p.path(
                    &[vec2(sign * 8.0, hip + 4.0), vec2(foot.x, foot.y - 6.0)],
                    11.8,
                    INK,
                );
                p.path(
                    &[vec2(sign * 8.0, hip + 4.0), vec2(foot.x, foot.y - 6.0)],
                    7.4,
                    SUIT,
                );
                p.sh1(SUIT, 2.1, ell(sign * 8.0, hip + 5.0, 7.0, 5.8));
                shoe(p, foot.x, foot.y, false, true, sign * swing * 0.1);
            }
            return;
        }
        let hx = if side { 1.5 * sign } else { 6.0 * sign };
        p.hose(
            (hx, hip),
            (fx, fy - 7.0),
            27.0,
            // knees bend ahead
            if side { -1.0 } else { sign * 0.8 },
            7.4,
            Some(SUIT),
        );
        let roll = if side { steps[i].roll * a } else { 0.0 };
        let tap = if i == 1 { tap } else { 0.0 };
        shoe(p, fx, fy, side, !back, roll - tap * 0.4);
    };
    let overhead = !f.basket.is_none();
    // a hand is ahead when the other side's foot is, and back when that one is: the foot is
    // farthest ahead at phase 0, and farthest back at the end of its stance
    let beat = ph - (stance - 0.5) * PI;
    let near = trig::cos(beat - 0.15);
    // seen from the front, the arm that is back goes behind the body
    let hidden = (!side && !back && a > 0.5 && f.act == Act::None && !overhead)
        .then_some(usize::from(near < 0.0));
    let arm = |p: &mut Pen, i: usize| {
        let out = if i == 1 { 1.0 } else { -1.0 };
        let swing = out * near;
        // the wrist follows a little after
        let drag = out * trig::cos(beat - 0.8);
        let sx = if side { 0.0 } else { 12.0 * out };
        let (mut hx, mut hy, mut an, mut hand) = if side {
            (
                swing * 21.0 * a + 6.0,
                sho + 23.0 - swing.abs() * 8.0 * a + sg * 1.6 + rock * 5.0,
                1.0 - drag * 1.0 * a,
                Hand::Open,
            )
        } else {
            (
                // the one in front comes in across the body
                out * (22.0 - swing * 6.0 * a + rock * 4.0),
                // farther off is higher on the screen: ahead as you see the back, behind as
                // you see the front
                sho + 23.0 + swing * if back { -9.0 } else { 9.0 } * a + sg * 1.6,
                PI / 2.0 - out * (0.35 + drag * 0.3 * a),
                Hand::Open,
            )
        };
        // elbows bend behind
        let mut bend = if side { 1.0 } else { -out };
        let mut length = 27.0;
        if overhead {
            (hx, hy, an, hand) = (
                if side { 4.0 + out * 9.0 } else { out * 19.0 },
                sho - 50.0 + sg,
                -PI / 2.0,
                Hand::Hold,
            );
            bend = out;
            length = 56.0;
        }
        let lamp = f.holds_lamp && i == 1 && f.act != Act::Drive;
        if lamp {
            // held out before them, and level however they walk
            (hx, hy, an, hand) = if side {
                (23.0, sho + 5.0 + up * 2.0 * a, -0.2, Hand::Hold)
            } else {
                (27.0, sho + 7.0 + up * 2.0 * a, PI / 2.0 - 0.9, Hand::Hold)
            };
            length = 28.0;
        }
        if tug > 0.0 && i == 1 && !lamp {
            let k = tug;
            (hx, hy) = (
                hx + (if side { 16.0 } else { 23.0 } - hx) * k,
                hy + (sho - 38.0 - hy) * k,
            );
            (an, hand) = (
                if k > 0.5 { -2.0 } else { an },
                if k > 0.5 { Hand::Hold } else { hand },
            );
            length = 27.0 + 18.0 * k;
        }
        match f.act {
            Act::Wave if i == 1 => {
                // from the elbow, with the glove flopping after
                let w = trig::sin(t * 11.0);
                (hx, hy, an) = (
                    if side { 20.0 } else { 25.0 } + w * 5.0,
                    sho - 25.0 - w.abs() * 2.0,
                    -PI / 2.0 + trig::sin(t * 11.0 - 0.9) * 0.6,
                );
                length = 31.0;
            }
            Act::Dance if !overhead => {
                let k = sway * out;
                (hx, hy, an) = (
                    out * (24.0 + k.abs() * 2.0),
                    sho + 4.0 - k * 25.0,
                    if k > 0.0 { -PI / 2.0 } else { PI / 2.0 } + out * k * 0.4,
                );
                length = 31.0;
                bend = out;
            }
            // the hands are on the seat beside them
            Act::Sit if !overhead => {
                (hx, hy, an) = if side {
                    (3.0 + out * 4.0, hip - 1.0, 1.3)
                } else if back {
                    (out * 16.0, hip - 9.0, PI / 2.0)
                } else {
                    (out * 21.0, hip - 1.0, PI / 2.0 - out * 0.25)
                };
            }
            Act::Drive => {
                let jolt = trig::sin(t * 21.0 + out) * 0.9;
                (hx, hy, an, hand) = (
                    if side { 21.0 } else { out * 9.0 },
                    sho + 11.0 + jolt,
                    0.2,
                    Hand::Fist,
                );
            }
            _ => {}
        }
        if let Some(h) = &held
            && let Some(g) = if i == 1 { Some(h.near) } else { h.far }
        {
            // from the front and the back the act is toward you or away: it goes down the middle
            let (gx, gy) = if side {
                (g.x, g.y)
            } else if f.act == Act::Hurt {
                (out * (13.0 + g.x * 0.5), g.y)
            } else if f.act == Act::Swing {
                // up over the head, and down before them
                let (x, up) = if back { (15.0, 14.0) } else { (3.0, 0.0) };
                (out * 4.0 + x, g.y - up)
            } else if h.far.is_some() {
                (out * 10.0, g.y + g.x * 0.22)
            } else {
                (6.0 + g.x * 0.3, g.y + g.x * 0.22)
            };
            let k = has;
            (hx, hy) = (hx + (gx - hx) * k, hy + (sho + gy - hy) * k);
            if k > 0.4 {
                let turn = match f.act {
                    _ if side => g.turn,
                    Act::Swing => {
                        let [front, away] = keys(
                            f.u,
                            &[
                                (0.0, [-1.2, -1.2]),
                                (0.2, [-1.8, -1.9]),
                                (0.36, [1.3, -1.3]),
                                (1.0, [1.5, -1.0]),
                            ],
                        );
                        if back { away } else { front }
                    }
                    Act::Hurt => -PI / 2.0 + out * 0.6,
                    _ => PI / 2.0,
                };
                (an, hand) = (turn, g.hand);
            }
            let reach = vec2(hx - sx, hy - sho).length();
            length = (length + (27.0 - length) * k).max(reach);
        }
        p.hose((sx, sho + 1.0), (hx, hy), length, bend, 6.8, Some(SUIT));
        if i == 1 && has > 0.25 {
            tool(p, f.act, hx, hy, an, side, f.big_can, f.u, t);
        }
        if lamp {
            p.at(hx + 6.0, hy + 5.0, 0.0, 1.0, 1.0, crate::lamps_art::in_hand);
        }
        p.glove(hx, hy, an, 1.0, out < 0.0 || side, hand, RED);
    };
    if side {
        arm(p, 0);
    } else if back {
        arm(p, 0);
        arm(p, 1);
    } else if let Some(i) = hidden {
        arm(p, i);
    }
    if sits && back {
        // the seat's back hides them
    } else if !driving {
        // seen from the front or the back, the foot farther off goes behind
        let first = usize::from(!side && feet[0].1 > feet[1].1);
        leg(p, first);
        leg(p, 1 - first);
    }
    let lean = if side {
        0.09 * a + tilt - rock * 0.16
    } else {
        // over the foot that stands
        -s * 0.07 * a + rock * 0.06
    };
    let thin = 1.0 / sq.sqrt();
    p.at(0.0, bob, lean, thin, sq, |p| {
        if side {
            p.sh1(TEAL, 2.2, rr(-19.0, -50.0, 11.0, 21.0, 5.0));
        }
        let body = p.sh1(
            f.overalls.0,
            2.4,
            blob(
                &[
                    (-13.0, -52.0),
                    (0.0, -54.0),
                    (13.0, -52.0),
                    (15.0, -34.0),
                    (12.0, -23.0),
                    (0.0, -21.0),
                    (-12.0, -23.0),
                    (-15.0, -34.0),
                ],
                0.17,
            ),
        );
        p.shade(
            SUIT,
            &body,
            &rr(-20.0, -60.0, 40.0, if back { 13.0 } else { 17.0 }, 0.0),
        );
        if side {
            p.fill(f.overalls.0, &rr(-4.0, -52.0, 5.4, 12.0, 0.0));
        } else if !back {
            p.fill(f.overalls.0, &rr(-8.0, -47.0, 16.0, 12.0, 2.0));
            p.fill(f.overalls.0, &rr(-10.0, -52.4, 4.6, 12.0, 0.0));
            p.fill(f.overalls.0, &rr(5.4, -52.4, 4.6, 12.0, 0.0));
        }
        p.shade(f.overalls.1, &body, &ell_r(17.0, -27.0, 8.0, 16.0, 0.15));
        if side {
            p.fill(GOLD, &ell(-1.3, -43.0, 1.9, 1.9));
        } else if back {
            for x in [-11.0, 1.0] {
                p.sh1(TEAL, 2.2, rr(x, -52.0, 10.0, 23.0, 5.0));
                p.fill(CREAM, &rr(x + 2.4, -48.0, 2.4, 10.0, 1.2));
            }
        } else {
            p.fill(GOLD, &ell(-7.6, -44.5, 1.9, 1.9));
            p.fill(GOLD, &ell(7.6, -44.5, 1.9, 1.9));
            p.sh1(STEEL, 1.5, rr(-6.0, -42.0, 12.0, 8.6, 2.0));
            p.fill(RED, &ell(-3.0, -37.7, 1.5, 1.5));
            p.fill(GOLD, &ell(0.4, -37.7, 1.5, 1.5));
            p.fill(LEAF, &ell(3.6, -37.7, 1.3, 1.3));
        }
    });
    // the head follows the body, late
    let nod = trig::sin(ph * 2.0 - 0.33) * a;
    let hx = if side {
        2.0 + tilt * 46.0 + a * 1.5 - rock * 6.0
    } else {
        -s * 2.0 * a
    };
    let turn = if side {
        0.04 * a + nod * 0.035 + tilt * 0.45 - rock * 0.2
    } else {
        -s * 0.06 * a + rock * 0.08
    };
    p.at(
        hx,
        bob * 1.15 - (sq - 1.0) * 50.0 + nod * 0.8,
        turn,
        1.0 + (1.0 - sq) * 0.25,
        1.0 - (1.0 - sq) * 0.25,
        |p| {
            const Y: f32 = -70.0;
            p.sh1(GOLD, 2.1, ell(0.0, -52.0, 13.0, 4.0)); // the neck ring
            let glass = p.sh1(GLASS, 2.4, ell(0.0, Y, 22.5, 21.0));
            if back {
                p.fill(HAIR, &ell(0.0, Y + 3.0, 13.5, 14.0));
                p.fill(HAIR_S, &ell(6.5, Y + 6.0, 6.5, 10.5));
            } else {
                let hair = if side {
                    ell(-5.0, Y + 1.0, 12.0, 14.0)
                } else {
                    ell(0.0, Y - 1.0, 16.4, 14.0)
                };
                p.shade(HAIR, &glass, &hair);
                let face = if side {
                    blob(
                        &[
                            (-5.0, Y - 9.0),
                            (8.0, Y - 11.0),
                            (17.0, Y - 3.0),
                            (17.0, Y + 8.0),
                            (8.0, Y + 15.0),
                            (-4.0, Y + 13.0),
                            (-8.0, Y + 3.0),
                        ],
                        0.17,
                    )
                } else {
                    blob(
                        &[
                            (-14.0, Y - 4.0),
                            (0.0, Y - 10.0),
                            (14.0, Y - 4.0),
                            (14.0, Y + 8.0),
                            (7.0, Y + 15.0),
                            (-7.0, Y + 15.0),
                            (-14.0, Y + 8.0),
                        ],
                        0.17,
                    )
                };
                p.fill(SKIN, &face);
                // a sit in the sun, and the eyes fall shut for a while
                let doze = if sits {
                    (f.u - 4.0).max(0.0) % 9.0
                } else {
                    0.0
                };
                let doze = ease(doze * 1.4) * ease((4.6 - doze) * 1.4);
                let open = blink(t, 1) * (1.0 - doze);
                let busy = has > 0.4;
                // the eyes stay on the work, up as it comes up
                let ly = match f.act {
                    _ if !busy => 0.0,
                    Act::Tip => -0.6,
                    Act::Pick if f.u > 0.5 => -0.7,
                    _ => 0.7,
                };
                let lx = looks;
                let dazed = f.act == Act::Down && f.u < 0.9 || f.act == Act::Hurt && busy;
                let wide = busy
                    && (0.45..0.95).contains(&f.u)
                    && matches!(f.act, Act::Pick | Act::Tip | Act::Fill);
                if dazed {
                    // eyes shut tight, and all teeth
                    let (a, b) = if side { (3.0, 11.6) } else { (-5.6, 5.6) };
                    for (x, k) in [(a, 1.0), (b, if side { 0.8 } else { 1.0 })] {
                        for d in [-1.0, 1.0] {
                            p.line(
                                &[(x - 3.8 * k, Y - 4.0 * d), (x + 3.8 * k, Y + 4.0 * d)],
                                2.8,
                                INK,
                            );
                        }
                    }
                    let x = if side { 8.0 } else { 0.0 };
                    p.oh(x, Y + 9.6, 5.6, 2.2);
                    p.sh1(TONGUE, 1.5, ell(x * 1.95, Y + 6.2, 3.4, 2.7));
                } else if side {
                    p.eye(3.4, Y + 0.4, 4.2, 6.8, (0.5 + lx * 0.5, ly), open);
                    p.eye(11.6, Y + 0.4, 3.5, 6.4, (0.5 + lx * 0.5, ly), open);
                    if wide {
                        p.oh(8.0, Y + 9.0, 5.4, 2.0)
                    } else {
                        p.grin(8.0, Y + 9.4, 4.6, 1.5)
                    }
                    p.sh1(TONGUE, 1.5, ell(15.6, Y + 6.2, 3.4, 2.7));
                } else {
                    p.eye(-5.4, Y + 0.6, 5.0, 7.0, (lx, ly), open);
                    p.eye(5.4, Y + 0.6, 5.0, 7.0, (lx, ly), open);
                    if wide {
                        p.oh(0.0, Y + 9.0, 6.6, 2.1)
                    } else {
                        p.grin(0.0, Y + 9.4, 6.6, 1.5)
                    }
                    p.sh1(TONGUE, 1.5, ell(0.0, Y + 6.2, 3.4, 2.7));
                }
            }
            p.line(
                &[(-18.0, Y + 6.0), (-19.0, Y - 1.0), (-17.0, Y - 8.0)],
                2.8,
                GLOVE,
            );
            // the hat floats up as the head drops, and lands after it
            let float = trig::sin(ph * 2.0 + 1.45).max(0.0) * 3.4 * a
                + (1.0 - tall).max(0.0) * has * 26.0
                + tug * 7.0;
            let hop = Y - 17.0 + sg * 0.3 - float - rock.abs() * 3.0;
            let tip = if side {
                -0.07 - nod * 0.05 + rock * 0.3
            } else {
                -0.05 - s * 0.05 * a
            } + tug * 0.18;
            p.at(if side { -1.0 } else { 0.0 }, hop, tip, 1.0, 1.0, |p| {
                let brim = p.sh1(
                    STRAW,
                    2.3,
                    blob(
                        &[
                            (-28.0, 1.5),
                            (-15.0, -3.0),
                            (15.0, -3.0),
                            (28.0, 1.5),
                            (15.0, 5.0),
                            (-15.0, 5.0),
                        ],
                        0.17,
                    ),
                );
                p.shade(STRAW_S, &brim, &ell(4.0, 6.6, 28.0, 3.6));
                let crown = p.sh1(
                    STRAW,
                    2.3,
                    blob(
                        &[
                            (-14.0, 0.0),
                            (-13.0, -13.0),
                            (-6.0, -18.5),
                            (0.0, -16.5),
                            (6.0, -18.5),
                            (13.0, -13.0),
                            (14.0, 0.0),
                            (0.0, 3.0),
                        ],
                        0.15,
                    ),
                );
                p.shade(STRAW_S, &crown, &ell_r(13.0, -9.0, 5.5, 13.0, 0.1));
                let band = clipped(&crown, &rr(-17.0, -6.0, 34.0, 12.0, 0.0));
                p.fill(if f.ribbon { BLUE } else { RED }, &band);
                if f.ribbon {
                    let x = if side { -9.0 } else { 9.0 };
                    p.at(x, 1.0, 0.2, 0.62, 0.62, |p| {
                        crate::town_art::ribbon(p, BLUE)
                    });
                }
                if f.lamp && !back {
                    let x = if side { 13.0 } else { 0.0 };
                    p.sh1(STEEL, 1.8, ell(x, -5.0, if side { 4.4 } else { 6.6 }, 6.6));
                    p.fill(
                        Color::hex(0xfff6d6),
                        &ell(
                            x + if side { 1.2 } else { 0.0 },
                            -5.0,
                            if side { 2.8 } else { 4.4 },
                            4.6,
                        ),
                    );
                }
            });
        },
    );
    if side {
        arm(p, 1);
    } else if !back {
        for i in 0..2 {
            if hidden != Some(i) {
                arm(p, i);
            }
        }
    }
    if overhead || f.act == Act::Tip && has > 0.0 {
        basket(
            p,
            f,
            bob - (sq - 1.0) * 60.0,
            hx + turn * 70.0,
            nod,
            rock,
            has,
        );
    }
}

/// What the hand holds in a chore.
#[allow(clippy::too_many_arguments)]
fn tool(p: &mut Pen, act: Act, x: f32, y: f32, turn: f32, side: bool, big: bool, u: f32, t: f32) {
    if act == Act::Swing {
        wrench(p, x, y, turn, side, u);
        return;
    }
    let turn = if side { turn } else { 0.25 };
    match act {
        Act::Water | Act::Fill => {
            let (size, tin, dark, rose) = if big {
                (1.3, GOLD, GOLD_S, RED)
            } else {
                (1.0, TEAL, TEAL_S, GOLD)
            };
            p.at(x + 2.0, y - 2.0, turn, size, size, |p| {
                p.line(&[(8.0, 13.0), (17.0, 8.0), (22.0, -1.0)], 6.4, INK);
                p.line(&[(8.0, 13.0), (17.0, 8.0), (22.0, -1.0)], 2.8, tin);
                p.sh1(rose, 1.6, ell_r(23.0, -2.4, 2.4, 5.0, 0.5));
                let tank = p.sh1(tin, 2.0, rr(-10.0, 3.0, 20.0, 17.0, 5.0));
                p.shade(dark, &tank, &rr(4.0, 0.0, 8.0, 24.0, 0.0));
                p.line(&[(-8.0, 5.0), (0.0, -2.0), (8.0, 5.0)], 3.4, INK);
            });
            if act == Act::Water && (0.2..0.95).contains(&u) {
                // an arc of drops out of the rose
                let (s, c) = trig::sin_cos(turn);
                let (out, up) = (25.0 * size, 2.0 * size);
                let (rx, ry) = (x + 2.0 + out * c + up * s, y - 2.0 + out * s - up * c);
                for i in 0..5 {
                    let q = (t * 3.4 + i as f32 / 5.0).fract();
                    let d = (i % 3) as f32 - 1.0;
                    p.sh1(
                        WATER,
                        1.2,
                        ell_r(rx + q * (9.0 + d * 5.0), ry + q * q * 30.0, 2.1, 3.2, -0.4),
                    );
                }
            }
        }
        Act::Plant if u < 0.75 => {
            // the seeds leave the hand
            let q = ((u - 0.2) / 0.5).clamp(0.0, 1.0);
            if u > 0.2 {
                for i in 0..3 {
                    let d = i as f32 - 1.0;
                    p.sh1(
                        SEED,
                        1.1,
                        ell(
                            x + 8.0 + q * 6.0 + d * (2.0 + q * 4.0),
                            y + 4.0 + q * q * 16.0 - d.abs(),
                            2.4,
                            2.0,
                        ),
                    );
                }
            }
        }
        Act::Oil => {
            p.at(x + 4.0, y - 3.0, 0.15, 1.0, 1.0, |p| {
                p.line(&[(6.0, 0.0), (22.0, -7.0)], 4.6, INK);
                p.line(&[(6.0, 0.0), (22.0, -7.0)], 1.8, GOLD_L);
                p.sh1(
                    GOLD,
                    1.8,
                    blob(
                        &[
                            (-7.0, 9.0),
                            (-5.0, -2.0),
                            (0.0, -6.0),
                            (5.0, -2.0),
                            (7.0, 9.0),
                            (0.0, 11.0),
                        ],
                        0.14,
                    ),
                );
            });
            let q = (u * 3.0).fract();
            p.sh1(
                INK,
                0.6,
                ell(x + 27.0 + q * 7.0, y - 10.0 + q * q * 20.0, 2.0, 2.6),
            );
        }
        _ => {}
    }
}

/// The wrench, long as an arm, and the air it cuts.
fn wrench(p: &mut Pen, x: f32, y: f32, turn: f32, side: bool, u: f32) {
    if side && (0.26..0.5).contains(&u) {
        // from over the shoulder down to the ground, thin where it began
        let k = ease((u - 0.26) / 0.1);
        let gone = ease((u - 0.38) / 0.12);
        let (from, to) = (-2.3 + gone * 2.4, -2.3 + k * 2.9);
        if to > from + 0.1 {
            let arc = |r: f32, a: f32| vec2(4.0, -44.0) + Vec2::from_angle(a) * r;
            let mut out: Vec<Vec2> = (0..=10)
                .map(|i| arc(64.0, from + (to - from) * i as f32 / 10.0))
                .collect();
            out.extend((0..=10).rev().map(|i| {
                let q = i as f32 / 10.0;
                arc(64.0 - 22.0 * q, from + (to - from) * q)
            }));
            p.sh1(CREAM, 1.8, out);
        }
    }
    p.at(x, y, turn, 1.0, 1.0, |p| {
        p.sh(
            STEEL,
            2.2,
            &[
                rr(-9.0, -4.0, 42.0, 8.0, 3.6),
                blob(
                    &[
                        (28.0, -5.0),
                        (36.0, -12.0),
                        (49.0, -11.0),
                        (47.0, -4.0),
                        (39.0, -2.6),
                        (39.0, 2.6),
                        (47.0, 4.0),
                        (49.0, 11.0),
                        (36.0, 12.0),
                        (28.0, 5.0),
                    ],
                    0.1,
                ),
            ],
        );
        p.sh1(RED, 1.8, rr(-10.0, -4.6, 21.0, 9.2, 4.0));
        p.line(&[(15.0, -1.4), (31.0, -1.4)], 1.8, GLOVE);
    });
}

/// The basket overhead: it lags the walk, and its crops hop in it.
fn basket(p: &mut Pen, f: &Farmer, bob: f32, x: f32, nod: f32, rock: f32, has: f32) {
    let n = f.basket.sum();
    let a = f.moving;
    let (mut px, mut py, mut turn) = (
        x + rock * 7.0,
        -108.0 + bob - nod * 1.8,
        trig::sin(f.phase - 1.0) * 0.07 * a + rock * 0.2,
    );
    if f.act == Act::Tip {
        let side = f.view == View::Side;
        let k = keys(
            f.u,
            &[
                (0.0, [0.0, 0.0, 0.0]),
                (0.3, [20.0, -4.0, 2.0]),
                (0.75, [20.0, -3.0, 2.1]),
                (1.05, [2.0, 6.0, 0.0]),
            ],
        );
        (px, py) = (px + k[0], py + k[1] + ease((f.u - 0.95) * 3.0) * 60.0);
        turn += if side { k[2] } else { k[2] * 0.5 };
        if has < 0.15 {
            return;
        }
    }
    p.at(px, py, turn, 1.0, 1.0, |p| {
        for i in 0..n.min(5) {
            // as many of each as its share of the basket
            let mut upto = 0;
            let shown = f.basket.iter().find(|&(_, had)| {
                upto += had;
                i < (upto * 5).div_ceil(n).min(upto)
            });
            let Some((crop, _)) = shown else { continue };
            // each hops on its own beat
            let hop = trig::sin(f.phase * 2.0 - 1.2 - i as f32 * 0.7).max(0.0) * 3.0 * a
                + (rock * 6.0).max(0.0);
            p.at(
                -14.0 + i as f32 * 7.0,
                -3.0 - if i % 2 == 1 { 4.0 } else { 0.0 } - hop,
                (i as f32 - 2.0) * 0.22,
                0.68,
                0.68,
                |p| picked(p, crop),
            );
        }
        p.sh1(
            if f.big_basket { GOLD } else { WOOD },
            2.2,
            poly(&[(-23.0, -9.0), (23.0, -9.0), (18.0, 9.0), (-18.0, 9.0)]),
        );
        for i in 0..5 {
            let x = -16.0 + i as f32 * 8.0;
            p.line(&[(x, -7.0), (x * 0.82, 7.0)], 1.4, WOOD_S);
        }
        p.line(&[(-23.0, -9.0), (23.0, -9.0)], 5.4, INK);
        p.line(&[(-23.0, -9.0), (23.0, -9.0)], 2.2, GOLD_L);
    });
}
