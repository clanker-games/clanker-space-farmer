//! The townsfolk: a mushroom who bakes, a mole who mends, a snail with the mail, an old robot
//! and a child. Four of them walk on two hoses and one glides. They face you, or right when
//! they walk: mirror them for left.

use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Crumb,
    Burr,
    Dash,
    Gasket,
    Blip,
}

impl Who {
    pub const ALL: [Who; 5] = [Who::Crumb, Who::Burr, Who::Dash, Who::Gasket, Who::Blip];
    pub fn name(self) -> &'static str {
        match self {
            Who::Crumb => "Auntie Crumb",
            Who::Burr => "Burr",
            Who::Dash => "Dash",
            Who::Gasket => "Gasket",
            Who::Blip => "Blip",
        }
    }
    /// Its color where one of them is only a dot, or a line on the notes.
    pub fn color(self) -> Color {
        match self {
            Who::Crumb => CRUST,
            Who::Burr => FUR_L,
            Who::Dash => SNAIL,
            Who::Gasket => TIN,
            Who::Blip => CORAL,
        }
    }
    /// How high its head reaches, for what hangs over it.
    pub fn tall(self) -> f32 {
        match self {
            Who::Crumb => 122.0,
            Who::Burr => 106.0,
            Who::Dash => 98.0,
            Who::Gasket => 112.0,
            Who::Blip => 78.0,
        }
    }
}

const CRUST: Color = Color::hex(0xd18c4a);
const CRUST_S: Color = Color::hex(0xab6830);
const CRUST_L: Color = Color::hex(0xf4d9a2);
const STALK: Color = Color::hex(0xf7e6cb);
const STALK_S: Color = Color::hex(0xe0c39a);
const CHEEK: Color = Color::hex(0xf0a58c);
const FUR: Color = Color::hex(0x6d5560);
const FUR_S: Color = Color::hex(0x523f49);
const FUR_L: Color = Color::hex(0x9a7c86);
const MUZZLE: Color = Color::hex(0xd9b9ae);
const NOSE: Color = Color::hex(0xf08fa0);
const HIDE: Color = Color::hex(0xc98545);
const HIDE_S: Color = Color::hex(0x9f632d);
const SNAIL: Color = Color::hex(0xc3cf72);
const SNAIL_S: Color = Color::hex(0x9aa850);
const SHELL: Color = Color::hex(0x4f9fd0);
const SHELL_S: Color = Color::hex(0x3a7ba6);
const SHELL_L: Color = Color::hex(0x8fc8e8);
const TIN: Color = Color::hex(0x93a9ae);
const TIN_S: Color = Color::hex(0x6f868c);
const TIN_L: Color = Color::hex(0xb9cace);
const RUSTY: Color = Color::hex(0xc77b4c);
const CORAL: Color = Color::hex(0xf2917c);
const CORAL_S: Color = Color::hex(0xd16c5b);
const CORAL_L: Color = Color::hex(0xfbb9a6);

/// What one of them is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    /// Its own small business: a rolling pin, a hammer, a letter.
    Own,
    Wave,
    /// It leaps for joy.
    Glad,
}

/// What one of them does for as long as it stands somewhere.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Its own small business, as in `Mood::Own`.
    #[default]
    Own,
    /// A hand to the chin.
    Look,
    Sit,
    Nap,
    Dance,
    /// The band: a squeezebox, and a barrel for a drum.
    Play,
    Eat,
    /// Up at the stars.
    Gaze,
    /// With a hammer.
    Work,
    /// From foot to foot in the wet.
    Splash,
    /// A story, with both hands.
    Tell,
    /// Bent over something that wants doing.
    Help,
}

impl Act {
    pub const ALL: [Act; 12] = [
        Act::Own,
        Act::Look,
        Act::Sit,
        Act::Nap,
        Act::Dance,
        Act::Play,
        Act::Eat,
        Act::Gaze,
        Act::Work,
        Act::Splash,
        Act::Tell,
        Act::Help,
    ];

    /// Whether it looks up from this to wave.
    pub fn greets(self) -> bool {
        !matches!(
            self,
            Act::Nap | Act::Play | Act::Dance | Act::Work | Act::Splash
        )
    }
}

pub struct Folk {
    pub who: Who,
    pub act: Act,
    /// How high it sits when it does: a bench, or 0 for the ground.
    pub seat: f32,
    /// Seen from the side as it walks right, and otherwise from the front.
    pub side: bool,
    /// The walk, as the farmer's: radians, how much of one it is, and pixels in a radian, ahead
    /// and down.
    pub phase: f32,
    pub moving: f32,
    pub stride: Vec2,
    pub mood: Mood,
    /// Seconds into the mood.
    pub spent: f32,
    pub talks: bool,
    /// A paper hat, on top of whatever is there.
    pub party: bool,
    pub look: (f32, f32),
}

impl Folk {
    pub const fn still(who: Who) -> Folk {
        Folk {
            who,
            act: Act::Own,
            seat: 0.0,
            side: false,
            phase: 0.0,
            moving: 0.0,
            stride: vec2(6.0, 0.0),
            mood: Mood::Own,
            spent: 9.0,
            talks: false,
            party: false,
            look: (0.0, 0.0),
        }
    }
}

/// What it does now: a walk, a word and a leap of joy go before anything it stands and does.
fn doing(o: &Folk) -> Act {
    if o.side || o.moving > 0.3 || o.mood != Mood::Own || o.talks && o.act != Act::Sit {
        Act::Own
    } else {
        o.act
    }
}

/// Where the hands are for what it does, and what is in them.
fn busy_hands(o: &Folk, b: &Build, sho: f32, t: f32) -> [Option<Rest>; 2] {
    let (wide, long) = (b.sho.0, b.arm.0);
    let rest = |x: f32, y: f32, turn: f32, hand: Hand| Some(Rest { x, y, turn, hand });
    match doing(o) {
        Act::Own | Act::Tell => [None, None],
        Act::Look => {
            let tap = trig::sin(t * 2.6).max(0.0) * 1.6;
            [
                rest(4.0, sho + long * 0.62, 0.1, Hand::Fist),
                rest(9.0, sho - 5.0 - tap, -2.2, Hand::Fist),
            ]
        }
        Act::Sit => {
            // both hands in the lap
            let y = sho + long * 0.86;
            [
                rest(-6.0, y, 0.5, Hand::Open),
                rest(6.0, y, PI - 0.5, Hand::Open),
            ]
        }
        Act::Nap => {
            let y = sho + long * 0.8 + trig::sin(t * 1.4);
            [
                rest(-5.0, y, 0.2, Hand::Fist),
                rest(5.0, y, PI - 0.2, Hand::Fist),
            ]
        }
        Act::Gaze => {
            let y = sho + long * 0.86;
            [
                rest(-(wide + 5.0), y, PI / 2.0 + 0.4, Hand::Open),
                rest(wide + 5.0, y, PI / 2.0 - 0.4, Hand::Open),
            ]
        }
        Act::Dance | Act::Splash => [-1.0, 1.0].map(|out: f32| {
            // one up as the other goes down, on the beat of the band
            let k = trig::sin(t * TAU * BEAT * 0.5) * out;
            rest(
                out * (wide + long * 0.6),
                sho - long * 0.5 * k,
                if k > 0.0 { -PI / 2.0 } else { PI / 2.0 }
                    + out * 0.5 * if k > 0.0 { 1.0 } else { -1.0 },
                Hand::Open,
            )
        }),
        Act::Play if o.who == Who::Gasket => {
            let k = squeeze(t);
            let y = sho + long * 0.5;
            [
                rest(-13.0 - k * 9.0, y, 0.0, Hand::Fist),
                rest(13.0 + k * 9.0, y, PI, Hand::Fist),
            ]
        }
        Act::Play => [0.0, 1.0].map(|i| {
            // first one stick, then the other
            let u = (t * BEAT + i * 0.5).fract();
            let up = keys(
                u,
                &[(0.0, [0.0]), (0.35, [1.0]), (0.85, [1.0]), (1.0, [0.0])],
            )[0];
            let out = i * 2.0 - 1.0;
            rest(
                out * 13.0,
                -30.0 - up * 13.0,
                PI / 2.0 + out * (0.5 - up * 0.6),
                Hand::Fist,
            )
        }),
        Act::Eat => {
            let u = (t * 0.42 + o.who as u32 as f32 * 0.21).fract();
            let up = keys(
                u,
                &[
                    (0.0, [0.0]),
                    (0.14, [1.0]),
                    (0.34, [1.0]),
                    (0.5, [0.0]),
                    (1.0, [0.0]),
                ],
            )[0];
            [
                rest(-(wide * 0.5), sho + long * 0.72, 0.3, Hand::Open),
                rest(
                    15.0 - up * 5.0,
                    sho + long * 0.5 - up * (long * 0.5 + 4.0),
                    PI + 0.5 * up,
                    Hand::Hold,
                ),
            ]
        }
        Act::Work => {
            let up = swing(t);
            [
                rest(12.0, -20.0, 0.4, Hand::Fist),
                rest(
                    wide + 5.0 + up * 3.0,
                    -20.0 - up * (long + 12.0),
                    0.5 - up * 1.7,
                    Hand::Fist,
                ),
            ]
        }
        Act::Help => {
            let k = trig::sin(t * 7.0) * 3.0;
            [
                rest(4.0, -14.0 + k, 1.2, Hand::Open),
                rest(17.0, -14.0 - k, 1.2, Hand::Open),
            ]
        }
    }
}

