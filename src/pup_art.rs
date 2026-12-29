//! The rocket's pups as they are drawn: the figure, its landing ring, and how it comes and goes
//! on the farm.

use crate::pen::{pal::*, *};
use crate::place_art::billows;
use crate::pups::{At, Doing, FILLED, LOADS, PUPS};
use crate::robot_art::crate_of;
use crate::{Crop, Fly, Mote, RING, World};
use engine::prelude::*;
use std::f32::consts::PI;

/// The color of each one's nose and fins, its ring, and its route on the map.
pub const COATS: [Color; PUPS] = [RED, TEAL, PLUM, GOLD];

/// How a pup holds itself.
#[derive(Clone, Copy)]
pub struct Pose {
    pub coat: Color,
    pub load: Option<(Crop, u32)>,
    /// How long its flame is, 0 to 1.
    pub burn: f32,
    /// Stretched or squashed, from its feet.
    pub tall: f32,
    pub asleep: bool,
    /// It would like to be told where to.
    pub asks: bool,
    /// Just down with a load, 1 to 0.
    pub glad: f32,
    pub look: (f32, f32),
    pub seed: u32,
}

impl Pose {
    pub const STILL: Pose = Pose {
        coat: RED,
        load: None,
        burn: 0.0,
        tall: 1.0,
        asleep: false,
        asks: false,
        glad: 0.0,
        look: (0.2, 0.1),
        seed: 0,
    };
}

/// A pup on its ring, or in the air: about its feet, nose up.
pub fn pup(p: &mut Pen, o: &Pose) {
    let (t, seed) = (p.t, o.seed as f32 * 1.7);
    let flies = o.burn > 0.0;
    let hum = if flies {
        trig::sin(t * 40.0 + seed) * 0.012
    } else if o.asleep {
        trig::sin(t * 1.6 + seed) * 0.03
    } else {
        bounce(t * 0.9 + seed) * 0.03
    };
    let hop = if o.glad > 0.0 {
        trig::sin(o.glad * PI * 3.0).abs() * 9.0 * o.glad
    } else {
        0.0
    };
    if !flies {
        p.shadow(2.0, 0.0, 24.0 - hop * 0.6, 6.0);
    }
    if flies {
        let s = o.burn * (1.0 + trig::sin(t * 50.0 + seed) * 0.14);
        let lick = trig::sin(t * 31.0 + seed) * 2.4;
        for (color, w, long) in [(FLAME, 9.0, 34.0), (FLAME_L, 4.4, 19.0)] {
            let out = blob(
                &[
                    (-w, -9.0),
                    (0.0, -12.0),
                    (w, -9.0),
                    (w * 0.8 + lick * 0.3, long * 0.4 * s),
                    (lick, long * s),
                    (-w * 0.8 + lick * 0.3, long * 0.4 * s),
                ],
                0.17,
            );
            if color == FLAME {
                p.sh1(color, 2.0, out);
            } else {
                p.fill(color, &out);
            }
        }
    }
    let tall = o.tall + hum;
    p.at(0.0, -hop, 0.0, 1.0 + (1.0 - tall) * 0.7, tall, |p| {
        // the far arm goes behind it, unless both hands are full
        if o.load.is_none() {
            arm(p, o, -1.0);
        }
        for f in [-1.0, 1.0] {
            let out = f * (1.0 - o.tall) * 12.0;
            p.sh1(
                o.coat,
                2.2,
                blob(
                    &[
                        (f * 12.0, -27.0),
                        (f * 21.0, -18.0),
                        (f * 26.0 + out, -4.0),
                        (f * 24.0 + out, 0.0),
                        (f * 15.0 + out, -1.0),
                        (f * 10.0, -9.0),
                    ],
                    0.14,
                ),
            );
        }
        let hull = p.sh1(
            CREAM,
            2.4,
            blob(
                &[
                    (-12.0, -5.0),
                    (-20.0, -21.0),
                    (-19.0, -41.0),
                    (-10.0, -58.0),
                    (0.0, -65.0),
                    (10.0, -58.0),
                    (19.0, -41.0),
                    (20.0, -21.0),
                    (12.0, -5.0),
                    (0.0, -3.0),
                ],
                0.16,
            ),
        );
        p.shade(GLOVE_S, &hull, &rr(12.0, -52.0, 16.0, 50.0, 0.0));
        p.shade(o.coat, &hull, &rr(-30.0, -80.0, 60.0, 29.0, 0.0));
        p.line(&[(-15.5, -51.0), (0.0, -49.0), (15.5, -51.0)], 2.2, INK);
        // the ball on its nose, as its mother's
        let nod = trig::sin(t * 5.0 + seed) * if flies { 2.0 } else { 0.7 };
        p.line(&[(0.0, -65.0), (nod, -72.0)], 2.8, INK);
        p.sh1(GOLD, 1.8, ell(nod, -74.0, 3.4, 3.4));
        let open = if o.asleep { 0.0 } else { blink(t, o.seed + 7) };
        p.eye(-5.4, -38.0, 5.2, 7.4, o.look, open);
        p.eye(6.6, -38.0, 4.9, 7.2, o.look, open);
        if o.asleep {
            p.oh(0.8, -28.6, 4.0, 1.4);
        } else if o.asks {
            p.smile(0.8, -26.0, 4.0, -1.6);
        } else if o.glad > 0.0 || flies {
            p.grin(0.8, -28.4, 6.0, 3.0);
        } else {
            p.smile(0.8, -27.4, 5.0, 2.6);
        }
        if let Some((crop, n)) = o.load {
            // on the ground it stands before its feet, and in the air it hangs from its gloves
            let y = if flies { 13.0 } else { 3.0 };
            p.at(0.0, y, trig::sin(t * 3.0 + seed) * 0.03, 0.8, 0.8, |p| {
                crate_of(p, Some(crop), n, WOOD)
            });
        }
        if o.load.is_some() {
            arm(p, o, -1.0);
        }
        arm(p, o, 1.0);
    });
}

