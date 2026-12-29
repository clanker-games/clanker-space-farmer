//! The crew: up to four of the farmer's own robots, sent into the cave at the ring of a bell.
//! They walk to the rock, go down, do what their sentence says and come home, whether the
//! farmer watches, goes along or farms on. What they do down there is `hands.rs`; the floors are
//! `den.rs`'s, and the page they are sent from is `crew_page.rs`. Nothing here draws from
//! `World::rng`, and a farm that never rings the bell goes on as it did.

use crate::cave::{self, FLOORS};
use crate::den::{Den, Way, ores};
use crate::hands::{Doing, Hand, Leads, Stand, Ways};
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// How many go at a time.
pub const SEATS: usize = 4;

/// What a crew is sent for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Errand {
    /// To clear the next floor, and set up its extractors.
    #[default]
    Clear,
    /// To empty the extractors.
    Fetch,
}

/// When a crew that fights comes home.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Until {
    Done,
    One,
    #[default]
    Two,
}

/// Every floor, where a floor is asked for.
pub const EVERYWHERE: u8 = FLOORS as u8;

/// The crew's own sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewPlan {
    pub errand: Errand,
    pub until: Until,
    /// Which extractors to empty: a floor's, or all of them.
    pub place: u8,
    /// To go back for more whenever there is some.
    pub again: bool,
}

impl Default for CrewPlan {
    fn default() -> CrewPlan {
        CrewPlan {
            errand: Errand::Clear,
            until: Until::Two,
            place: EVERYWHERE,
            again: true,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Crew {
    pub plan: CrewPlan,
    /// Who goes, by their ids.
    pub who: [Option<u32>; SEATS],
    /// Where on its page one is: the line and the blank.
    pub choice: (u32, u32),
    /// Why the page did not send them, and steps since it said so.
    pub said: Option<(Refusal, u32)>,
    pub out: Option<Trip>,
    /// Trips made, and how the last one went.
    pub trips: u32,
    pub last: Option<Report>,
    /// They were called out for a launch, and go back for ore once the farmer is here again.
    pub goes_on: bool,
}

/// Why nobody sets off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Nobody,
    NothingToFetch,
}

/// How a trip went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub floor: u32,
    pub cleared: bool,
    pub ore: u32,
    pub downs: u32,
    /// They came to somebody they could do nothing to.
    #[serde(default)]
    pub vain: bool,
}

/// A robot's part in a trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Leg {
    /// On its way to the rock's mouth.
    Going,
    /// In it: on a floor, or between two.
    Under,
}

/// Somebody between two places nobody sees them walk: to a floor, or out of the mouth.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Passing {
    pub hand: Hand,
    pub steps: u32,
    pub to: Option<u32>,
}

/// A trip under way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trip {
    /// Steps since the bell.
    pub age: u32,
    /// The floor they are at, or on their way to.
    pub floor: u32,
    /// Floors they still go on to.
    pub route: Vec<u32>,
    pub between: Vec<Passing>,
    /// They are done, or have had enough: out with them.
    pub home: bool,
    /// The farmer called them, and they do not go again by themselves.
    pub called: bool,
    /// They are at their farm work until there is something to fetch.
    pub rests: bool,
    pub report: Report,
    pub dents: u32,
    pub downs: u32,
    /// What there is left to beat on their floor, and seconds since that was more.
    left: u32,
    vain: f32,
}

impl Trip {
    fn new(route: &[u32]) -> Trip {
        Trip {
            age: 0,
            floor: route[0],
            route: route[1..].to_vec(),
            between: Vec::new(),
            home: false,
            called: false,
            rests: false,
            report: Report {
                floor: route[0],
                ..Report::default()
            },
            dents: 0,
            downs: 0,
            left: 0,
            vain: 0.0,
        }
    }
}

/// Steps it takes to pass a floor on the way.
const PASS: u32 = 100;
/// Steps they farm at least between two trips for ore.
const REST: u32 = 50 * 60;
/// Seconds they go on where they get nowhere.
const VAIN: f32 = 40.0;
/// Steps after which a robot that has not found the mouth is taken to be there.
const LOST: u32 = 40 * 60;

/// What a floor is called.
pub fn called(floor: u32) -> &'static str {
    ["the cave", "the cellar", "the bedroom"][floor.min(FLOORS - 1) as usize]
}