/// Beats of the band in a second.
pub const BEAT: f32 = 2.3;

fn squeeze(t: f32) -> f32 {
    trig::sin(t * TAU * BEAT * 0.25) * 0.5 + 0.5
}

/// The hammer, 0 down on the work to 1 lifted.
fn swing(t: f32) -> f32 {
    let u = (t * 1.15).fract();
    keys(
        u,
        &[
            (0.0, [0.0]),
            (0.5, [1.0]),
            (0.8, [1.0]),
            (0.92, [0.0]),
            (1.0, [0.0]),
        ],
    )[0]
}

/// What is in a hand that is busy, before the hand is drawn over it. The second hand is drawn
/// last, so what both hold is drawn with the first.
fn held(p: &mut Pen, o: &Folk, i: usize, x: f32, y: f32) {
    let t = p.t;
    match doing(o) {
        Act::Eat if i == 1 => {
            // a bun with a bite out of it
            let bun = p.sh1(CRUST, 1.8, ell(x - 9.0, y - 2.0, 7.4, 5.8));
            p.shade(CRUST_S, &bun, &ell(x - 9.0, y + 3.0, 8.0, 3.4));
            p.fill(CRUST_L, &ell_r(x - 11.0, y - 4.6, 2.6, 1.1, -0.4));
        }
        Act::Play if o.who == Who::Gasket && i == 0 => {
            let w = 13.0 + squeeze(t) * 9.0;
            p.sh1(RED, 1.8, rr(-w, y - 9.0, w * 2.0, 18.0, 2.0));
            for k in 1..6 {
                let x = -w + w * 2.0 * k as f32 / 6.0;
                p.path(&[vec2(x, y - 8.0), vec2(x, y + 8.0)], 1.8, RED_S);
            }
            for s in [-1.0, 1.0] {
                p.sh1(GOLD, 1.8, rr(s * w - 4.0, y - 11.0, 8.0, 22.0, 2.4));
            }
        }
        Act::Play if o.who != Who::Gasket => {
            if i == 0 {
                // a barrel on its end, before the drummer
                let tub = p.sh1(
                    WOOD,
                    2.2,
                    blob(
                        &[
                            (-17.0, -25.0),
                            (17.0, -25.0),
                            (19.0, -10.0),
                            (15.0, 3.0),
                            (-15.0, 3.0),
                            (-19.0, -10.0),
                        ],
                        0.12,
                    ),
                );
                p.shade(WOOD_S, &tub, &rr(6.0, -30.0, 20.0, 40.0, 0.0));
                p.shade(STEEL_S, &tub, &rr(-24.0, -19.0, 48.0, 3.6, 0.0));
                p.shade(STEEL_S, &tub, &rr(-24.0, -4.0, 48.0, 3.6, 0.0));
                p.sh1(CREAM, 2.0, ell(0.0, -25.0, 17.0, 5.0));
            }
            let tip = vec2(x * 0.3, (y + 13.0).min(-26.0));
            p.path(&[vec2(x, y), tip], 5.0, INK);
            p.path(&[vec2(x, y), tip], 2.0, WOOD);
        }
        Act::Work if i == 1 => {
            let up = swing(t);
            p.at(x, y, 0.4 - up * 1.5, 1.0, 1.0, |p| {
                p.path(&[vec2(0.0, 0.0), vec2(17.0, -4.0)], 6.0, INK);
                p.path(&[vec2(0.0, 0.0), vec2(17.0, -4.0)], 2.8, WOOD);
                let head = p.sh1(STEEL, 1.8, rr(13.0, -13.0, 9.0, 18.0, 2.0));
                p.shade(STEEL_S, &head, &rr(13.0, -1.0, 12.0, 8.0, 0.0));
            });
        }
        _ => {}
    }
}

/// How long a leap of joy lasts.
pub const LEAP: f32 = 0.9;
/// The share of the walk a foot stands: over half, so they never leave the ground.
const STANCE: f32 = 0.56;

/// What the limbs of a figure are like.
struct Build {
    hip: f32,
    /// Half the shoulders' width, and their height.
    sho: (f32, f32),
    /// How far apart the feet stand.
    feet: f32,
    leg: (f32, f32),
    arm: (f32, f32),
    /// Without a color, a robot's black hose.
    limb: Option<Color>,
    shoe: (Color, Color, f32),
    cuff: Color,
    hand: f32,
}

/// Where a hand rests when it has something to do: from the middle at the ground, how it
/// points and what it does.
#[derive(Clone, Copy)]
struct Rest {
    x: f32,
    y: f32,
    turn: f32,
    hand: Hand,
}

/// How the body holds itself, for whoever draws it.
struct Held {
    lean: f32,
    /// What hangs loose follows this, late.
    drag: f32,
    /// It is off the ground.
    air: f32,
}

fn leap(o: &Folk) -> (f32, f32) {
    if o.mood != Mood::Glad {
        return (0.0, 1.0);
    }
    let [y, tall] = keys(
        o.spent / LEAP,
        &[
            (0.0, [0.0, 1.0]),
            (0.14, [0.0, 0.82]),
            (0.38, [-26.0, 1.12]),
            (0.56, [0.0, 0.86]),
            (0.74, [-9.0, 1.05]),
            (0.88, [0.0, 0.95]),
            (1.0, [0.0, 1.0]),
        ],
    );
    (y, tall)
}

fn shoe(p: &mut Pen, x: f32, y: f32, side: bool, rot: f32, (top, sole, s): (Color, Color, f32)) {
    p.at(x, y, rot, s, s, |p| {
        if side {
            p.sh(
                top,
                2.0,
                &[
                    ell(6.0, -4.4, 8.0, 5.2),
                    ell(-2.0, -5.0, 6.0, 5.4),
                    rr(-7.4, -4.6, 21.0, 4.6, 2.0),
                ],
            );
            p.fill(sole, &rr(-7.4, -2.4, 21.0, 2.4, 1.2));
            p.fill(CREAM, &ell_r(8.0, -7.0, 2.6, 1.3, 0.2));
        } else {
            let out = p.sh1(top, 2.0, ell(0.0, -4.6, 7.8, 5.6));
            p.shade(sole, &out, &rr(-10.0, -2.4, 24.0, 6.0, 0.0));
            p.fill(CREAM, &ell(-1.8, -7.0, 2.4, 1.3));
        }
    });
}

