//! Between the planets. A farm the farmer leaves stands still as it is until they are back, so
//! nothing is ever lost or missed by going: `Left` in `kept.rs` is what stays, and all else
//! comes along. Once a rocket has been filled it flies wherever the farmer likes, both ways and
//! as often as they like, and takes a load of crops from the store beside it. Nothing here draws
//! from `World::rng`.

use crate::asks::Need;
use crate::kept::Left;
use crate::planet::*;
use crate::{CROPS, Crop, Event, News, Scene, Stage, World, lessons};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The star map while it is open: where to, and what comes along.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stars {
    pub to: u32,
    /// 0 the planets, and then the crops there are to load.
    pub row: u32,
    pub load: [u32; CROPS],
    /// It opened after a launch, so there is no farm to go back to but by flying.
    pub up: bool,
    /// Steps the rocket has been on its way, 0 until it goes.
    pub flies: u32,
}

/// Steps a flight takes on the map, and the landing after it.
pub const CROSSING: u32 = 170;
pub const LANDING: u32 = 96;
/// Crops more or less with a press.
const BY: u32 = 5;

impl World {
    /// Whether the rocket on this planet was ever filled: from then on it only flies.
    pub fn has_flown(&self) -> bool {
        self.flown & (1 << nth(self.planet)) != 0
    }