impl World {
    /// Where one stands to ring the bell.
    pub fn bell_front(&self) -> Option<Vec2> {
        Some(self.map().bell? + vec2(0.0, 20.0))
    }

    /// A robot of this id, wherever it is.
    pub fn robot(&self, id: u32) -> Option<&crate::Robot> {
        self.robots.iter().find(|r| r.id == id)
    }

    /// Those who go, as they stand on the page.
    pub fn goers(&self) -> impl Iterator<Item = &crate::Robot> {
        self.crew
            .who
            .iter()
            .flatten()
            .filter_map(|&id| self.robot(id))
    }

    /// Floors there is ore to fetch from, by the crew's sentence.
    pub fn fetches(&self) -> Vec<u32> {
        let place = self.crew.plan.place;
        (0..self.mine.floors())
            .filter(|&f| place == EVERYWHERE || u32::from(place) == f)
            .filter(|&f| self.mine.clear(f) && self.waits(f) > 0)
            .collect()
    }

    /// Ore they could all carry between them.
    fn carries(&self) -> u32 {
        self.goers()
            .filter_map(|r| Some(Hand::new(r, r.made?, &self.tuning, Vec2::ZERO)))
            .map(|h| h.room(&self.tuning))
            .sum()
    }

    /// The floors they go to for it: the one with the most if that is all they can carry.
    fn way_to_fetch(&self) -> Vec<u32> {
        let floors = self.fetches();
        let most = floors.iter().copied().rev().max_by_key(|&f| self.waits(f));
        match most {
            Some(f) if self.waits(f) >= self.carries() => vec![f],
            _ => floors,
        }
    }

    /// A seat for everybody who has none, and none for who is gone.
    pub(crate) fn seat_crew(&mut self) {
        let built: Vec<u32> = self.crew().map(|r| r.id).collect();
        for seat in &mut self.crew.who {
            seat.take_if(|id| !built.contains(id));
        }
        if self.crew.trips == 0 && self.crew.who.iter().all(Option::is_none) {
            // the first time all who can go do
            for (seat, id) in self.crew.who.iter_mut().zip(built) {
                *seat = Some(id);
            }
        }
        if self.mine.next().is_none() {
            self.crew.plan.errand = Errand::Fetch;
        } else if !self.mine.cleared {
            self.crew.plan.errand = Errand::Clear;
        }
        let place = self.crew.plan.place;
        if place != EVERYWHERE && !self.mine.clear(place.into()) {
            self.crew.plan.place = EVERYWHERE;
        }
    }

    /// The bell is rung, as its page would. Whether anybody went.
    pub fn rings(&mut self, events: &mut Vec<Event>) -> bool {
        self.seat_crew();
        self.send_crew(events)
    }

    /// Off with them. Whether anybody went.
    pub(crate) fn send_crew(&mut self, events: &mut Vec<Event>) -> bool {
        if self.map().bell.is_none() {
            return false;
        }
        if self.goers().next().is_none() {
            self.crew.said = Some((Refusal::Nobody, 0));
            events.push(Event::Refused);
            return false;
        }
        let route = match self.crew.plan.errand {
            Errand::Clear => self.mine.next().into_iter().collect(),
            Errand::Fetch => self.way_to_fetch(),
        };
        if route.is_empty() && !(self.crew.plan.errand == Errand::Fetch && self.crew.plan.again) {
            self.crew.said = Some((Refusal::NothingToFetch, 0));
            events.push(Event::Refused);
            return false;
        }
        self.crew.said = None;
        self.crew.goes_on = false;
        self.crew.trips += 1;
        self.head_out(&route, events);
        true
    }

    /// The trip itself: to these floors, or to wait until there is ore on any.
    fn head_out(&mut self, route: &[u32], events: &mut Vec<Event>) {
        if route.is_empty() {
            self.crew.out = Some(Trip {
                rests: true,
                ..Trip::new(&[0])
            });
            return;
        }
        self.crew.out = Some(Trip::new(route));
        let ids: Vec<u32> = self.goers().map(|r| r.id).collect();
        for &id in &ids {
            let Some(i) = self.robots.iter().position(|r| r.id == id) else {
                continue;
            };
            // what it carries goes in a crate, and its job is somebody else's
            let c = self.crate_at(self.robots[i].pos);
            let r = &mut self.robots[i];
            r.trip = Some(Leg::Going);
            r.job = None;
            r.mate = None;
            r.fix = None;
            r.work = 0.0;
            r.nap = None;
            r.away = false;
            r.glad = 0.0;
            let load = std::mem::take(&mut r.load);
            let odds = std::mem::take(&mut r.odds);
            for (there, n) in self.crates[c].iter_mut().zip(load) {
                *there += n;
            }
            self.crate_odds[c].join(odds);
        }
        for r in &mut self.robots {
            if r.mate.is_some_and(|mate| ids.contains(&mate)) {
                r.mate = None;
                r.fix = None;
            }
        }
        events.push(Event::CrewSent {
            n: ids.len() as u32,
        });
    }