/// A body on two hoses with two more for arms. `rests` is where the hands are while it stands
/// and has nothing to say; `holds` draws what a hand holds, before the hand.
fn walker(
    p: &mut Pen,
    o: &Folk,
    b: &Build,
    rests: [Option<Rest>; 2],
    body: impl Fn(&mut Pen, &Held),
    holds: impl Fn(&mut Pen, usize, f32, f32, f32),
) {
    let t = p.t;
    let act = doing(o);
    let side = o.side;
    // a dance is a walk that goes nowhere, on the beat
    let (ph, a) = match act {
        Act::Dance | Act::Splash => (t * TAU * BEAT * 0.5, 0.85),
        _ => (o.phase, o.moving),
    };
    let (mut jump, tall) = leap(o);
    if act == Act::Splash {
        jump -= trig::sin(t * TAU * BEAT).max(0.0) * 7.0;
    }
    let up = trig::sin(ph - 0.6).abs();
    let slow = if act == Act::Nap { 0.35 } else { 1.0 };
    let sg = bounce(t * slow + o.who as u32 as f32 * 0.23) * (1.0 - a);
    // sat down, the hip is on the seat
    let sits = act == Act::Sit || act == Act::Nap && o.seat > 0.0;
    let down = if sits { -b.hip - o.seat.max(5.0) } else { 0.0 };
    let bob = -(up - 0.25) * 3.4 * a + sg * 1.0 + jump + down;
    let sq = (1.0 + (up - 0.5) * 0.07 * a - sg * 0.018) * tall;
    let s = trig::sin(ph);
    let steps = [0.0, PI].map(|late| step(ph + late, STANCE));
    let k = b.shoe.2;
    p.shadow(0.0, 0.0, (b.feet + 14.0) * (1.0 + jump * 0.012), 6.0);
    let feet = [0, 1].map(|i| {
        let (o_, k_) = (&steps[i], if i == 0 { -1.0 } else { 1.0 });
        let rest = if side {
            -1.0 + k_ * 4.5 * (1.0 - a)
        } else {
            k_ * b.feet
        };
        let tip = if side {
            trig::sin(o_.roll.abs()) * if o_.roll > 0.0 { 11.0 } else { 5.0 } * k
        } else {
            0.0
        };
        if sits {
            // on a bench they swing, on the ground they stick out
            let kick = if o.seat > 0.0 {
                trig::sin(t * 2.4 + k_) * 2.0 - 1.0
            } else {
                4.0
            };
            return (rest * if o.seat > 0.0 { 1.0 } else { 1.5 }, kick);
        }
        (
            rest + if side { o_.ahead * o.stride.x * a } else { 0.0 },
            (o_.ahead * o.stride.y - o_.lift * 7.0 - tip) * a + jump * 0.9,
        )
    });
    let hip = b.hip + bob * 0.8;
    let leg = |p: &mut Pen, i: usize| {
        let (fx, fy) = feet[i];
        let sign = if i == 1 { 1.0 } else { -1.0 };
        let hx = if side {
            1.5 * sign
        } else {
            b.feet * 0.75 * sign
        };
        p.hose(
            (hx, hip),
            (fx, fy - 7.0 * k),
            b.leg.0,
            if side { -1.0 } else { sign * 0.8 },
            b.leg.1,
            b.limb,
        );
        let roll = if side { steps[i].roll * a } else { 0.0 };
        shoe(p, fx, fy, side, roll, b.shoe);
    };
    let sho = b.sho.1 * sq + bob;
    let busy = busy_hands(o, b, b.sho.1 * sq, t);
    let rests = if act == Act::Own { rests } else { busy };
    // a hand is ahead when the other side's foot is
    let beat = ph - (STANCE - 0.5) * PI;
    let near = trig::cos(beat - 0.15);
    let arm = |p: &mut Pen, i: usize| {
        let out = if i == 1 { 1.0 } else { -1.0 };
        let swing = out * near;
        let drag = out * trig::cos(beat - 0.8);
        let sx = if side { out * 2.0 } else { b.sho.0 * out };
        let long = b.arm.0;
        let (mut hx, mut hy, mut an, mut hand) = if side {
            (
                swing * long * 0.62 * a + 4.0,
                sho + long * 0.85 - swing.abs() * 5.0 * a + sg * 1.4,
                1.1 - drag * 0.8 * a,
                Hand::Open,
            )
        } else {
            (
                out * (b.sho.0 + long * 0.36),
                sho + long * 0.85 + sg * 1.4 - swing.max(0.0) * 6.0 * a,
                PI / 2.0 - out * 0.35,
                Hand::Open,
            )
        };
        let mut bend = if side { 1.0 } else { -out };
        if let Some(r) = rests[i] {
            (hx, hy) = (r.x, r.y + bob);
            (an, hand) = (r.turn, r.hand);
        } else if o.talks || act == Act::Tell {
            // one hand at a time makes the point
            let say = trig::sin(t * 5.2 + if i == 1 { 0.0 } else { 2.4 });
            let k = ease(say * 1.6);
            hx += out * 5.0 * k;
            hy -= long * 0.75 * k;
            an = if side {
                -0.5
            } else {
                PI / 2.0 - out * (0.35 + 1.9 * k)
            };
        }
        match o.mood {
            Mood::Wave if i == 1 => {
                let w = trig::sin(t * 11.0);
                (hx, hy) = (
                    sx + out * long * 0.72 + w * 4.0,
                    sho - long * 0.8 - w.abs() * 2.0,
                );
                an = -PI / 2.0 + trig::sin(t * 11.0 - 0.9) * 0.6;
                hand = Hand::Open;
            }
            Mood::Glad if o.spent < LEAP && rests[i].is_none() => {
                let k = ease(o.spent * 9.0) * ease((LEAP - o.spent) * 5.0);
                let (ux, uy) = (out * (b.sho.0 + long * 0.62), sho - long * 0.8);
                (hx, hy) = (hx + (ux - hx) * k, hy + (uy - hy) * k);
                if k > 0.4 {
                    an = -PI / 2.0 + out * 0.4;
                    bend = out;
                }
            }
            _ => {}
        }
        let reach = vec2(hx - sx, hy - sho).length();
        p.hose((sx, sho), (hx, hy), long.max(reach), bend, b.arm.1, b.limb);
        if act == Act::Own {
            holds(p, i, hx, hy, an);
        } else {
            held(p, o, i, hx, hy);
        }
        p.glove(hx, hy, an, b.hand, out < 0.0 || side, hand, b.cuff);
    };
    if side {
        arm(p, 0);
    }
    let first = usize::from(!side && feet[0].1 > feet[1].1);
    leg(p, first);
    leg(p, 1 - first);
    let held = Held {
        lean: match act {
            // the head goes down, and comes up with a start
            Act::Nap => 0.07 + trig::sin(t * 1.4) * 0.03,
            Act::Look => 0.04,
            Act::Dance | Act::Splash => -s * 0.12,
            _ if side => 0.05 * a,
            _ => -s * 0.05 * a,
        },
        drag: trig::sin(ph * 2.0 - 0.9) * a + sg * 0.4 - jump * 0.05,
        air: -jump,
    };
    p.at(0.0, bob, held.lean, 1.0 / sq.sqrt(), sq, |p| body(p, &held));
    if side {
        arm(p, 1);
    } else {
        arm(p, 0);
        arm(p, 1);
    }
}