    /// The planets there are to fly to: all of them, once any rocket has been filled.
    pub fn open_planets(&self) -> impl Iterator<Item = u32> + '_ {
        (0..PLANETS as u32).filter(|&p| p != self.planet && self.flown != 0)
    }

    /// Whether the farmer ever was on a planet.
    pub fn been(&self, planet: u32) -> bool {
        self.planet == planet || self.away.iter().any(|l| l.planet == planet)
    }

    /// A farm the farmer left.
    pub fn left(&self, planet: u32) -> Option<&Left> {
        self.away.iter().find(|l| l.planet == planet)
    }

    /// How many crops the rocket takes: more for each rocket filled.
    pub fn hold(&self) -> u32 {
        let [first, more] = self.tuning.hold;
        first + more * self.flown.count_ones().saturating_sub(1)
    }

    /// How many of a crop lie by the rocket here.
    pub fn stored(&self, crop: Crop) -> u32 {
        self.store[crop as usize]
    }

    /// What is asked for on a planet that does not grow there, and is neither there yet nor on
    /// its way by pup.
    pub fn wanted_on(&self, planet: u32) -> [u32; CROPS] {
        let mut out = self.asked_on(planet);
        for crop in Crop::ALL {
            let there = self.stored_on(planet, crop) + self.coming(planet, crop, None);
            out[crop as usize] = out[crop as usize].saturating_sub(there);
        }
        out
    }

    /// What is asked for on a planet that does not grow there, whatever is there already.
    pub(crate) fn asked_on(&self, planet: u32) -> [u32; CROPS] {
        let mut out = [0; CROPS];
        for ask in crate::Ask::ALL {
            let card = ask.card();
            let told = self.town.told(ask);
            if card.planet != planet || card.pair == planet || told.stage == Stage::Done {
                continue;
            }
            let Need::Crops(want) = card.need else {
                continue;
            };
            // what is asked for only after something else can wait for the next flight
            let open = told.stage == Stage::Taken
                || (card.opens)(self)
                    && (card.after).is_none_or(|a| self.town.told(a).stage == Stage::Done);
            if !open {
                continue;
            }
            for crop in Crop::PAIRS[nth(card.pair)] {
                out[crop as usize] += want[crop.index()] - told.given[crop.index()];
            }
        }
        out
    }

    /// What the rocket is loaded with unless the farmer says otherwise: what is wanted there
    /// first, and then what grows here, for the market.
    pub fn usual_load(&self, to: u32) -> [u32; CROPS] {
        let mut room = self.hold();
        let mut out = [0; CROPS];
        let wanted = self.wanted_on(to);
        for crop in Crop::ALL {
            let n = wanted[crop as usize].min(self.stored(crop)).min(room);
            out[crop as usize] = n;
            room -= n;
        }
        let [a, b] = self.crops();
        for (crop, share) in [(a, room / 2), (b, room), (a, room)] {
            let rest = self.stored(crop) - out[crop as usize];
            let used: u32 = out.iter().sum();
            let n = rest.min(share).min(self.hold() - used);
            out[crop as usize] += n;
        }
        out
    }

    /// Where one would most likely want to go next: to town, or home from there.
    fn first_choice(&self) -> u32 {
        let main = MAIN;
        let mut open = self.open_planets();
        if self.planet != main {
            return main;
        }
        let been: Vec<u32> = self.open_planets().filter(|&p| self.been(p)).collect();
        been.last().copied().or(open.next()).unwrap_or(0)
    }

    /// The crops there are to load, and any that lie in the load already.
    pub fn loadable(&self) -> Vec<Crop> {
        let all = Crop::ALL.into_iter();
        all.filter(|&c| self.stored(c) > 0).collect()
    }

    pub(crate) fn open_stars(&mut self, up: bool, events: &mut Vec<Event>) {
        let to = self.first_choice();
        // what is in the hand goes in with the rest
        self.stow();
        self.open_stars_to(to, up, events);
    }

    pub(crate) fn open_stars_to(&mut self, to: u32, up: bool, events: &mut Vec<Event>) {
        self.stars = Some(Stars {
            to,
            row: 0,
            load: self.usual_load(to),
            up,
            flies: 0,
        });
        self.farmer.moving = 0.0;
        self.go(Scene::Stars);
        events.push(Event::PanelOpened);
    }

    /// The basket's crops and those in robots' arms go where they belong.
    fn stow(&mut self) {
        let basket = std::mem::take(&mut self.farmer.basket);
        self.farmer.odds = Default::default();
        for crop in self.crops() {
            self.store[crop as usize] += basket[crop.index()];
        }
    }

    pub(crate) fn step_stars(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let Some(mut s) = self.stars.take() else {
            self.go(Scene::Farm);
            return;
        };
        if s.flies > 0 {
            s.flies += 1;
            // whoever has seen it presses on
            let skips = s.flies > 20 && (pressed.a || pressed.start || pressed.mouse_left);
            if s.flies > CROSSING || skips {
                self.fly_to(s.to, s.load);
                self.landing = LANDING;
                events.push(Event::Landed);
                return;
            }
            self.stars = Some(s);
            return;
        }
        let there: Vec<u32> = self.open_planets().collect();
        let crops = self.loadable();
        // the last row leads to the pups' routes
        let routes = crops.len() as u32 + 1;
        let rows = routes + u32::from(!self.pups.is_empty() && !s.up);
        let was = (s.to, s.row, s.load);
        if pressed.down {
            s.row = (s.row + 1) % rows;
        } else if pressed.up {
            s.row = (s.row + rows - 1) % rows;
        }
        s.row = s.row.min(rows - 1);
        let way = i32::from(pressed.right) - i32::from(pressed.left);
        let choose = |s: &mut Stars, to: u32| {
            s.to = to;
            s.load = self.usual_load(to);
        };
        if way != 0 && s.row == 0 {
            let at = there.iter().position(|&p| p == s.to).unwrap_or(0) as i32;
            let n = there.len() as i32;
            choose(&mut s, there[(at + way).rem_euclid(n) as usize]);
        } else if way != 0 && s.row < routes {
            let crop = crops[s.row as usize - 1];
            s.load[crop as usize] = self.loads(&s.load, crop, way);
        }
        let mut goes = pressed.a && s.row != routes;
        let mut turns = pressed.a && s.row == routes;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && pressed.mouse_left
        {
            let at = vec2(x as f32, y as f32);
            use crate::stars_art as art;
            if let Some(&p) = there
                .iter()
                .find(|&&p| at.distance(art::ball(p).0) < art::ball(p).1 + 14.0)
            {
                s.row = 0;
                choose(&mut s, p);
            } else if art::go_button().contains(at) {
                goes = true;
            } else if art::back_button().contains(at) {
                leaves = true;
            } else if rows > routes && art::routes_button().contains(at) {
                turns = true;
            } else {
                for (i, &crop) in crops.iter().enumerate() {
                    for (k, way) in [(0, -1), (1, 1)] {
                        if art::knob(i as u32, k).contains(at) {
                            s.row = i as u32 + 1;
                            s.load[crop as usize] = self.loads(&s.load, crop, way);
                        }
                    }
                }
            }
        }
        if (s.to, s.row, s.load) != was {
            events.push(Event::Chose);
        }
        if self.scene_age < 10 {
            (goes, leaves, turns) = (false, false, false);
        }
        if turns {
            self.open_routes(Some(s.to), events);
            return;
        }
        if goes {
            if !s.up {
                // up from here, with everybody aboard
                self.crew_at_once();
            }
            s.flies = 1;
            events.push(Event::Away);
        } else if leaves {
            if s.up {
                self.stay();
            } else {
                self.go(Scene::Farm);
                self.farmer.busy = self.farmer.busy.max(0.3);
            }
            events.push(Event::PanelClosed { ordered: false });
            return;
        }
        self.stars = Some(s);
    }

    /// How many of a crop come along after a press for more or fewer.
    fn loads(&self, load: &[u32; CROPS], crop: Crop, way: i32) -> u32 {
        let now = load[crop as usize];
        let others = load.iter().sum::<u32>() - now;
        let most = self.stored(crop).min(self.hold() - others);
        if way > 0 {
            (now + BY).min(most)
        } else {
            now.saturating_sub(BY)
        }
    }

    /// The farm as it stays behind.
    fn stays(&self) -> Left {
        Left {
            planet: self.planet,
            steps: self.steps,
            tiles: self.kept_tiles(),
            crates: self.crates,
            crate_odds: self.crate_odds.clone(),
            cargo: self.cargo,
            store: self.store.to_vec(),
            fills: self.fills,
            by_hand: self.by_hand,
            by_robots: self.by_robots,
            round: self.round > 0,
            told_full: self.told_full,
            filled: self.filled,
            tractor: (self.tractor.pos, self.tractor.strength, self.tractor.welds),
            strollers: self.kept_strollers(),
            placed: self
                .decor
                .placed
                .iter()
                .map(crate::kept::KeptPlaced::of)
                .collect(),
            home: self.kept_home(),
            mine: crate::Mine {
                ore: [0; 3],
                visits: 0,
                ..self.mine.clone()
            },
            plan: self.crew.plan,
            fetching: self.crew.goes_on,
            water: self.water.works.clone(),
        }
    }

    /// The farm as it was left, about the farmer again.
    fn back_on(&mut self, left: Left) {
        self.steps = left.steps;
        self.take_tiles(left.tiles);
        self.crates = left.crates;
        self.crate_odds = left.crate_odds;
        self.cargo = left.cargo;
        for (n, was) in self.store.iter_mut().zip(left.store) {
            *n = was;
        }
        self.fills = left.fills;
        self.by_hand = left.by_hand;
        self.by_robots = left.by_robots;
        self.round = if left.round { 1000 } else { 0 };
        self.told_full = left.told_full;
        self.filled = left.filled;
        (self.tractor.pos, self.tractor.strength, self.tractor.welds) = left.tractor;
        self.take_strollers(left.strollers);
        // they never left the count of what there is, only the box
        for p in left.placed.iter().chain(&left.home.placed) {
            self.decor.store[p.piece as usize] += 1;
        }
        self.home.paper = left.home.paper;
        self.home.boards = left.home.boards;
        self.take_placed(left.placed, false);
        self.take_placed(left.home.placed, true);
        let (ore, visits) = (self.mine.ore, self.mine.visits);
        self.mine = crate::Mine {
            ore,
            visits,
            ..left.mine
        };
        self.crew.plan = left.plan;
        self.crew.goes_on = left.fetching;
        self.take_works(left.water);
    }

    /// Down on another planet with a load for its store. The farm that was left stands still,
    /// and the robots, what they learned, the tools and the box of decorations come along.
    pub(crate) fn fly_to(&mut self, to: u32, load: [u32; CROPS]) {
        self.crew_at_once();
        self.stow();
        for r in 0..self.robots.len() {
            // what it carries goes in a crate
            let c = self.crate_at(self.robots[r].pos);
            let r = &mut self.robots[r];
            let (load, odds) = (std::mem::take(&mut r.load), std::mem::take(&mut r.odds));
            for (there, n) in self.crates[c].iter_mut().zip(load) {
                *there += n;
            }
            self.crate_odds[c].join(odds);
        }
        for (n, gone) in self.store.iter_mut().zip(load) {
            *n -= gone.min(*n);
        }
        let from = self.planet;
        let left = self.stays();
        let was = std::mem::replace(self, World::blank(0, self.tuning.clone()));
        self.planet = nth(to) as u32;
        self.tiles = crate::farm::field(self.map(), false);
        self.rng = was.rng;
        self.clock = was.clock;
        self.flown = was.flown;
        self.scene = Scene::Farm;
        self.away = was.away;
        self.away.push(left);
        self.move_town(was.town);
        self.decor = was.decor;
        self.decor.placed.clear();
        // the extractors stay behind, and what the ore did for the robots comes along
        self.mine = crate::Mine {
            visits: was.mine.visits,
            ore: was.mine.ore,
            ..crate::Mine::new(self.planet)
        };
        self.crew = crate::Crew {
            plan: was.crew.plan,
            trips: was.crew.trips,
            ..crate::Crew::default()
        };
        self.farmer.seed = self.crops()[0];
        self.lessons = lessons::before_launch(&was.lessons);
        let back = self.away.iter().position(|l| l.planet == self.planet);
        if let Some(i) = back {
            let left = self.away.remove(i);
            self.back_on(left);
        } else {
            self.lessons = lessons::landed(&was.lessons);
        }
        for (n, more) in self.store.iter_mut().zip(load) {
            *n += more;
        }
        // the pups go on with their routes, wherever they are
        self.pups = was.pups;
        // the table comes along, with all that is in its jars
        self.lab = was.lab;
        self.open_lab();
        // and so does the bench, windmills and all
        self.forge = was.forge;
        self.open_forge();
        self.farmer.big_basket = was.farmer.big_basket;
        // the robots come out to the left
        self.farmer.pos = DOOR + vec2(74.0, 40.0);
        self.cam = self.farmer.pos + vec2(0.0, -30.0);
        if was.farmer.big_can {
            self.give_big_can();
        }
        let place = |id: &u32| was.robots.iter().position(|r| r.id == *id);
        let seats = was.crew.who.map(|id| id.as_ref().and_then(place));
        for r in was.robots {
            self.wake(r.kind);
            let Some(new) = self.robots.last_mut() else {
                continue;
            };
            new.made = r.made;
            new.ways = r.ways;
            new.past = r.past;
            new.past.retain(|(p, _)| *p != from);
            if r.ordered {
                new.past.push((from, r.order));
            }
            match new.past.iter().find(|(p, _)| *p == self.planet) {
                // it goes on with what it was told here
                Some(&(_, order)) => {
                    new.order = order;
                    new.ordered = true;
                    new.nap = None;
                }
                // it keeps its order, and asks if that still holds
                None => new.order = r.order,
            }
        }
        // and the crew keeps its seats
        for (seat, i) in self.crew.who.iter_mut().zip(seats) {
            *seat = i.and_then(|i| Some(self.robots.get(i)?.id));
        }
        self.crew_goes_on();
        if was.knows_then {
            self.learn_then();
        }
        self.fx.clear();
        self.news = Some((News::At(self.planet), 0));
        self.settle();
    }

    /// One step of the rocket on its way down.
    pub(crate) fn come_down(&mut self, events: &mut Vec<Event>) {
        self.landing -= 1;
        self.tick_looks();
        self.farmer.idle = 0.0;
        if self.landing == 26 {
            for x in [-50.0, -20.0, 20.0, 50.0] {
                self.dust(HOME + vec2(x, 10.0));
            }
        }
        if self.landing == 0 {
            self.farmer.wave = 1.6;
            // the press that chose this plants nothing
            self.farmer.busy = 0.3;
            self.steam(DOOR + vec2(0.0, -14.0), 6, 0.0);
            events.push(Event::WentOut);
        }
    }

    pub(crate) fn check_away(&self) -> Result<(), String> {
        for (i, left) in self.away.iter().enumerate() {
            if left.planet as usize >= PLANETS || left.planet == self.planet {
                return Err(format!("planet {} is left behind", left.planet));
            }
            if self.away[..i].iter().any(|l| l.planet == left.planet) {
                return Err(format!("planet {} is left twice", left.planet));
            }
            let (n, want) = (left.tiles.len(), map(left.planet).tiles());
            if n != want && n != map(0).tiles() {
                return Err(format!("{n} tiles on planet {}, not {want}", left.planet));
            }
        }
        if self.flown >> PLANETS != 0 {
            return Err(format!("flown from {:b}", self.flown));
        }
        if self.scene == Scene::Stars && self.stars.is_none() {
            return Err("a star map with nothing on it".into());
        }
        if let Some(s) = &self.stars
            && s.load.iter().sum::<u32>() > self.hold()
        {
            return Err(format!("{:?} is more than the rocket takes", s.load));
        }
        Ok(())
    }
}
