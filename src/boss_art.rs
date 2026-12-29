//! The mole under Roundabout and the toad under Biscuit. He is the night porter of a mine nobody
//! rides through any more, and is never seen below the waist; she takes her bath in the spring.

use crate::bosses::{LANDS, LIFTS};
use crate::brood_art::{MOLE, MOLE_S, cracks, dizzy, mound};
use crate::later_art::Brutal;
use crate::pen::{pal::*, *};
use crate::view::hash;
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

const NOSE: Color = Color::hex(0xf2a2a0);
const NOSE_S: Color = Color::hex(0xcf7780);
const CAP: Color = Color::hex(0x3f5a8c);
const CAP_S: Color = Color::hex(0x2c4168);
const VEST: Color = RED;
const HIDE: Color = Color::hex(0x6fae7a);
const HIDE_S: Color = Color::hex(0x46805a);
const HIDE_L: Color = Color::hex(0xa9d99a);
const BELLY: Color = Color::hex(0xf0e6b4);
const BELLY_S: Color = Color::hex(0xd2c28c);
const BATH: Color = Color::hex(0xf08fb0);
const BATH_S: Color = Color::hex(0xcc6289);
const LICK: Color = Color::hex(0xee7f93);
const LICK_S: Color = Color::hex(0xc4556f);

/// The letters of somebody asleep, going up from `at`.
pub(crate) fn snores(p: &mut Pen, at: Vec2) {
    let t = p.t;
    for i in 0..3 {
        let q = (t * 0.27 + i as f32 / 3.0).fract();
        let at = at + vec2(q * 34.0 + trig::sin(q * 9.0) * 5.0, -q * 52.0);
        let k = (0.35 + q * 0.65) * 11.0 * (1.0 - ease((q - 0.85) / 0.15));
        let z = [vec2(-k, -k), vec2(k, -k), vec2(-k, k), vec2(k, k)].map(|e| at + e * 0.8);
        p.path(&z, 7.0, INK);
        p.path(&z, 3.4, CREAM);
    }
}

pub(crate) fn sweat(p: &mut Pen, at: Vec2, wide: f32) {
    for i in 0..3 {
        let q = (p.t * 1.7 + i as f32 / 3.0).fract();
        let way = [-1.0, 0.7, -0.3][i];
        p.sh1(
            WATER,
            1.6,
            ell_r(
                at.x + way * (wide + q * 26.0),
                at.y - trig::sin(q * PI) * 20.0 + q * 16.0,
                3.0,
                4.8,
                way * 0.6,
            ),
        );
    }
}

/// A porter's cap, its peak to the front.
fn cap(p: &mut Pen, at: Vec2, turn: f32, size: f32) {
    p.at(at.x, at.y, turn, size, size, |p| {
        let top = p.sh1(
            CAP,
            2.6,
            blob(
                &[
                    (-30.0, -6.0),
                    (-37.0, -21.0),
                    (-18.0, -31.0),
                    (18.0, -31.0),
                    (37.0, -21.0),
                    (30.0, -6.0),
                ],
                0.13,
            ),
        );
        p.shade(CAP_S, &top, &ell_r(24.0, -14.0, 14.0, 20.0, 0.3));
        let band = p.sh1(GOLD, 2.2, rr(-29.0, -11.0, 58.0, 11.0, 4.0));
        p.shade(GOLD_S, &band, &rr(10.0, -12.0, 24.0, 14.0, 0.0));
        let peak = p.sh1(
            INK,
            1.6,
            blob(
                &[
                    (-26.0, -1.0),
                    (0.0, -3.0),
                    (26.0, -1.0),
                    (18.0, 8.0),
                    (-18.0, 8.0),
                ],
                0.16,
            ),
        );
        p.shade(CAP_S, &peak, &ell(-6.0, 1.0, 14.0, 2.6));
        // a wheel for a badge
        p.sh1(STEEL, 1.6, ell(0.0, -20.0, 6.6, 6.6));
        p.fill(CAP_S, &ell(0.0, -20.0, 2.6, 2.6));
    });
}

/// A hand like a spade.
fn spade(p: &mut Pen, at: Vec2, turn: f32, side: f32) {
    p.at(at.x, at.y, turn, side, 1.0, |p| {
        for i in 0..5 {
            let a = (i as f32 - 2.0) * 0.3;
            p.at(0.0, 0.0, a, 1.0, 1.0, |p| {
                p.sh1(
                    GLOVE,
                    2.0,
                    blob(
                        &[(-4.6, -12.0), (0.0, -31.0), (4.6, -12.0), (0.0, -4.0)],
                        0.1,
                    ),
                );
            });
        }
        let palm = p.sh1(NOSE, 2.4, ell(0.0, -3.0, 16.0, 14.0));
        p.shade(NOSE_S, &palm, &ell(5.0, 5.0, 14.0, 7.0));
        for i in [-1.0, 0.0, 1.0] {
            p.line(&[(i * 6.0, -11.0), (i * 5.0, -4.0)], 2.0, NOSE_S);
        }
    });
}