/// A mouth: a grin at rest, and as many shapes as words want while it talks.
fn mouth(p: &mut Pen, o: &Folk, x: f32, y: f32, w: f32) {
    if o.mood == Mood::Glad && o.spent < LEAP {
        return p.grin(x, y - 1.0, w * 1.15, w * 0.42);
    }
    let act = doing(o);
    if act == Act::Nap {
        return p.oh(x, y + 0.6, w * 0.7, w * (0.2 + trig::sin(p.t * 1.4) * 0.08));
    }
    if act == Act::Gaze {
        return p.oh(x, y + 0.4, w * 0.7, w * 0.3);
    }
    let chews = act == Act::Eat && !o.talks;
    if !o.talks && act != Act::Tell && !chews {
        return p.grin(x, y, w, w * 0.24);
    }
    if chews {
        let k = trig::sin(p.t * 9.0) * 0.5 + 0.5;
        return p.oh(x, y + 0.6, w * (1.0 - k * 0.3), w * (0.18 + k * 0.2));
    }
    match (p.t * 9.0) as u32 % 7 {
        0 | 4 => p.oh(x, y + 0.6, w * 0.8, w * 0.34),
        1 | 5 => p.grin(x, y - 0.4, w, w * 0.34),
        2 => p.oh(x, y + 0.4, w * 1.1, w * 0.5),
        3 => p.smile(x, y + 1.4, w * 0.7, 1.4),
        _ => p.grin(x, y, w * 0.8, w * 0.22),
    }
}

/// Two eyes about `x`: seen from the side the far one is narrower and close to the edge.
fn eyes(p: &mut Pen, o: &Folk, x: f32, y: f32, apart: f32, r: (f32, f32), open: f32) {
    let act = doing(o);
    let shut = if act == Act::Nap {
        0.0
    } else {
        blink(p.t, 5 + o.who as u32 * 3) * open
    };
    let look = match act {
        Act::Gaze => (trig::sin(p.t * 0.5 + o.who as u32 as f32) * 0.5, -1.0),
        Act::Work | Act::Help => (0.4, 0.9),
        _ if o.side => (0.5, o.look.1),
        _ => o.look,
    };
    if o.side {
        p.eye(x - apart * 0.75, y, r.0 * 0.95, r.1, look, shut);
        p.eye(x + apart * 0.85, y, r.0 * 0.8, r.1 * 0.95, look, shut);
    } else {
        p.eye(x - apart, y, r.0, r.1, look, shut);
        p.eye(x + apart, y, r.0, r.1, look, shut);
    }
}

pub fn folk(p: &mut Pen, o: &Folk) {
    match o.who {
        Who::Crumb => crumb(p, o),
        Who::Burr => burr(p, o),
        Who::Dash => dash(p, o),
        Who::Gasket => gasket(p, o),
        Who::Blip => blip(p, o),
    }
}

/// It stands and minds its own business.
fn at_ease(o: &Folk) -> bool {
    o.mood == Mood::Own && !o.talks && o.moving < 0.3 && (o.side || o.act == Act::Own)
}

/// A paper hat for a birthday, its brim's middle here.
fn paper_hat(p: &mut Pen, o: &Folk, x: f32, y: f32, tilt: f32) {
    if !o.party {
        return;
    }
    let (color, dots) = match o.who {
        Who::Crumb => (TEAL, GOLD_L),
        Who::Burr => (GOLD_L, RED),
        Who::Dash => (RED_L, GLOVE),
        Who::Gasket => (GOLD, TEAL),
        Who::Blip => (BLUE, GOLD_L),
    };
    p.at(x, y, tilt, 1.0, 1.0, |p| {
        let cone = p.sh1(
            color,
            2.0,
            poly(&[(-10.0, 1.0), (0.0, -25.0), (10.0, 1.0), (0.0, 3.6)]),
        );
        for (x, y, r) in [(-4.0, -3.0, 2.4), (3.6, -7.0, 2.2), (-1.0, -14.0, 1.9)] {
            p.shade(dots, &cone, &ell(x, y, r, r));
        }
        p.sh1(
            GLOVE,
            1.5,
            crate::decor_sets::star(0.0, -26.0, 5.6, 6, p.t * 0.8),
        );
    });
}

/// The baker: a stout mushroom whose cap is a loaf, scored and browned.
fn crumb(p: &mut Pen, o: &Folk) {
    let t = p.t;
    let side = o.side;
    let build = Build {
        hip: -17.0,
        sho: (14.0, -43.0),
        feet: 7.5,
        leg: (14.0, 7.0),
        arm: (25.0, 6.6),
        limb: Some(STALK),
        shoe: (RED, RED_S, 0.95),
        cuff: TEAL,
        hand: 0.95,
    };
    // she pats the pin in her other palm
    let pat = trig::sin(t * 5.0).max(0.0);
    let rests = if at_ease(o) && !side {
        [
            Some(Rest {
                x: -9.0,
                y: -33.0,
                turn: 0.1,
                hand: Hand::Open,
            }),
            Some(Rest {
                x: 19.0,
                y: -35.0 - pat * 7.0,
                turn: PI,
                hand: Hand::Fist,
            }),
        ]
    } else {
        [None, None]
    };
    let body = |p: &mut Pen, h: &Held| {
        let f = if side { 5.0 } else { 0.0 };
        let stalk = p.sh1(
            STALK,
            2.4,
            blob(
                &[
                    (-14.0, -82.0),
                    (14.0, -82.0),
                    (15.0, -50.0),
                    (20.0, -30.0),
                    (15.0, -15.0),
                    (0.0, -12.0),
                    (-15.0, -15.0),
                    (-20.0, -30.0),
                    (-15.0, -50.0),
                ],
                0.17,
            ),
        );
        p.shade(STALK_S, &stalk, &ell_r(19.0, -34.0, 8.0, 26.0, 0.1));
        // the apron
        let bib = if side {
            rr(0.0, -43.0, 26.0, 40.0, 4.0)
        } else {
            rr(-13.0, -43.0, 26.0, 40.0, 4.0)
        };
        p.shade(TEAL, &stalk, &rr(-30.0, -29.5, 60.0, 5.0, 0.0));
        p.shade(GLOVE, &stalk, &bib);
        p.shade(TEAL, &stalk, &rr(-30.0, -29.5, 60.0, 3.4, 0.0));
        p.fill(RED_L, &rr(f - 6.0, -25.0, 12.0, 8.0, 2.5));
        p.line(&[(f - 6.0, -25.0), (f + 6.0, -25.0)], 1.8, INK);
        // a smudge of flour
        p.fill(CHEEK, &ell(f - 11.0, -53.4, 3.2, 2.2));
        if !side {
            p.fill(CHEEK, &ell(11.0, -53.4, 3.2, 2.2));
        }
        eyes(p, o, f, -62.0, 5.6, (5.0, 7.2), 1.0);
        mouth(p, o, f, -52.6, 5.6);
        p.sh1(
            NOSE,
            1.4,
            ell(f + if side { 5.0 } else { 0.0 }, -56.0, 2.8, 2.2),
        );
        // the cap rocks on after her
        let rock = h.drag * 0.05 + trig::sin(t * 1.7) * 0.012;
        p.at(
            0.0,
            -79.0 - h.air * 0.12 - h.drag.abs() * 1.2,
            rock,
            1.0,
            1.0,
            |p| {
                p.sh1(STALK_S, 2.4, ell(0.0, 2.0, 27.0, 6.5));
                for i in 0..7 {
                    let x = -18.0 + i as f32 * 6.0;
                    p.path(&[vec2(x * 0.6, 0.0), vec2(x, 6.0)], 1.3, CRUST_S);
                }
                let cap = p.sh1(
                    CRUST,
                    2.6,
                    blob(
                        &[
                            (-37.0, -1.0),
                            (-35.0, -17.0),
                            (-20.0, -33.0),
                            (0.0, -37.0),
                            (20.0, -33.0),
                            (35.0, -17.0),
                            (37.0, -1.0),
                            (20.0, 2.4),
                            (0.0, 0.4),
                            (-20.0, 2.4),
                        ],
                        0.17,
                    ),
                );
                p.shade(CRUST_S, &cap, &ell(12.0, 8.0, 46.0, 13.0));
                // three slashes, as a baker scores a loaf
                for x in [-17.0, 1.0, 19.0] {
                    p.at(x, -20.0 + x.abs() * 0.18, 0.5, 1.0, 1.0, |p| {
                        p.sh1(
                            CRUST_L,
                            1.6,
                            blob(&[(-3.4, 0.0), (0.0, -9.5), (3.4, 0.0), (0.0, 9.5)], 0.16),
                        );
                    });
                }
                p.line(
                    &[(-29.0, -12.0), (-26.0, -20.0), (-19.0, -26.5)],
                    2.6,
                    CRUST_L,
                );
                paper_hat(p, o, 10.0, -33.0, 0.22);
            },
        );
    };
    walker(p, o, &build, rests, body, |p, i, x, y, an| {
        // the pin goes everywhere with her
        if i == 1 && o.mood == Mood::Own {
            let turn = if at_ease(o) && !side { PI } else { an + 1.2 };
            p.at(x, y, turn, 1.0, 1.0, |p| {
                p.line(&[(-13.0, 0.0), (34.0, 0.0)], 6.4, INK);
                p.line(&[(-13.0, 0.0), (34.0, 0.0)], 3.0, WOOD_S);
                let pin = p.sh1(WOOD, 1.9, rr(4.0, -5.2, 24.0, 10.4, 4.0));
                p.shade(WOOD_S, &pin, &rr(4.0, 1.4, 24.0, 5.0, 0.0));
            });
        }
    });
}

