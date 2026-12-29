//! Players who go through the whole game by its buttons, from the first field on Pebble to the
//! planet that is all theirs, each in a way of their own. `tests/pacing.rs` times them.
//!
//! None of them is a person. They know where everything is, never take a wrong turn and never get
//! bored. What is slow about people is put in by hand, and each number of it is in `Style`: the
//! share of the time their hands rest, how long a page or a new line is read, and how soon they
//! look at their orders again.

use super::*;
use std::collections::BTreeSet;

/// What somebody spends cogs on planets for. Whoever has to pay for one does, whatever this says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pays {
    Never,
    /// The next one, as soon as they can.
    Next,
    /// They save up for the one farthest off.
    Farthest,
}

/// How somebody plays.
#[derive(Clone, Debug)]
pub struct Style {
    pub name: &'static str,
    /// Steps of every hundred on the farm that the hands rest.
    pub idle: u64,
    /// Seconds a page is read the first time, and each time after that.
    pub reads: [f32; 2],
    /// Steps between two presses in a talk.
    pub beat: u64,
    /// Seconds until the orders are looked at again.
    pub looks: f32,
    /// How much of the ground they may plow for fields of their own they do plow.
    pub plows: f32,
    /// Robots they build at the most.
    pub builds: usize,
    /// Taps they lay a pipe to.
    pub pipes: usize,
    /// They have a word with everybody, do favors, see the caves and the table, and spend cogs.
    pub all: bool,
    /// They fill each rocket before they fly on, and do not just have a look at every planet.
    pub fills: bool,
    /// Planets they open with cogs.
    pub pays: Pays,
}

impl Style {
    /// Straight on to whatever the game asks for next, and nothing beside.
    pub fn straight() -> Style {
        Style {
            name: "straight",
            idle: 15,
            reads: [4.0, 1.0],
            beat: 40,
            looks: 45.0,
            plows: 0.5,
            builds: 3,
            pipes: 99,
            all: false,
            fills: true,
            pays: Pays::Never,
        }
    }

    /// Everything there is, as it comes.
    pub fn curious() -> Style {
        Style {
            name: "curious",
            idle: 25,
            reads: [8.0, 2.0],
            beat: 80,
            looks: 60.0,
            plows: 1.0,
            builds: 99,
            pipes: 99,
            all: true,
            fills: true,
            pays: Pays::Never,
        }
    }

    /// Slow hands, long looks, and orders that are seldom changed.
    pub fn slow() -> Style {
        Style {
            name: "slow",
            idle: 50,
            reads: [15.0, 4.0],
            beat: 150,
            looks: 240.0,
            plows: 0.2,
            builds: 1,
            pipes: 4,
            all: false,
            fills: true,
            pays: Pays::Never,
        }
    }

    /// Off to the next planet as soon as there is one to go to.
    pub fn hopper() -> Style {
        Style {
            name: "hopper",
            fills: false,
            pays: Pays::Next,
            ..Style::straight()
        }
    }

    /// Does all there is and spends nothing until the farthest planet is open, and then the next.
    pub fn skipper() -> Style {
        Style {
            name: "skipper",
            pays: Pays::Farthest,
            ..Style::curious()
        }
    }

    /// The same, but pays for whatever comes next.
    pub fn payer() -> Style {
        Style {
            name: "payer",
            pays: Pays::Next,
            ..Style::curious()
        }
    }

    pub fn all() -> [Style; 6] {
        [
            Style::straight(),
            Style::curious(),
            Style::slow(),
            Style::hopper(),
            Style::skipper(),
            Style::payer(),
        ]
    }
}

/// What a step of theirs went into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spent {
    /// Reads a page or a line, or rests their hands.
    Reads,
    Rests,
    /// On a page, or in a talk.
    Pages,
    /// The farm's work that no robot was told to do.
    Farms,
    /// Work that robots would do too.
    Helps,
    /// Nothing at all to do.
    Waits,
    /// On the tractor or at a weld.
    Plows,
    /// Pipes, lamps, the bench, the table, the pups, the skybean, on the way to the rocket.
    Builds,
    /// With the neighbors.
    Calls,
    Cave,
    /// In the rocket.
    Flies,
}

pub struct Player {
    pub style: Style,
    pub spent: Spent,
    pub bot: Bot,
    /// Steps they still read.
    rest: u32,
    seen: BTreeSet<String>,
    scene: Scene,
    lesson: Option<&'static str>,
    planet: u32,
    /// The step they last looked at their orders, at the pups' routes, and at the bench.
    looked: u32,
    routed: u32,
    /// Steps on this page, and since the rocket was full.
    page: u32,
    full: u32,
    goal: Option<u32>,
    furrow: Option<Furrow>,
    /// Where the lamp in hand goes.
    lamp: Option<Vec2>,
    /// Steps on this planet since the landing, and when a visit was last given up.
    here: u32,
    errand: u32,
    calls: u32,
    /// The side of the tractor they try to climb on from.
    side: usize,
    /// They have said who stays, by the page that asks.
    split: bool,
    /// A tile they gave up on, and when.
    leaves: Option<(usize, u32)>,
    /// The farm each pup is to fetch from, on the page of their routes.
    ways: Vec<Option<u32>>,
    /// How often they came up against the same thing, and when they last did.
    bumps: (u32, u32),
}

/// A row to plow, from its first place of the net to its last.
struct Furrow {
    row: u8,
    from: u8,
    to: u8,
    began: bool,
    age: u32,
}

const PRESS: Input = Input {
    a: true,
    ..Input::NONE
};
const BACK: Input = Input {
    b: true,
    ..Input::NONE
};

fn tapped(input: Input, tap: bool) -> Input {
    if tap { input } else { Input::NONE }
}

fn click(at: Vec2, tap: bool) -> Input {
    Input {
        pointer: Some((at.x as i32, at.y as i32)),
        mouse_left: tap,
        ..Input::NONE
    }
}