/// How the mole holds himself: up out of the ground, his lean, and each hand from its shoulder.
type Hold = [f32; 6];

pub fn mole(p: &mut Pen, act: Brutal, u: f32, stride: Vec2) {
    let t = p.t;
    match act {
        Brutal::Stomp | Brutal::Sulk => return burrows(p, act, u, stride),
        Brutal::Swipe if u < LANDS => {
            // the ground says where
            let k = u / LANDS;
            cracks(p, vec2(92.0, 56.0), 0.2 + k);
            let shake = trig::sin(t * 55.0) * (1.0 + k * 3.0);
            p.at(shake, 0.0, 0.0, 1.0, 1.0, |p| {
                mound(p, 44.0 + k * 14.0, 20.0 + k * 20.0, 0.4 + k, 3);
            });
            return;
        }
        _ => {}
    }
    let b = bounce(t * 0.6);
    let out = act == Brutal::Swipe;
    // up out of it like a cork
    let v = if out {
        (u - LANDS) / (1.0 - LANDS)
    } else {
        1.0
    };
    let rest: Hold = [0.0, 0.0, 30.0, 34.0, -30.0, 34.0];
    let [up, lean, rx, ry, lx, ly]: Hold = match act {
        Brutal::Idle => [b * 1.5, 0.0, 30.0, 34.0 + b * 2.0, -30.0, 34.0 + b * 2.0],
        Brutal::Doze => {
            let breath = trig::sin(t * 1.7);
            [-13.0 + breath * 2.0, 0.1, 27.0, 38.0, -34.0, 38.0]
        }
        Brutal::Roar => keys(
            u,
            &[
                (0.0, rest),
                (0.25, [-10.0, 0.0, 22.0, 16.0, -26.0, 28.0]),
                (0.4, [8.0, -0.04, 12.0, -18.0, -44.0, -44.0]),
                (0.82, [6.0, -0.04, 12.0, -18.0, -46.0, -40.0]),
                (1.0, rest),
            ],
        ),
        Brutal::Swipe => keys(
            v,
            &[
                (0.0, [-56.0, 0.0, 34.0, -30.0, -34.0, -30.0]),
                (0.3, [18.0, 0.0, 52.0, -52.0, -52.0, -52.0]),
                (0.75, [2.0, 0.0, 50.0, -20.0, -50.0, -20.0]),
                (1.0, [0.0, 0.05, 40.0, 26.0, -40.0, 26.0]),
            ],
        ),
        // he has lost his glasses, and feels about for them
        Brutal::Winded => {
            let s = trig::sin(t * 5.0);
            let back = ease((u - 0.86) / 0.14);
            [
                -4.0 - back * 34.0 + b,
                trig::sin(t * 2.5) * 0.13,
                40.0 + s * 9.0,
                38.0 + s.abs() * -7.0,
                -42.0 + s * 9.0,
                38.0 - (1.0 - s.abs()) * 7.0,
            ]
        }
        Brutal::Reel => keys(
            u,
            &[
                (0.0, rest),
                (0.2, [4.0, -0.24, 50.0, -16.0, -34.0, -6.0]),
                (0.6, [-6.0, 0.14, 44.0, 14.0, -44.0, 10.0]),
                (1.0, [-46.0, 0.0, 34.0, 4.0, -34.0, 4.0]),
            ],
        ),
        _ => [
            -10.0 + b,
            trig::sin(t * 2.6) * 0.07,
            34.0,
            36.0,
            -38.0,
            -30.0,
        ],
    };
    let beaten = act == Brutal::Beaten;
    let whistles = act == Brutal::Roar && (0.36..0.85).contains(&u);
    let blind = act == Brutal::Winded || act == Brutal::Reel || beaten || out;
    p.shadow(0.0, 2.0, 66.0, 15.0);
    if out && v < 0.8 {
        // half the floor comes up with him
        for i in 0..9 {
            let (s, c) = trig::sin_cos(i as f32 * TAU / 9.0 + 0.2);
            let far = 50.0 + v * 60.0 * (0.6 + hash(i, 85) * 0.8);
            let high = trig::sin((v * 1.2).min(1.0) * PI) * (60.0 + hash(i, 86) * 60.0);
            let r = 5.0 + hash(i, 87) * 6.0;
            p.sh1(
                Color::hex(0x8a6655),
                2.0,
                ell(c * far, s * far * 0.4 - high, r * 1.2, r),
            );
        }
    }
    p.at(0.0, -up, lean, 1.0, 1.0, |p| {
        // his back, and the waistcoat over it
        let all = [
            (-48.0, 16.0),
            (-51.0, -26.0),
            (-37.0, -64.0),
            (-16.0, -84.0),
            (16.0, -84.0),
            (37.0, -64.0),
            (51.0, -26.0),
            (48.0, 16.0),
        ];
        // nothing of him shows below the ground
        let body = p.sh1(
            MOLE,
            2.8,
            blob(&all.map(|(x, y): (f32, f32)| (x, y.min(up + 8.0))), 0.15),
        );
        p.shade(MOLE_S, &body, &ell_r(42.0, -20.0, 20.0, 62.0, 0.16));
        p.shade(VEST, &body, &ell(0.0, 14.0, 62.0, 40.0));
        p.shade(RED_S, &body, &ell_r(44.0, 8.0, 17.0, 34.0, 0.1));
        p.shade(
            CREAM,
            &body,
            &poly(&[(-15.0, -34.0), (15.0, -34.0), (0.0, 12.0)]),
        );
        for y in [-2.0, 12.0] {
            if y < up {
                p.sh1(GOLD, 1.6, ell(0.0, y, 3.4, 3.4));
            }
        }
        // a watch on a chain
        if up > 10.0 {
            p.path(
                &spline(&[vec2(3.0, 10.0), vec2(16.0, 16.0), vec2(28.0, 4.0)]),
                2.4,
                GOLD_S,
            );
        }
        face(p, act, u, whistles, blind);
    });
    for (f, hand) in [(-1.0, vec2(lx, ly)), (1.0, vec2(rx, ry))] {
        let from = vec2(f * 42.0, (-36.0 - up).min(-6.0));
        let at = from + hand;
        let elbow = (from + at) * 0.5 + vec2(f * 15.0, 7.0);
        let arm = spline(&spline(&[from, elbow, at]));
        p.path(&arm, 24.0, INK);
        p.path(&arm, 18.6, MOLE);
        let turn = if hand.y < 0.0 {
            f * 0.4
        } else {
            f * (1.7 - hand.y * 0.01)
        };
        if beaten && f < 0.0 {
            // his own handkerchief, on a stick
            let wave = trig::sin(t * 7.0) * 0.3;
            p.at(at.x, at.y, wave - 0.1, 1.0, 1.0, |p| {
                p.line(&[(0.0, 6.0), (0.0, -62.0)], 7.0, INK);
                p.line(&[(0.0, 6.0), (0.0, -62.0)], 3.2, WOOD);
                let flap = trig::sin(t * 7.0 - 1.0) * 5.0;
                let flag = p.sh1(
                    GLOVE,
                    2.2,
                    blob(
                        &[
                            (0.0, -62.0),
                            (-40.0, -58.0 + flap),
                            (-37.0, -30.0 + flap),
                            (0.0, -32.0),
                        ],
                        0.07,
                    ),
                );
                p.shade(GLOVE_S, &flag, &ell(-20.0, -34.0 + flap, 24.0, 7.0));
            });
        }
        spade(p, at, turn, f);
    }
    // the edge of his hole, before him
    let rim = p.sh1(
        Color::hex(0x8a6655),
        2.8,
        blob(
            &[
                (-66.0, 0.0),
                (-46.0, -13.0),
                (-22.0, -1.0),
                (6.0, -7.0),
                (30.0, 0.0),
                (50.0, -12.0),
                (66.0, 1.0),
                (38.0, 19.0),
                (-38.0, 19.0),
            ],
            0.14,
        ),
    );
    p.shade(Color::hex(0x63463c), &rim, &ell(12.0, 17.0, 54.0, 9.0));
    for i in 0..5 {
        let (s, c) = trig::sin_cos(0.35 + i as f32 * 0.6);
        let r = 4.0 + hash(i, 88) * 4.0;
        p.sh1(
            Color::hex(0x8a6655),
            1.8,
            ell(c * 70.0, s * 20.0, r * 1.2, r),
        );
    }
    if act == Brutal::Doze {
        snores(p, vec2(34.0, -92.0));
    }
    if act == Brutal::Winded && u < 0.84 {
        sweat(p, vec2(0.0, -108.0), 34.0);
    }
    if beaten || act == Brutal::Reel {
        dizzy(p, vec2(0.0, -126.0 - up), 38.0, 7.6, 0.0);
    }
}

