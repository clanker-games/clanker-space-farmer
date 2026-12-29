//! Mothilda, who sleeps in the old lamp works under Nightcap and wants no light on. She flies
//! over whoever is there and comes down where they stand, and every third time she beats her
//! wings and blows the lamps out. But she is a moth: a lamp that burns is more than she can
//! leave alone. She flies at its glass, and lies there. She wakes, tires and is beaten as the
//! brute is (`den.rs`).

use crate::bosses::{LANDS, LIFTS};
use crate::cave;
use crate::den::{Den, Foe, Mark, apart, within};
use crate::later_art::Brutal;
use crate::{Event, World};
use engine::prelude::*;

/// How high she flies.
const FLIES: f32 = 104.0;
/// How far off she sees a lamp.
const SEES: f32 = 660.0;
/// How far about her she comes down on somebody.
pub(crate) const WINGS: Vec2 = vec2(104.0, 62.0);
/// How far her wings blow whoever stands there, and put lamps out.
const BLOWS: f32 = 300.0;
const DOUSES: f32 = 470.0;
/// Every so many times it is her wings.
const GUSTS: u32 = 3;

impl World {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_moth(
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
        let mad = if foe.mad { 1.25 } else { 1.0 };
        match foe.act {
            Brutal::Stomp => {
                foe.high += (FLIES - foe.high) * 0.07;
                let was = foe.walked;
                foe.walked += DT * 2.4 * mad;
                if was.floor() != foe.walked.floor() {
                    events.push(Event::Fluttered { x, y });
                }
                if let Some(i) = self.wick_near(den, foe.pos, SEES) {
                    // she forgets whoever it was
                    let at = den.wicks[i].at;
                    self.glides(foe, plan, at, self.tuning.moth_speed * 1.5);
                    foe.lash = false;
                    if apart(foe.pos, at) < 58.0 && foe.high > FLIES * 0.6 {
                        self.douse_wick(den, i, events);
                        events.push(Event::Dazzled { x, y });
                        // beside it, and not in it
                        let side = if foe.pos.x < at.x { -1.0 } else { 1.0 };
                        let to = at + vec2(side * 74.0, 16.0);
                        foe.pos = cave::keep_in(plan, foe.pos, to, 46.0);
                        self.batter(den, self.tuning.ram, self.tuning.ram_holds, events);
                    }
                    return true;
                }
                let Some(at) = near else {
                    if foe.spent > 1.0 {
                        foe.begin(Brutal::Idle);
                    }
                    return true;
                };
                self.glides(foe, plan, at, self.tuning.moth_speed * mad);
                if foe.spent > 0.7 && apart(at, foe.pos) < 130.0 || foe.spent > 5.0 {
                    foe.begin(Brutal::Swipe);
                    foe.took = 0;
                    foe.turns += 1;
                    foe.lash = foe.turns.is_multiple_of(GUSTS);
                    foe.from = foe.pos;
                    foe.aim = foe.pos;
                    events.push(Event::Wound { x, y });
                }
            }
            Brutal::Idle => return false,
            Brutal::Roar => {
                // up she goes, and the rest is as with him
                foe.high += (FLIES * 0.5 - foe.high) * 0.05;
                return false;
            }
            Brutal::Swipe if foe.lash => {
                foe.high += (FLIES * 0.55 - foe.high) * 0.1;
                if foe.u() >= LANDS && !foe.landed {
                    // she beats her wings, and nobody is hurt by that
                    foe.landed = true;
                    den.shake = den.shake.max(3.0);
                    events.push(Event::Gusted { x, y });
                    for m in marks {
                        let e = m.at - foe.pos;
                        if apart(m.at, foe.pos) < BLOWS {
                            let way = if e.length() < 1.0 { vec2(0.0, 1.0) } else { e };
                            den.shove(m.who, way.normalized() * 430.0);
                        }
                    }
                    for i in 0..den.wicks.len() {
                        if apart(den.wicks[i].at, foe.pos) < DOUSES {
                            self.douse_wick(den, i, events);
                        }
                    }
                    den.dust(foe.pos + vec2(0.0, 8.0), 7, 1.2);
                }
                if over {
                    foe.lash = false;
                    foe.begin(Brutal::Stomp);
                }
            }
            Brutal::Swipe => {
                let u = foe.u();
                if u < LIFTS
                    && let Some(at) = near
                {
                    // until she goes, she goes for where somebody is
                    let e = at - foe.pos;
                    foe.side = if e.x > 0.0 { -1.0 } else { 1.0 };
                    foe.aim = cave::keep_in(plan, foe.pos, at, 40.0);
                    foe.high += (FLIES * 1.25 - foe.high) * 0.12;
                    foe.from = foe.pos;
                } else if !foe.landed {
                    let k = ((u - LIFTS) / (LANDS - LIFTS)).clamp(0.0, 1.0);
                    foe.pos = foe.from + (foe.aim - foe.from) * crate::pen::ease(k);
                    foe.high = FLIES * 1.25 * (1.0 - k * k);
                    if k >= 1.0 {
                        foe.landed = true;
                        foe.high = 0.0;
                        den.shake = den.shake.max(5.0);
                        den.dust(foe.pos + vec2(0.0, 8.0), 7, 1.1);
                        let (x, y) = (foe.pos.x, foe.pos.y);
                        events.push(Event::Flopped { x, y });
                        for m in marks {
                            if within(m.at, foe.pos, WINGS) {
                                self.strike(den, m.who, foe.pos, 460.0, events);
                            }
                        }
                    }
                }
                if over {
                    foe.begin(Brutal::Winded);
                }
            }
            Brutal::Sulk => {
                // off to somewhere darker, by the way the farmer came in
                foe.high += (54.0 - foe.high) * 0.05;
                foe.walked += DT * 1.8;
                let door = cave::door(plan);
                let speed = self.tuning.moth_speed * 1.5;
                if foe.pos.y > door.y - 60.0 {
                    foe.pos += vec2((door.x - foe.pos.x).clamp(-2.0, 2.0), speed * DT);
                } else {
                    self.glides(foe, plan, door, speed);
                }
            }
            _ => {
                foe.high += (0.0 - foe.high) * 0.2;
                return false;
            }
        }
        true
    }

    /// A stretch of her way through the air, round the pillars.
    fn glides(&self, foe: &mut Foe, plan: &'static [&'static str], to: Vec2, speed: f32) {
        let next = cave::toward(plan, foe.pos, to);
        let e = next - foe.pos;
        if e.x.abs() > 4.0 {
            foe.side = if e.x > 0.0 { -1.0 } else { 1.0 };
        }
        let step = e.normalized() * (speed * DT).min(e.length());
        let was = foe.pos;
        foe.pos = cave::keep_in(plan, foe.pos, foe.pos + step, 30.0);
        foe.stride += ((foe.pos - was) / DT - foe.stride) * 0.12;
    }
}