/// The planets in the order they are first flown to: where the star map points first, and then
/// one after another.
fn next_new(w: &World) -> Option<u32> {
    let points = w.stars.as_ref().map(|s| s.to);
    let new = |p: &u32| !w.been(*p) && w.is_open(*p);
    points
        .filter(new)
        .or_else(|| (0..WILD as u32).find(|p| new(p)))
}

/// Sells whatever the stall takes, and goes.
fn sells(w: &World, tap: bool) -> Input {
    let deals = w.deals();
    let sold = [Deal::Far, Deal::SellFirst, Deal::SellSecond];
    let i = (deals.iter()).position(|&d| sold.contains(&d) && w.can_trade(d));
    match i {
        Some(i) if i as u32 == w.pick => tapped(PRESS, tap),
        Some(_) => tapped(
            Input {
                down: true,
                ..Input::NONE
            },
            tap,
        ),
        None => tapped(BACK, tap),
    }
}

impl Player {
    pub fn new(style: Style) -> Player {
        let mut bot = Bot::new();
        bot.flies_on = true;
        bot.neighbor = style.all;
        bot.friendly = style.all;
        bot.caves = style.all;
        bot.deep = style.all;
        bot.leaves = true;
        Player {
            style,
            spent: Spent::Reads,
            bot,
            rest: 0,
            seen: BTreeSet::new(),
            scene: Scene::Title,
            lesson: None,
            planet: 0,
            looked: 0,
            routed: 0,
            page: 0,
            full: 0,
            goal: None,
            furrow: None,
            lamp: None,
            here: 0,
            errand: 0,
            calls: 0,
            side: 0,
            split: false,
            leaves: None,
            ways: Vec::new(),
            bumps: (0, 0),
        }
    }

    /// Round whatever stands in the way: a few steps back, and from the third time on a good
    /// way to the side.
    fn gets_round(&mut self, w: &World, input: Input) -> Input {
        let was = self.bot.round_it;
        let input = self.bot.round_things(w, input);
        if self.bot.round_it > was {
            let (n, at) = self.bumps;
            let again = if w.clock - at < 60 * 8 { n + 1 } else { 1 };
            self.bumps = (again, w.clock);
            if again.is_multiple_of(3) {
                self.bot.sidle = 70;
            }
        }
        input
    }

    /// Something to read: long the first time, and a glance after that.
    fn reads(&mut self, what: &str, share: f32) {
        let new = self.seen.insert(what.to_string());
        let secs = self.style.reads[usize::from(!new)] * share;
        self.rest = self.rest.max((secs * 60.0) as u32);
    }

    pub fn input(&mut self, w: &World) -> Input {
        self.bot.beat += 1;
        self.here += 1;
        let tap = self.bot.beat.is_multiple_of(4);
        if w.planet != self.planet {
            self.planet = w.planet;
            self.here = 0;
            self.full = 0;
            self.goal = None;
            self.furrow = None;
            self.lamp = None;
            self.looked = 0;
            if w.planet != YOURS {
                self.reads(planet_name(w.planet), 1.0);
            }
        }
        if w.scene != self.scene {
            self.scene = w.scene;
            self.page = 0;
            self.split = false;
            self.ways.clear();
            let quiet = [
                Scene::Farm,
                Scene::Launch,
                Scene::End,
                Scene::Cave,
                Scene::Title,
                Scene::Talk,
                Scene::Weld,
            ];
            if !quiet.contains(&w.scene) {
                self.reads(&format!("{:?}", w.scene), 1.0);
            }
        }
        self.page += 1;
        let line = w.lessons.now(LESSONS).map(|now| now.step.name);
        if line != self.lesson {
            self.lesson = line;
            if let Some(line) = line
                && !self.seen.contains(line)
            {
                self.reads(line, 0.5);
            }
        }
        if self.rest > 0 && !matches!(w.scene, Scene::Cave | Scene::Weld) {
            self.rest -= 1;
            self.spent = Spent::Reads;
            return Input::NONE;
        }
        self.spent = Spent::Pages;
        match w.scene {
            Scene::Farm if w.landing > 0 => {
                self.spent = Spent::Flies;
                Input::NONE
            }
            Scene::Farm => {
                let driving = w.farmer.driving;
                if !driving && self.bot.beat % 100 < self.style.idle {
                    self.spent = Spent::Rests;
                    return Input::NONE;
                }
                let mut input = self.farm(w, tap);
                // the bench, the rings and the door are nearer than what they are after now and then
                let unasked = match w.chore() {
                    Ok(Chore::Forge) => self.next_robot(w).is_none() && !self.wants_a_mill(w),
                    Ok(Chore::Fly) => self.goal.is_none(),
                    Ok(Chore::Routes) => !self.wants_routes(w),
                    _ => false,
                };
                input.a &= driving || !unasked;
                if driving {
                    return input;
                }
                self.gets_round(w, input)
            }
            Scene::Launch | Scene::End => {
                self.spent = Spent::Flies;
                self.by_bot(w)
            }
            Scene::Orders => self.fill(w, tap),
            Scene::Stars => self.stars(w, tap),
            Scene::Stay => self.stay(w, tap),
            Scene::Forge => self.forge(w, tap),
            Scene::Stall => sells(w, tap),
            Scene::Routes => self.routes(w, tap),
            Scene::Talk => {
                self.spent = Spent::Calls;
                if self.bot.beat % self.style.beat >= 4 {
                    return Input::NONE;
                }
                self.by_bot(w)
            }
            Scene::Cave => {
                self.spent = Spent::Cave;
                // until every machine runs and is empty, and then up again
                let deepest = floors(w.planet) - 1;
                let all = (0..=deepest).all(|f| w.mine.clear(f));
                let runs = |f: u32| w.mine.rigs(f).iter().all(|k| k.runs());
                self.bot.homeward = all && (0..=deepest).all(runs) && self.page > 60 * 25;
                self.by_bot(w)
            }
            Scene::Weld => {
                self.spent = Spent::Plows;
                self.by_bot(w)
            }
            _ => self.by_bot(w),
        }
    }