/// His face and his cap.
fn face(p: &mut Pen, act: Brutal, u: f32, whistles: bool, blind: bool) {
    let t = p.t;
    let y = -56.0;
    for f in [-1.0, 1.0] {
        let x = f * 15.0;
        if act == Brutal::Doze {
            p.path(
                &spline(&[vec2(x - 8.0, y), vec2(x, y + 4.0), vec2(x + 8.0, y)]),
                3.0,
                INK,
            );
            continue;
        }
        if blind {
            // two dots, screwed up, without the glass before them
            if act == Brutal::Reel || act == Brutal::Beaten {
                crate::pest_art::crosses(p, x, y, 4.4);
            } else {
                p.path(
                    &[
                        vec2(x - 6.0, y - 3.0),
                        vec2(x + f * 1.0, y),
                        vec2(x - 6.0, y + 3.0),
                    ],
                    3.0,
                    INK,
                );
            }
            p.path(
                &spline(&[
                    vec2(x - 7.0, y - 11.0),
                    vec2(x, y - 15.0),
                    vec2(x + 7.0, y - 11.0),
                ]),
                3.4,
                INK,
            );
            continue;
        }
        let glass = p.sh1(GLASS, 3.0, ell(x, y, 12.6, 12.6));
        p.shade(GLOVE, &glass, &ell_r(x - 5.0, y - 5.0, 4.0, 2.6, -0.7));
        let open = blink(t, 15);
        p.eye_ink(x + 1.0, y + 1.0, 5.4, 6.4, (0.0, 0.3), open, 1.2);
        // cross brows over the rims
        p.path(
            &[vec2(x + f * 12.0, y - 17.0), vec2(x - f * 7.0, y - 12.0)],
            4.6,
            INK,
        );
    }
    if !blind && act != Brutal::Doze {
        p.path(&[vec2(-3.0, y - 1.0), vec2(3.0, y - 1.0)], 3.0, INK);
    }
    if blind && act != Brutal::Beaten {
        // they hang off one ear
        let sway = trig::sin(t * 6.0) * 0.2;
        p.at(38.0, y - 4.0, 0.9 + sway, 1.0, 1.0, |p| {
            for y in [8.0, 30.0] {
                let glass = p.sh1(GLASS, 2.6, ell(0.0, y, 10.0, 10.0));
                p.shade(GLOVE, &glass, &ell(-3.0, y - 4.0, 3.0, 2.0));
            }
        });
    }
    // whiskers, and the nose that knows everything
    let sniff = trig::sin(t * 8.0) * 1.4;
    for f in [-1.0, 1.0] {
        for (dy, out) in [(-3.0, 31.0), (4.0, 33.0)] {
            p.path(
                &spline(&[
                    vec2(f * 13.0, y + 20.0 + dy * 0.4),
                    vec2(f * 24.0, y + 18.0 + dy),
                    vec2(f * out, y + 20.0 + dy * 2.4 + sniff),
                ]),
                1.8,
                INK,
            );
        }
    }
    if whistles {
        let puff = trig::sin(t * 40.0) * 1.2;
        for f in [-1.0, 1.0] {
            p.sh1(NOSE, 1.8, ell(f * 14.0, y + 27.0, 9.0 + puff, 8.0 + puff));
        }
        p.at(7.0, y + 32.0, -0.1, 1.0, 1.0, |p| {
            let pipe = p.sh1(STEEL, 2.2, rr(-4.0, -5.0, 22.0, 9.0, 3.0));
            p.shade(STEEL_S, &pipe, &rr(-4.0, 0.0, 24.0, 6.0, 0.0));
            p.sh1(STEEL, 2.2, ell(18.0, 2.0, 8.0, 8.0));
            p.fill(INK, &ell(18.0, 1.0, 3.0, 3.0));
        });
        // the note itself
        for i in 0..4 {
            let q = (u * 9.0 + i as f32 * 0.25).fract();
            let a = -0.7 + i as f32 * 0.32;
            let way = Vec2::from_angle(a);
            let from = vec2(28.0, y + 30.0) + way * (12.0 + q * 34.0);
            p.path(&[from, from + way * 17.0], 6.0, INK);
            p.path(&[from, from + way * 17.0], 2.8, GOLD_L);
        }
    } else if act == Brutal::Doze {
        let r = 5.0 + trig::sin(t * 1.7) * 3.4;
        let bubble = p.sh1(GLASS, 1.6, ell(13.0 + r, y + 17.0, r, r));
        p.shade(GLOVE, &bubble, &ell(11.0 + r, y + 15.0, r * 0.4, r * 0.3));
    } else if blind {
        let m = p.sh1(MOUTH, 2.0, ell(0.0, y + 33.0, 10.0, 7.0));
        p.shade(GLOVE, &m, &rr(-5.0, y + 24.0, 10.0, 8.0, 1.0));
    } else {
        p.line(
            &[(-10.0, y + 32.0), (0.0, y + 35.0), (10.0, y + 32.0)],
            2.6,
            INK,
        );
        p.sh1(GLOVE, 1.6, rr(-5.0, y + 33.0, 10.0, 8.0, 1.4));
        p.line(&[(0.0, y + 34.0), (0.0, y + 40.0)], 1.4, INK);
    }
    let nose = p.sh1(NOSE, 2.4, ell(0.0, y + 17.0 + sniff, 14.0, 11.0));
    p.shade(NOSE_S, &nose, &ell(4.0, y + 23.0 + sniff, 12.0, 5.4));
    p.fill(GLOVE, &ell(-4.6, y + 13.0 + sniff, 3.4, 2.2));
    let askew = match act {
        Brutal::Doze => 0.22,
        Brutal::Beaten => 0.5,
        _ if blind => -0.28,
        _ => 0.0,
    };
    let tips = if act == Brutal::Doze { 14.0 } else { 0.0 };
    cap(p, vec2(askew * 26.0, -74.0 + tips), askew, 1.0);
}

