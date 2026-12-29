//! The rocket's pups: small rockets that carry crops from planet to planet by themselves, each on
//! a route the farmer gave it as a sentence. The big rocket is never needed for it, so it is
//! always there to fly.
//!
//! A crop is in one place at a time: in a store or in a pup. It changes places in one step, on
//! the ground, so nothing is lost or doubled whenever a save is written. They load on farms the
//! farmer is not on as on the one underfoot. Nothing here draws from `World::rng`.

use crate::planet::*;
use crate::{CROPS, Crop, Event, Fly, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// As many as there are other planets than the main one.
pub const PUPS: usize = 4;
/// Those that come for rockets filled.
pub(crate) const FILLED: usize = 3;

/// Steps from the first crop aboard until it lifts off.
pub const LOADS: u32 = 54;
/// Steps it sits after it came down, before it looks what there is to do.
const SITS: u32 = 40;

/// What a pup carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freight {
    /// Both crops of the planet it loads on.
    Both,
    /// Only the first of them, or the second.
    First,
    Second,
    /// Of any crop as many as the neighbors at the other end ask for.
    Asked,
    /// From where all of them grow, one by its name.
    Of(Crop),
}

impl Freight {
    /// What can be told to carry from a planet.
    pub fn all(from: u32) -> Vec<Freight> {
        if (from as usize) < WILD {
            return vec![
                Freight::Both,
                Freight::First,
                Freight::Second,
                Freight::Asked,
            ];
        }
        let each = Crop::of(from).iter().copied().map(Freight::Of);
        std::iter::once(Freight::Both)
            .chain(each)
            .chain([Freight::Asked])
            .collect()
    }

    /// As it is read on a planet: what grows there is told by other names than elsewhere.
    pub fn read(self, from: u32) -> Freight {
        if Freight::all(from).contains(&self) {
            self
        } else {
            Freight::Both
        }
    }
}

/// A pup's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Route {
    pub what: Freight,
    pub from: u32,
    pub to: u32,
    /// It waits for a full load.
    pub full: bool,
    /// It stops once so many of each lie there: a place in `pup_until`, or past its end for
    /// never.
    pub until: u8,
}

/// Where a pup is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    Down {
        planet: u32,
    },
    /// So many steps gone on its way.
    Up {
        from: u32,
        to: u32,
        gone: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pup {
    pub route: Route,
    /// It flies its route. Off, it finishes its flight and rests where it comes down.
    pub on: bool,
    pub at: At,
    #[serde(deserialize_with = "crate::kept::padded")]
    pub load: [u32; CROPS],
    /// Steps since it came down, or since its load came aboard.
    pub sat: u32,
    /// Crops it has brought, all told.
    pub brought: u32,
}

/// Why a pup stays where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waits {
    /// Nothing of it lies in that store.
    Empty,
    /// So many of a full load.
    Short { n: u32, of: u32 },
    /// As many lie there already as it was told to bring.
    Enough,
    /// The neighbors there ask for nothing that is not there or on its way.
    NobodyAsks,
}

/// What a pup is at, for whoever looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    /// It was never told to fly.
    NoRoute,
    Rests,
    Loads,
    Flies,
    /// On its way with nothing aboard.
    FliesBack,
    Waits(Waits),
}

/// The page where the pups get their routes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Routes {
    /// The pup and the blank that are chosen.
    pub choice: (u32, u32),
    /// The page was opened from the star map, and leads back to it: the planet chosen there.
    pub map: Option<u32>,
}

impl Pup {
    pub fn aboard(&self) -> u32 {
        self.load.iter().sum()
    }

    /// The planet it stands on.
    pub fn down_on(&self) -> Option<u32> {
        match self.at {
            At::Down { planet } => Some(planet),
            At::Up { .. } => None,
        }
    }

    /// Where what it carries will be put down.
    fn bound_for(&self) -> u32 {
        match self.at {
            At::Up { to, .. } => to,
            At::Down { .. } => self.route.to,
        }
    }

    /// The crop there is most of aboard.
    pub fn shows(&self) -> Option<Crop> {
        let most = Crop::ALL.into_iter().rev();
        most.filter(|&c| self.load[c as usize] > 0)
            .max_by_key(|&c| self.load[c as usize])
    }
}

impl World {
    /// The places for a pup to come down on, on the planet the farmer is on.
    pub fn ring(&self, pup: usize) -> Vec2 {
        self.map().pad + vec2((pup as f32 - 1.0) * RING, 0.0)
    }

    /// Steps a pup is on its way from one planet to another.
    pub fn crossing(&self) -> u32 {
        ((self.tuning.pup_flight * 60.0) as u32).max(1)
    }

    /// One for each rocket that was filled, from the first flight on, and one for the skybean's
    /// first growth.
    pub fn pups_due(&self) -> usize {
        if self.away.is_empty() {
            return 0;
        }
        (self.flown.count_ones() as usize).min(FILLED) + self.bean_pups()
    }