    /// The bot's own hand, in the same step.
    fn by_bot(&mut self, w: &World) -> Input {
        self.bot.beat -= 1;
        self.bot.input(w)
    }

    // ----- the orders

    /// How many of each crop of this farm there still have to be.
    fn wants(&self, w: &World) -> [i32; 2] {
        let pair = w.pair();
        if w.bean.planted && !w.in_flower() && w.has_flown() {
            let short = self.bean_short(w);
            let here = |c: Crop| {
                if w.planet == MAIN {
                    0
                } else {
                    w.stored(c) as i32
                }
            };
            return pair.map(|c| short[c as usize] as i32 - here(c));
        }
        pair.map(|c| w.goal() as i32 - w.cargo[c] as i32)
    }

    /// What a robot should be told. A slow player leaves it at what they offer at first, until
    /// they look again.
    fn order_for(&self, w: &World, i: usize) -> Order {
        let r = &w.robots[i];
        let mut want = r.order;
        let nth = w.robots[..i].iter().filter(|o| o.kind == r.kind).count() as u8;
        let of = |kind: Kind| w.robots.iter().filter(|o| o.kind == kind).count();
        let first = self.style.looks > 100.0 && self.here < 60 * 200;
        let two = u8::from(of(Kind::Hauler) >= 2);
        match r.kind {
            Kind::Waterer | Kind::Picker | Kind::Planter if !first => want.field = 3,
            _ => {}
        }
        match r.kind {
            Kind::Waterer => want.pond = nth % 2,
            Kind::Picker => want.crate_ = (nth % 2) * two,
            Kind::Hauler => want.crate_ = nth % 2,
            Kind::Planter => {
                // whatever there is less of, and a row of each while they are about even
                let [a, b] = self.wants(w);
                let apart = (a - b).abs() as f32 / w.goal() as f32;
                let was = !r.order.own;
                if apart > if was { 0.06 } else { 0.15 } {
                    want.own = false;
                    want.what = if a > b { What::Melons } else { What::Berries };
                } else {
                    want.own = true;
                    if matches!(want.what, What::Either | What::Plain) {
                        want.what = What::Melons;
                    }
                }
            }
            _ => {}
        }
        want
    }

    /// The first blank that is not as it should be: the robot and the blank.
    fn wrong(&self, w: &World) -> Option<(usize, usize)> {
        w.robots.iter().enumerate().find_map(|(i, r)| {
            let (now, want) = (r.order, self.order_for(w, i));
            let blanks = now.blanks(r.trade());
            let b = blanks.iter().position(|blank| match blank {
                Blank::What => now.what != want.what,
                Blank::Field => now.field != want.field,
                Blank::Pond => now.pond != want.pond,
                Blank::Crate => now.crate_ != want.crate_,
                Blank::Own => now.own != want.own,
                _ => false,
            })?;
            Some((i, b))
        })
    }

    fn fill(&mut self, w: &World, tap: bool) -> Input {
        self.looked = w.clock;
        if !tap {
            return Input::NONE;
        }
        // whoever finds no end to it leaves it at that
        let Some((i, b)) = self.wrong(w).filter(|_| self.page < 60 * 60) else {
            return BACK;
        };
        if w.choice.0 as usize != i {
            Input {
                down: true,
                ..Input::NONE
            }
        } else if w.choice.1 as usize != b {
            Input {
                right: true,
                ..Input::NONE
            }
        } else {
            PRESS
        }
    }

    // ----- between the planets

    /// Where to, once at the star map.
    fn heads_for(&self, w: &World) -> u32 {
        if w.quilt.open {
            return YOURS;
        }
        self.goal
            .filter(|&p| p != w.planet)
            .or_else(|| next_new(w))
            .or_else(|| self.saves_for(w).filter(|&p| w.may_open(p).is_ok()))
            .or_else(|| self.unfilled(w))
            .unwrap_or(if w.is_open(MAIN) { MAIN } else { 0 })
    }

    /// An open planet whose rocket still waits, as long as that would open another.
    fn unfilled(&self, w: &World) -> Option<u32> {
        let mut there = w.open_planets().filter(|_| w.closed().next().is_some());
        there.find(|&p| w.flown & (1 << p) == 0)
    }

    /// The closed planet they put cogs by for, if they do.
    fn saves_for(&self, w: &World) -> Option<u32> {
        if w.flown == 0 {
            return None;
        }
        // what a rocket has already opened is seen first
        if next_new(w).is_some_and(|p| p != w.planet) {
            return None;
        }
        // where each takes a rocket too, cogs alone are no use yet, and then nobody gets by
        // without them
        let has_to = w.tuning.planets_ask == PlanetsAsk::RocketAndCogs;
        if has_to && !w.has_a_rocket_for_it() {
            return None;
        }
        match self.style.pays {
            Pays::Farthest => w.closed().last(),
            Pays::Next => w.closed().next(),
            Pays::Never => w.closed().next().filter(|_| has_to),
        }
    }

    /// To the rocket with cogs enough for a planet, or to the stall to earn some.
    fn earns(&mut self, w: &World, tap: bool) -> Option<Input> {
        let to = self.saves_for(w)?;
        if w.may_open(to).is_ok() {
            self.goal = Some(to);
            return Some(self.goes_to_the_rocket(w, tap));
        }
        let Some(at) = w.stall() else {
            // with nothing else left to do, to where there is one, with a load to sell
            let stuck = w.tuning.planets_ask == PlanetsAsk::RocketAndCogs
                && w.has_flown()
                && !w.is_paid_for_crops();
            if stuck && w.crops().iter().any(|&c| w.stored(c) >= 20) {
                self.goal = Some(if w.is_open(MAIN) { MAIN } else { 0 });
                return Some(self.goes_to_the_rocket(w, tap));
            }
            return None;
        };
        let has = w.farmer.basket.of(w.planet).iter().any(|&n| n >= 4) && self.sells_here(w);
        if has || w.can_trade(Deal::Far) {
            self.spent = Spent::Calls;
            return Some(Bot::toward(w, at, 14.0).unwrap_or(tapped(PRESS, tap)));
        }
        None
    }

