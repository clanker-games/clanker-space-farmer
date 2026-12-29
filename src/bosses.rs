//! Who sleeps in the caves of the larger planets, but for the moth (`moth.rs`): a mole who goes under the ground and comes
//! up where you stood, and a toad who jumps there or lashes out with her tongue. They wake, tire
//! and are beaten as the brute is (`den.rs`), and as with him, whoever steps aside in time has
//! them where every hit counts for two. Nothing here draws from `World::rng`.

use crate::cave;
use crate::den::{Den, Foe, Mark, apart, within};
use crate::later_art::Brutal;
use crate::planet::{DARK, DRY, MAIN};
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Boss {
    #[default]
    Brute,
    Mole,
    Toad,
    Moth,
}

/// Whose cave a planet's is.
pub fn boss(planet: u32) -> Boss {
    match planet {
        MAIN => Boss::Mole,
        DRY => Boss::Toad,
        DARK => Boss::Moth,
        _ => Boss::Brute,
    }
}

/// How far about him the mole comes up, and about her the toad comes down.
const UP: Vec2 = vec2(84.0, 52.0);
const DOWN: Vec2 = vec2(112.0, 68.0);
/// How far the toad's tongue reaches, and how wide it is.
const TONGUE: f32 = 340.0;
const THICK: f32 = 30.0;
/// How far she jumps at once.
const LEAP: f32 = 430.0;
/// When in a strike the blow falls.
pub const LANDS: f32 = 0.6;
/// When in a leap she leaves the ground.
pub const LIFTS: f32 = 0.3;

/// How far somebody is off the line of the tongue, as the ground lies.
fn off_line(from: Vec2, to: Vec2, at: Vec2) -> f32 {
    let flat = |q: Vec2| vec2(q.x, q.y * 1.5);
    let (a, b, q) = (flat(from), flat(to), flat(at));
    let way = b - a;
    let k = ((q - a).dot(way) / way.dot(way).max(0.001)).clamp(0.0, 1.0);
    (a + way * k).distance(q)
}

impl Foe {
    /// Under the ground, or up in the air: nobody gets at him.
    pub fn hidden(&self) -> bool {
        match self.who {
            Boss::Brute => false,
            Boss::Mole => match self.act {
                Brutal::Stomp => true,
                Brutal::Sulk => true,
                Brutal::Swipe => !self.landed,
                _ => false,
            },
            Boss::Toad => self.high > 30.0,
            // while she whistles through her teeth or reels she can be got at
            Boss::Moth => self.high > 44.0 && self.act != Brutal::Roar,
        }
    }

    /// Where something that runs along the ground, or blows out of it, gets at him.
    pub fn on_the_ground(&self) -> bool {
        !self.hidden()
    }

    /// The way out of a blow that is coming, for somebody who stands there.
    pub fn threat(&self, at: Vec2) -> Option<Vec2> {
        if self.act != Brutal::Swipe || self.landed {
            return None;
        }
        let clear = |middle: Vec2, r: Vec2| {
            within(at, middle, r).then(|| {
                let e = at - middle;
                let e = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
                vec2(e.x, e.y * 1.8).normalized()
            })
        };
        match self.who {
            Boss::Brute => clear(self.pos + vec2(-self.side * 30.0, 12.0), vec2(142.0, 88.0)),
            Boss::Mole => clear(self.aim, UP * 1.3),
            Boss::Toad if self.lash => {
                if off_line(self.pos, self.aim, at) > THICK + 26.0 {
                    return None;
                }
                let way = (self.aim - self.pos).normalized();
                let side = vec2(-way.y, way.x);
                let e = at - self.pos;
                Some(side * if e.dot(side) < 0.0 { -1.0 } else { 1.0 })
            }
            Boss::Toad => clear(self.aim, DOWN * 1.25),
            // her wings hurt nobody
            Boss::Moth if self.lash => None,
            Boss::Moth => clear(self.aim, crate::moth::WINGS * 1.25),
        }
    }
}

impl World {
    /// The way out of whatever is about to hit somebody who stands there on the farmer's floor:
    /// the cart, a spout or a blow. For a bot, and for the robots.
    pub fn hazard(&self, at: Vec2) -> Option<Vec2> {
        let den = self.den.as_ref()?;
        self.hazard_in(den, at)
    }

    pub(crate) fn hazard_in(&self, den: &Den, at: Vec2) -> Option<Vec2> {
        den.foe
            .as_ref()
            .and_then(|foe| foe.threat(at))
            .or_else(|| self.off_the_rails(at, 0.75))
            .or_else(|| self.off_the_spout(den, at))
    }