    /// The planets a route can lead to.
    pub fn known(&self) -> Vec<u32> {
        (0..PLANETS as u32).filter(|&p| self.been(p)).collect()
    }

    /// How many of a crop lie by the rocket on any planet.
    pub fn stored_on(&self, planet: u32, crop: Crop) -> u32 {
        if planet == self.planet {
            self.stored(crop)
        } else {
            self.left(planet).map_or(0, |l| l.stored(crop))
        }
    }

    fn store_of(&mut self, planet: u32) -> Option<&mut [u32]> {
        if planet == self.planet {
            return Some(&mut self.store);
        }
        let left = self.away.iter_mut().find(|l| l.planet == planet)?;
        Some(&mut left.store)
    }

    /// Crops on their way to a planet by pup, those of one of them left out.
    pub fn coming(&self, planet: u32, crop: Crop, but: Option<usize>) -> u32 {
        let others = self.pups.iter().enumerate();
        others
            .filter(|&(i, p)| Some(i) != but && p.bound_for() == planet)
            .map(|(_, p)| p.load[crop as usize])
            .sum()
    }

    /// How many of each it was told to bring, None for as many as there are.
    pub fn until(&self, route: &Route) -> Option<u32> {
        self.tuning.pup_until.get(route.until as usize).copied()
    }

    /// The load a pup would take aboard now, or why there is none.
    pub fn next_load(&self, i: usize) -> Result<[u32; CROPS], Waits> {
        let route = self.pups[i].route;
        let hold = self.pup_hold();
        let mut load = [0; CROPS];
        if route.what == Freight::Asked {
            let there = self.asked_on(route.to);
            // what is asked for where it lies stays there
            let here = self.asked_on(route.from);
            let (mut asked, mut room) = (0, hold);
            for crop in Crop::ALL {
                let c = crop as usize;
                let has = self.stored_on(route.to, crop) + self.coming(route.to, crop, Some(i));
                let need = there[c].saturating_sub(has);
                let lies = self.stored_on(route.from, crop).saturating_sub(here[c]);
                load[c] = need.min(lies).min(room);
                room -= load[c];
                asked += need;
            }
            return match (asked, hold - room) {
                (0, _) => Err(Waits::NobodyAsks),
                (_, 0) => Err(Waits::Empty),
                _ => Ok(load),
            };
        }
        let [first, second] = Crop::pair(route.from);
        let crops = match route.what {
            Freight::First => vec![first],
            Freight::Second => vec![second],
            Freight::Of(crop) => vec![crop],
            _ => Crop::of(route.from).to_vec(),
        };
        let until = self.until(&route).map(|n| n.max(hold));
        let room = |crop: Crop| {
            let has = self.stored_on(route.to, crop) + self.coming(route.to, crop, Some(i));
            until.map_or(hold, |n| n.saturating_sub(has)).min(hold)
        };
        let wanted = crops.iter().map(|&c| room(c)).sum::<u32>().min(hold);
        if wanted == 0 || route.full && wanted < hold {
            return Err(Waits::Enough);
        }
        // half of each, and then more of whichever there is more of
        let can = |crop: Crop| self.stored_on(route.from, crop).min(room(crop));
        let mut left = hold;
        for (k, &crop) in crops.iter().enumerate() {
            let share = left / (crops.len() - k) as u32;
            let n = can(crop).min(share);
            load[crop as usize] = n;
            left -= n;
        }
        for &crop in &crops {
            let n = (can(crop) - load[crop as usize]).min(left);
            load[crop as usize] += n;
            left -= n;
        }
        match hold - left {
            0 => Err(Waits::Empty),
            n if route.full && n < hold => Err(Waits::Short { n, of: hold }),
            _ => Ok(load),
        }
    }

    pub fn pup_does(&self, i: usize) -> Doing {
        let pup = &self.pups[i];
        match pup.at {
            At::Up { .. } if pup.aboard() > 0 => Doing::Flies,
            At::Up { .. } => Doing::FliesBack,
            At::Down { .. } if !pup.on && pup.brought == 0 => Doing::NoRoute,
            At::Down { .. } if !pup.on => Doing::Rests,
            At::Down { .. } if pup.aboard() > 0 => Doing::Loads,
            At::Down { planet } if planet != pup.route.from => Doing::FliesBack,
            At::Down { .. } => match self.next_load(i) {
                Ok(_) => Doing::Loads,
                Err(why) => Doing::Waits(why),
            },
        }
    }

    /// Pups that are owed come down beside the big rocket, one at a time.
    pub(crate) fn meet_pups(&mut self, events: &mut Vec<Event>) {
        let n = self.pups.len();
        if n >= self.pups_due() || self.news.is_some() || self.landing > 0 {
            return;
        }
        let Some(from) = self.away.last().map(|l| l.planet) else {
            return;
        };
        self.pups.push(Pup {
            route: Route {
                what: Freight::Both,
                from,
                to: self.planet,
                full: true,
                until: 1,
            },
            on: false,
            at: At::Down {
                planet: self.planet,
            },
            load: [0; CROPS],
            sat: 0,
            brought: 0,
        });
        events.push(Event::PupCame { n: n as u32 + 1 });
    }

