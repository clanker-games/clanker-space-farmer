//! The clockwork lamps of the old lamp works under Nightcap. A wrench or a robot winds one up,
//! and it burns for a while, goes out and has to cool. Moths cannot leave a lit one alone: they
//! fly at the glass until they drop. A dust bunny comes together again after every blow, unless
//! it is hit by lamplight. Nothing here draws from `World::rng`.

use crate::cave;
use crate::den::{Den, apart, within};
use crate::looks::LONG;
use crate::planet::DARK;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// How near a wrench has to come down.
const NEAR: Vec2 = vec2(92.0, 60.0);

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wick {
    pub at: Vec2,
    /// Seconds it still burns, and then until it can be wound up again.
    pub left: f32,
    pub cool: f32,
    /// For the eye: seconds since it was lit, or went out.
    pub since: f32,
}

impl Wick {
    pub fn lit(&self) -> bool {
        self.left > 0.0
    }

    /// It can be wound up.
    pub fn ready(&self) -> bool {
        self.left <= 0.0 && self.cool <= 0.0
    }
}

/// Where they stand in a planet's cave.
pub fn wicks(planet: u32) -> Vec<Vec2> {
    if planet != DARK {
        return Vec::new();
    }
    let all = cave::spots(cave::floor(planet, 0), "l");
    all.into_iter().map(|s| s.1).collect()
}

/// All of them, cold.
pub(crate) fn cold(planet: u32) -> Vec<Wick> {
    let one = |at| Wick {
        at,
        left: 0.0,
        cool: 0.0,
        since: LONG,
    };
    wicks(planet).into_iter().map(one).collect()
}

impl World {
    /// How far one of them lights the floor.
    pub fn wick_light(&self) -> Vec2 {
        vec2(self.tuning.wick_light[0], self.tuning.wick_light[1])
    }

    /// Whether a place on a floor is in the light of one.
    pub fn by_wicklight(&self, den: &Den, at: Vec2) -> bool {
        let reach = self.wick_light();
        den.wicks.iter().any(|w| w.lit() && within(at, w.at, reach))
    }

    /// The lit one nearest to a place, if there is one within so far.
    pub(crate) fn wick_near(&self, den: &Den, at: Vec2, far: f32) -> Option<usize> {
        let off = |w: &Wick| apart(at, w.at);
        let lit = den.wicks.iter().enumerate();
        lit.filter(|(_, w)| w.lit() && off(w) < far)
            .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
            .map(|(i, _)| i)
    }

    /// The one a swing from here would wind up.
    pub fn wick_at_hand(&self, den: &Den, from: Vec2) -> Option<usize> {
        let all = den.wicks.iter().enumerate();
        all.filter(|(_, w)| w.ready() && within(from, w.at, NEAR))
            .min_by(|a, b| apart(from, a.1.at).total_cmp(&apart(from, b.1.at)))
            .map(|(i, _)| i)
    }

    /// Wound up by somebody.
    pub(crate) fn light_wick(&self, den: &mut Den, i: usize, events: &mut Vec<Event>) {
        let Some(w) = den.wicks.get_mut(i).filter(|w| w.ready()) else {
            return;
        };
        w.left = self.tuning.wick_burns;
        w.since = 0.0;
        let at = w.at;
        den.stars(at + vec2(14.0, -84.0), 7, 0.8);
        events.push(Event::WickLit { x: at.x, y: at.y });
    }

    /// Blown out, or flown into.
    pub(crate) fn douse_wick(&self, den: &mut Den, i: usize, events: &mut Vec<Event>) {
        let Some(w) = den.wicks.get_mut(i).filter(|w| w.lit()) else {
            return;
        };
        w.left = 0.0;
        w.cool = self.tuning.wick_cools;
        w.since = 0.0;
        let at = w.at;
        den.dust(at + vec2(14.0, -60.0), 3, 0.6);
        events.push(Event::WickOut { x: at.x, y: at.y });
    }

    pub(crate) fn step_wicks(&mut self, den: &mut Den, events: &mut Vec<Event>) {
        if self.mine.clear(den.floor) {
            return;
        }
        for i in 0..den.wicks.len() {
            let w = &mut den.wicks[i];
            w.since = (w.since + DT).min(LONG);
            w.cool = (w.cool - DT).max(0.0);
            if w.lit() && w.left <= DT {
                self.douse_wick(den, i, events);
            } else {
                w.left = (w.left - DT).max(0.0);
            }
        }
    }
}