    /// Where a robot on its way to the cave walks to, and in with it once it is there.
    pub(crate) fn walks_in(&mut self, i: usize) -> Option<Vec2> {
        let mouth = self.mouth()?;
        let wrap = self.globe();
        let trip = self.crew.out.as_mut()?;
        let r = &self.robots[i];
        let near = wrap.distance(r.pos, mouth) < 34.0;
        if !near && trip.age < LOST {
            return Some(mouth + vec2(0.0, -4.0));
        }
        let Some(make) = r.made else {
            self.robots[i].trip = None;
            return None;
        };
        let door = cave::door(cave::floor(self.planet, trip.floor));
        let hand = Hand::new(r, make, &self.tuning, door);
        trip.between.push(Passing {
            hand,
            steps: 40 + trip.floor * PASS,
            to: Some(trip.floor),
        });
        let r = &mut self.robots[i];
        r.trip = Some(Leg::Under);
        r.pos = wrap.norm(mouth);
        r.moving = 0.0;
        None
    }

    /// All of them in at the mouth and down where they are going, for a start that is there.
    pub(crate) fn crew_at_the_door(&mut self) {
        let Some(mouth) = self.mouth() else { return };
        for i in 0..self.robots.len() {
            if self.robots[i].trip == Some(Leg::Going) {
                self.robots[i].pos = mouth;
                self.walks_in(i);
            }
        }
        for b in self.crew.out.iter_mut().flat_map(|t| &mut t.between) {
            b.steps = 1;
        }
    }

    /// How many of the crew are still on their way to the mouth.
    fn still_going(&self) -> bool {
        self.robots.iter().any(|r| r.trip == Some(Leg::Going))
    }

    /// The floor the crew is on, wherever the farmer is.
    pub fn raid(&self) -> Option<&Den> {
        self.den
            .iter()
            .chain(&self.below)
            .find(|den| !den.crew.is_empty())
    }

    /// Everybody of the crew that is under the ground, on a floor or on the way.
    pub fn hands(&self) -> impl Iterator<Item = &Hand> {
        let between = self.crew.out.iter().flat_map(|t| &t.between);
        self.den
            .iter()
            .chain(&self.below)
            .flat_map(|den| &den.crew)
            .chain(between.map(|b| &b.hand))
    }

    /// One step of a trip, on whatever floor the farmer is not.
    pub(crate) fn step_crew(&mut self, events: &mut Vec<Event>) {
        if let Some((_, age)) = &mut self.crew.said {
            *age += 1;
        }
        let Some(trip) = &mut self.crew.out else {
            return;
        };
        trip.age = trip.age.saturating_add(1);
        if trip.rests {
            self.crew_rests(events);
            return;
        }
        if let Some(mut den) = self.below.take() {
            den.age = den.age.saturating_add(1);
            for fx in &mut den.fx {
                fx.age += DT;
            }
            den.fx.retain(|fx| fx.age < fx.life());
            den.shake = 0.0;
            let plan = cave::floor(self.planet, den.floor);
            let mut told = Vec::new();
            self.live(&mut den, plan, &mut told);
            events.extend(told.into_iter().filter(Event::is_the_crews));
            if !den.crew.is_empty() {
                self.below = Some(den);
            }
        }
        self.crew_passes(events);
        self.crew_ends(events);
    }