fn arm(p: &mut Pen, o: &Pose, f: f32) {
    let t = p.t + o.seed as f32;
    let flies = o.burn > 0.0;
    let (x, y, turn, hand) = if o.load.is_some() {
        let y = if flies { 6.0 } else { -4.0 };
        (f * 14.5, y, PI / 2.0 + f * 0.9, Hand::Hold)
    } else if o.glad > 0.0 {
        let sway = trig::sin(t * 14.0) * 3.0;
        (f * 30.0 + sway, -54.0, -PI / 2.0 + f * 0.4, Hand::Open)
    } else if o.asks && f > 0.0 {
        let sway = trig::sin(t * 7.0) * 4.0;
        (30.0 + sway, -52.0, -PI / 2.0 + 0.3, Hand::Open)
    } else if flies {
        // arms back, as whoever flies fast
        (f * 28.0, -9.0, PI / 2.0 - f * 0.5, Hand::Fist)
    } else {
        let sway = trig::sin(t * 2.0 + f) * 1.2;
        (
            f * 27.0,
            if o.asleep { -4.0 } else { -13.0 } + sway,
            PI / 2.0 - f * 0.25,
            Hand::Open,
        )
    };
    let least = if o.load.is_some() { 31.0 } else { 20.0 };
    let long = vec2(x - f * 18.0, y + 27.0).length().max(least);
    p.hose((f * 18.0, -27.0), (x, y), long, -f, 4.2, None);
    p.glove(x, y, turn, 0.62, f < 0.0, hand, GLOVE);
}

/// The rings they come down on, painted on a slab. One that nobody has come to yet is bare.
pub fn rings(p: &mut Pen, came: usize) {
    // the slab is made longer for the fourth
    let n = came.max(FILLED);
    let wide = RING * n as f32;
    p.sh1(
        STEEL,
        2.2,
        rr(-RING * 1.5 - 4.0, -18.0, wide + 8.0, 38.0, 17.0),
    );
    p.fill(
        Color::hex(0xc4c5c0),
        &rr(-RING * 1.5 - 2.0, -17.0, wide + 4.0, 31.0, 15.0),
    );
    for (i, &coat) in COATS.iter().enumerate().take(n) {
        let x = (i as f32 - 1.0) * RING;
        let color = if i < came { coat } else { STEEL };
        p.fill(color, &ell(x, -1.0, 18.0, 10.5));
        p.fill(CREAM, &ell(x, -1.0, 13.0, 7.2));
        p.fill(color, &ell(x, -1.0, 6.0, 3.2));
    }
}

/// How high over its ring a pup is, on the planet the farmer is on: none if it is elsewhere, or
/// too high to be seen.
pub fn height(w: &World, i: usize) -> Option<f32> {
    let up = match w.pups[i].at {
        At::Down { planet } => return (planet == w.planet).then_some(0.0),
        At::Up { from, gone, .. } if from == w.planet => {
            let s = gone.saturating_sub(COUNTS) as f32 / 60.0;
            s * s * 190.0
        }
        At::Up { to, gone, .. } if to == w.planet => {
            let u = w.crossing().saturating_sub(gone) as f32 / 110.0;
            u * u * 640.0
        }
        At::Up { .. } => return None,
    };
    (up < 900.0).then_some(up)
}

