//! The skybean: one bean the size of a melon, which Dash brings to Roundabout once the farmer has
//! been on every planet. It grows five times, and for each growth it wants some of every crop
//! there is, so all five farms have a part in it. Whatever lies in the store by the rocket feeds
//! it: the farmer gives it all there is in one go, and robots with nothing else to do carry it
//! over by the armful, on a farm that was left as well. A pup told to carry whatever is asked for
//! brings what it lacks. Once it is full it splits its hoop, and the next one is welded on, by the
//! farmer or by whoever has a torch. Each of the neighbors looks after one growth and has a
//! present for it.
//!
//! Nothing else in the game waits for any of it. How much it wants is one table, `bean` in
//! tuning.toml, and what the flower is for at the end is `World::flower_opens` and
//! `World::in_flower` alone. A crop stays in the store until it is handed over, so whatever a
//! robot is called away from, nothing is lost. Nothing here draws from `World::rng`.

use crate::folk_art::Who;
use crate::planet::*;
use crate::robots::{Nap, Robot};
use crate::weld::Weld;
use crate::{CROPS, Crop, Event, Fly, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// How often it grows until it is in flower.
pub const GROWTHS: usize = 5;

/// Its plot on Roundabout, past the table with the lens.
pub const PLOT_AT: Vec2 = vec2(25.7 * T, 8.0 * T);

/// Who looks after each growth.
pub const KEEPERS: [Who; GROWTHS] = [Who::Dash, Who::Gasket, Who::Burr, Who::Blip, Who::Crumb];

/// The bean, as a save keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bean {
    /// The parcel has come, and it is in the ground.
    pub came: bool,
    pub planted: bool,
    /// How many times it has grown.
    pub grown: u32,
    /// What it has had of the growth under way.
    #[serde(deserialize_with = "crate::kept::padded")]
    pub given: [u32; CROPS],
    /// How clean the hoop of each was welded.
    #[serde(deserialize_with = "crate::kept::padded")]
    pub hoops: [f32; GROWTHS],
    /// Robots with nothing to do carry for it.
    pub helped: bool,
    /// Crops they have carried, all told.
    pub carried: u32,
    /// The farmer has seen it open.
    pub seen: bool,
    /// What the growth under way wants from each planet, where that is not what the tuning says:
    /// it keeps the numbers it began with when they change between two releases.
    pub asks: Option<[u32; WILD]>,
}

/// What the growths wanted before a save told it.
const ONCE: [[u32; WILD]; GROWTHS] = [
    [10; WILD],
    [20, 35, 20, 20, 20],
    [30, 30, 30, 50, 30],
    [40, 40, 40, 40, 60],
    [60; WILD],
];

impl Default for Bean {
    fn default() -> Bean {
        Bean {
            came: false,
            planted: false,
            grown: 0,
            given: [0; CROPS],
            hoops: [0.0; GROWTHS],
            helped: true,
            carried: 0,
            seen: false,
            asks: None,
        }
    }
}

/// What a robot does for it, between two jobs of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lend {
    /// Off to the store for so many of a crop, and off to the bean with them.
    Fetch(Crop, u32),
    Carry(Crop, u32),
}

impl Lend {
    /// What it has in its arms.
    pub fn carries(self) -> Option<(Crop, u32)> {
        match self {
            Lend::Carry(crop, n) => Some((crop, n)),
            Lend::Fetch(..) => None,
        }
    }

    fn of(self) -> (Crop, u32) {
        match self {
            Lend::Fetch(crop, n) | Lend::Carry(crop, n) => (crop, n),
        }
    }
}

impl World {
    /// How many of each crop the growth under way wants, all told.
    pub fn bean_wants(&self) -> [u32; CROPS] {
        let bean = &self.bean;
        let mut out = [0; CROPS];
        if bean.planted
            && let Some(row) = (bean.asks.as_ref()).or(self.tuning.bean.get(bean.grown as usize))
        {
            for crop in Crop::ALL {
                out[crop as usize] = row[crop.planet()];
            }
        }
        out
    }

    /// The bean for a save, with what the growth under way wants.
    pub(crate) fn bean_kept(&self) -> Bean {
        let row = self.tuning.bean.get(self.bean.grown as usize);
        Bean {
            asks: (self.bean.asks).or(row.filter(|_| self.bean.planted).copied()),
            ..self.bean
        }
    }