    /// The rocket here wants nothing more, so what they pick goes to the stall.
    fn sells_here(&self, w: &World) -> bool {
        w.has_flown() && w.stall().is_some() && self.saves_for(w).is_some()
    }

    fn stars(&mut self, w: &World, tap: bool) -> Input {
        self.spent = Spent::Flies;
        let Some(s) = &w.stars else {
            return Input::NONE;
        };
        if s.flies > 0 {
            // a slow one looks out of the window
            return tapped(PRESS, tap && self.style.looks < 100.0);
        }
        let to = self.heads_for(w);
        if to == w.planet {
            // the door was nearer than what they were after
            return tapped(BACK, tap);
        }
        self.goal = Some(to);
        if s.to == to && w.may_open(to).is_err() && !w.is_open(to) {
            self.goal = None;
            return tapped(BACK, tap);
        }
        if s.row != 0 {
            return tapped(
                Input {
                    up: true,
                    ..Input::NONE
                },
                tap,
            );
        }
        if s.to != to {
            return tapped(
                Input {
                    right: true,
                    ..Input::NONE
                },
                tap,
            );
        }
        tapped(PRESS, tap)
    }

    /// With enough of them one for each job stays, and otherwise everybody comes along.
    fn stay(&mut self, w: &World, tap: bool) -> Input {
        let want = if w.robots.len() >= 8 {
            Split::OneOfEach
        } else {
            Split::AllCome
        };
        if !self.split && w.split_now() != Some(want) {
            let k = Split::ALL.iter().position(|&s| s == want).unwrap_or(0);
            return click(stay_split(k).center(), tap);
        }
        self.split = true;
        // and whoever finds no light where they go
        let to = w.stars.as_ref().map_or(MAIN, |s| s.to);
        if w.too_many_for(to) > 0
            && let Some(i) = (w.robots.iter()).rposition(|r| r.made.is_some() && !r.stays)
        {
            return click(stay_place(i, w.robots.len()).center(), tap);
        }
        click(stay_go().center(), tap)
    }

    /// Gives every pup a route: what the skybean asks for from the farms that have most of it,
    /// and before there is one whatever its page offers.
    fn routes(&mut self, w: &World, tap: bool) -> Input {
        self.routed = w.clock;
        if !tap {
            return Input::NONE;
        }
        if self.page > 60 * 60 {
            return BACK;
        }
        // made up once for the page, since the pups fly on meanwhile
        if self.ways.len() != w.pups.len() {
            self.ways = (0..w.pups.len()).map(|i| self.route_for(w, i)).collect();
        }
        for (i, pup) in w.pups.iter().enumerate() {
            let r = pup.route;
            let last = if r.what == Freight::Asked { 3 } else { 5 };
            let wrong = match self.ways[i] {
                Some(_) if r.what != Freight::Asked => Some(0),
                Some(from) if r.from != from => Some(1),
                Some(_) if r.to != MAIN => Some(2),
                _ if !pup.on => Some(last),
                _ => None,
            };
            let Some(at) = wrong else { continue };
            return if w.routes.choice.0 as usize != i {
                Input {
                    down: true,
                    ..Input::NONE
                }
            } else if w.routes.choice.1 != at {
                Input {
                    right: true,
                    ..Input::NONE
                }
            } else {
                PRESS
            };
        }
        BACK
    }

    /// Which farm a pup should fetch from for the skybean.
    fn route_for(&self, w: &World, i: usize) -> Option<u32> {
        if !w.bean.planted || w.in_flower() {
            return None;
        }
        let short = self.bean_short(w);
        let mut from: Vec<(u32, u32)> = (0..WILD as u32)
            .filter(|&p| p != MAIN)
            .map(|p| {
                let has = Crop::pair(p).map(|c| short[c as usize].min(w.stored_on(p, c)));
                (has.iter().sum(), p)
            })
            .collect();
        from.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        // no pup is sent elsewhere for a farm that has nothing either
        let now = w.pups[i].route.from;
        let taken = |p: u32| {
            w.pups[..i]
                .iter()
                .enumerate()
                .any(|(k, _)| from.get(k).is_some_and(|f| f.1 == p))
        };
        let has = |p: u32| from.iter().find(|f| f.1 == p).map_or(0, |f| f.0);
        if w.pups[i].route.what == Freight::Asked && now != MAIN && has(now) >= 10 && !taken(now) {
            return Some(now);
        }
        from.get(i).map(|f| f.1)
    }

    /// What the skybean lacks that is neither on Roundabout nor on its way. What a neighbor there
    /// waits for counts too, since it is kept for them.
    fn bean_short(&self, w: &World) -> [u32; CROPS] {
        let mut out = w.wanted_on(MAIN);
        for c in Crop::pair(MAIN) {
            let lacks = w.bean_lacks()[c as usize];
            out[c as usize] = lacks.saturating_sub(w.stored_on(MAIN, c));
        }
        out
    }

