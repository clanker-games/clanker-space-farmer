//! How the planets open. A filled rocket opens the next one on the star map for nothing, and cogs
//! open any of them out of turn: the farther ahead of the rockets, the more. An open planet stays
//! open, and flying between open ones costs nothing. Nobody can be stuck: of the open planets
//! there is always one whose rocket was never filled, as long as any is closed. The numbers are
//! `planets_ask` and `planet_prices` in tuning.toml. Nothing here draws from `World::rng`.

use crate::planet::*;
use crate::{Crops, Event, Fx, Mote, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// What a planet asks for before one can fly to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanetsAsk {
    /// A filled rocket opens the next one, and cogs open any of them without.
    RocketOrCogs,
    /// Each filled rocket lets the farmer open one, whichever they like, and it costs cogs too.
    RocketAndCogs,
}

/// Why a planet cannot be opened just now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shut {
    /// Another rocket has to be filled first.
    Rocket,
    /// So many cogs are missing.
    Cogs(u32),
}

/// The planets that have to be opened, a bit for each. Pebble is where everybody begins, and the
/// farmer's own opens with the flower.
pub(crate) const LOCKS: u32 = (1 << WILD) - 2;
/// Steps a lock takes to spring off.
pub const SPRINGS: u32 = 54;

impl World {
    /// Whether the rocket may fly to a planet, once it flies at all.
    pub fn is_open(&self, planet: u32) -> bool {
        match planet {
            0 => true,
            YOURS => self.quilt.open,
            _ => self.opened & (1 << nth(planet)) != 0,
        }
    }

    /// The planets that are closed yet, in the order in which rockets open them.
    pub fn closed(&self) -> impl Iterator<Item = u32> + use<> {
        let opened = self.opened;
        (1..WILD as u32).filter(move |&p| opened & (1 << p) == 0)
    }

    /// How many closed planets lie before this one on the star map.
    fn ahead(&self, planet: u32) -> Option<usize> {
        self.closed().position(|p| p == planet)
    }

    /// How many more planets are open than rockets were filled: those that were paid for alone.
    fn paid_for(&self) -> usize {
        let open = (self.opened & LOCKS).count_ones();
        open.saturating_sub(self.flown.count_ones()) as usize
    }

    /// Cogs to open a closed planet now: more for each that lies before it, and for each that was
    /// opened without a rocket.
    pub fn planet_price(&self, planet: u32) -> Option<u32> {
        let prices = &self.tuning.planet_prices;
        let i = self.ahead(planet)? + self.paid_for();
        Some(prices[i.min(prices.len() - 1)])
    }

    /// Rockets to fill until a closed planet opens by itself, if one ever does.
    pub fn rockets_to(&self, planet: u32) -> Option<u32> {
        match self.tuning.planets_ask {
            PlanetsAsk::RocketOrCogs => self.ahead(planet).map(|i| i as u32 + 1),
            PlanetsAsk::RocketAndCogs => None,
        }
    }

    /// What the next filled rocket opens by itself.
    pub fn next_to_open(&self) -> Option<u32> {
        self.closed().find(|&p| self.rockets_to(p) == Some(1))
    }

    /// Whether a rocket was filled for which no planet was opened yet, where that is asked for.
    pub fn has_a_rocket_for_it(&self) -> bool {
        (self.opened & LOCKS).count_ones() < self.flown.count_ones()
    }

    /// Whether a closed planet can be opened with cogs now, and what stands in the way if not.
    pub fn may_open(&self, planet: u32) -> Result<u32, Shut> {
        let price = self.planet_price(planet).unwrap_or(0);
        if self.tuning.planets_ask == PlanetsAsk::RocketAndCogs && !self.has_a_rocket_for_it() {
            Err(Shut::Rocket)
        } else if self.town.cogs < price {
            Err(Shut::Cogs(price - self.town.cogs))
        } else {
            Ok(price)
        }
    }

    /// Whether crops in the rocket bring cogs: as long as there is a planet to save up for.
    pub fn is_paid_for_crops(&self) -> bool {
        self.tuning.crops_a_cog > 0 && self.closed().next().is_some()
    }

    /// Crops that went into the rocket where the farmer is, and the cogs for them.
    pub(crate) fn crops_pay(&mut self, n: u32, events: &mut Vec<Event>) {
        if !self.is_paid_for_crops() {
            return;
        }
        self.toward += n;
        let cogs = self.toward / self.tuning.crops_a_cog;
        self.toward %= self.tuning.crops_a_cog;
        if cogs > 0 {
            self.town.cogs += cogs;
            self.fx.push(Fx {
                mote: Mote::Cogs { n: cogs },
                at: HOPPER + vec2(0.0, -96.0),
                age: 0.0,
            });
            events.push(Event::CropsPaid { cogs });
        }
    }