    /// One step of every pup, wherever it is.
    pub(crate) fn step_pups(&mut self, events: &mut Vec<Event>) {
        for i in 0..self.pups.len() {
            self.step_pup(i, events);
        }
    }

    fn step_pup(&mut self, i: usize, events: &mut Vec<Event>) {
        let crossing = self.crossing();
        let pup = &mut self.pups[i];
        let route = pup.route;
        match pup.at {
            At::Up { from, to, gone } if gone + 1 < crossing => {
                pup.at = At::Up {
                    from,
                    to,
                    gone: gone + 1,
                };
            }
            At::Up { to, .. } => {
                pup.at = At::Down { planet: to };
                pup.sat = 0;
                let n = pup.aboard();
                pup.brought += n;
                self.unload(i, to);
                events.push(Event::PupDown {
                    n,
                    here: to == self.planet,
                });
            }
            At::Down { planet } => {
                pup.sat = pup.sat.saturating_add(1);
                let (sat, loaded) = (pup.sat, pup.aboard() > 0);
                if loaded && (!pup.on || planet == route.to) {
                    // it was told otherwise before it was off
                    pup.sat = 0;
                    self.unload(i, planet);
                } else if !pup.on || sat < if loaded { LOADS } else { SITS } {
                    // it sits
                } else if loaded {
                    self.lift(i, planet, route.to, events);
                } else if planet != route.from {
                    self.lift(i, planet, route.from, events);
                } else if let Ok(load) = self.next_load(i) {
                    self.take_aboard(i, planet, load);
                }
            }
        }
    }

    fn lift(&mut self, i: usize, from: u32, to: u32, events: &mut Vec<Event>) {
        self.pups[i].at = At::Up { from, to, gone: 0 };
        events.push(Event::PupOff {
            here: from == self.planet,
        });
    }

    /// Out of a store and into a pup, in the one step.
    fn take_aboard(&mut self, i: usize, planet: u32, load: [u32; CROPS]) {
        let Some(store) = self.store_of(planet) else {
            return;
        };
        let mut got = [0; CROPS];
        for ((there, want), got) in store.iter_mut().zip(load).zip(&mut got) {
            *got = want.min(*there);
            *there -= *got;
        }
        self.pups[i].load = got;
        self.pups[i].sat = 0;
        if planet == self.planet {
            for crop in Crop::ALL {
                self.hop_over(crop, HOPPER + vec2(0.0, -110.0), Fly::Pup(i as u32), got);
            }
        }
    }

    /// Out of a pup and into the store where it stands, in the one step.
    fn unload(&mut self, i: usize, planet: u32) {
        let load = self.pups[i].load;
        let Some(store) = self.store_of(planet) else {
            return;
        };
        for (there, n) in store.iter_mut().zip(load) {
            *there += n;
        }
        self.pups[i].load = [0; CROPS];
        if planet == self.planet {
            self.gulp = 1.0;
            let from = self.ring(i) + vec2(0.0, -26.0);
            for crop in Crop::ALL {
                self.hop_over(crop, from, Fly::Rocket, load);
            }
        }
    }

    /// A few of a crop on their way between a pup and the big rocket, for the eye alone.
    fn hop_over(&mut self, crop: Crop, from: Vec2, to: Fly, load: [u32; CROPS]) {
        let n = load[crop as usize];
        if n > 0 {
            self.fly(crop, from, to, n);
        }
    }

    pub(crate) fn check_pups(&self) -> Result<(), String> {
        if self.pups.len() > PUPS {
            return Err(format!("{} pups", self.pups.len()));
        }
        for (i, pup) in self.pups.iter().enumerate() {
            let (a, b) = match pup.at {
                At::Down { planet } => (planet, planet),
                At::Up { from, to, .. } => (from, to),
            };
            let r = pup.route;
            for planet in [a, b, r.from, r.to] {
                if planet as usize >= PLANETS || !self.been(planet) {
                    return Err(format!("pup {i} knows planet {planet}: {pup:?}"));
                }
            }
            if r.from == r.to {
                return Err(format!("pup {i} flies from planet {} to itself", r.to));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_landing_rings_are_in_nobodys_way() {
        for map in &MAPS {
            let globe = map.globe(Wrap::Hexagon);
            for x in [-60.0, 0.0, 60.0] {
                let at = map.pad + vec2(x, 0.0);
                for &(middle, r) in map.blocks() {
                    let e = globe.delta(middle, at);
                    let far = vec2(e.x / (r.x + 8.0), e.y / (r.y + 8.0)).length();
                    assert!(far > 1.0, "planet {}: {middle:?}", map.planet);
                }
                assert!(!map.in_beds(at), "planet {}", map.planet);
            }
        }
    }
}