/// The smith: a mole in a leather apron, a welder's mask tipped up on the brow.
fn burr(p: &mut Pen, o: &Folk) {
    let t = p.t;
    let side = o.side;
    let build = Build {
        hip: -14.0,
        sho: (19.0, -42.0),
        feet: 9.0,
        leg: (11.0, 8.0),
        arm: (22.0, 8.0),
        limb: Some(FUR),
        shoe: (BROWN, BROWN_S, 1.0),
        cuff: GOLD,
        hand: 1.25,
    };
    // a cog tossed up and caught, over and over
    let toss = (t * 0.9).fract();
    let rests = if at_ease(o) && !side {
        [
            None,
            Some(Rest {
                x: 27.0,
                y: -38.0 + wobble(toss, 1.0) * 5.0,
                turn: -0.3,
                hand: Hand::Open,
            }),
        ]
    } else {
        [None, None]
    };
    let body = |p: &mut Pen, h: &Held| {
        let f = if side { 7.0 } else { 0.0 };
        let coat = p.sh1(
            FUR,
            2.4,
            blob(
                &[
                    (-16.0, -74.0),
                    (0.0, -80.0),
                    (16.0, -74.0),
                    (23.0, -52.0),
                    (24.0, -28.0),
                    (15.0, -12.0),
                    (-15.0, -12.0),
                    (-24.0, -28.0),
                    (-23.0, -52.0),
                ],
                0.17,
            ),
        );
        p.shade(FUR_S, &coat, &ell_r(24.0, -36.0, 9.0, 34.0, 0.05));
        p.shade(HIDE, &coat, &rr(f - 15.0, -42.0, 30.0, 40.0, 5.0));
        p.shade(HIDE_S, &coat, &rr(f - 15.0, -24.0, 30.0, 3.0, 0.0));
        p.shade(HIDE, &coat, &rr(-30.0, -29.0, 60.0, 4.4, 0.0));
        for (x, c) in [(-7.0, STEEL), (0.0, GOLD), (7.0, STEEL)] {
            p.sh1(c, 1.2, rr(f + x - 1.6, -31.0, 3.2, 9.0, 1.4));
        }
        // eyes close together over a long nose
        eyes(p, o, f, -66.0, 5.2, (4.8, 6.4), 1.0);
        if side {
            p.sh1(
                MUZZLE,
                2.0,
                blob(
                    &[
                        (2.0, -58.0),
                        (18.0, -60.0),
                        (31.0, -56.0),
                        (29.0, -48.0),
                        (14.0, -44.0),
                        (3.0, -46.0),
                    ],
                    0.17,
                ),
            );
            mouth(p, o, 17.0, -50.0, 4.6);
            let sniff = trig::sin(t * 9.0) * 0.6;
            p.sh1(NOSE, 1.9, ell(32.0, -56.0 + sniff, 6.2, 5.2));
            p.fill(GLOVE, &ell(30.0, -58.4 + sniff, 1.8, 1.2));
        } else {
            p.sh1(MUZZLE, 2.0, ell(0.0, -51.0, 14.0, 8.6));
            mouth(p, o, 0.0, -49.4, 5.2);
            let sniff = trig::sin(t * 9.0) * 0.6;
            p.sh1(NOSE, 1.9, ell(0.0, -56.6 + sniff, 7.0, 5.4));
            p.fill(GLOVE, &ell(-2.4, -58.8 + sniff, 2.0, 1.3));
            for (x, d) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                p.path(
                    &[
                        vec2(x * 10.0, -51.0 + d * 1.6),
                        vec2(x * 23.0, -51.0 + d * 5.0),
                    ],
                    1.3,
                    INK,
                );
            }
        }
        // the mask, up on its hinge: it drops a little at every step
        let flap = h.drag * 0.06 + h.air * 0.012;
        p.at(
            f * 0.6,
            -80.0,
            flap - if side { 0.18 } else { 0.0 },
            1.0,
            1.0,
            |p| {
                let mask = p.sh1(
                    STEEL,
                    2.4,
                    blob(
                        &[
                            (-19.0, 2.0),
                            (-20.0, -13.0),
                            (-12.0, -23.0),
                            (12.0, -23.0),
                            (20.0, -13.0),
                            (19.0, 2.0),
                            (0.0, 5.0),
                        ],
                        0.15,
                    ),
                );
                p.shade(STEEL_S, &mask, &ell(12.0, 0.0, 18.0, 11.0));
                p.sh1(NIGHT, 1.8, rr(-12.0, -16.0, 24.0, 10.0, 3.0));
                p.path(&[vec2(-8.0, -9.4), vec2(-3.0, -13.4)], 2.0, NIGHT_2);
                for x in [-18.6, 18.6] {
                    p.sh1(GOLD, 1.6, ell(x, 1.0, 3.2, 3.2));
                }
                paper_hat(p, o, -8.0, -20.0, -0.24);
            },
        );
    };
    walker(p, o, &build, rests, body, |p, i, x, y, _| {
        if i == 1 && at_ease(o) && !side {
            let high = 4.0 * toss * (1.0 - toss) * 34.0;
            cog(p, x + 9.0, y - 8.0 - high, toss * TAU, 1.0);
        }
    });
}

/// A cog: what the town pays with.
pub fn cog(p: &mut Pen, x: f32, y: f32, turn: f32, s: f32) {
    p.at(x, y, turn, s, s, |p| {
        let teeth: Vec<Vec2> = (0..24)
            .map(|i| {
                let r = if i % 3 == 0 { 6.6 } else { 9.2 };
                Vec2::from_angle(i as f32 * TAU / 24.0) * r
            })
            .collect();
        p.sh1(GOLD, 1.9, teeth);
        p.fill(GOLD_L, &ell(-0.6, -0.8, 5.4, 5.2));
        p.fill(GOLD, &ell(0.4, 0.6, 5.0, 4.8));
        p.fill(INK, &ell(0.0, 0.0, 2.8, 2.8));
    });
}