/// On his way under the ground: a long heap with a cap on it, or, beaten, a small flag.
fn burrows(p: &mut Pen, act: Brutal, walked: f32, stride: Vec2) {
    let way = if stride.length() > 8.0 {
        stride.normalized()
    } else {
        Vec2::ZERO
    };
    for i in (1..6).rev() {
        // the furrow behind him settles again
        let back = way * -(i as f32 * 25.0 + walked.fract() * 20.0);
        let r = 26.0 - i as f32 * 4.0;
        let hump = p.sh1(
            Color::hex(0x63463c),
            2.0,
            ell(back.x, back.y * 0.85, r * 1.25, r * 0.55),
        );
        p.shade(
            Color::hex(0x8a6655),
            &hump,
            &ell(back.x - 4.0, back.y * 0.85 - r * 0.24, r * 0.8, r * 0.24),
        );
    }
    let jog = trig::sin(walked * TAU).abs() * 5.0;
    if act == Brutal::Sulk {
        p.at(
            4.0,
            -24.0 - jog,
            trig::sin(p.t * 6.0) * 0.12,
            1.0,
            1.0,
            |p| {
                p.line(&[(0.0, 8.0), (0.0, -52.0)], 7.0, INK);
                p.line(&[(0.0, 8.0), (0.0, -52.0)], 3.2, WOOD);
                let flap = trig::sin(p.t * 9.0) * 4.0;
                p.sh1(
                    GLOVE,
                    2.2,
                    blob(
                        &[
                            (0.0, -52.0),
                            (34.0, -48.0 + flap),
                            (32.0, -25.0 + flap),
                            (0.0, -27.0),
                        ],
                        0.07,
                    ),
                );
            },
        );
    } else {
        cap(
            p,
            vec2(0.0, -29.0 - jog),
            trig::sin(walked * TAU) * 0.12 + way.x * 0.12,
            0.9,
        );
    }
    mound(p, 47.0, 32.0 + jog, 0.5, 5);
}