    /// At work on the farm until the glasses are worth the walk.
    fn crew_rests(&mut self, events: &mut Vec<Event>) {
        if !self.clock.is_multiple_of(60) {
            return;
        }
        if self.goers().next().is_none() {
            self.crew.out = None;
            return;
        }
        let floors = self.fetches();
        let ore: u32 = floors.iter().map(|&f| self.waits(f)).sum();
        let place = self.crew.plan.place;
        let there =
            (0..self.mine.floors()).filter(|&f| place == EVERYWHERE || u32::from(place) == f);
        let theirs = |w: &&crate::Work| w.runs() && !w.dig.floats;
        let holds = |f: u32| -> u32 {
            let rigs = self.mine.rigs(f).iter().filter(theirs);
            rigs.map(|w| w.dig.room(&self.tuning)).sum()
        };
        // all they can carry, or what the glasses hold if that is less
        let worth = self.carries().min(there.map(holds).sum::<u32>() * 7 / 10);
        let age = self.crew.out.as_ref().map_or(0, |t| t.age);
        if age > REST && ore >= worth.max(1) {
            let route = self.way_to_fetch();
            self.head_out(&route, events);
        }
    }

    /// Those between two places get there.
    fn crew_passes(&mut self, events: &mut Vec<Event>) {
        let Some(trip) = &mut self.crew.out else {
            return;
        };
        for b in &mut trip.between {
            b.steps = b.steps.saturating_sub(1);
        }
        let mut waiting = std::mem::take(&mut trip.between);
        let mut left = Vec::new();
        // one at a time through a door
        let mut through = false;
        for b in waiting.drain(..) {
            if b.steps > 0 || through {
                left.push(b);
                continue;
            }
            match b.to {
                None => {
                    self.comes_out(b.hand, events);
                    through = true;
                }
                Some(floor) => {
                    let here = self.den.as_ref().is_some_and(|den| den.floor == floor);
                    let taken = self.below.as_ref().is_some_and(|den| den.floor != floor);
                    if !here && taken {
                        // the last of them is still on the stairs
                        left.push(b);
                        continue;
                    }
                    self.comes_to(floor, b.hand);
                    through = true;
                }
            }
        }
        if through {
            for b in &mut left {
                b.steps = b.steps.max(26);
            }
        }
        if let Some(trip) = &mut self.crew.out {
            trip.between = left;
        }
    }

    /// In at the passage of a floor.
    fn comes_to(&mut self, floor: u32, mut hand: Hand) {
        let door = cave::door(cave::floor(self.planet, floor));
        let den = match &mut self.den {
            Some(den) if den.floor == floor => den,
            _ => {
                if self.below.is_none() {
                    self.below = Some(self.fresh_den(floor));
                }
                let Some(den) = &mut self.below else { return };
                den
            }
        };
        let side = if den.crew.len().is_multiple_of(2) {
            -12.0
        } else {
            12.0
        };
        hand.pos = door + vec2(side, 6.0);
        hand.act = Doing::Ready;
        den.crew.push(hand);
    }

    /// Out of the rock's mouth, with what it carries.
    fn comes_out(&mut self, hand: Hand, events: &mut Vec<Event>) {
        let Some(mouth) = self.mouth() else { return };
        for (ore, n) in crate::Ore::ALL.into_iter().zip(hand.load) {
            if n > 0 {
                self.bank(ore, n, events);
            }
        }
        let n = hand.loaded();
        if let Some(trip) = &mut self.crew.out {
            trip.report.ore += n;
        }
        let wrap = self.globe();
        let Some(r) = self.robots.iter_mut().find(|r| r.id == hand.robot) else {
            return;
        };
        let side = (hand.robot % 4) as f32 * 26.0 - 40.0;
        r.trip = None;
        r.pos = wrap.norm(mouth + vec2(side, 24.0));
        r.age = 0;
        // a fight costs it oil, and nothing else
        let lost = (hand.most - hand.hearts) as f32 / hand.most as f32;
        r.wear = (r.wear + 0.1 + lost * 0.4).min(1.0);
        if hand.up() {
            r.glad = 0.0;
        } else {
            r.wear = r.wear.max(0.92);
        }
        let at = r.pos;
        self.steam(at + vec2(0.0, -14.0), 4, 0.0);
        if n > 0 {
            self.stars(at + vec2(0.0, -40.0), 5, 0.1);
        }
    }