/// A letter with a red seal, about its middle.
pub fn letter(p: &mut Pen, x: f32, y: f32, turn: f32, s: f32) {
    p.at(x, y, turn, s, s, |p| {
        p.sh1(GLOVE, 1.9, rr(-11.0, -7.5, 22.0, 15.0, 2.0));
        p.path(
            &[vec2(-10.0, -6.5), vec2(0.0, 1.0), vec2(10.0, -6.5)],
            1.6,
            INK,
        );
        p.fill(RED, &ell(0.0, 1.6, 3.0, 3.0));
    });
}

/// The mail: a snail in a post cap, a stamp on its shell. It glides, so it has no walk but a
/// wave that runs along its foot, and it is always seen from the side.
fn dash(p: &mut Pen, o: &Folk) {
    let t = p.t;
    // always seen from the side, it stands as others do who face you
    let o = &Folk {
        side: false,
        look: if doing(o) == Act::Gaze {
            (0.2, -1.0)
        } else {
            o.look
        },
        ..*o
    };
    let act = doing(o);
    let (phase, a) = if act == Act::Dance {
        (t * TAU * BEAT * 0.5, 0.9)
    } else {
        (o.phase, o.moving)
    };
    let (jump, tall) = leap(o);
    let sg = bounce(t + 0.4) * (1.0 - a);
    // it reaches out, then draws its shell up after it
    let inch = trig::sin(phase);
    let long = 1.0 + inch * 0.09 * a;
    let pull = trig::sin(phase - 1.1) * a;
    p.shadow(-2.0, 0.0, 42.0 * long, 6.5);
    let foot: Vec<(f32, f32)> = {
        let mut out = vec![
            (-48.0 * long, -1.0 + jump * 0.6),
            (-34.0 * long, -9.0 + jump * 0.8),
        ];
        out.extend([
            (6.0, -14.0 + jump),
            (17.0 * long, -28.0 + jump),
            (31.0 * long, -24.0 + jump),
            (38.0 * long, -8.0 + jump * 0.8),
            (37.0 * long, 0.0 + jump * 0.6),
        ]);
        // the wave under it runs from the tail to the head
        for i in 0..5 {
            let x = 24.0 - i as f32 * 15.0;
            let w = trig::sin(phase * 2.0 - x * 0.11).max(0.0) * 3.0 * a;
            out.push((x * long, 1.6 - w + jump * 0.6));
        }
        out
    };
    let arm = |p: &mut Pen, i: usize| {
        let out = if i == 1 { 1.0 } else { -1.0 };
        let sho = (20.0 * long + out * 3.0, -33.0 + jump);
        let (mut hx, mut hy, mut an, mut hand) = (
            sho.0 + 10.0 + out * 6.0 + trig::sin(phase + out) * 3.0 * a,
            sho.1 + 13.0 + sg,
            0.6,
            Hand::Open,
        );
        let ease_ = at_ease(o);
        if i == 1 && (ease_ || a >= 0.3 && o.mood == Mood::Own) {
            // a letter held up to the light, then turned over
            hx = sho.0 + 21.0;
            hy = sho.1 + 1.0 + sg;
            (an, hand) = (-0.2, Hand::Hold);
        } else if act == Act::Dance {
            let k = trig::sin(t * TAU * BEAT * 0.5) * out;
            hx = sho.0 + out * 14.0 + 4.0;
            hy = sho.1 - 13.0 * k;
            an = if k > 0.0 { -PI / 2.0 } else { 0.9 };
        } else if act == Act::Eat && i == 1 {
            let u = trig::sin(t * 2.6).max(0.0);
            (hx, hy) = (sho.0 + 19.0 - u * 3.0, sho.1 - 1.0 - u * 13.0);
            (an, hand) = (PI + 0.6, Hand::Hold);
        } else if o.talks {
            let say = ease(trig::sin(t * 5.2 + if i == 1 { 0.0 } else { 2.4 }) * 1.6);
            hx += 6.0 * say;
            hy -= 18.0 * say;
            an -= 1.2 * say;
        }
        match o.mood {
            Mood::Wave if i == 1 => {
                let w = trig::sin(t * 11.0);
                (hx, hy) = (sho.0 + 27.0 + w * 4.0, sho.1 - 13.0 - w.abs() * 2.0);
                an = -PI / 2.0 + trig::sin(t * 11.0 - 0.9) * 0.6;
            }
            Mood::Glad if o.spent < LEAP => {
                let k = ease(o.spent * 9.0) * ease((LEAP - o.spent) * 5.0);
                hx += (sho.0 + out * 17.0 - hx) * k;
                hy += (sho.1 - 20.0 - hy) * k;
                an = -PI / 2.0 + out * 0.4;
            }
            _ => {}
        }
        let reach = vec2(hx - sho.0, hy - sho.1).length();
        p.hose(sho, (hx, hy), 23.0f32.max(reach), 1.0, 6.2, Some(SNAIL));
        if act == Act::Eat {
            held(p, o, i, hx, hy);
        } else if i == 1 && o.mood == Mood::Own && !o.talks && act != Act::Dance {
            let flip = trig::sin(t * 1.3) * 0.2;
            letter(p, hx + 12.0, hy - 4.0, -0.25 + flip, 0.95);
        }
        p.glove(hx, hy, an, 0.9, true, hand, RED);
    };
    arm(p, 0);
    // the neck goes behind the shell, so the body is drawn first
    let body = p.sh1(SNAIL, 2.4, blob(&foot, 0.16));
    p.shade(SNAIL_S, &body, &ell(0.0, 4.0, 60.0, 7.4));
    let neck = |x: f32, y: f32| vec2(x, y);
    let hx = 30.0 * long + pull * 1.5;
    let hy = -61.0 * tall + jump + sg * 1.4;
    p.path(
        &spline(&[
            neck(22.0 * long, -18.0 + jump),
            neck(23.0 * long, -36.0 + jump),
            neck(hx - 2.0, hy + 6.0),
        ]),
        20.4,
        INK,
    );
    p.path(
        &spline(&[
            neck(23.0 * long, -15.0 + jump),
            neck(23.0 * long, -36.0 + jump),
            neck(hx - 2.0, hy + 6.0),
        ]),
        15.8,
        SNAIL,
    );
    // the shell, which comes along a moment late
    p.at(
        -15.0 - pull * 3.0,
        -10.0 + jump * 1.1 + sg * 0.6,
        pull * 0.05 - 0.04,
        1.0,
        tall,
        |p| {
            let shell = p.sh1(SHELL, 2.6, ell(0.0, -26.0, 29.0, 27.0));
            p.shade(SHELL_S, &shell, &ell_r(13.0, -11.0, 26.0, 15.0, -0.5));
            let curl: Vec<Vec2> = (0..22)
                .map(|i| {
                    let (s, c) = trig::sin_cos(0.7 - i as f32 * 0.48);
                    let r = 25.0 * (1.0 - i as f32 / 23.0);
                    vec2(3.0 + c * r, -26.0 + s * r * 0.94)
                })
                .collect();
            p.path(&curl, 2.6, INK);
            p.line(
                &[(-23.0, -30.0), (-19.0, -41.0), (-10.0, -48.0)],
                3.0,
                SHELL_L,
            );
            // a stamp, stuck on a little crooked
            p.at(-13.0, -20.0, -0.16, 1.0, 1.0, |p| {
                p.sh1(GLOVE, 1.7, rr(-8.5, -9.5, 17.0, 19.0, 1.6));
                p.fill(RED_L, &rr(-6.0, -7.0, 12.0, 14.0, 0.8));
                p.fill(GOLD, &ell(0.0, 0.0, 4.4, 4.4));
                p.fill(GOLD_L, &ell_r(0.0, 0.4, 6.4, 1.4, -0.3));
            });
        },
    );
    // the strap and the bag
    p.line(
        &[
            (28.0 * long, -42.0 + jump),
            (19.0, -28.0 + jump),
            (14.0, -17.0 + jump),
        ],
        3.4,
        BROWN_S,
    );
    let bag = p.sh1(BROWN, 2.0, rr(3.0, -20.0 + jump, 20.0, 15.0, 3.0));
    p.shade(BROWN_S, &bag, &rr(3.0, -20.0 + jump, 20.0, 5.6, 0.0));
    p.fill(GOLD, &ell(13.0, -13.4 + jump, 1.7, 1.7));
    // two eyes on two stalks, each a little late in its own way
    let sway = |i: f32| trig::sin(t * 1.9 + i * 1.7) * 1.6 + pull * 2.4;
    let tips = [(-9.0, 0.0), (9.0, 1.0)].map(|(x, i)| (hx + x + sway(i), hy - 27.0 + sg * 0.6));
    for (i, &(x, y)) in tips.iter().enumerate() {
        let from = hx + if i == 0 { -7.0 } else { 7.0 };
        p.line(
            &[
                (from, hy - 6.0),
                ((from + x) / 2.0 + 0.6, hy - 17.0),
                (x, y),
            ],
            8.2,
            INK,
        );
        p.line(
            &[
                (from, hy - 6.0),
                ((from + x) / 2.0 + 0.6, hy - 17.0),
                (x, y),
            ],
            4.4,
            SNAIL,
        );
    }
    let head = p.sh1(SNAIL, 2.4, ell(hx, hy, 15.0, 13.0));
    p.shade(SNAIL_S, &head, &ell(hx + 4.0, hy + 13.0, 14.0, 5.6));
    p.fill(CHEEK, &ell(hx - 8.0, hy + 3.4, 3.2, 2.2));
    p.fill(CHEEK, &ell(hx + 11.0, hy + 3.4, 2.6, 2.2));
    mouth(p, o, hx + 2.4, hy + 3.0, 5.8);
    let open = if act == Act::Nap {
        0.0
    } else {
        blink(t, 5 + o.who as u32 * 3)
    };
    for (x, y) in tips {
        p.eye(
            x,
            y - 3.0,
            5.6,
            7.0,
            (o.look.0.max(-0.4) + 0.25, o.look.1),
            open,
        );
    }
    // the post cap sits between them
    p.at(hx, hy - 10.0 - sg.abs() * 0.6, pull * 0.08, 1.0, 1.0, |p| {
        let cap = p.sh1(
            BLUE,
            2.0,
            blob(
                &[
                    (-10.0, 0.0),
                    (-10.5, -7.5),
                    (0.0, -10.5),
                    (10.5, -7.5),
                    (10.0, 0.0),
                ],
                0.14,
            ),
        );
        p.shade(DENIM_S, &cap, &rr(-14.0, -3.4, 28.0, 6.0, 0.0));
        p.sh1(NIGHT, 1.6, ell_r(4.0, 1.0, 11.0, 2.6, 0.06));
        p.sh1(GOLD, 1.2, ell(1.0, -5.0, 2.6, 2.6));
        paper_hat(p, o, -2.0, -9.0, -0.16);
    });
    arm(p, 1);
}

