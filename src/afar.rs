//! The farms the farmer is not on. Each goes on as it was told, by the same rules and in the same
//! steps as the one underfoot: the robots who stayed plant, water, pick and haul, pipes water
//! their rows, and extractors fill their glasses. For a step it takes the place of the farm the
//! farmer is on (`World::trade_places`), so there is one set of rules and no second one to keep
//! alike. What only shows is thrown away.
//!
//! What needs the farmer waits for them: a full rocket, a first order, a cave. `World::rng` is
//! as it was after it, so the farm underfoot grows the same whatever the others do.

use crate::crop_art::Crop;
use crate::crops::Crops;
use crate::farm::Tile;
use crate::kept::{KeptHome, KeptPlaced};
use crate::lab::{Odds, Stroller};
use crate::lamps::Lights;
use crate::looks::LONG;
use crate::planet::*;
use crate::robot_art::Kind;
use crate::robots::Robot;
use crate::water::Works;
use crate::{CROPS, Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::mem::swap;

/// A planet the farmer is not on: its farm, which goes on by itself, and the robots who stayed.
/// What is here is what a flight leaves behind, and all else comes along.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Left {
    pub planet: u32,
    pub steps: u32,
    pub tiles: Vec<Tile>,
    #[serde(default)]
    pub plots: Vec<crate::Plot>,
    pub crates: [Crops; 2],
    pub(crate) crate_odds: [Odds; 2],
    pub cargo: Crops,
    pub store: [u32; CROPS],
    pub(crate) fills: u32,
    pub(crate) by_hand: u32,
    pub(crate) by_robots: u32,
    pub(crate) round: bool,
    pub(crate) told_full: bool,
    pub(crate) filled: u32,
    pub(crate) tractor: (Vec2, u32, u32),
    pub strollers: Vec<Stroller>,
    pub placed: Vec<KeptPlaced>,
    pub(crate) home: KeptHome,
    /// Its cave, with no ore counted.
    pub mine: crate::Mine,
    /// What its crew was told, and whether they go back for ore again and again.
    pub(crate) plan: crate::crew::CrewPlan,
    pub(crate) fetching: bool,
    /// Its pump, tower and pipes.
    pub water: Works,
    /// Its lamps and its lighthouse.
    pub lights: Lights,
    /// Burr's pans by its bench.
    #[serde(default)]
    pub pans: crate::Pans,
    /// Those who stayed.
    pub robots: Vec<Robot>,
    /// What was in its rocket when the farmer left, so whatever is more came in since.
    pub had: Crops,
    /// Steps since anybody there did anything.
    pub quiet: u32,
}

/// How a farm nobody is on fares, for whoever looks at the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fares {
    /// No robot stayed: what grows there ripens and waits.
    Alone,
    Works,
    /// Its rocket is full, and waits for somebody to fly it.
    Full,
    Stopped(Lacks),
}

/// Why nobody there does anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lacks {
    CratesFull,
    NobodyPicks,
    NobodyWaters,
    NobodyPlants,
    /// What grows there has no light.
    Light,
    /// All of it is done, as far as their orders go.
    Orders,
}

impl Fares {
    /// In as few words as there is room for by a planet.
    pub fn says(self) -> &'static str {
        match self {
            Fares::Alone => "Nobody stayed",
            Fares::Works => "At work",
            Fares::Full => "Rocket full!",
            Fares::Stopped(Lacks::CratesFull) => "Crates full",
            Fares::Stopped(Lacks::NobodyPicks) => "Nobody picks",
            Fares::Stopped(Lacks::NobodyWaters) => "Nobody waters",
            Fares::Stopped(Lacks::NobodyPlants) => "Nobody plants",
            Fares::Stopped(Lacks::Light) => "In the dark",
            Fares::Stopped(Lacks::Orders) => "Out of orders",
        }
    }
}

/// So long without anything done, and a farm has stopped: longer than a crop takes for a stage.
const QUIET: u32 = 60 * 45;