    /// What there is to do for the skybean here, or the planet to go to for it.
    fn bean(&mut self, w: &World, tap: bool) -> Option<Input> {
        if w.planet == MAIN && w.bean.came {
            let at = w.bean_at()?;
            let to = |near: f32| Bot::toward(w, at + vec2(0.0, 34.0), near);
            if !w.bean.planted || w.wants_a_hoop() {
                return Some(to(14.0).unwrap_or(tapped(PRESS, tap)));
            }
            if !w.in_flower() {
                let lacks: u32 = w.bean_lacks().iter().sum();
                let give: u32 = Crop::ALL.into_iter().map(|c| w.bean_can_have(c)).sum();
                if give > 0 && (give == lacks || give >= 40) {
                    return Some(to(14.0).unwrap_or(tapped(PRESS, tap)));
                }
            }
        }
        if !w.bean.planted {
            // somebody who has been everywhere is told of it on Roundabout
            let all = (0..WILD as u32).all(|p| w.been(p));
            if all && w.planet != MAIN && (w.has_flown() || !self.style.fills) {
                self.goal = Some(MAIN);
                return Some(self.goes_to_the_rocket(w, tap));
            }
            return None;
        }
        if w.in_flower() {
            self.goal = Some(if w.quilt.open { YOURS } else { MAIN });
            return (w.planet != MAIN || w.quilt.open).then(|| self.goes_to_the_rocket(w, tap));
        }
        let short = self.bean_short(w);
        let of = |p: u32| Crop::pair(p).map(|c| (short[c as usize], w.stored_on(p, c)));
        if w.planet != MAIN {
            let need: u32 = of(w.planet).iter().map(|n| n.0).sum();
            let has: u32 = of(w.planet).iter().map(|n| n.0.min(n.1)).sum();
            if has >= need.min(w.hold()) {
                self.goal = Some(MAIN);
                return Some(self.goes_to_the_rocket(w, tap));
            }
            return None;
        }
        // what lies ready elsewhere goes first, and what has to be grown yet after it
        let farms = || (0..WILD as u32).filter(|&p| p != MAIN);
        let ready = |p: u32| -> u32 { of(p).iter().map(|n| n.0.min(n.1)).sum() };
        let lacks = |p: u32| -> u32 { of(p).iter().map(|n| n.0).sum() };
        let best = farms().max_by_key(|&p| ready(p))?;
        // unless a pup is on it and all but through
        let served = |p: u32| {
            let on = |pup: &&Pup| pup.on && pup.route.from == p && pup.route.what == Freight::Asked;
            w.pups.iter().filter(on).count() as u32 * w.pup_hold()
        };
        let mut to = None;
        if ready(best) > served(best) {
            to = Some(best);
        } else {
            let worst = farms().max_by_key(|&p| lacks(p).saturating_sub(ready(p)))?;
            if lacks(worst) > ready(worst) {
                to = Some(worst);
            } else if ready(best) > 0 && self.idle_here(w) {
                to = Some(best);
            }
        }
        self.goal = Some(to?);
        Some(self.goes_to_the_rocket(w, tap))
    }

    /// Nothing that only the farmer would do here.
    fn idle_here(&self, w: &World) -> bool {
        let lacks = w.bean_lacks();
        let own = w
            .pair()
            .map(|c| lacks[c as usize].saturating_sub(w.stored(c)));
        own.iter().sum::<u32>() == 0
    }

    /// Everything out of the hands, and to the rocket's door.
    fn goes_to_the_rocket(&mut self, w: &World, tap: bool) -> Input {
        self.spent = Spent::Builds;
        if w.farmer.carries() > 0 {
            return Bot::toward(w, HOPPER + vec2(14.0, 20.0), 10.0).unwrap_or(tapped(PRESS, tap));
        }
        Bot::toward(w, DOOR + vec2(0.0, 20.0), 14.0).unwrap_or(tapped(PRESS, tap))
    }

    // ----- the bench

    /// The next robot: of the job here that fewest have, out of the drawers as far as they go.
    fn next_robot(&self, w: &World) -> Option<[RobotPart; 3]> {
        let crew = w.crew().count();
        if !w.forge.open || crew as u32 >= w.power() || w.all_built() >= self.style.builds {
            return None;
        }
        let there = |p: RobotPart| w.forge.drawers[p.index()] > 0;
        let bodies = [RobotBody::Tin, RobotBody::Barrel, RobotBody::Thimble];
        let movers = [Mover::Legs, Mover::Wheel, Mover::Spring];
        let body = (bodies.into_iter().map(RobotPart::Body)).find(|&p| there(p));
        let mover = (movers.into_iter().map(RobotPart::Mover)).find(|&p| there(p));
        let parts = |tool: Kind| {
            [
                body.unwrap_or(RobotPart::Body(RobotBody::Tin)),
                mover.unwrap_or(RobotPart::Mover(Mover::Legs)),
                RobotPart::Tool(tool),
            ]
        };
        let price = |p: RobotPart| if there(p) { 0 } else { w.tuning.price_of(p) };
        let costs = |tool: &Kind| parts(*tool).map(price).iter().sum::<u32>();
        // whoever saves up builds of what lies in the drawers
        if self.saves(w) && costs(&Kind::Planter) + costs(&Kind::Hauler) > 0 {
            return None;
        }
        // fields are what wants most hands, and one oil can is enough
        let has = |k: Kind| w.robots.iter().filter(|r| r.kind == k).count();
        let more = |k: Kind| usize::from(k == Kind::Hauler);
        [Kind::Planter, Kind::Picker, Kind::Waterer, Kind::Hauler]
            .into_iter()
            .filter(|k| costs(k) <= w.town.cogs)
            .min_by_key(|&k| has(k) * 2 + more(k))
            .or_else(|| {
                (costs(&Kind::Oiler) <= w.town.cogs && has(Kind::Oiler) == 0).then_some(Kind::Oiler)
            })
            .map(parts)
    }

    /// Whether nothing is spent on anything but planets just now.
    fn saves(&self, w: &World) -> bool {
        self.style.pays != Pays::Never && w.flown != 0 && w.closed().next().is_some()
    }

    fn wants_a_mill(&self, w: &World) -> bool {
        w.forge.open
            && self.style.all
            && !self.saves(w)
            && w.crew().count() as u32 >= w.power()
            && w.mill_costs().is_some_and(|n| n <= w.town.cogs)
    }

