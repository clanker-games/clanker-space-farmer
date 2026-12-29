//! Between the planets. A farm the farmer leaves goes on by itself (`afar.rs`) with the robots who
//! stay there, and nothing is ever lost or missed by going: `Left` is what stays, and all else
//! comes along. Once a rocket has been filled it flies to every planet that is open (`opens.rs`),
//! both ways and as often as the farmer likes, and takes a load of crops from the store beside it.
//! Nothing here draws from `World::rng`.

use crate::afar::Left;
use crate::asks::Need;
use crate::opens::{LOCKS, SPRINGS};
use crate::planet::*;
use crate::robots::Robot;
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
    /// Whether the rocket on this planet was ever filled: from then on nothing more is counted.
    /// On the farmer's own planet nothing is, from the start.
    pub fn has_flown(&self) -> bool {
        self.on_own() || self.flown & (1 << nth(self.planet)) != 0
    }

    /// The planets there are to fly to: those that are open, once any rocket has been filled, and
    /// the farmer's own once the skybean's seed has come to rest.
    pub fn open_planets(&self) -> impl Iterator<Item = u32> + '_ {
        self.there_are()
            .filter(|&p| p != self.planet && self.flown != 0 && self.is_open(p))
    }

    /// Whether the farmer ever was on a planet.
    pub fn been(&self, planet: u32) -> bool {
        self.planet == planet || self.away.iter().any(|l| l.planet == planet)
    }

    /// A farm the farmer is not on.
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
        let mut out = self.asked_by_folk(planet);
        if planet == MAIN {
            // the skybean asks for all of them
            let lacks = self.bean_lacks();
            for crop in Crop::ALL {
                if !crop.grows_on(planet) {
                    out[crop as usize] += lacks[crop as usize];
                }
            }
        }
        out
    }

    /// The same of the neighbors alone.
    pub(crate) fn asked_by_folk(&self, planet: u32) -> [u32; CROPS] {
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
                || ask.is_due(self)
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
        // as much of one as of another, and then of whatever there is more of, but nothing that
        // the skybean here still wants
        let crops = self.crops();
        let bean = if self.planet == MAIN {
            self.bean_lacks()
        } else {
            [0; CROPS]
        };
        let even = room / crops.len() as u32;
        let first = crops[..crops.len() - 1].iter().map(|&crop| (crop, even));
        for (crop, share) in first.chain(crops.iter().rev().map(|&crop| (crop, room))) {
            let kept = out[crop as usize] + bean[crop as usize];
            let rest = self.stored(crop).saturating_sub(kept);
            let used: u32 = out.iter().sum();
            let n = rest.min(share).min(self.hold() - used);
            out[crop as usize] += n;
        }
        out
    }

    /// Where one would most likely want to go next: once the rocket here was filled on to the next
    /// planet nobody has been on, and else to town, or home from there.
    fn first_choice(&self, up: bool) -> u32 {
        let main = MAIN;
        if self.quilt.open && !self.been(YOURS) {
            return YOURS;
        }
        let mut open = self.open_planets();
        if (self.full() || self.has_flown())
            && let Some(new) = self.open_planets().find(|&p| !self.been(p))
        {
            return new;
        }
        if self.has_a_rocket_for_it()
            && let Some(next) = self.closed().next()
            && (up || self.may_open(next).is_ok())
        {
            // a full rocket has earned one, and it is to be chosen yet
            return next;
        }
        if self.planet != main && self.is_open(main) {
            return main;
        }
        let been: Vec<u32> = self.open_planets().filter(|&p| self.been(p)).collect();
        let open = been.last().copied().or(open.next());
        open.or(self.closed().next()).unwrap_or(0)
    }

    /// The load the star map begins with: none for a planet that is closed.
    fn load_for(&self, to: u32) -> [u32; CROPS] {
        if self.is_open(to) {
            self.usual_load(to)
        } else {
            [0; CROPS]
        }
    }

    /// The crops there are to load, and any that lie in the load already.
    pub fn loadable(&self) -> Vec<Crop> {
        let all = Crop::ALL.into_iter();
        all.filter(|&c| self.stored(c) > 0).collect()
    }

    pub(crate) fn open_stars(&mut self, up: bool, events: &mut Vec<Event>) {
        let to = self.first_choice(up);
        // what is in the hand goes in with the rest
        self.stow();
        self.open_stars_to(to, up, events);
    }

    pub(crate) fn open_stars_to(&mut self, to: u32, up: bool, events: &mut Vec<Event>) {
        self.stars = Some(Stars {
            to,
            row: 0,
            load: self.load_for(to),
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
        for crop in self.crops().iter().copied() {
            self.store[crop as usize] += basket[crop];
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
        if let Some((_, age)) = &mut self.sprung {
            *age += 1;
            if *age > SPRINGS {
                self.sprung = None;
            }
        }
        // the closed ones can be looked at too, and there is nothing to load for them
        let there: Vec<u32> = self.there_are().filter(|&p| p != self.planet).collect();
        let shut = !self.is_open(s.to);
        let crops = if shut { Vec::new() } else { self.loadable() };
        // the last rows lead to the pups' routes, and to who stays
        let routes = crops.len() as u32 + 1;
        let routed = !self.pups.is_empty() && !s.up && !shut;
        let who = routes + u32::from(routed);
        let rows = who + u32::from(!self.robots.is_empty() && !shut);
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
            s.load = self.load_for(to);
        };
        if way != 0 && s.row == 0 {
            let at = there.iter().position(|&p| p == s.to).unwrap_or(0) as i32;
            let n = there.len() as i32;
            choose(&mut s, there[(at + way).rem_euclid(n) as usize]);
        } else if way != 0 && s.row < routes {
            let crop = crops[s.row as usize - 1];
            s.load[crop as usize] = self.loads(&s.load, crop, way);
        }
        let mut turns = pressed.a && routed && s.row == routes;
        let mut asks = pressed.a && rows > who && s.row == who;
        let mut goes = pressed.a && !turns && !asks;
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
            } else if routed && art::routes_button().contains(at) {
                turns = true;
            } else if rows > who && art::who_button().contains(at) {
                asks = true;
            } else {
                for (i, &crop) in crops.iter().enumerate() {
                    for (k, way) in [(0, -1), (1, 1)] {
                        if art::knob(i as u32, k, crops.len()).contains(at) {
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
            (goes, leaves, turns, asks) = (false, false, false, false);
        }
        if turns {
            self.open_routes(Some(s.to), events);
            return;
        }
        if goes && !self.is_open(s.to) {
            // the first press opens it, and the next one flies
            if self.buy_planet(s.to, events) {
                s.load = self.usual_load(s.to);
            }
            self.stars = Some(s);
            return;
        }
        if self.sprung.is_some_and(|(p, age)| p == s.to && age < 20) {
            // whoever presses twice does not fly by mistake
            goes = false;
        }
        if goes && (!self.has_asked() || self.too_many_for(s.to) > 0) {
            // once on every farm it asks by itself, and when some have to stay
            asks = true;
        }
        if asks {
            self.stars = Some(s);
            self.open_stay(events);
            return;
        }
        if goes {
            self.stars = Some(s);
            self.lift_off(events);
            return;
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

    /// Up from here with whoever comes along.
    pub(crate) fn lift_off(&mut self, events: &mut Vec<Event>) {
        let Some(mut s) = self.stars.take() else {
            return;
        };
        if !s.up {
            self.crew_at_once();
        }
        s.flies = 1;
        self.stars = Some(s);
        events.push(Event::Away);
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

    /// The farm as it stays behind, with whoever stays there.
    fn stays(&mut self) -> Left {
        let (robots, comes) = std::mem::take(&mut self.robots)
            .into_iter()
            .partition(|r: &Robot| r.stays);
        self.robots = comes;
        let mut left = Left {
            planet: self.planet,
            steps: self.steps,
            tiles: std::mem::take(&mut self.tiles),
            plots: std::mem::take(&mut self.plots),
            crates: self.crates,
            crate_odds: self.crate_odds.clone(),
            cargo: self.cargo,
            store: self.store,
            fills: self.fills,
            by_hand: self.by_hand,
            by_robots: self.by_robots,
            round: self.round > 0,
            told_full: self.told_full,
            filled: self.filled,
            tractor: (self.tractor.pos, self.tractor.strength, self.tractor.welds),
            strollers: std::mem::take(&mut self.strollers),
            placed: self
                .decor
                .placed
                .iter()
                .map(crate::kept::KeptPlaced::of)
                .collect(),
            home: self.kept_home(),
            mine: crate::Mine {
                ore: [0; crate::ORES],
                visits: 0,
                ..self.mine.clone()
            },
            plan: self.crew.plan,
            fetching: self.crew.goes_on,
            water: self.water.works.clone(),
            lights: self.leave_lights(),
            pans: self.pans,
            robots,
            had: self.cargo,
            quiet: 0,
        };
        let ids: Vec<u32> = left.robots.iter().map(|r| r.id).collect();
        for r in &mut left.robots {
            // whoever was never told anything goes by the order it came with
            r.ordered = true;
            r.mate = r.mate.filter(|mate| ids.contains(mate));
            r.fix = r.fix.filter(|_| false);
        }
        left
    }

    /// The farm as it was left, about the farmer again.
    fn back_on(&mut self, left: Left) {
        self.steps = left.steps;
        self.tiles = left.tiles;
        self.plots = left.plots;
        self.crates = left.crates;
        self.crate_odds = left.crate_odds;
        self.cargo = left.cargo;
        self.store = left.store;
        self.fills = left.fills;
        self.by_hand = left.by_hand;
        self.by_robots = left.by_robots;
        self.round = if left.round { 1000 } else { 0 };
        self.told_full = left.told_full;
        self.filled = left.filled;
        (self.tractor.pos, self.tractor.strength, self.tractor.welds) = left.tractor;
        self.strollers = left.strollers;
        self.pans = left.pans;
        self.town.cogs += std::mem::take(&mut self.pans.jar);
        self.robots = left.robots;
        for r in &mut self.robots {
            // they have oiled each other for the day the farmer comes home
            r.wear = 0.0;
        }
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
        self.take_lights(left.lights);
    }

    /// Down on another planet with a load for its store. The farm that is left goes on with the
    /// robots who stay, and the others, what they learned, the tools and the box of decorations
    /// come along.
    pub(crate) fn fly_to(&mut self, to: u32, load: [u32; CROPS]) {
        self.crew_at_once();
        self.stow();
        for _ in 0..self.too_many_for(to) {
            // there is no light for the last of them there
            let comes = |r: &Robot| r.made.is_some() && !r.stays;
            if let Some(i) = self.robots.iter().rposition(comes) {
                self.robots[i].stays = true;
            }
        }
        for r in 0..self.robots.len() {
            if self.robots[r].stays {
                continue;
            }
            // what it carries goes in a crate
            let c = self.crate_at(self.robots[r].pos);
            let r = &mut self.robots[r];
            let (load, odds) = (std::mem::take(&mut r.load), std::mem::take(&mut r.odds));
            self.crates[c].add(load);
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
        // nobody is numbered twice, whoever stays where
        self.ids = was.ids;
        self.asked = was.asked;
        self.clock = was.clock;
        self.flown = was.flown;
        self.toward = was.toward;
        self.opened = was.opened | (1 << self.planet) & LOCKS;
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
        let mut news = News::At(self.planet);
        if let Some(i) = back {
            let left = self.away.remove(i);
            if !left.robots.is_empty() {
                news = News::Back {
                    planet: left.planet,
                    came: left.came_in(),
                    cogs: left.pans.jar,
                    robots: left.robots.len() as u32,
                };
            }
            self.back_on(left);
        } else {
            self.lessons = lessons::landed(&was.lessons);
            if self.on_own() {
                // there is nothing here but what is plowed, so the tractor comes welded
                self.tractor.strength = self.tuning.weld_tiles as u32;
                self.tractor.welds = 1;
            }
        }
        for (n, more) in self.store.iter_mut().zip(load) {
            *n += more;
        }
        // the pups go on with their routes, wherever they are
        self.pups = was.pups;
        // the skybean stands where it was planted, and feeds on what comes there meanwhile
        self.bean = was.bean;
        // and the farmer's own planet looks as it did
        self.quilt = was.quilt;
        self.sewn = was.sewn;
        // the table comes along, with all that is in its jars
        self.lab = was.lab;
        // and so does the bench, windmills and all
        self.forge = was.forge;
        if self.on_own() {
            // no rocket is filled here, so nothing is left to wait for
            self.open_lab();
            self.open_forge();
        }
        self.farmer.big_basket = was.farmer.big_basket;
        // the robots come out to the left
        self.farmer.pos = DOOR + vec2(74.0, 40.0);
        self.cam = self.farmer.pos + vec2(0.0, -30.0);
        if was.farmer.big_can {
            self.give_big_can();
        }
        for r in was.robots {
            let mut new = Robot {
                made: r.made,
                ways: r.ways,
                wanted: r.wanted,
                past: r.past,
                past_also: r.past_also,
                ..Robot::new(r.id, r.kind)
            };
            self.steam(DOOR + vec2(0.0, -14.0), 5, 0.0);
            self.stars(DOOR + vec2(0.0, -30.0), 5, 0.12);
            new.past.retain(|(p, _)| *p != from);
            new.past_also.retain(|(p, _)| *p != from);
            if r.ordered {
                new.past.push((from, r.order));
                new.past_also.extend(r.also.map(|also| (from, also)));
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
            let was = (new.past_also.iter()).find(|(p, _)| *p == self.planet);
            // told before it had a chip, it knows no more than it did
            new.also = r.also.map(|also| was.map_or(also, |&(_, order)| order));
            if r.order.rule.is_some() {
                new.learn_when();
            }
            new.keep_to_rules(self.crops());
            self.robots.push(new);
        }
        // the crew keeps its seats, also those of who is not here
        self.crew.who = was.crew.who;
        self.crew_goes_on();
        if was.knows_then {
            self.learn_then();
        }
        self.fx.clear();
        self.news = Some((news, 0));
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
            crate::kept::check_tiles(&left.tiles, &left.plots, left.planet)?;
            let globe = map(left.planet).globe(self.tuning.wrap);
            crate::kept::check_robots(&left.robots, globe)?;
            if left.robots.iter().any(|r| !r.ordered || r.trip.is_some()) {
                return Err(format!("somebody on planet {} is not at work", left.planet));
            }
            if left.by_hand + left.by_robots != left.cargo.sum() {
                return Err(format!("{:?} in the rocket on {}", left.cargo, left.planet));
            }
        }
        let mut ids: Vec<u32> = self.everybody().map(|r| r.id).collect();
        ids.sort_unstable();
        if ids.windows(2).any(|w| w[0] == w[1]) {
            return Err(format!("robots are numbered {ids:?}"));
        }
        if self.afar || self.scene == Scene::Stay && self.staying.is_none() {
            return Err("a page or a farm that is half done".into());
        }
        if self.flown >> WILD != 0 {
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