/// The old robot: a boiler with a steel wool mustache, a flat cap and a stick.
fn gasket(p: &mut Pen, o: &Folk) {
    let t = p.t;
    let side = o.side;
    let build = Build {
        hip: -20.0,
        sho: (20.0, -46.0),
        feet: 9.5,
        leg: (17.0, 7.2),
        arm: (26.0, 7.0),
        limb: None,
        shoe: (BROWN, BROWN_S, 1.0),
        cuff: DENIM,
        hand: 1.0,
    };
    let sag = trig::sin(t * 1.8);
    // both hands on the stick while it stands; it plants the stick as it walks
    let half = (o.phase / TAU).rem_euclid(1.0) * 2.0;
    let far = o.stride.x * PI * 0.5;
    // planted, it goes back under him just as fast as he goes on; lifted, it swings ahead
    let (reach, tick) = if half < 1.0 {
        (
            far * (2.0 * ease(half) - 1.0) * o.moving,
            trig::sin(half * PI) * o.moving,
        )
    } else {
        (far * (3.0 - 2.0 * half) * o.moving, 0.0)
    };
    let rests = if o.mood == Mood::Own && !o.talks {
        if side {
            [
                None,
                Some(Rest {
                    x: 23.0 + reach * 0.38,
                    y: -35.0 - tick * 6.0,
                    turn: 0.9,
                    hand: Hand::Fist,
                }),
            ]
        } else {
            [
                None,
                Some(Rest {
                    x: 32.0,
                    y: -34.0,
                    turn: 1.3,
                    hand: Hand::Fist,
                }),
            ]
        }
    } else {
        [None, None]
    };
    let body = |p: &mut Pen, h: &Held| {
        let f = if side { 7.0 } else { 0.0 };
        // the pipe on its back coughs now and then
        let px = if side { -14.0 } else { 15.0 };
        p.line(&[(px, -70.0), (px, -90.0)], 9.4, INK);
        p.line(&[(px, -70.0), (px, -90.0)], 5.0, TIN_S);
        p.line(&[(px - 5.0, -92.0), (px + 5.0, -92.0)], 6.4, INK);
        for i in 0..2 {
            let u = (t * 0.45 + i as f32 * 0.5).fract();
            let r = (2.4 + u * 5.0) * (1.0 - ease(u * 2.2 - 1.2));
            if r > 0.5 {
                p.sh1(
                    CREAM,
                    1.5,
                    ell(px + trig::sin(u * 7.0) * 3.0, -96.0 - u * 24.0, r, r * 0.9),
                );
            }
        }
        let tank = p.sh1(
            TIN,
            2.6,
            blob(
                &[
                    (-20.0, -72.0),
                    (0.0, -82.0),
                    (20.0, -72.0),
                    (23.0, -46.0),
                    (21.0, -22.0),
                    (0.0, -17.0),
                    (-21.0, -22.0),
                    (-23.0, -46.0),
                ],
                0.15,
            ),
        );
        p.shade(TIN_S, &tank, &ell_r(24.0, -46.0, 10.0, 38.0, 0.0));
        p.line(
            &[(-17.0, -40.0), (-17.5, -52.0), (-16.0, -66.0)],
            3.0,
            TIN_L,
        );
        // a band of rivets, and a patch somebody welded on long ago
        p.shade(TIN_S, &tank, &rr(-30.0, -43.0, 60.0, 4.6, 0.0));
        for i in 0..5 {
            p.fill(INK, &ell(-16.0 + i as f32 * 8.0, -40.7, 1.2, 1.2));
        }
        if !side {
            p.sh1(RUSTY, 1.6, ell_r(-12.0, -27.0, 6.4, 5.0, 0.3));
            for x in [-15.0, -11.0] {
                p.path(&[vec2(x, -30.0), vec2(x + 2.0, -24.4)], 1.4, INK);
            }
        }
        // the gauge on its belly trembles
        let gx = if side { 11.0 } else { 7.0 };
        p.sh1(GOLD, 2.0, ell(gx, -28.0, 8.4, 8.4));
        p.fill(GLOVE, &ell(gx, -28.0, 6.4, 6.4));
        let turn = -2.0 + trig::sin(t * 21.0) * 0.1 + h.air * 0.05 + sag * 0.12;
        let (s, c) = trig::sin_cos(turn);
        p.path(
            &[vec2(gx, -28.0), vec2(gx + c * 5.0, -28.0 + s * 5.0)],
            1.8,
            RED,
        );
        eyes(p, o, f, -65.0, 6.0, (5.0, 6.0), 0.86);
        // heavy lids and brows
        for x in [-6.0f32, 6.0] {
            let x = f + x * if side { 0.8 } else { 1.0 };
            // raised in the middle, which is kindly
            let tip = (x - f).signum() * if side { 0.0 } else { -1.6 };
            p.line(
                &[
                    (x - 5.6, -72.4 + tip),
                    (x, -74.6 - h.air * 0.1),
                    (x + 5.6, -72.4 - tip),
                ],
                5.0,
                INK,
            );
            p.line(
                &[
                    (x - 5.2, -72.4 + tip),
                    (x, -74.6 - h.air * 0.1),
                    (x + 5.2, -72.4 - tip),
                ],
                2.6,
                GLOVE,
            );
        }
        if o.talks || o.mood == Mood::Glad {
            mouth(p, o, f, -52.0, 6.0);
        }
        // steel wool: it puffs as he speaks
        let puff = if o.talks {
            trig::sin(t * 18.0) * 0.6
        } else {
            sag * 0.4
        };
        p.sh(
            GLOVE,
            1.9,
            &[
                blob(
                    &[
                        (f, -58.6),
                        (f - 9.0, -58.0),
                        (f - 18.0 - puff, -51.0),
                        (f - 9.0, -49.6 + puff),
                        (f, -53.6),
                    ],
                    0.18,
                ),
                blob(
                    &[
                        (f, -58.6),
                        (f + 9.0, -58.0),
                        (f + 18.0 + puff, -51.0),
                        (f + 9.0, -49.6 + puff),
                        (f, -53.6),
                    ],
                    0.18,
                ),
            ],
        );
        p.sh1(
            RED,
            1.6,
            ell(f + if side { 3.0 } else { 0.0 }, -59.4, 4.2, 3.4),
        );
        // the flat cap
        let tip = -0.06 + h.drag * 0.05;
        p.at(f * 0.4 - 1.0, -81.0 - h.air * 0.14, tip, 1.0, 1.0, |p| {
            let cap = p.sh1(
                DENIM,
                2.3,
                blob(
                    &[
                        (-21.0, 1.0),
                        (-20.0, -9.0),
                        (-6.0, -15.0),
                        (12.0, -12.0),
                        (22.0, -3.0),
                        (20.0, 2.0),
                        (0.0, 0.0),
                    ],
                    0.16,
                ),
            );
            p.shade(DENIM_S, &cap, &ell(8.0, 3.0, 22.0, 5.0));
            let peak = if side { 20.0 } else { 7.0 };
            p.sh1(DENIM_S, 1.9, ell_r(peak, 1.6, 13.0, 3.2, 0.08));
            p.fill(DENIM_S, &ell(-2.0, -13.8, 2.6, 1.4));
            paper_hat(p, o, -7.0, -12.0, -0.2);
        });
    };
    walker(p, o, &build, rests, body, |p, i, x, y, _| {
        if i == 1 && o.mood == Mood::Own && !o.talks {
            // its foot stays on the ground while the hand rocks over it
            let foot = if side { -tick * 7.0 } else { 0.0 };
            let lean = if side { 5.0 + reach * 0.62 } else { 3.0 };
            let hook = [
                (x - 9.0, y - 5.0),
                (x - 5.0, y - 12.0),
                (x + 2.0, y - 9.0),
                (x, y + 2.0),
            ];
            p.line(&hook, 7.4, INK);
            p.path(&[vec2(x, y), vec2(x + lean, foot - 1.0)], 7.4, INK);
            p.line(&hook, 3.4, WOOD);
            p.path(&[vec2(x, y), vec2(x + lean, foot - 1.0)], 3.4, WOOD);
        }
    });
}