    /// The rocket that is nearest to full of those never filled: on which planet, how many crops
    /// it holds that count, and how many it takes.
    pub fn nearest_rocket(&self) -> Option<(u32, u32, u32)> {
        let all = (0..WILD as u32).filter(|&p| self.is_open(p) && self.flown & (1 << p) == 0);
        let of = all.map(|p| {
            let goal = self.goal_of(p);
            let cargo = match self.left(p) {
                Some(left) => left.cargo,
                None if p == self.planet => self.cargo,
                None => Crops::NONE,
            };
            let n: u32 = cargo.of(p).iter().map(|&n| n.min(goal)).sum();
            (p, n, goal * 2)
        });
        // of two as full as each other the one the farmer stands by
        of.max_by_key(|&(p, n, all)| (n * 1000 / all, p == self.planet))
    }

    /// The rocket here is off for the first time: from now on it flies, and what it opens is open.
    pub(crate) fn rocket_was_filled(&mut self, events: &mut Vec<Event>) {
        let next = self.next_to_open();
        self.flown |= 1 << nth(self.planet);
        if let Some(planet) = next {
            self.open_up(planet, 0, events);
        }
    }

    /// Pays for a closed planet, if that can be.
    pub(crate) fn buy_planet(&mut self, planet: u32, events: &mut Vec<Event>) -> bool {
        match self.may_open(planet) {
            Ok(price) if !self.is_open(planet) => {
                self.town.cogs -= price;
                self.open_up(planet, price, events);
                true
            }
            _ => {
                events.push(Event::Refused);
                false
            }
        }
    }

    fn open_up(&mut self, planet: u32, cogs: u32, events: &mut Vec<Event>) {
        self.opened |= 1 << nth(planet);
        self.sprung = Some((planet, 0));
        events.push(Event::PlanetOpened { planet, cogs });
    }

    /// As many are open as rockets were filled, and all the farmer has been on: for a farm that
    /// was set up and not played.
    pub(crate) fn open_as_flown(&mut self) {
        for left in &self.away {
            self.opened |= (1 << nth(left.planet)) & LOCKS;
        }
        self.opened |= (1 << nth(self.planet)) & LOCKS;
        let lacks = (self.flown.count_ones()).saturating_sub(self.opened.count_ones());
        let next: Vec<u32> = self.closed().take(lacks as usize).collect();
        for planet in next {
            self.opened |= 1 << planet;
        }
    }

    pub(crate) fn check_opened(&self) -> Result<(), String> {
        if self.opened & !LOCKS != 0 {
            return Err(format!("opened {:b}", self.opened));
        }
        match (0..PLANETS as u32).find(|&p| self.been(p) && !self.is_open(p)) {
            Some(p) => Err(format!("the farmer was on planet {p}, which is closed")),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Ask, Tuning};

    fn at(start: &str) -> World {
        let start = start.into();
        World::new(
            1,
            Tuning {
                start,
                ..Tuning::default()
            },
        )
    }

    /// Whatever is filled and whatever is paid for, in any order and either way: as long as a
    /// planet is closed there is an open one whose rocket was never filled, or one was filled and
    /// its planet is to be chosen yet. Nothing that was open closes.
    #[test]
    fn nobody_can_get_stuck() {
        let mut rng = Rng::new(7);
        let mut world = at("closed_farm");
        for round in 0..400 {
            let both = round % 2 == 0;
            world.tuning.planets_ask = if both {
                PlanetsAsk::RocketAndCogs
            } else {
                PlanetsAsk::RocketOrCogs
            };
            (world.flown, world.opened) = (0b1, if both { 0 } else { 0b10 });
            while let Some(next) = world.closed().next() {
                // there is always a way to more cogs
                assert!(world.is_paid_for_crops());
                world.town.cogs = 10_000;
                let was = world.opened;
                let shut: Vec<u32> = world.closed().collect();
                let one = shut[rng.range_i32(0, shut.len() as i32) as usize];
                let waits = |p: &u32| world.is_open(*p) && world.flown & (1 << p) == 0;
                let waiting: Vec<u32> = (0..WILD as u32).filter(waits).collect();
                let may = world.may_open(one).is_ok();
                assert!(may || !waiting.is_empty(), "stuck with {was:b}");
                if may && (waiting.is_empty() || rng.range_i32(0, 2) == 0) {
                    assert!(world.buy_planet(one, &mut Vec::new()));
                    assert!(world.is_open(one));
                } else {
                    world.planet = waiting[rng.range_i32(0, waiting.len() as i32) as usize];
                    world.rocket_was_filled(&mut Vec::new());
                    assert_eq!(world.is_open(next), !both);
                }
                assert_eq!(world.opened & was, was);
            }
        }
    }

    /// Nobody asks for a crop that grows on a planet nobody can go to yet.
    #[test]
    fn favors_wait_for_their_planet() {
        let mut world = at("closed_farm");
        assert!(Ask::OldSoup.is_due(&world) && !Ask::Washers.is_due(&world));
        world.opened |= 1 << DRY;
        assert!(Ask::Washers.is_due(&world));
    }
}