    /// The bean out of a save. A growth somebody has begun to feed goes on as it began.
    pub(crate) fn take_bean(&mut self, bean: Bean) {
        let n = bean.grown as usize;
        let began = bean.planted && n < GROWTHS;
        let asks = (bean.asks).or(ONCE.get(n).copied()).filter(|_| began);
        let now = self.tuning.bean.get(n).copied();
        self.bean = Bean {
            asks: asks.filter(|_| asks != now),
            ..bean
        };
    }

    /// And how many of each it still lacks.
    pub fn bean_lacks(&self) -> [u32; CROPS] {
        let mut out = self.bean_wants();
        for (n, had) in out.iter_mut().zip(self.bean.given) {
            *n = n.saturating_sub(had);
        }
        out
    }

    /// How much it has had, and of how much.
    pub fn bean_had(&self) -> (u32, u32) {
        let wants: u32 = self.bean_wants().iter().sum();
        (wants - self.bean_lacks().iter().sum::<u32>(), wants)
    }

    /// It has had all it wants, and waits for its hoop.
    pub fn wants_a_hoop(&self) -> bool {
        let bean = &self.bean;
        bean.planted && (bean.grown as usize) < GROWTHS && self.bean_lacks() == [0; CROPS]
    }

    /// It is in flower, and every farm has its light: whatever grows does so faster.
    pub fn in_flower(&self) -> bool {
        self.bean.grown as usize >= GROWTHS
    }

    /// How many times as fast crops grow for it, on every farm.
    pub(crate) fn flower_light(&self) -> f32 {
        if self.in_flower() {
            self.tuning.flower.max(0.1)
        } else {
            1.0
        }
    }

    /// Who looks after the growth under way.
    pub fn keeper(&self) -> Option<Who> {
        let bean = &self.bean;
        (bean.planted).then(|| KEEPERS.get(bean.grown as usize).copied())?
    }

    /// Lights for robots that hang on it.
    pub(crate) fn bean_lights(&self) -> u32 {
        let [low, high] = self.tuning.bean_lights;
        match self.bean.grown {
            0 | 1 => 0,
            2 | 3 => low,
            _ => low + high,
        }
    }

    /// The pup that Dash brings for the first growth.
    pub(crate) fn bean_pups(&self) -> usize {
        usize::from(self.bean.grown > 0)
    }

    /// Crops a pup carries at a time: more, once it has a pod from the bean to put them in.
    pub fn pup_hold(&self) -> u32 {
        let more = if self.bean.grown >= 3 {
            self.tuning.bean_pods
        } else {
            0
        };
        (self.tuning.pup_load + more).max(1)
    }

    /// Where it stands, on the planet that has a plot for it.
    pub fn bean_at(&self) -> Option<Vec2> {
        self.map().prop(crate::town_art::Prop::Bean)
    }

    /// Whether the farmer stands before it.
    pub(crate) fn by_the_bean(&self, from: Vec2) -> bool {
        self.bean_at()
            .is_some_and(|at| self.globe().distance(from, at + vec2(0.0, 12.0)) < 62.0)
    }

    /// The parcel, once the farmer has stood on every planet there is.
    pub(crate) fn meet_bean(&mut self, events: &mut Vec<Event>) {
        if self.bean.came
            || self.bean_at().is_none()
            || self.landing > 0
            || self.news.is_some()
            || !(0..WILD as u32).all(|p| self.been(p))
        {
            return;
        }
        self.bean.came = true;
        events.push(Event::BeanCame);
    }

    /// Into the ground with it.
    pub(crate) fn plant_bean(&mut self, events: &mut Vec<Event>) {
        let Some(at) = self.bean_at() else { return };
        self.bean.planted = true;
        self.bean_since = 0.0;
        self.clods(at, 6, 0.0);
        self.stars(at + vec2(0.0, -30.0), 6, 0.2);
        events.push(Event::BeanPlanted { x: at.x, y: at.y });
    }

    /// What lies in the store for it: not what a neighbor on this planet asks for.
    pub fn bean_can_have(&self, crop: Crop) -> u32 {
        let c = crop as usize;
        let kept = self.asked_by_folk(self.planet)[c];
        (self.store[c].saturating_sub(kept)).min(self.bean_lacks()[c])
    }

    /// So many of a crop, out of the store and into the bean, in the one step.
    fn feed(&mut self, crop: Crop, n: u32) -> u32 {
        let n = n.min(self.bean_can_have(crop));
        self.store[crop as usize] -= n;
        self.bean.given[crop as usize] += n;
        n
    }