/// The toad, facing you. `reach` is her tongue's end from her foot while it is out, `lash`
/// whether this blow is with it, and `high` how far she is off the ground, all as she is drawn.
pub struct Toad {
    pub act: Brutal,
    pub u: f32,
    pub lash: bool,
    pub reach: Vec2,
    pub high: f32,
    /// The way she is after somebody.
    pub way: f32,
}

pub fn toad(p: &mut Pen, o: &Toad) {
    let t = p.t;
    let b = bounce(t * 0.5);
    let (act, u) = (o.act, o.u);
    let leaps = act == Brutal::Swipe && !o.lash;
    let lashes = act == Brutal::Swipe && o.lash;
    let hop = act == Brutal::Sulk;
    let air = ease(o.high / 34.0);
    // how wide and how tall she is just now, and how far she leans to a side
    let [wide, tall, lean] = match act {
        Brutal::Doze => {
            let breath = trig::sin(t * 1.5);
            [1.0 + breath * 0.03, 0.94 + breath * 0.04, 0.0]
        }
        Brutal::Roar => keys(
            u,
            &[
                (0.0, [1.0, 1.0, 0.0]),
                (0.25, [1.12, 0.82, 0.0]),
                (0.42, [0.96, 1.12, 0.0]),
                (0.82, [0.98, 1.08, 0.0]),
                (1.0, [1.0, 1.0, 0.0]),
            ],
        ),
        _ if leaps => keys(
            u,
            &[
                (0.0, [1.0, 1.0, 0.0]),
                (LIFTS * 0.8, [1.2, 0.68, 0.0]),
                (LIFTS + 0.05, [0.84, 1.2, o.way * 0.14]),
                (LANDS - 0.03, [0.9, 1.1, o.way * -0.1]),
                (LANDS + 0.05, [1.42, 0.46, 0.0]),
                (1.0, [1.32, 0.56, 0.0]),
            ],
        ),
        _ if lashes => keys(
            u,
            &[
                (0.0, [1.0, 1.0, 0.0]),
                (LANDS * 0.8, [1.08, 0.92, o.way * -0.13]),
                (LANDS + 0.04, [0.97, 1.02, o.way * 0.16]),
                (1.0, [1.0, 0.98, o.way * 0.1]),
            ],
        ),
        Brutal::Winded if o.lash => {
            let pull = trig::sin(t * 12.0) * 0.03;
            [1.0 - pull, 0.98 + pull, o.way * (-0.09 + pull)]
        }
        Brutal::Winded => {
            let back = ease((u - 0.86) / 0.14);
            [1.32 - 0.32 * back, 0.56 + 0.44 * back + b * 0.012, 0.0]
        }
        Brutal::Reel => keys(
            u,
            &[
                (0.0, [1.0, 1.0, 0.0]),
                (0.2, [1.16, 0.8, -0.16]),
                (0.5, [0.94, 1.08, 0.1]),
                (1.0, [1.0, 1.0, 0.0]),
            ],
        ),
        Brutal::Beaten => [1.14, 0.8 + b * 0.01, trig::sin(t * 2.6) * 0.05],
        _ => [
            1.0 - air * 0.05 + b * 0.01,
            1.0 + air * 0.08 + b * 0.015,
            0.0,
        ],
    };
    let flop = act == Brutal::Winded && !o.lash && u < 0.9 || leaps && u > LANDS;
    let small = (1.0 - o.high / 420.0).clamp(0.5, 1.0);
    p.shadow(0.0, 2.0, 82.0 * small * wide.min(1.2), 19.0 * small);
    if leaps && u > LANDS && u < 0.92 {
        // the ring of water she throws up
        let k = (u - LANDS) / (0.92 - LANDS);
        for i in 0..11 {
            let (s, c) = trig::sin_cos(i as f32 * TAU / 11.0);
            let far = 76.0 + k * 56.0;
            let up = trig::sin(k * PI) * (30.0 + hash(i, 91) * 30.0);
            p.sh1(
                WATER,
                2.0,
                ell(c * far, s * far * 0.42 - up, 6.0 - k * 2.0, 8.0 - k * 2.0),
            );
        }
    }
    p.at(0.0, -o.high, 0.0, 1.0, 1.0, |p| {
        // the hind legs: folded at her sides, trailing in the air, or flat out
        for f in [-1.0, 1.0] {
            let hip = vec2(f * 44.0 * wide, -26.0 * tall);
            let (knee, foot) = if flop {
                (vec2(f * 96.0, -18.0), vec2(f * 116.0, 6.0))
            } else {
                (
                    vec2(f * (82.0 - air * 26.0), -40.0 + air * 34.0),
                    vec2(f * (66.0 - air * 12.0), -3.0 + air * 44.0),
                )
            };
            let leg = spline(&spline(&[hip, knee, foot]));
            p.path(&leg, 30.0, INK);
            p.path(&leg, 24.0, HIDE_S);
            for i in [-1.0, 0.0, 1.0] {
                let toe = foot + vec2(f * 5.0 + i * 12.0, 3.0 + air * 6.0);
                p.sh1(HIDE, 2.2, ell(toe.x, toe.y, 8.0, 5.6));
            }
        }
        p.at(0.0, 0.0, lean, wide, tall, |p| {
            body(p, o, flop);
        });
        // short arms, planted before her
        for f in [-1.0, 1.0] {
            let from = vec2(f * 34.0 * wide, -34.0 * tall);
            let hand = if flop {
                vec2(f * 74.0, 12.0)
            } else if act == Brutal::Beaten {
                vec2(f * 40.0, 4.0)
            } else {
                vec2(f * (27.0 + air * 34.0), 5.0 - air * 40.0)
            };
            let elbow = (from + hand) * 0.5 + vec2(f * 13.0, 0.0);
            let arm = spline(&spline(&[from, elbow, hand]));
            p.path(&arm, 19.0, INK);
            p.path(&arm, 13.6, HIDE);
            for i in [-1.0, 0.0, 1.0] {
                p.sh1(HIDE_L, 2.0, ell(hand.x + i * 9.0, hand.y + 3.0, 6.6, 5.2));
            }
        }
        if hop {
            // her duck comes along
            p.at(74.0, -44.0, trig::sin(t * 6.0) * 0.1, 0.9, 0.9, duck);
        }
    });
    if act == Brutal::Doze {
        snores(p, vec2(52.0, -122.0));
    }
    if act == Brutal::Winded && u < 0.84 {
        sweat(p, vec2(0.0, if o.lash { -132.0 } else { -92.0 }), 56.0);
    }
    if act == Brutal::Beaten || act == Brutal::Reel || flop {
        let y = if flop { -92.0 } else { -146.0 };
        dizzy(p, vec2(0.0, y), 46.0, 8.0, 0.0);
    }
}