    /// Something larger than anybody's blow gets him: so many hits at once, and he lies there
    /// for so many seconds more than he would.
    pub(crate) fn batter(&mut self, den: &mut Den, n: u32, holds: f32, events: &mut Vec<Event>) {
        let half = self.brute_hits(den.floor) / 2;
        let Some(foe) = den.foe.as_mut() else { return };
        foe.left = foe.left.saturating_sub(n);
        foe.stung = 0.0;
        foe.high = 0.0;
        foe.took = 0;
        let (x, y) = (foe.pos.x, foe.pos.y);
        events.push(Event::Bonked { hard: true, x, y });
        if foe.left == 0 {
            foe.begin(Brutal::Beaten);
            events.push(Event::Beaten { x, y });
            self.clear_floor(den, events);
            return;
        }
        // he has no breath left to be angry with
        foe.mad |= foe.left <= half;
        foe.begin(Brutal::Winded);
        foe.landed = true;
        foe.held = holds;
        den.stars(vec2(x, y - 60.0), 9, 1.0);
    }

    /// What the mole and the toad do otherwise than the brute. Whether it was one of those.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_other(
        &mut self,
        den: &mut Den,
        foe: &mut Foe,
        plan: &'static [&'static str],
        marks: &[Mark],
        near: Option<Vec2>,
        over: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        match foe.who {
            Boss::Brute => false,
            Boss::Mole => self.step_mole(den, foe, plan, marks, near, over, events),
            Boss::Toad => self.step_toad(den, foe, plan, marks, near, over, events),
            Boss::Moth => self.step_moth(den, foe, plan, marks, near, over, events),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn step_mole(
        &mut self,
        den: &mut Den,
        foe: &mut Foe,
        plan: &'static [&'static str],
        marks: &[Mark],
        near: Option<Vec2>,
        over: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        let (x, y) = (foe.pos.x, foe.pos.y);
        let mad = if foe.mad { 1.3 } else { 1.0 };
        match foe.act {
            // under the ground, straight to where somebody stands
            Brutal::Stomp => {
                let Some(at) = near else {
                    if foe.spent > 1.0 {
                        foe.begin(Brutal::Idle);
                    }
                    return true;
                };
                let e = cave::toward(plan, foe.pos, at) - foe.pos;
                let speed = self.tuning.mole_speed * mad;
                self.digs(den, foe, plan, e, speed, events);
                if foe.spent > 0.55 && apart(at, foe.pos) < 46.0 || foe.spent > 5.0 {
                    foe.begin(Brutal::Swipe);
                    foe.aim = cave::keep_in(plan, foe.pos, at, 34.0);
                    foe.took = 0;
                    events.push(Event::Wound { x, y });
                }
            }
            Brutal::Swipe => {
                // the last bit of the way, and then up
                foe.pos += (foe.aim - foe.pos) * 0.12;
                if foe.u() >= LANDS && !foe.landed {
                    foe.landed = true;
                    foe.pos = foe.aim;
                    let (x, y) = (foe.pos.x, foe.pos.y);
                    den.shake = den.shake.max(5.0);
                    den.dust(foe.pos + vec2(0.0, 8.0), 7, 1.1);
                    events.push(Event::Burst { x, y });
                    for m in marks {
                        if within(m.at, foe.pos, UP) {
                            self.strike(den, m.who, foe.pos, 460.0, events);
                        }
                    }
                }
                if over {
                    foe.begin(Brutal::Winded);
                }
            }
            Brutal::Sulk => {
                // off under the ground, by the way the farmer came in
                let door = cave::door(plan);
                let e = door - foe.pos;
                let speed = self.tuning.mole_speed * 1.6;
                if foe.pos.y > door.y - 30.0 {
                    foe.pos.y += speed * DT;
                } else {
                    let to = cave::toward(plan, foe.pos, door);
                    let e = if e.length() < 90.0 { e } else { to - foe.pos };
                    self.digs(den, foe, plan, e, speed, events);
                }
            }
            _ => return false,
        }
        true
    }

    /// A stretch of the mole's way under the ground.
    fn digs(
        &mut self,
        den: &mut Den,
        foe: &mut Foe,
        plan: &'static [&'static str],
        e: Vec2,
        speed: f32,
        events: &mut Vec<Event>,
    ) {
        let step = e.normalized() * (speed * DT).min(e.length());
        let to = cave::keep_in(plan, foe.pos, foe.pos + step, 26.0);
        let went = to - foe.pos;
        foe.pos = to;
        foe.stride += (went / DT - foe.stride) * 0.2;
        let was = foe.walked;
        foe.walked += went.length() / 46.0;
        if was.floor() != foe.walked.floor() {
            den.dust(foe.pos + vec2(0.0, 4.0), 2, 0.6);
            events.push(Event::Dug {
                x: foe.pos.x,
                y: foe.pos.y,
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn step_toad(
        &mut self,
        den: &mut Den,
        foe: &mut Foe,
        plan: &'static [&'static str],
        marks: &[Mark],
        near: Option<Vec2>,
        over: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        let (x, y) = (foe.pos.x, foe.pos.y);
        match foe.act {
            // she sits, and makes up her mind
            Brutal::Stomp => {
                let Some(at) = near else {
                    if foe.spent > 1.0 {
                        foe.begin(Brutal::Idle);
                    }
                    return true;
                };
                let e = at - foe.pos;
                foe.side = if e.x > 0.0 { -1.0 } else { 1.0 };
                if foe.spent > if foe.mad { 0.45 } else { 0.8 } {
                    foe.begin(Brutal::Swipe);
                    foe.took = 0;
                    foe.turns += 1;
                    // her tongue for whoever is near, every other time
                    foe.lash = !foe.turns.is_multiple_of(2) && e.length() < TONGUE - 30.0;
                    foe.aim = foe.pos;
                    foe.from = foe.pos;
                    events.push(Event::Wound { x, y });
                }
            }
            Brutal::Swipe => {
                let u = foe.u();
                if u < LIFTS
                    && let Some(at) = near
                {
                    // until she goes, she goes for where somebody is
                    let e = at - foe.from;
                    foe.side = if e.x > 0.0 { -1.0 } else { 1.0 };
                    foe.aim = if foe.lash {
                        let way = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
                        let far = (e.length() + 70.0).min(TONGUE);
                        foe.from + way.normalized() * far
                    } else {
                        let to = foe.from + e.normalized() * e.length().min(LEAP);
                        cave::keep_in(plan, foe.from, to, 58.0)
                    };
                }
                if foe.lash {
                    if u >= LANDS && !foe.landed {
                        foe.landed = true;
                        events.push(Event::Lashed { x, y });
                        for m in marks {
                            if off_line(foe.pos, foe.aim, m.at) < THICK {
                                self.strike(den, m.who, foe.pos, 420.0, events);
                            }
                        }
                    }
                } else if u >= LIFTS && !foe.landed {
                    let k = ((u - LIFTS) / (LANDS - LIFTS)).min(1.0);
                    foe.pos = foe.from + (foe.aim - foe.from) * k;
                    foe.high = trig::sin(k * PI) * 150.0;
                    if k >= 1.0 {
                        self.comes_down(den, foe, marks, events);
                    }
                }
                if over {
                    foe.begin(Brutal::Winded);
                }
            }
            Brutal::Sulk => {
                // off with her, a hop at a time
                let door = cave::door(plan);
                let was = foe.walked;
                foe.walked += DT * 1.7;
                let q = foe.walked.fract();
                foe.high = if q < 0.6 {
                    trig::sin(q / 0.6 * PI) * 46.0
                } else {
                    0.0
                };
                if q < 0.6 {
                    let speed = 300.0 * DT;
                    if foe.pos.y > door.y - 60.0 {
                        foe.pos += vec2((door.x - foe.pos.x).clamp(-2.0, 2.0), speed);
                    } else {
                        let to = cave::toward(plan, foe.pos, door);
                        let e = to - foe.pos;
                        let next = foe.pos + e.normalized() * speed.min(e.length().max(2.0));
                        foe.pos = cave::keep_in(plan, foe.pos, next, 30.0);
                    }
                }
                if was.fract() < 0.6 && q >= 0.6 {
                    den.shake = den.shake.max(2.0);
                    den.dust(foe.pos, 3, 0.7);
                    events.push(Event::Stomped { x, y });
                }
            }
            _ => return false,
        }
        true
    }

    /// All of her at once.
    fn comes_down(
        &mut self,
        den: &mut Den,
        foe: &mut Foe,
        marks: &[Mark],
        events: &mut Vec<Event>,
    ) {
        foe.landed = true;
        foe.high = 0.0;
        den.shake = den.shake.max(7.0);
        den.dust(foe.pos + vec2(0.0, 10.0), 7, 1.1);
        events.push(Event::Flopped {
            x: foe.pos.x,
            y: foe.pos.y,
        });
        for m in marks {
            if within(m.at, foe.pos, DOWN) {
                self.strike(den, m.who, foe.pos, 460.0, events);
            }
        }
    }
}