    /// Whether something was the last it wanted, and all that was given now.
    fn fed(&mut self, n: u32, by_hand: bool, events: &mut Vec<Event>) {
        if n == 0 {
            return;
        }
        let Some(at) = self.bean_at() else { return };
        self.bean_gulp = 1.0;
        events.push(Event::BeanFed {
            n,
            by_hand,
            x: at.x,
            y: at.y,
        });
        if self.wants_a_hoop() {
            events.push(Event::BeanFull);
        }
    }

    /// The farmer gives it all there is for it: out of the basket, and out of the store.
    pub(crate) fn feed_all(&mut self, events: &mut Vec<Event>) -> u32 {
        let from = self.farmer.pos + vec2(0.0, -40.0);
        let mut all = 0;
        for crop in self.crops().iter().copied() {
            let had = self.farmer.basket[crop];
            let n = had.min(self.bean_lacks()[crop as usize]);
            if n > 0 {
                self.farmer.odds.shift(crop as usize, n, had);
                self.farmer.basket[crop] -= n;
                self.bean.given[crop as usize] += n;
                self.fly(crop, from, Fly::Bean, n);
                all += n;
            }
        }
        for crop in Crop::ALL {
            let n = self.feed(crop, u32::MAX);
            if n > 0 {
                self.fly(crop, HOPPER + vec2(0.0, -90.0), Fly::Bean, n);
                all += n;
            }
        }
        self.fed(all, true, events);
        all
    }

    /// How many crops a robot takes under its arms.
    pub fn armful(&self, r: &Robot) -> u32 {
        match r.made {
            Some(make) => self.tuning.body_carries[make.body as usize],
            None => self.tuning.picker_load,
        }
        .max(1)
    }

    /// What a robot with nothing to do could fetch for the bean: of what it lacks most, as much
    /// as nobody else is about to bring.
    fn next_armful(&self, i: usize) -> Option<Lend> {
        let coming = |crop: Crop| -> u32 {
            let others = self.robots.iter().enumerate().filter(|&(j, _)| j != i);
            others
                .filter_map(|(_, r)| r.lends.map(Lend::of))
                .filter(|&(c, _)| c == crop)
                .map(|(_, n)| n)
                .sum()
        };
        let there = |crop: Crop| self.bean_can_have(crop).saturating_sub(coming(crop));
        let crop = Crop::ALL.into_iter().rev().max_by_key(|&c| there(c))?;
        let n = there(crop).min(self.armful(&self.robots[i]));
        (n > 0).then_some(Lend::Fetch(crop, n))
    }

    /// Whether a robot carries for the bean just now, and where to: what is in its arms goes
    /// there first, and a walk to the store is given up for any work of its own.
    pub(crate) fn lends_a_hand(&mut self, i: usize, nap: Option<Nap>) -> Option<Vec2> {
        let r = &self.robots[i];
        if let Some(lend @ Lend::Carry(..)) = r.lends {
            if self.bean_lacks()[lend.of().0 as usize] > 0 {
                return self.lend_to(i, lend);
            }
            self.robots[i].lends = None;
        }
        let r = &self.robots[i];
        let idle = nap.is_some_and(|nap| nap != Nap::NoOrder);
        if !idle || !self.bean.helped || self.bean_at().is_none() || r.loaded() > 0 {
            self.robots[i].lends = None;
            return None;
        }
        let lend = self.next_armful(i);
        self.robots[i].lends = lend;
        self.lend_to(i, lend?)
    }

    /// Where it stands for that, each a little to a side of its own.
    fn lend_to(&self, i: usize, lend: Lend) -> Option<Vec2> {
        let k = (i % 5) as f32 - 2.0;
        Some(match lend {
            Lend::Fetch(..) => HOPPER + vec2(k * 24.0 + 22.0, 14.0 + (i % 2) as f32 * 9.0),
            Lend::Carry(..) => self.bean_at()? + vec2(k * 27.0, 26.0 + (2.0 - k.abs()) * 5.0),
        })
    }

    /// It stands at the store or at the bean, and its arms are full, or empty again.
    pub(crate) fn bring_armful(&mut self, i: usize, events: &mut Vec<Event>) {
        let from = self.robots[i].pos + vec2(0.0, -44.0);
        match self.robots[i].lends {
            Some(Lend::Fetch(crop, n)) => {
                let n = n.min(self.bean_can_have(crop));
                self.robots[i].lends = (n > 0).then_some(Lend::Carry(crop, n));
                if n > 0 {
                    let Vec2 { x, y } = from;
                    events.push(Event::Lifted { x, y });
                }
            }
            Some(Lend::Carry(crop, n)) => {
                self.robots[i].lends = None;
                let n = self.feed(crop, n);
                self.bean.carried += n;
                if n > 0 {
                    self.fly(crop, from, Fly::Bean, n);
                }
                self.fed(n, false, events);
            }
            None => {}
        }
    }