    fn forge(&mut self, w: &World, tap: bool) -> Input {
        if let Some(parts) = self.next_robot(w).filter(|_| self.page < 60 * 60) {
            let draft = &w.forge.draft;
            let part = parts.into_iter().find(|&p| !draft.has(p));
            let place = part.map_or(WELD_IT, |p| p.index() as u32);
            return click(forge_place(place).center(), tap);
        }
        if self.wants_a_mill(w) {
            return click(forge_place(MILL).center(), tap);
        }
        tapped(BACK, tap)
    }

    // ----- the farm

    fn farm(&mut self, w: &World, tap: bool) -> Input {
        let press = tapped(PRESS, tap);
        if w.farmer.driving {
            self.spent = Spent::Plows;
            return self.drive(w, tap);
        }
        if w.water.hose.is_some() || w.night.held {
            self.spent = Spent::Builds;
            return self.carry(w, tap);
        }
        self.spent = Spent::Pages;
        let start = tapped(
            Input {
                start: true,
                ..Input::NONE
            },
            tap,
        );
        let told = w.robots.iter().all(|r| r.ordered);
        if w.waiting().is_some() {
            return start;
        }
        let since = |then: u32| (w.clock - then) as f32 / 60.0;
        if told && since(self.looked) > self.style.looks && self.wrong(w).is_some() {
            return start;
        }
        if w.full() {
            self.full += 1;
            // who has something to see to yet does that first, but not for ever
            if !self.style.all || self.full > 60 * 100 || !busy_here(w) {
                self.goal = None;
                return self.goes_to_the_rocket(w, tap);
            }
        }
        self.spent = Spent::Builds;
        if w.planet == YOURS {
            return Input::NONE;
        }
        if told && let Some(input) = self.set_up(w, tap) {
            return input;
        }
        if told && w.farmer.carries() == 0 || w.bean.planted {
            if self.wants_routes(w) {
                return Bot::toward(w, w.map().pad + vec2(0.0, 26.0), 14.0).unwrap_or(press);
            }
            if let Some(input) = self.bean(w, tap) {
                self.spent = Spent::Builds;
                return input;
            }
        }
        if told && let Some(input) = self.earns(w, tap) {
            return input;
        }
        // nothing more to do here for the next planet, and a rocket waits elsewhere
        if told
            && w.has_flown()
            && self.saves_for(w).is_none()
            && let Some(to) = next_new(w).or_else(|| self.unfilled(w))
        {
            self.goal = Some(to);
            return self.goes_to_the_rocket(w, tap);
        }
        // a look at each planet, and on
        if !self.style.fills && w.flown != 0 && told && !w.bean.came {
            let new = (0..WILD as u32).find(|&p| !w.been(p) && w.is_open(p));
            if self.here > 60 * 60
                && let Some(to) = new
            {
                self.goal = Some(to);
                return self.goes_to_the_rocket(w, tap);
            }
        }
        if told
            && self.style.all
            && !w.bean.planted
            && let Some(input) = self.sights(w, tap)
        {
            return input;
        }
        if told && (self.next_robot(w).is_some() || self.wants_a_mill(w)) {
            return Bot::toward(w, w.forge_at() + vec2(-4.0, 34.0), 14.0).unwrap_or(press);
        }
        if told
            && w.robots.len() >= 2
            && w.farmer.carries() < 4
            && !w.full()
            && (w.round == 0 || self.next_furrow(w).is_some())
        {
            self.spent = Spent::Plows;
            // from another side if something else is nearer on this one
            let sides = [
                vec2(0.0, -20.0),
                vec2(0.0, 30.0),
                vec2(-70.0, 4.0),
                vec2(70.0, 4.0),
            ];
            let at = w.tractor.pos + sides[self.side % sides.len()];
            let there = matches!(w.chore(), Ok(Chore::Drive | Chore::Weld));
            return match Bot::toward(w, at, 14.0) {
                Some(way) if !there || self.side == 0 => way,
                _ if there => press,
                _ => {
                    self.side += 1;
                    Input::NONE
                }
            };
        }
        self.side = 0;
        self.chores(w, tap)
    }

    /// What somebody who sees everything does besides the farm.
    fn sights(&mut self, w: &World, tap: bool) -> Option<Input> {
        let press = tapped(PRESS, tap);
        self.spent = Spent::Calls;
        // nobody spends a whole day on their neighbors: half of the time at most
        let calls = self.calls < 60 * 60 || self.errand > self.calls;
        self.errand += 1;
        self.bot.saves = self.saves(w);
        if calls {
            let input = (self.bot.call_round(w, tap)).or_else(|| self.bot.errand(w, tap));
            if input.is_some() {
                self.calls += 2;
                return input;
            }
        }
        self.spent = Spent::Builds;
        if w.lab.open
            && w.lab.mix.iter().all(|mix| mix.is_none())
            && let Some(table) = w.table()
        {
            return Some(Bot::toward(w, table + vec2(0.0, 30.0), 14.0).unwrap_or(press));
        }
        self.spent = Spent::Cave;
        let glasses = w.brims() && (0..3).any(|i| w.mine.ore[i] < w.tuning.boons[i]);
        let deep = (0..floors(w.planet)).any(|f| !w.mine.clear(f));
        if w.wrench()
            && w.robots.len() >= 3
            && (deep || glasses)
            && let Some(mouth) = w.mouth()
        {
            return Some(Bot::toward(w, mouth + vec2(0.0, 14.0), 26.0).unwrap_or(press));
        }
        self.spent = Spent::Builds;
        if self.saves(w) {
            return None;
        }
        // a larger wheel, more lamps, a larger lens
        if let (Some(n), Some(well)) = (w.next_wheel(), w.map().well)
            && n <= w.town.cogs
        {
            let at = well.pump + WHEEL + vec2(0.0, 22.0);
            return Some(Bot::toward(w, at, 14.0).unwrap_or(press));
        }
        if let (Some(n), Some(rack)) = (w.next_lamp(), w.rack())
            && w.racked() == 0
            && n <= w.town.cogs
            && w.night.works.lamps.len() < 10
        {
            return Some(Bot::toward(w, rack + vec2(0.0, 18.0), 14.0).unwrap_or(press));
        }
        None
    }