    /// Everybody is out again: how it went, and whether they go back.
    fn crew_ends(&mut self, events: &mut Vec<Event>) {
        let Some(trip) = &self.crew.out else { return };
        if !trip.between.is_empty() || self.robots.iter().any(|r| r.trip.is_some()) {
            return;
        }
        let report = Report {
            downs: trip.downs,
            ..trip.report
        };
        self.crew.last = Some(report);
        let again = self.crew.plan.errand == Errand::Fetch && self.crew.plan.again && !trip.called;
        self.crew.out = again.then(|| Trip {
            rests: true,
            ..Trip::new(&[0])
        });
        events.push(Event::CrewHome {
            floor: report.floor,
            cleared: report.cleared,
            ore: report.ore,
            downs: report.downs,
        });
    }

    /// They are called home, as the page would.
    pub fn calls(&mut self, events: &mut Vec<Event>) {
        self.call_home(events);
    }

    /// Home with them, whatever they are at.
    pub(crate) fn call_home(&mut self, events: &mut Vec<Event>) {
        let Some(trip) = &mut self.crew.out else {
            return;
        };
        if trip.rests {
            self.crew.out = None;
        } else {
            trip.home = true;
            trip.called = true;
            trip.route.clear();
            for b in &mut trip.between {
                b.to = None;
            }
            // whoever had not gone in yet goes back to work
            for r in &mut self.robots {
                if r.trip == Some(Leg::Going) {
                    r.trip = None;
                }
            }
        }
        events.push(Event::CrewCalled);
    }

    /// The rocket waits for nobody: out of the cave with all of them, at once.
    pub(crate) fn crew_at_once(&mut self) {
        let Some(trip) = self.crew.out.take() else {
            return;
        };
        let plan = self.crew.plan;
        self.crew.goes_on = plan.errand == Errand::Fetch && plan.again && !trip.called;
        let mut hands: Vec<Hand> = trip.between.into_iter().map(|b| b.hand).collect();
        for den in self.den.iter_mut().chain(&mut self.below) {
            hands.append(&mut den.crew);
        }
        self.below = None;
        for hand in hands {
            self.comes_out(hand, &mut Vec::new());
        }
        for r in &mut self.robots {
            r.trip = None;
        }
    }

    /// The farmer is back: those who fetch ore again and again go on with it.
    pub(crate) fn crew_goes_on(&mut self) {
        if std::mem::take(&mut self.crew.goes_on) && self.goers().next().is_some() {
            self.crew.out = Some(Trip {
                rests: true,
                ..Trip::new(&[0])
            });
        }
    }

