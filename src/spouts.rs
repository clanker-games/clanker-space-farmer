//! The spouts under Biscuit: holes in the floor of the wet cave that blow, each on a beat of its
//! own. They bubble first, so nobody has to be there. Whoever is gets tossed: the farmer and the
//! robots lose nothing by it, a robot's can is full after, and the small ones and the toad land
//! on their backs. Nothing here draws from `World::rng`.

use crate::cave;
use crate::den::{Den, within};
use crate::pest_art::Antic;
use crate::robot_art::Kind;
use crate::view::hash;
use crate::{Event, Mote, World};
use engine::prelude::*;

/// Seconds from one time a spout blows to the next, how long it bubbles before, and how long it
/// blows.
const BEAT: f32 = 6.4;
const BUBBLES: f32 = 1.3;
const BLOWS: f32 = 0.9;
/// How far about it one is tossed.
const REACH: Vec2 = vec2(46.0, 29.0);

/// What a spout is at, and how far through it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spout {
    Still(f32),
    Bubbles(f32),
    Blows(f32),
}

/// The spouts of a planet's cave.
pub fn spouts(planet: u32) -> Vec<Vec2> {
    if planet != crate::planet::DRY {
        return Vec::new();
    }
    let all = cave::spots(cave::floor(planet, 0), "g");
    all.into_iter().map(|s| s.1).collect()
}

/// Seconds into its beat.
fn beat(i: usize, tide: f32) -> f32 {
    (tide + hash(i as u32, 71) * BEAT).rem_euclid(BEAT)
}

/// What the spout of this number is at, so many seconds into a visit.
pub fn spout(i: usize, tide: f32) -> Spout {
    let at = beat(i, tide);
    if at < BLOWS {
        Spout::Blows(at / BLOWS)
    } else if at > BEAT - BUBBLES {
        Spout::Bubbles((at - BEAT + BUBBLES) / BUBBLES)
    } else {
        Spout::Still((at - BLOWS) / (BEAT - BUBBLES - BLOWS))
    }
}

impl World {
    /// The way off a spout that is about to blow, for whoever stands on it.
    pub(crate) fn off_the_spout(&self, den: &Den, at: Vec2) -> Option<Vec2> {
        if self.mine.clear(den.floor) {
            return None;
        }
        let all = spouts(self.planet);
        let (_, q) = all.iter().enumerate().find(|&(i, &q)| {
            matches!(spout(i, den.tide), Spout::Bubbles(_)) && within(at, q, REACH * 1.15)
        })?;
        let e = at - *q;
        Some(if e.length() < 1.0 {
            vec2(1.0, 0.0)
        } else {
            e.normalized()
        })
    }

    pub(crate) fn step_spouts(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        let all = spouts(self.planet);
        if all.is_empty() {
            return;
        }
        let was = den.tide;
        den.tide += DT;
        let calm = self.mine.clear(den.floor);
        for (i, q) in all.into_iter().enumerate() {
            let (x, y) = (q.x, q.y);
            let (a, b) = (beat(i, was), beat(i, den.tide));
            if calm {
                continue;
            }
            if a < BEAT - BUBBLES && b >= BEAT - BUBBLES {
                events.push(Event::Bubbled { x, y });
            }
            if b >= a {
                continue;
            }
            // it blows
            events.push(Event::Spouted { x, y });
            for k in 0..6 {
                let dx = (k as f32 - 2.5) * 20.0;
                den.add(
                    Mote::Drop { dx },
                    q + vec2(0.0, -70.0),
                    0.1 + k as f32 * 0.03,
                );
            }
            for m in den.marks() {
                if !within(m.at, q, REACH) {
                    continue;
                }
                let e = m.at - q;
                let way = if e.length() < 4.0 {
                    vec2(0.0, 1.0)
                } else {
                    e.normalized()
                };
                den.shove(m.who, way * 380.0);
                if let Some(k) = m.who {
                    let h = &mut den.crew[k];
                    if h.kind == Kind::Waterer {
                        h.charge = self.tuning.body_room(h.make.body, h.kind) as f32;
                    }
                }
                events.push(Event::Tossed { x, y });
            }
            for p in &mut den.pests {
                if p.about() && p.act != Antic::Out && within(p.pos, q, REACH) {
                    p.begin(Antic::Flat);
                    events.push(Event::Tumbled { x, y });
                }
            }
            let foe = den.foe.as_ref().filter(|f| f.fights() && f.awake());
            if foe.is_some_and(|f| f.on_the_ground() && within(f.pos, q, vec2(92.0, 56.0))) {
                let n = self.tuning.ram;
                self.batter(den, n, self.tuning.ram_holds, events);
                den.shake = den.shake.max(6.0);
            }
        }
    }
}