fn body(p: &mut Pen, o: &Toad, flop: bool) {
    let t = p.t;
    let (act, u) = (o.act, o.u);
    let roar = act == Brutal::Roar && (0.36..0.85).contains(&u);
    let upset = flop || matches!(act, Brutal::Beaten | Brutal::Reel);
    let lashed = o.lash && (act == Brutal::Swipe && u > LANDS - 0.05 || act == Brutal::Winded);
    // the domes her eyes sit in
    for f in [-1.0, 1.0] {
        let dome = p.sh1(HIDE, 2.8, ell(f * 33.0, -101.0, 21.0, 20.0));
        p.shade(HIDE_S, &dome, &ell(f * 33.0 + 10.0, -92.0, 15.0, 17.0));
    }
    let out = p.sh1(
        HIDE,
        3.0,
        blob(
            &[
                (-60.0, 2.0),
                (-70.0, -34.0),
                (-58.0, -72.0),
                (-34.0, -98.0),
                (0.0, -102.0),
                (34.0, -98.0),
                (58.0, -72.0),
                (70.0, -34.0),
                (60.0, 2.0),
                (0.0, 11.0),
            ],
            0.16,
        ),
    );
    p.shade(HIDE_S, &out, &ell_r(60.0, -24.0, 24.0, 58.0, 0.2));
    let front = p.sh1(
        BELLY,
        2.0,
        blob(
            &[
                (-38.0, 4.0),
                (-45.0, -26.0),
                (-30.0, -52.0),
                (0.0, -57.0),
                (30.0, -52.0),
                (45.0, -26.0),
                (38.0, 4.0),
                (0.0, 9.0),
            ],
            0.16,
        ),
    );
    p.shade(BELLY_S, &front, &ell(10.0, 6.0, 42.0, 14.0));
    for y in [-14.0, -30.0] {
        p.path(
            &spline(&[
                vec2(-24.0, y - 2.0),
                vec2(0.0, y + 4.0),
                vec2(24.0, y - 2.0),
            ]),
            2.0,
            BELLY_S,
        );
    }
    // warts
    for (x, y, r) in [
        (-55.0, -52.0, 5.0),
        (-47.0, -66.0, 3.4),
        (54.0, -58.0, 4.6),
        (61.0, -42.0, 3.4),
        (-62.0, -34.0, 3.4),
    ] {
        p.fill(HIDE_L, &ell(x, y, r * 1.1, r));
    }
    // pearls
    for i in 0..9 {
        let a = i as f32 / 8.0 * 2.0 - 1.0;
        let at = vec2(a * 41.0, -60.0 + (1.0 - a * a) * 13.0);
        p.sh1(GLOVE, 1.7, ell(at.x, at.y, 4.6, 4.6));
    }
    // the throat, which swells before she sings
    if roar {
        let k = 1.0 + trig::sin(t * 30.0) * 0.05;
        let sac = p.sh1(HIDE_L, 2.6, ell(0.0, -48.0, 40.0 * k, 25.0 * k));
        p.shade(HIDE, &sac, &ell(10.0, -34.0, 34.0, 13.0));
        p.fill(GLOVE, &ell_r(-18.0, -57.0, 7.0, 4.0, -0.5));
    }
    // a mouth from one side to the other
    if roar || act == Brutal::Swipe && !upset {
        let gape = if roar { 13.0 } else { 9.0 };
        let m = p.sh1(MOUTH, 2.6, ell(0.0, -72.0, 38.0, gape));
        p.shade(LICK, &m, &ell(0.0, -64.0, 26.0, gape * 0.6));
    } else if lashed {
        let m = p.sh1(MOUTH, 2.6, ell(0.0, -71.0, 27.0, 10.0));
        p.shade(LICK, &m, &ell(0.0, -66.0, 18.0, 6.0));
    } else if upset {
        p.path(
            &spline(&[
                vec2(-36.0, -72.0),
                vec2(-17.0, -77.0),
                vec2(0.0, -71.0),
                vec2(17.0, -77.0),
                vec2(36.0, -72.0),
            ]),
            3.4,
            INK,
        );
        let l = p.sh1(
            LICK,
            2.2,
            blob(
                &[
                    (10.0, -73.0),
                    (28.0, -74.0),
                    (30.0, -52.0),
                    (20.0, -45.0),
                    (11.0, -53.0),
                ],
                0.15,
            ),
        );
        p.shade(LICK_S, &l, &ell(24.0, -48.0, 9.0, 8.0));
    } else {
        let down = if act == Brutal::Sulk { 5.0 } else { -4.0 };
        p.path(
            &spline(&[
                vec2(-42.0, -74.0 - down * 0.4),
                vec2(0.0, -70.0 - down),
                vec2(42.0, -74.0 - down * 0.4),
            ]),
            3.6,
            INK,
        );
        // painted lips
        p.path(
            &spline(&[
                vec2(-15.0, -70.6 - down),
                vec2(0.0, -67.0 - down),
                vec2(15.0, -70.6 - down),
            ]),
            3.4,
            BATH_S,
        );
    }
    for x in [-6.0, 6.0] {
        p.fill(INK, &ell(x, -87.0, 2.0, 1.5));
    }
    for f in [-1.0, 1.0] {
        let x = f * 33.0;
        if upset {
            p.sh1(GLOVE, 2.0, ell(x, -103.0, 14.0, 13.0));
            crate::pest_art::crosses(p, x, -103.0, 5.6);
            continue;
        }
        if act == Brutal::Doze {
            let lid = p.sh1(HIDE_L, 2.2, ell(x, -103.0, 15.0, 13.0));
            p.shade(HIDE, &lid, &ell(x, -96.0, 16.0, 9.0));
            p.path(
                &spline(&[
                    vec2(x - 14.0, -101.0),
                    vec2(x, -95.0),
                    vec2(x + 14.0, -101.0),
                ]),
                3.2,
                INK,
            );
            for k in [-1.0, 0.0, 1.0] {
                p.path(
                    &[vec2(x + k * 8.0, -96.0), vec2(x + k * 11.0, -90.0)],
                    2.2,
                    INK,
                );
            }
            continue;
        }
        let wide = act == Brutal::Swipe || roar;
        p.eye_ink(
            x,
            -103.0,
            14.0,
            if wide { 14.6 } else { 13.0 },
            (o.way * 0.7, 0.35),
            if wide { 1.0 } else { blink(t, 21) * 0.92 },
            2.2,
        );
        if !wide {
            // a heavy lid, and lashes at the end of it
            p.path(
                &spline(&[
                    vec2(x - 15.0, -107.0),
                    vec2(x, -112.0),
                    vec2(x + 15.0, -107.0),
                ]),
                6.0,
                HIDE_S,
            );
        }
        for k in [0.0, 1.0] {
            let from = vec2(x + f * (12.0 + k), -110.0 + k * 5.0);
            p.path(&[from, from + vec2(f * 8.0, -5.0 + k * 3.0)], 2.6, INK);
        }
    }
    // her bath cap
    let slip = if upset { 0.24 } else { 0.0 };
    p.at(slip * 30.0, -108.0, slip, 1.0, 1.0, |p| {
        let top = p.sh1(
            BATH,
            2.6,
            blob(
                &[
                    (-23.0, 0.0),
                    (-27.0, -17.0),
                    (-15.0, -32.0),
                    (15.0, -32.0),
                    (27.0, -17.0),
                    (23.0, 0.0),
                    (0.0, 4.0),
                ],
                0.16,
            ),
        );
        p.shade(BATH_S, &top, &ell_r(19.0, -10.0, 9.0, 20.0, 0.2));
        for (x, y) in [(-13.0, -20.0), (2.0, -25.0), (-3.0, -11.0), (14.0, -15.0)] {
            p.shade(GLOVE, &top, &ell(x, y, 3.6, 3.4));
        }
        for i in 0..6 {
            let x = (i as f32 - 2.5) * 9.4;
            p.sh1(BATH, 1.8, ell(x, 1.0, 6.0, 4.6));
        }
    });
    if lashed {
        tongue(p, o);
    }
}