    /// Where the crew on a floor goes next, all of them together.
    pub(crate) fn crew_leads(
        &mut self,
        den: &mut Den,
        plan: &'static [&'static str],
        events: &mut Vec<Event>,
    ) -> Leads {
        let n = den.crew.len();
        let door = cave::door(plan);
        let fetches = self.crew.plan.errand == Errand::Fetch;
        let gathering = self.still_going() && (den.lit <= 0.0 || fetches);
        let waiting = |trip: &Trip| {
            trip.between.iter().any(|b| b.to == Some(den.floor)) || gathering && trip.age < 20 * 60
        };
        let up = den.crew.iter().filter(|h| h.up()).count();
        let downs = n - up;
        // the farmer goes ahead, unless they only stand there
        let farmer = den.way == Way::Here && den.hearts > 0 && self.farmer.idle < 5.0;
        let first = den
            .crew
            .iter()
            .find(|h| h.up() && h.ways.stand == Stand::Front)
            .or_else(|| den.crew.iter().find(|h| h.up() && !farmer));
        let ahead = first.map(|h| h.robot);
        let heart = match first {
            Some(h) => h.pos,
            None if farmer => den.pos,
            None => door,
        };
        let mut leads = Leads {
            home: false,
            out: door + vec2(0.0, 40.0),
            to: None,
            ahead,
            heart,
            rigs: vec![None; n],
        };
        let until = self.crew.plan.until;
        let errand = self.crew.plan.errand;
        let cleared = self.mine.clear(den.floor);
        let lots = self.mine.gone(den.floor);
        let Some(trip) = &mut self.crew.out else {
            leads.home = true;
            return leads;
        };
        let waits = waiting(trip);
        let enough = match until {
            Until::Done => false,
            Until::One => downs >= 1,
            Until::Two => downs >= 2.min(n),
        };
        let left = den.pests.iter().map(|p| p.left).sum::<u32>()
            + den.foe.as_ref().map_or(0, |f| f.left)
            + 100 * lots;
        if left != trip.left || cleared || waits || farmer {
            trip.left = left;
            trip.vain = 0.0;
        } else {
            trip.vain += DT;
        }
        if !trip.home && !cleared && trip.vain > VAIN {
            // nobody there can do anything about whoever is left
            trip.home = true;
            trip.report.vain = true;
            events.push(Event::CrewTurns);
        }
        if !trip.home && !cleared && (up == 0 && !waits || enough) {
            trip.home = true;
            events.push(Event::CrewTurns);
        }
        if trip.home {
            leads.home = true;
            return leads;
        }
        if den.floor < trip.floor {
            // on to the next floor
            leads.home = true;
            leads.out = cave::hole(plan, den.floor).unwrap_or(leads.out);
            return leads;
        }
        if !cleared {
            if waits {
                // together, or not at all
                leads.heart = door + vec2(0.0, -120.0);
                return leads;
            }
            leads.to = self.lair(den.floor).or(den.foe.as_ref().map(|f| f.pos));
            return leads;
        }
        if den.floor == trip.floor && errand == Errand::Clear {
            trip.report.cleared = true;
        }
        if den.foe.is_some() || den.lit < 2.6 {
            // the lamps come on, and he goes his way
            return leads;
        }
        // to the extractors: the nearest to each, one at a time
        let rigs = self.mine.rigs(den.floor);
        let wants = |j: usize| match errand {
            Errand::Clear => !rigs[j].runs(),
            Errand::Fetch => rigs[j].runs() && !rigs[j].dig.floats && rigs[j].glass >= 1.0,
        };
        let spots = ores(plan);
        let mut free: Vec<usize> = (0..rigs.len()).filter(|&j| wants(j)).collect();
        let bolts = errand == Errand::Clear;
        let room: Vec<bool> = den
            .crew
            .iter()
            .map(|h| h.up() && (bolts || h.loaded() < h.room(&self.tuning)))
            .collect();
        // who is at one stays at it
        for (i, h) in den.crew.iter().enumerate() {
            if matches!(h.act, Doing::Bolt | Doing::Load)
                && let Some(k) = free.iter().position(|&j| Some(j as u32) == h.with())
            {
                leads.rigs[i] = Some((free.remove(k), bolts));
            }
        }
        while !free.is_empty() {
            let mut best: Option<(f32, usize, usize)> = None;
            for (i, h) in den.crew.iter().enumerate() {
                if !room[i] || leads.rigs[i].is_some() {
                    continue;
                }
                for (k, &j) in free.iter().enumerate() {
                    let far = spots[j].1.distance(h.pos);
                    if best.is_none_or(|b| far < b.0) {
                        best = Some((far, i, k));
                    }
                }
            }
            let Some((_, i, k)) = best else { break };
            leads.rigs[i] = Some((free.remove(k), bolts));
        }
        let busy = den
            .crew
            .iter()
            .any(|h| matches!(h.act, Doing::Bolt | Doing::Load | Doing::Cheer));
        if leads.rigs.iter().all(Option::is_none) && !busy && !waits {
            // nothing left to do here
            let full = room.iter().all(|r| !r);
            let Some(trip) = &mut self.crew.out else {
                return leads;
            };
            if trip.route.is_empty() || full {
                trip.home = true;
                leads.home = true;
            } else {
                trip.floor = trip.route.remove(0);
                leads.home = true;
                leads.out = cave::hole(plan, den.floor).unwrap_or(leads.out);
            }
        }
        leads
    }

    /// Whoever has got to the way out is off the floor.
    pub(crate) fn crew_leaves(
        &mut self,
        den: &mut Den,
        plan: &'static [&'static str],
        leads: &Leads,
    ) {
        if !leads.home {
            return;
        }
        let Some(trip) = &mut self.crew.out else {
            return;
        };
        let door = cave::door(plan);
        let down = leads.out.y < door.y;
        let mut i = 0;
        while i < den.crew.len() {
            let h = &den.crew[i];
            let gone = if down {
                h.pos.distance(leads.out) < 30.0
            } else {
                h.pos.y > door.y + 16.0
            };
            if !gone {
                i += 1;
                continue;
            }
            let hand = den.crew.remove(i);
            let (steps, to) = if down {
                let floors = trip.floor.saturating_sub(den.floor).max(1);
                (PASS * floors, Some(trip.floor))
            } else {
                (30 + den.floor * PASS, None)
            };
            trip.between.push(Passing { hand, steps, to });
        }
    }

    pub(crate) fn check_crew(&self) -> Result<(), String> {
        let under = self.robots.iter().filter(|r| r.trip == Some(Leg::Under));
        let ids: Vec<u32> = under.map(|r| r.id).collect();
        let mut hands: Vec<u32> = self.hands().map(|h| h.robot).collect();
        hands.sort_unstable();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        if hands != sorted {
            return Err(format!("robots {sorted:?} are below, and hands {hands:?}"));
        }
        if self.crew.out.is_none() && self.robots.iter().any(|r| r.trip.is_some()) {
            return Err("somebody is on a trip that is over".into());
        }
        if self.below.as_ref().is_some_and(|den| den.crew.is_empty()) {
            return Err("nobody is on the floor that is kept".into());
        }
        if let (Some(a), Some(b)) = (&self.den, &self.below)
            && a.floor == b.floor
        {
            return Err(format!("floor {} twice", a.floor));
        }
        for den in self.den.iter().chain(&self.below) {
            let plan = cave::floor(self.planet, den.floor);
            for h in &den.crew {
                if h.hearts > h.most || h.act == Doing::Down && h.up() {
                    return Err(format!("a hand is {h:?}"));
                }
                if !cave::inside(plan, h.pos) && h.pos.y < cave::door(plan).y - 20.0 {
                    return Err(format!("a robot is in the rock at {:?}", h.pos));
                }
            }
        }
        Ok(())
    }
}