    fn wants_routes(&self, w: &World) -> bool {
        let since = (w.clock - self.routed) as f32 / 60.0;
        if w.pups.is_empty() || since < self.style.looks {
            return false;
        }
        (0..w.pups.len()).any(|i| {
            let pup = &w.pups[i];
            match self.route_for(w, i) {
                Some(from) => !pup.on || pup.route.what != Freight::Asked || pup.route.from != from,
                None => !pup.on,
            }
        })
    }

    /// Pipes and lamps, where the planet has them.
    fn set_up(&mut self, w: &World, tap: bool) -> Option<Input> {
        let press = tapped(PRESS, tap);
        if let Some(rack) = w.rack()
            && w.racked() > 0
        {
            return Some(Bot::toward(w, rack + vec2(0.0, 18.0), 14.0).unwrap_or(press));
        }
        let well = w.map().well?;
        if w.water.works.laid.len() >= self.style.pipes {
            return None;
        }
        // from the tower as far as a hose reaches, and on from there
        let wrap = w.globe();
        let reach = w.hose_reach() - 30.0;
        let open: Vec<u8> = (w.tap_ids().into_iter())
            .filter(|&t| !w.is_laid(t.into()))
            .collect();
        let near = |from: u8| {
            let at = w.source(from);
            open.iter().any(|&t| wrap.distance(at, w.source(t)) < reach)
        };
        if near(TOWER) {
            let at = well.tower + REEL + vec2(0.0, 14.0);
            return Some(Bot::toward(w, at, 14.0).unwrap_or(press));
        }
        let from = (w.water.works.laid.iter().map(|p| p.tap))
            .filter(|&t| near(t))
            .min_by(|&a, &b| {
                let far = |t: u8| wrap.distance(w.farmer.pos, w.source(t));
                far(a).total_cmp(&far(b))
            })?;
        Some(Bot::toward(w, w.source(from), 8.0).unwrap_or(press))
    }

    /// The hose to a tap, or the lamp to where it lights the most that is dark.
    fn carry(&mut self, w: &World, tap: bool) -> Input {
        let press = tapped(PRESS, tap);
        if w.water.hose.is_some() {
            let Some(at) = w.next_tap() else {
                return tapped(BACK, tap);
            };
            return Bot::toward(w, at + vec2(0.0, 10.0), 20.0).unwrap_or(press);
        }
        let at = *self.lamp.get_or_insert_with(|| dark_spot(w));
        let done = Bot::toward(w, at, 7.0);
        if done.is_none() && tap {
            if w.lamp_spot().is_none() {
                // no room after all: a little farther down
                self.lamp = Some(w.globe().norm(w.farmer.pos + vec2(17.0, 40.0)));
                return Input::NONE;
            }
            self.lamp = None;
            // one of them goes for a walk
            return if w.night.works.lamps.len() == 3 {
                BACK
            } else {
                PRESS
            };
        }
        done.unwrap_or(Input::NONE)
    }

    // ----- the tractor

    /// Tiles they plow for fields of their own: as many as there are hands for.
    fn plow_to(&self, w: &World) -> usize {
        let most = w.own_tiles().1 as f32 * self.style.plows;
        (most as usize).min(w.robots.len() * 14)
    }

    /// The nearest stretch to the rocket that can be plowed yet.
    fn next_furrow(&self, w: &World) -> Option<Furrow> {
        if !w.has_yard() || w.round == 0 || w.own_tiles().0 + 5 > self.plow_to(w) {
            return None;
        }
        thread_local! {
            static NONE_AT: std::cell::Cell<(u32, usize)> = const { std::cell::Cell::new((9, 0)) };
        }
        // looked for once for as many as are plowed
        let now = (w.planet, w.own_tiles().0 + 1);
        if NONE_AT.get() == now {
            return None;
        }
        let map = w.map();
        let mut best: Option<(f32, Furrow)> = None;
        let mut run: Vec<(u8, u8)> = Vec::new();
        let mut take = |run: &mut Vec<(u8, u8)>| {
            for part in run.chunks(14).filter(|p| p.len() >= 5) {
                let (from, to) = (part[0], part[part.len() - 1]);
                let mid = map.cell_at(part[part.len() / 2]);
                let far = w.globe().distance(mid, HOPPER) + 300.0 / part.len() as f32;
                if best.as_ref().is_none_or(|b| far < b.0) {
                    best = Some((
                        far,
                        Furrow {
                            row: from.1,
                            from: from.0,
                            to: to.0,
                            began: false,
                            age: 0,
                        },
                    ));
                }
            }
            run.clear();
        };
        for cell in map.open_cells() {
            let on = run
                .last()
                .is_some_and(|l| l.1 == cell.1 && l.0 + 1 == cell.0);
            if !on {
                take(&mut run);
            }
            if w.may_plow(cell).is_ok() {
                run.push(cell);
            }
        }
        take(&mut run);
        if best.is_none() {
            NONE_AT.set(now);
        }
        best.map(|b| b.1)
    }

    fn drive(&mut self, w: &World, tap: bool) -> Input {
        if w.round == 0 {
            return self.bot.farm(w, tap);
        }
        if self.furrow.is_none() {
            self.furrow = self.next_furrow(w);
        }
        let Some(f) = &mut self.furrow else {
            return tapped(BACK, tap);
        };
        f.age += 1;
        if f.age > 60 * 25 {
            self.furrow = None;
            return tapped(BACK, tap);
        }
        // the plow bites a little behind
        let from = w.map().cell_at((f.from, f.row)) + vec2(86.0 - 34.0, 14.0);
        if !f.began {
            if let Some(way) = Bot::toward(w, from, 10.0) {
                return way;
            }
            f.began = true;
            return Input {
                right: true,
                ..Input::NONE
            };
        }
        let end = w.map().cell_at((f.to, f.row)) + vec2(86.0 + 10.0, 14.0);
        let left = w.globe().delta(w.tractor.pos, end).x;
        if left < 0.0 {
            self.furrow = None;
            return Input::NONE;
        }
        Input {
            a: true,
            right: true,
            ..Input::NONE
        }
    }