/// Out of her mouth, and on the ground at its end. She pulls, and it stays where it is.
fn tongue(p: &mut Pen, o: &Toad) {
    let t = p.t;
    let mouth = vec2(0.0, -68.0);
    // out in no time, and back at the end
    let far = if o.act == Brutal::Swipe {
        ease((o.u - LANDS + 0.05) / 0.07)
    } else {
        1.0 - ease((o.u - 0.84) / 0.12)
    };
    if far <= 0.02 {
        return;
    }
    let end = mouth + (o.reach - mouth) * far;
    let e = end - mouth;
    let side = vec2(-e.y, e.x).normalized();
    let taut = if o.act == Brutal::Winded { 5.0 } else { 2.0 };
    let line: Vec<Vec2> = (0..=12)
        .map(|i| {
            let k = i as f32 / 12.0;
            let wave = trig::sin(k * PI * 2.0 + t * 26.0) * trig::sin(k * PI) * taut;
            mouth + e * k + side * wave + vec2(0.0, trig::sin(k * PI) * 9.0)
        })
        .collect();
    p.path(&line, 22.0, INK);
    p.path(&line, 16.4, LICK);
    p.path(&line, 4.0, LICK_S);
    let tip = p.sh1(LICK, 2.8, ell(end.x, end.y, 22.0, 13.0));
    p.shade(LICK_S, &tip, &ell(end.x + 5.0, end.y + 6.0, 18.0, 6.6));
    p.fill(GLOVE, &ell_r(end.x - 7.0, end.y - 4.0, 5.0, 2.4, -0.3));
}

/// A rubber duck.
pub fn duck(p: &mut Pen) {
    let body = p.sh1(
        GOLD_L,
        2.2,
        blob(
            &[
                (-20.0, -10.0),
                (-9.0, -9.0),
                (4.0, -8.0),
                (15.0, -5.0),
                (13.0, 6.0),
                (0.0, 10.0),
                (-14.0, 7.0),
            ],
            0.16,
        ),
    );
    p.shade(GOLD, &body, &ell(2.0, 8.0, 16.0, 6.0));
    p.sh1(GOLD, 1.8, ell_r(-3.0, -1.0, 7.0, 4.4, -0.3));
    p.sh1(
        FLAME,
        1.8,
        blob(&[(15.0, -18.0), (25.0, -15.0), (15.0, -11.0)], 0.1),
    );
    let head = p.sh1(GOLD_L, 2.2, ell(9.0, -17.0, 9.4, 9.0));
    p.shade(GOLD, &head, &ell(12.0, -11.0, 8.0, 4.0));
    p.fill(INK, &ell(11.0, -19.0, 2.0, 2.6));
}