/// Steps it crouches before it goes.
const COUNTS: u32 = 20;

/// How a pup looks as it stands, leaves or lands here.
fn pose(w: &World, i: usize, up: f32) -> Pose {
    let pup = &w.pups[i];
    let does = w.pup_does(i);
    let (flies, tall) = match pup.at {
        At::Down { .. } => {
            // it gives as it comes down, and as each crop drops in
            let sat = pup.sat as f32 / 60.0;
            let came = if pup.brought > 0 {
                wobble(sat / 0.6, 1.5)
            } else {
                0.0
            };
            (false, 1.0 - came * 0.16)
        }
        At::Up { from, gone, .. } if from == w.planet => {
            let k = keys(
                gone as f32,
                &[
                    (0.0, [1.0]),
                    (12.0, [0.78]),
                    (COUNTS as f32, [0.78]),
                    (COUNTS as f32 + 10.0, [1.2]),
                    (COUNTS as f32 + 50.0, [1.06]),
                ],
            );
            (gone > 8, k[0])
        }
        At::Up { .. } => (true, 1.04),
    };
    // what is still in the air is not aboard yet
    let late =
        |fx: &&crate::Fx| matches!(fx.mote, Mote::Crop { to: Fly::Pup(k), .. } if k == i as u32);
    let coming = w.fx.iter().filter(late).count() as u32;
    let n = pup.aboard();
    let shown = if pup.sat < LOADS {
        n.min(6).saturating_sub(coming)
    } else {
        n
    };
    let e = w
        .globe()
        .delta(w.ring(i), w.farmer.pos + vec2(0.0, -40.0))
        .normalized();
    Pose {
        coat: COATS[i],
        load: pup.shows().filter(|_| shown > 0).map(|crop| (crop, shown)),
        burn: if !flies {
            0.0
        } else {
            ease((up + 14.0) / 60.0).max(0.25)
        },
        tall,
        asleep: does == Doing::Rests,
        asks: does == Doing::NoRoute,
        glad: if pup.brought > 0 && pup.sat < 40 && up <= 0.0 && n == 0 {
            1.0 - pup.sat as f32 / 40.0
        } else {
            0.0
        },
        look: (e.x * 0.8, e.y * 0.8),
        seed: i as u32,
    }
}

/// A pup on the farm, its ring's middle at `q` on the screen.
pub fn on_farm(w: &World, p: &mut Pen, q: Vec2, i: usize) {
    let Some(up) = height(w, i) else { return };
    let pose = pose(w, i, up);
    let gone = match w.pups[i].at {
        At::Up { from, gone, .. } if from == w.planet => Some(gone),
        _ => None,
    };
    if up > 0.0 {
        // its shadow stays below, and grows faint
        let k = 1.0 - (up / 500.0).min(1.0);
        p.fill_a(INK, 0.2 * k, &ell(q.x, q.y, 24.0 * k, 6.0 * k));
    }
    if let Some(gone) = gone {
        p.at(q.x, q.y, 0.0, 0.34, 0.34, |p| {
            crate::view::trail(p, Vec2::ZERO, gone, up / 0.34)
        });
    }
    p.tag("pup", i as u32)
        .at(q.x, q.y - up, 0.0, 1.0, 1.0, |p| pup(p, &pose));
    // the clouds as it goes, and as it comes down
    let u = match w.pups[i].at {
        At::Up { .. } if gone.is_some() => gone.map(|g| g as f32 / 130.0),
        At::Up { gone, .. } => {
            let left = w.crossing().saturating_sub(gone);
            (left < 16).then(|| 0.1 + (16 - left) as f32 / 110.0)
        }
        At::Down { .. } if w.pups[i].brought > 0 || w.pups[i].on => {
            (w.pups[i].aboard() == 0).then(|| 0.25 + w.pups[i].sat as f32 / 90.0)
        }
        At::Down { .. } => None,
    };
    if let Some(u) = u {
        p.at(q.x, q.y + 3.0, 0.0, 0.36, 0.36, |p| billows(p, u));
    }
}

/// What one says when the farmer is near.
pub fn says(does: Doing) -> Option<&'static str> {
    use crate::pups::Waits;
    Some(match does {
        Doing::NoRoute => "Where to?",
        Doing::Waits(Waits::Empty) => "Nothing to load",
        Doing::Waits(Waits::Short { .. }) => "Not a full load yet",
        Doing::Waits(Waits::Enough) => "There's enough there",
        Doing::Waits(Waits::NobodyAsks) => "Nobody asks for any",
        Doing::Rests | Doing::Loads | Doing::Flies | Doing::FliesBack => return None,
    })
}