    // ----- by hand

    /// The nearest thing to do in the fields: first of what no robot was told to do.
    fn chores(&mut self, w: &World, tap: bool) -> Input {
        let press = tapped(PRESS, tap);
        let wrap = w.globe();
        self.spent = Spent::Farms;
        let to_hopper = || Bot::toward(w, HOPPER + vec2(20.0, 24.0), 20.0).unwrap_or(PRESS);
        let carries = w.farmer.carries();
        if carries >= w.basket_room() {
            if self.sells_here(w) {
                // it is sold already, or nobody has robots to tell yet
                return self.earns(w, tap).unwrap_or_else(to_hopper);
            }
            return to_hopper();
        }
        let [a, b] = self.wants(w);
        let [one, two] = w.pair();
        let dry = w.tuning.wet * 0.3;
        // right by the pups' rings A is their page's, so what grows there is left to the robots
        let by_rings = |i: usize| {
            let e = wrap.delta(w.map().pad, w.tile_at(i));
            !w.pups.is_empty() && e.x.abs() < 150.0 && e.y.abs() < 60.0
        };
        let mut best: Option<(f32, usize)> = None;
        for (i, tile) in w.tiles.iter().enumerate() {
            let left = self.leaves.is_some_and(|l| l.0 == i && w.clock - l.1 < 600);
            if !tile.tilled || by_rings(i) || left {
                continue;
            }
            let field = w.field_of(i);
            let cared = |kind: Kind| {
                let on = |r: &Robot| r.kind == kind && r.ordered && r.order.in_field(field);
                w.robots.iter().any(on)
            };
            let cost = if tile.ripe().is_some() {
                if cared(Kind::Picker) { 400.0 } else { 0.0 }
            } else if tile.crop.is_none() {
                if cared(Kind::Planter) { 400.0 } else { 30.0 }
            } else if tile.thirsty() && tile.wet < dry && w.farmer.can > 0 && !w.is_piped(i) {
                if cared(Kind::Waterer) { 300.0 } else { 20.0 }
            } else {
                continue;
            };
            let cost = cost + wrap.distance(w.farmer.pos, w.tile_at(i));
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, i));
            }
        }
        let thirst = (0..w.tiles.len())
            .any(|i| w.tiles[i].thirsty() && w.tiles[i].wet < dry && !w.is_piped(i));
        if w.farmer.can == 0 && thirst && best.is_none_or(|b| b.0 > 120.0) {
            let banks = [bank_of(w, 0), bank_of(w, 1)];
            let far = |at: Vec2| wrap.distance(w.farmer.pos, at);
            let to = if far(banks[0]) < far(banks[1]) {
                banks[0]
            } else {
                banks[1]
            };
            if best.is_none_or(|b| b.0 >= 300.0) && self.has(w, Kind::Waterer) {
                self.spent = Spent::Helps;
            }
            return Bot::toward(w, to, 14.0).unwrap_or(PRESS);
        }
        let hauled = self.has(w, Kind::Hauler);
        if carries == 0
            && !hauled
            && let Some(c) = (0..2).find(|&c| w.crates[c].sum() >= 8)
        {
            return Bot::toward(w, w.map().crates[c] + vec2(0.0, 22.0), 12.0).unwrap_or(press);
        }
        let Some((cost, i)) = best else {
            if carries > 0 {
                return to_hopper();
            }
            self.spent = Spent::Waits;
            return Input::NONE;
        };
        if cost >= 300.0 {
            self.spent = Spent::Helps;
        }
        let want = if a >= b { one } else { two };
        if w.tiles[i].crop.is_none() && w.farmer.seed != want {
            return tapped(BACK, tap);
        }
        // held, but let go of where A would open something
        let on_it = matches!(
            w.chore(),
            Ok(Chore::Pick(_) | Chore::Plant(_) | Chore::Water(_)) | Err(_)
        );
        match Bot::toward(w, w.tile_at(i) + vec2(0.0, 6.0), 16.0) {
            Some(way) => Input { a: on_it, ..way },
            None if on_it => PRESS,
            None => {
                self.leaves = Some((i, w.clock));
                Input::NONE
            }
        }
    }

    fn has(&self, w: &World, kind: Kind) -> bool {
        w.robots.iter().any(|r| r.kind == kind && r.ordered)
    }
}

/// Beside the row where a lamp would light most of what no lamp lights yet.
fn dark_spot(w: &World) -> Vec2 {
    let (wrap, reach) = (w.globe(), w.lamp_reach());
    let covers = |lamp: Vec2, i: usize| {
        let e = wrap.delta(lamp, w.tile_at(i));
        vec2(e.x / reach.x, e.y / reach.y).length() < 1.0
    };
    let lamps: Vec<Vec2> = w.night.works.lamps.iter().map(|l| w.lamp_at(l).0).collect();
    let dark: Vec<usize> = (0..w.tiles.len())
        .filter(|&i| w.tiles[i].tilled && !lamps.iter().any(|&l| covers(l, i)))
        .collect();
    let mut best = (0, w.rack().unwrap_or(HOME) + vec2(0.0, 80.0));
    for i in (0..w.tiles.len()).filter(|&i| w.tiles[i].tilled) {
        for off in [vec2(0.0, 38.0), vec2(24.0, 38.0)] {
            let at = wrap.norm(w.tile_at(i) + off);
            if !w.lamp_fits(at) {
                continue;
            }
            let n = dark.iter().filter(|&&i| covers(at, i)).count();
            if n > best.0 {
                best = (n, at);
            }
        }
    }
    best.1
}