/// What a save keeps of it: who goes by their place among the robots, and whether they are out,
/// so they set off again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct KeptCrew {
    plan: CrewPlan,
    who: Vec<Option<u32>>,
    out: bool,
    /// Between two trips, at their farm work.
    rests: bool,
    trips: u32,
    last: Option<Report>,
}

impl World {
    pub(crate) fn kept_crew(&self) -> KeptCrew {
        let place = |id: u32| self.robots.iter().position(|r| r.id == id);
        KeptCrew {
            plan: self.crew.plan,
            who: self
                .crew
                .who
                .iter()
                .map(|id| Some(place((*id)?)? as u32))
                .collect(),
            // a trip that was all but over is over
            out: self
                .crew
                .out
                .as_ref()
                .is_some_and(|trip| match self.crew.plan.errand {
                    Errand::Clear => !trip.home && self.mine.next() == Some(trip.floor),
                    Errand::Fetch => {
                        let again = self.crew.plan.again && !trip.called;
                        again || !trip.home && !self.fetches().is_empty()
                    }
                }),
            rests: self.crew.out.as_ref().is_some_and(|trip| {
                // those who are home already are at work again
                let over = trip.home || self.fetches().is_empty();
                trip.rests || self.crew.plan.errand == Errand::Fetch && over
            }),
            trips: self.crew.trips,
            last: self.crew.last,
        }
    }

    /// The crew of a save, on its way again if it was out.
    pub(crate) fn take_up_crew(&mut self, kept: KeptCrew) {
        self.crew.plan = kept.plan;
        self.crew.trips = kept.trips;
        self.crew.last = kept.last;
        for (seat, i) in self.crew.who.iter_mut().zip(kept.who) {
            *seat = i
                .and_then(|i| self.robots.get(i as usize))
                .filter(|r| r.made.is_some())
                .map(|r| r.id);
        }
        if kept.out && self.goers().next().is_some() {
            let route: Vec<u32> = match self.crew.plan.errand {
                _ if kept.rests => Vec::new(),
                Errand::Clear => self.mine.next().into_iter().collect(),
                Errand::Fetch => self.way_to_fetch(),
            };
            self.head_out(&route, &mut Vec::new());
            for r in &mut self.robots {
                r.glad = crate::looks::LONG;
            }
        }
    }

    /// What the robots below have in their arms: a save counts it as brought home.
    pub fn ore_below(&self) -> [u32; crate::ORES] {
        let mut out = [0; crate::ORES];
        for hand in self.hands() {
            for (sum, n) in out.iter_mut().zip(hand.load) {
                *sum += n;
            }
        }
        out
    }

    /// What a robot is told for the cave.
    pub fn ways_of(&self, r: &crate::Robot) -> Ways {
        let first = r.made.map_or(
            Ways {
                stand: Stand::Among,
                pick: crate::hands::Pick::Near,
            },
            |make| Ways::first(r.kind, &make),
        );
        r.ways.unwrap_or(first)
    }
}