/// The child: all head, one tooth and a cap that would like to fly.
fn blip(p: &mut Pen, o: &Folk) {
    let t = p.t;
    let side = o.side;
    let build = Build {
        hip: -13.0,
        sho: (
            if side { 6.0 } else { 17.0 },
            if side { -17.0 } else { -21.0 },
        ),
        feet: 6.5,
        leg: (10.0, 5.8),
        arm: (if side { 12.0 } else { 15.0 }, 5.4),
        limb: Some(CORAL),
        shoe: (TEAL, TEAL_S, 0.78),
        cuff: GOLD,
        hand: 0.74,
    };
    // it cannot stand still: from foot to foot, hands behind and out again
    let fidget = trig::sin(t * 4.0);
    let rests = if at_ease(o) && !side {
        [
            Some(Rest {
                x: -21.0,
                y: -17.0 - fidget.max(0.0) * 6.0,
                turn: 2.4,
                hand: Hand::Open,
            }),
            Some(Rest {
                x: 21.0,
                y: -17.0 + fidget.min(0.0) * 6.0,
                turn: 0.7,
                hand: Hand::Open,
            }),
        ]
    } else {
        [None, None]
    };
    let body = |p: &mut Pen, h: &Held| {
        let f = if side { 5.0 } else { 0.0 };
        let tilt = if at_ease(o) && !side {
            fidget * 0.05
        } else {
            0.0
        };
        p.at(0.0, -10.0, tilt, 1.0, 1.0, |p| {
            let head = p.sh1(
                CORAL,
                2.3,
                blob(
                    &[
                        (0.0, -44.0),
                        (15.0, -37.0),
                        (20.5, -20.0),
                        (16.0, -3.0),
                        (0.0, 2.0),
                        (-16.0, -3.0),
                        (-20.5, -20.0),
                        (-15.0, -37.0),
                    ],
                    0.17,
                ),
            );
            p.shade(CORAL_S, &head, &ell_r(17.0, -10.0, 9.0, 20.0, 0.25));
            p.shade(CORAL_L, &head, &ell(f, -1.0, 11.0, 6.6));
            for (x, y) in [(-13.0, -10.0), (-15.0, -14.0), (-10.6, -13.6)] {
                p.fill(CORAL_S, &ell(f + x, y, 1.1, 1.1));
            }
            eyes(p, o, f, -21.6, 6.4, (6.0, 8.6), 1.0);
            mouth(p, o, f, -10.6, 6.6);
            if !(o.talks && (t * 9.0) as u32 % 7 == 3) {
                p.sh1(GLOVE, 1.1, rr(f - 2.4, -10.0, 4.4, 4.8, 1.2));
            }
            // the cap's propeller turns faster the gladder it is
            p.at(
                f * 0.3,
                -37.0 - h.air * 0.16,
                h.drag * 0.07,
                1.0,
                1.0,
                |p| {
                    let cap = p.sh1(
                        GOLD,
                        2.1,
                        blob(
                            &[
                                (-15.5, 2.0),
                                (-14.0, -8.0),
                                (0.0, -14.0),
                                (14.0, -8.0),
                                (15.5, 2.0),
                                (0.0, 4.6),
                            ],
                            0.16,
                        ),
                    );
                    p.shade(TEAL, &cap, &ell(0.0, -4.0, 5.2, 14.0));
                    p.shade(RED, &cap, &ell(-16.0, -4.0, 6.0, 14.0));
                    p.shade(RED, &cap, &ell(16.0, -4.0, 6.0, 14.0));
                    p.line(&[(0.0, -13.0), (0.0, -19.0)], 3.2, INK);
                    let speed = if o.mood == Mood::Own { 7.0 } else { 23.0 };
                    let w = trig::cos(t * speed + o.phase);
                    p.sh(
                        RED,
                        1.7,
                        &[
                            ell(-6.6 * w, -20.0, 1.6 + 5.4 * w.abs(), 2.6),
                            ell(6.6 * w, -20.0, 1.6 + 5.4 * w.abs(), 2.6),
                        ],
                    );
                    p.sh1(GOLD_L, 1.4, ell(0.0, -20.4, 2.2, 2.2));
                    paper_hat(p, o, 9.0, -9.0, 0.5);
                },
            );
        });
    };
    walker(p, o, &build, rests, body, |_, _, _, _, _| {});
}