impl Left {
    /// How many tiles something grows on, and how many there are.
    pub(crate) fn planted(&self) -> (usize, usize) {
        let n = self.tiles.iter().filter(|t| t.crop.is_some()).count();
        (n, self.tiles.len())
    }

    /// How many of a crop lie by its rocket.
    pub fn stored(&self, crop: Crop) -> u32 {
        self.store[crop as usize]
    }

    /// How many of each of its crops came to the rocket since the farmer left.
    pub fn came_in(&self) -> Crops {
        let n = |i: usize| self.cargo.0[i].saturating_sub(self.had.0[i]);
        Crops(std::array::from_fn(n))
    }

    /// Every piece that stands there, outside and in.
    pub(crate) fn pieces(&self) -> impl Iterator<Item = crate::Piece> + '_ {
        let all = self.placed.iter().chain(&self.home.placed);
        all.map(|p| p.piece)
    }
}

impl World {
    /// The farm underfoot and one that was left change places. Twice, and all is as it was.
    pub(crate) fn trade_places(&mut self, left: &mut Left) {
        swap(&mut self.planet, &mut left.planet);
        swap(&mut self.steps, &mut left.steps);
        swap(&mut self.tiles, &mut left.tiles);
        swap(&mut self.plots, &mut left.plots);
        swap(&mut self.crates, &mut left.crates);
        swap(&mut self.crate_odds, &mut left.crate_odds);
        swap(&mut self.cargo, &mut left.cargo);
        swap(&mut self.store, &mut left.store);
        swap(&mut self.by_robots, &mut left.by_robots);
        swap(&mut self.told_full, &mut left.told_full);
        swap(&mut self.filled, &mut left.filled);
        swap(&mut self.strollers, &mut left.strollers);
        swap(&mut self.water.works, &mut left.water);
        swap(&mut self.night.works, &mut left.lights);
        swap(&mut self.robots, &mut left.robots);
        swap(&mut self.pans, &mut left.pans);
        let (pos, strength, welds) = &mut left.tractor;
        swap(&mut self.tractor.pos, pos);
        swap(&mut self.tractor.strength, strength);
        swap(&mut self.tractor.welds, welds);
    }

    /// One step of every farm the farmer is not on.
    pub(crate) fn step_afar(&mut self, events: &mut Vec<Event>) {
        if self.away.is_empty() {
            return;
        }
        // what only shows is of the farm underfoot, and stays as it is, as does the chance that
        // drops and crops in the air are thrown by
        let rng = self.rng.clone();
        let fx = std::mem::take(&mut self.fx);
        let (gulp, thuds) = (self.gulp, self.thuds);
        let mut away = std::mem::take(&mut self.away);
        let mut told = Vec::new();
        let has = self.has_ore();
        self.afar = true;
        for left in &mut away {
            self.trade_places(left);
            self.farm_afar(&mut told);
            self.trade_places(left);
            left.quiet = if told.iter().any(is_work) {
                0
            } else {
                left.quiet.saturating_add(1)
            };
            if told.iter().any(|e| matches!(e, Event::Full)) {
                events.push(Event::FullAfar {
                    planet: left.planet,
                });
            }
            // the ground may change with nobody there, and that is news wherever the farmer is
            let sewn = |e: &Event| matches!(e, Event::Sewn { new: true, .. } | Event::QuiltWhole);
            events.extend(told.iter().filter(|e| sewn(e)).cloned());
            told.clear();
            left.mine.extract(left.planet, &self.tuning, has);
            // what the cart brings up waits by the rock
            let k = &self.tuning;
            let got = left.mine.haul(left.planet, k.cart_room, k.cart_calm);
            let mut room = (k.cart_pile).saturating_sub(left.mine.cart.pile.iter().sum());
            for (there, n) in left.mine.cart.pile.iter_mut().zip(got) {
                let n = n.min(room);
                *there += n;
                room -= n;
            }
            // and what the balloon does, beside it
            if let Some((ore, n)) = left.mine.float(left.planet, k) {
                let pile = &mut left.mine.balloon.pile;
                let room = (k.cart_pile).saturating_sub(pile.iter().sum());
                pile[ore as usize] += n.min(room);
            }
        }
        self.afar = false;
        self.away = away;
        self.fx = fx;
        self.rng = rng;
        (self.gulp, self.thuds) = (gulp, thuds);
    }