    /// The next hoop, close up.
    pub(crate) fn weld_hoop(&mut self, events: &mut Vec<Event>) {
        self.weld = Some(Weld::hoop(&mut self.rng));
        self.go(Scene::Weld);
        events.push(Event::WeldBegan);
    }

    /// The hoop holds, and up it goes.
    pub(crate) fn hoop_on(&mut self, clean: f32, events: &mut Vec<Event>) {
        if !self.wants_a_hoop() {
            return;
        }
        let bean = &mut self.bean;
        bean.hoops[bean.grown as usize] = clean.clamp(0.01, 1.0);
        bean.grown += 1;
        bean.given = [0; CROPS];
        bean.asks = None;
        self.bean_since = 0.0;
        let n = bean.grown;
        if let Some(at) = self.bean_at() {
            self.dust(at + vec2(0.0, 4.0));
            self.stars(at + vec2(0.0, -70.0), 9, 0.3);
        }
        for r in &mut self.robots {
            r.lends = None;
        }
        events.push(Event::BeanGrew { n });
    }

    /// One step of what it does by itself, on the farm the farmer is on.
    pub(crate) fn step_bean(&mut self, events: &mut Vec<Event>) {
        self.bean_since = (self.bean_since + DT).min(crate::looks::LONG);
        self.bean_gulp = (self.bean_gulp - DT * 2.6).max(0.0);
        self.meet_bean(events);
        // it opens for whoever is out on the farm with it, once it is up
        if self.in_flower()
            && !(self.bean.seen && self.quilt.open)
            && self.scene == Scene::Farm
            && self.landing == 0
            && !self.farmer.driving
            && self.bean_since > SHOOTS
            && self.bean_at().is_some()
        {
            self.flower_opens(events);
        }
    }

    /// How much higher the farmer looks: up along the stalk, while it shoots up close by.
    pub(crate) fn looks_up(&self) -> f32 {
        let near = |at| self.globe().distance(self.farmer.pos, at) < 260.0;
        if self.bean_since < SHOOTS + 1.2 && self.bean_at().is_some_and(near) {
            200.0
        } else {
            0.0
        }
    }

    /// What comes of it all: the one place to change for another ending. The flower opens, and
    /// every farm has its light from then on (`flower_light`). Its seed comes to rest and swells
    /// up into a planet that is all the farmer's own (`quilt.rs`). Whoever saw it open before
    /// there was one sees it once more.
    fn flower_opens(&mut self, events: &mut Vec<Event>) {
        self.bean.seen = true;
        self.quilt.open = true;
        self.farmer.moving = 0.0;
        self.go(Scene::Flower);
        events.push(Event::FlowerOpened);
    }

    /// The planet that grows where the flower's seed comes to rest, in the picture of it.
    /// Whatever else opens with it belongs in `flower_opens`.
    pub(crate) fn seed_planet(&self) -> Option<u32> {
        self.quilt.open.then_some(YOURS)
    }

    /// The picture of the open flower, until the farmer has seen enough of it.
    pub(crate) fn step_flower(&mut self, input: &Input) {
        self.bean_since = (self.bean_since + DT).min(crate::looks::LONG);
        let pressed = input.newly_pressed(&self.prev);
        let on = pressed.a || pressed.b || pressed.start || pressed.mouse_left;
        if self.scene_age > OPENS && on {
            self.go(Scene::Farm);
            self.iris = 0;
            self.farmer.busy = self.farmer.busy.max(0.3);
            self.farmer.wave = 1.1;
        }
    }

    /// What must hold of it.
    pub(crate) fn check_bean(&self) -> Result<(), String> {
        let bean = &self.bean;
        let hoops = bean.hoops.iter().all(|h| (0.0..=1.0).contains(h));
        if bean.grown as usize > GROWTHS || !hoops {
            return Err(format!("the bean is {bean:?}"));
        }
        if bean.planted && !bean.came || !bean.planted && (bean.grown > 0 || self.bean_had().0 > 0)
        {
            return Err(format!("nobody planted the bean, and it is {bean:?}"));
        }
        Ok(())
    }
}

/// Seconds it takes to shoot up.
pub const SHOOTS: f32 = 2.6;
/// Steps of the picture of the flower before a press ends it.
pub const OPENS: u32 = 370;