    /// The step of a farm with nobody on it, in the order of `step_farm`.
    fn farm_afar(&mut self, told: &mut Vec<Event>) {
        let blocks = self.map().blocks();
        self.steps += 1;
        for tile in &mut self.tiles {
            tile.since = (tile.since + DT).min(LONG);
        }
        self.step_lights();
        self.grow(told);
        crate::robots::step(self, blocks, told);
        self.step_menders();
        self.step_water(told);
        self.step_quirks(blocks, told);
        self.trim_odds();
        self.fx.clear();
    }

    /// Crops into the rocket of a farm the farmer is not on. What a number of them opens or
    /// wakes waits until the farmer is there to see it.
    pub(crate) fn deliver_afar(&mut self, load: Crops, events: &mut Vec<Event>) {
        for crop in self.crops().iter().copied() {
            self.cargo[crop] += load[crop];
            self.store[crop as usize] += load[crop];
        }
        let n = load.sum();
        self.by_robots += n;
        events.push(Event::Delivered { n, by_hand: false });
        if self.full() && !self.told_full {
            self.told_full = true;
            self.filled = self.steps;
            events.push(Event::Full);
        }
    }

    /// The robots of every farm.
    pub fn everybody(&self) -> impl Iterator<Item = &Robot> {
        self.robots
            .iter()
            .chain(self.away.iter().flat_map(|l| &l.robots))
    }

    /// How many of the four that come with the rocket are awake, wherever they are.
    pub fn woken(&self) -> usize {
        self.everybody().filter(|r| r.made.is_none()).count()
    }

    /// How many the farmer built, wherever they are.
    pub fn all_built(&self) -> usize {
        self.everybody().filter(|r| r.made.is_some()).count()
    }

    /// How a farm that was left fares.
    pub fn fares(&self, left: &Left) -> Fares {
        let goal = self.goal_of(left.planet);
        if left.planet != YOURS
            && self.flown & (1 << nth(left.planet)) == 0
            && left.cargo.of(left.planet).iter().all(|&n| n >= goal)
        {
            return Fares::Full;
        }
        if left.robots.is_empty() {
            return Fares::Alone;
        }
        let lacks = |kind: Kind| !left.robots.iter().any(|r| r.kind == kind);
        let any = |is: fn(&Tile) -> bool| left.tiles.iter().any(is);
        let brim = |c: &Crops| c.sum() >= self.crate_room();
        // these two keep everything from the store however busy the others are: fields that
        // nobody picks sow themselves, and somebody waters them for good
        if lacks(Kind::Hauler) && left.crates.iter().any(brim) {
            return Fares::Stopped(Lacks::CratesFull);
        }
        if lacks(Kind::Picker) && any(|t| t.ripe().is_some()) {
            return Fares::Stopped(Lacks::NobodyPicks);
        }
        if left.quiet < QUIET {
            return Fares::Works;
        }
        Fares::Stopped(
            if lacks(Kind::Waterer) && any(|t| t.thirsty() && t.wet <= 0.0) {
                Lacks::NobodyWaters
            } else if lacks(Kind::Planter) && any(|t| t.tilled && t.crop.is_none()) {
                Lacks::NobodyPlants
            } else if left.planet == DARK && any(|t| t.thirsty() && t.lit <= 0.0) {
                Lacks::Light
            } else {
                Lacks::Orders
            },
        )
    }
}

/// Whether somebody did something, and not only the crops.
fn is_work(event: &Event) -> bool {
    matches!(
        event,
        Event::Planted { .. }
            | Event::Watered { .. }
            | Event::Picked { .. }
            | Event::Crated { .. }
            | Event::Lifted { .. }
            | Event::Delivered { .. }
            | Event::BeanFed { .. }
            | Event::SetOff { .. }
    )
}
