//! The town: who lives in it, where they stand and walk, what each has asked and what is paid
//! for it. Nothing here draws from `World::rng`, so a farm grows the same with or without it.

use crate::asks::{Ask, Need};
use crate::board::Board;
use crate::folk_art::{Act, Mood, Who};
use crate::life::rounds::{MAILBOX, SECRET};
use crate::life::{Hearing, Life, Spot, Where};
use crate::looks::LONG;
use crate::planet::*;
use crate::town_art::{House, Prop};
use crate::trunk::Overalls;
use crate::view::hash;
use crate::{Event, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Houses are drawn this much larger than they are written.
pub const HOUSE: f32 = 1.15;
/// How near somebody has to be to be spoken to.
const NEAR: f32 = 54.0;

/// Who gets a letter on the mail round, a bit for each: those who live in the old street.
const LETTERS: u32 = 1 << Who::Burr as u32 | 1 << Who::Gasket as u32;

/// How far along an ask is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[default]
    Waiting,
    Taken,
    Done,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Told {
    pub stage: Stage,
    /// What was counted when it was asked.
    pub from: u32,
    /// Which letters are delivered or things found, a bit for each.
    pub got: u32,
    pub given: [u32; 2],
}

/// What Burr sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Good {
    Boots,
    Grease,
    Rods,
    Boards,
    Ribbon,
}

impl Good {
    pub const ALL: [Good; 5] = [
        Good::Boots,
        Good::Grease,
        Good::Rods,
        Good::Boards,
        Good::Ribbon,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Good::Boots => "Springy boots",
            Good::Grease => "Good grease",
            Good::Rods => "Strong rods",
            Good::Boards => "Crate boards",
            Good::Ribbon => "Blue ribbon",
        }
    }
    pub fn does(self) -> &'static str {
        match self {
            Good::Boots => "You walk a good bit faster.",
            Good::Grease => "Robots wear out half as fast.",
            Good::Rods => "A weld holds half as long again.",
            Good::Boards => "Each crate holds more.",
            Good::Ribbon => "For your hat. It does nothing at all.",
        }
    }
}

/// Somebody in town.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Villager {
    pub who: Who,
    pub pos: Vec2,
    /// 1 facing right, -1 left.
    pub face: f32,
    /// Whether it is out and about, where it means to be, and what it does there.
    pub place: Where,
    pub spot: Spot,
    pub act: Act,
    pub(crate) next: Act,
    /// How high what it sits on is, 0 for the ground, and will be where it is off to.
    pub seat: f32,
    pub(crate) next_seat: f32,
    /// The way there, the last of it first, and how fast it goes.
    pub(crate) path: Vec<Vec2>,
    pub(crate) pace: f32,
    /// Seconds it still stays.
    pub(crate) stay: f32,
    /// The part of which day it was planned for, and how many places it has been to in it.
    pub(crate) planned: u32,
    pub(crate) leg: u32,
    /// Seconds it has been held up, and how often it has looked for another way.
    pub(crate) stuck: f32,
    pub(crate) tries: u32,
    /// Seconds it would still stop for the farmer on its way, and has stayed on for them.
    pub(crate) patience: f32,
    pub(crate) lingers: f32,
    /// It has done here what it came to help with.
    pub(crate) helped: bool,
    /// It stands and talks with one of the others.
    pub(crate) busy_talking: bool,
    /// Where a stroll about its own room leads, after how long, and which stroll it is.
    to: Vec2,
    wait: f32,
    trips: u32,
    pub phase: f32,
    pub moving: f32,
    /// For the eye alone: which way it goes, as long as 1.
    pub heading: Vec2,
    pub mood: Mood,
    pub spent: f32,
    /// Seconds until it waves again at who comes near.
    pub(crate) waved: f32,
    /// For the eye alone: how far round it has turned.
    pub turn: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub folk: Vec<Villager>,
    /// One for each of `Ask::ALL`.
    pub told: Vec<Told>,
    pub cogs: u32,
    pub owns: Vec<Good>,
    /// Who has said hello, a bit for each, on each planet.
    pub met: [u32; PLANETS],
    /// Turns taken at small talk.
    pub chats: u32,
    /// Times a worn robot was oiled, by the farmer or by one with an oil can.
    pub oiled: u32,
    /// Seconds left of a warm pie, and until Burr has a pan to mend.
    pub warm: f32,
    /// The quirk that pie takes after, if its filling had one.
    pub flavor: Option<crate::Quirk>,
    pub pan_wait: f32,
    /// The overalls paid for, and those worn.
    pub trunk: Vec<Overalls>,
    pub wears: Overalls,
    pub board: Board,
    /// The days, and what they remember.
    pub life: Life,
    /// What some of them are saying to each other, and seconds until anybody may begin.
    pub hearing: Option<Hearing>,
    pub hush: f32,
    /// Where they come together at the farmer's own place, if there is one.
    pub yard: Option<crate::life::Yard>,
    /// For the eye alone: seconds since the till last rang, and a star that comes down.
    pub rang: f32,
    pub fell: Option<(Vec2, f32)>,
}

impl Villager {
    pub(crate) fn new(who: Who, pos: Vec2) -> Villager {
        Villager {
            who,
            pos,
            face: 1.0,
            place: Where::Out,
            spot: Spot::Door,
            act: Act::Own,
            next: Act::Own,
            seat: 0.0,
            next_seat: 0.0,
            path: Vec::new(),
            pace: 1.0,
            stay: 14.0 + who as u32 as f32 * 5.0,
            // the first part of the first day
            planned: 1,
            leg: 1,
            stuck: 0.0,
            tries: 0,
            patience: 5.0,
            lingers: 0.0,
            helped: false,
            busy_talking: false,
            to: pos,
            wait: 1.0 + who as u32 as f32 * 0.7,
            trips: who as u32 * 31,
            phase: 0.0,
            moving: 0.0,
            mood: Mood::Own,
            spent: LONG,
            waved: 0.0,
            heading: vec2(1.0, 0.0),
            turn: 1.0,
        }
    }
    pub fn feel(&mut self, mood: Mood) {
        self.mood = mood;
        self.spent = 0.0;
    }

    /// Where the next stroll leads, and after how long, both from its number.
    fn set_out(&mut self, home: Vec2, reach: f32, i: u32) {
        self.trips += 1;
        let k = hash(self.trips, 71 + i) * 2.0 - 1.0;
        self.to = home + vec2(k * reach, (hash(self.trips, 91) - 0.5) * 14.0);
        self.wait = 3.0 + hash(self.trips, 53) * 5.0;
    }

    /// One step about their own room: a few paces to and fro, and a stop to look at a guest.
    pub(crate) fn potter(&mut self, home: Vec2, reach: f32, guest: Vec2, speed: f32) {
        let e = guest - self.pos;
        let looks = e.length() < 78.0;
        if looks && e.x.abs() > 12.0 {
            self.face = e.x.signum();
        }
        let way = self.to - self.pos;
        if looks || self.wait > 0.0 || way.length() < 2.0 {
            self.moving = (self.moving - DT * 5.0).max(0.0);
            if !looks {
                self.wait -= DT;
            }
            if self.wait <= 0.0 && way.length() < 2.0 {
                self.set_out(home, reach, 7);
            }
        } else {
            let step = way * ((speed * DT).min(way.length()) / way.length());
            self.pos += step;
            self.moving = (self.moving + DT * 5.0).min(1.0);
            self.phase += step.length() / STRIDE;
            if way.x.abs() > 4.0 {
                self.face = way.x.signum();
            }
        }
        let step = DT * 14.0;
        self.turn += (self.face - self.turn).clamp(-step, step);
    }
}

/// Where Dash waits by the rocket with the first mail.
pub const DOORSTEP: Vec2 = vec2(19.0 * T, 15.2 * T);

/// What rolled or blew away on each planet.
pub fn lost(planet: u32) -> &'static [Vec2] {
    static LOST: [&[Vec2]; PLANETS] = [
        &[
            vec2(2.2 * T, 13.2 * T),
            vec2(24.0 * T, 4.6 * T),
            vec2(9.8 * T, 3.8 * T),
            vec2(25.6 * T, 15.4 * T),
            vec2(4.6 * T, 22.6 * T),
        ],
        &[
            vec2(12.8 * T, 11.8 * T),
            vec2(27.6 * T, 13.4 * T),
            vec2(2.6 * T, 22.8 * T),
            vec2(16.6 * T, 1.8 * T),
        ],
        // one by each thing to steer by
        &[
            vec2(38.6 * T, 23.8 * T),
            vec2(24.6 * T, 30.6 * T),
            vec2(60.2 * T, 57.6 * T),
            vec2(66.6 * T, 14.4 * T),
            vec2(12.0 * T, 49.4 * T),
        ],
        // washed up when there was something to wash them
        &[
            vec2(35.6 * T, 32.4 * T),
            vec2(41.8 * T, 29.6 * T),
            vec2(48.0 * T, 29.6 * T),
            vec2(8.6 * T, 22.6 * T),
        ],
        // spare bulbs, wherever they rolled to a stop
        &[
            vec2(5.6 * T, 19.0 * T),
            vec2(30.6 * T, 10.2 * T),
            vec2(39.6 * T, 30.6 * T),
            vec2(8.0 * T, 33.4 * T),
            vec2(47.6 * T, 8.6 * T),
        ],
        // nobody has lost anything here yet
        &[],
    ];
    LOST[nth(planet)]
}

impl Town {
    pub fn new(planet: u32) -> Town {
        Town {
            folk: Who::ALL
                .into_iter()
                .map(|who| {
                    let mut v = Villager::new(who, crate::life::rounds::home(who, planet));
                    // whoever lives elsewhere comes over by and by
                    if !crate::life::rounds::lives(who, planet) {
                        v.place = Where::Away;
                        v.stay = 0.0;
                    }
                    v
                })
                .collect(),
            told: vec![Told::default(); Ask::ALL.len()],
            cogs: 0,
            owns: Vec::new(),
            met: [0; PLANETS],
            chats: 0,
            oiled: 0,
            warm: 0.0,
            flavor: None,
            pan_wait: 0.0,
            trunk: Vec::new(),
            wears: Overalls::Denim,
            board: Board::default(),
            life: Life::default(),
            hearing: None,
            hush: 6.0,
            yard: None,
            rang: LONG,
            fell: None,
        }
    }

    pub fn told(&self, ask: Ask) -> &Told {
        &self.told[ask as usize]
    }

    pub fn owns(&self, good: Good) -> bool {
        self.owns.contains(&good)
    }

    pub fn find(&self, who: Who) -> Option<&Villager> {
        self.folk.iter().find(|v| v.who == who)
    }

    pub fn find_mut(&mut self, who: Who) -> Option<&mut Villager> {
        self.folk.iter_mut().find(|v| v.who == who)
    }
}

impl World {
    /// The asks on this planet, in the order they are written.
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        Ask::ALL
            .into_iter()
            .filter(|a| a.card().planet == nth(self.planet) as u32)
    }

    /// The asks the farmer has taken on and not finished here.
    pub fn open_asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.asks()
            .filter(|&a| self.town.told(a).stage == Stage::Taken)
    }

    /// How much of an ask is done, of how much.
    pub fn progress(&self, ask: Ask) -> (u32, u32) {
        let told = self.town.told(ask);
        let (n, of) = match ask.card().need {
            Need::Crops(crops) => (told.given[0] + told.given[1], crops[0] + crops[1]),
            Need::Letters => (told.got.count_ones(), LETTERS.count_ones()),
            Need::Finds(n) => (told.got.count_ones(), n),
            Need::So(is) => (u32::from(is(self)), 1),
            Need::More(count, n) => (count(self).saturating_sub(told.from), n),
            Need::Quirky(n) => (told.got, n),
        };
        if told.stage == Stage::Done {
            (of, of)
        } else {
            (n.min(of), of)
        }
    }

    /// Taken on, and all it needs is there: whoever asked wants to hear of it.
    pub fn ready(&self, ask: Ask) -> bool {
        let (n, of) = self.progress(ask);
        self.town.told(ask).stage == Stage::Taken && n >= of
    }

    /// What somebody would ask next.
    pub fn next_ask(&self, who: Who) -> Option<Ask> {
        self.asks().find(|&a| {
            let card = a.card();
            card.who == who
                && self.town.told(a).stage == Stage::Waiting
                && card
                    .after
                    .is_none_or(|b| self.town.told(b).stage == Stage::Done)
                && (card.opens)(self)
        })
    }

    /// The ask of somebody's that is under way.
    pub fn open_ask(&self, who: Who) -> Option<Ask> {
        self.open_asks().find(|a| a.card().who == who)
    }

    /// Whether the farmer carries a letter for somebody.
    pub fn letter_for(&self, who: Who) -> bool {
        let told = self.town.told(Ask::MailRound);
        self.planet == 0
            && LETTERS & (1 << who as u32) != 0
            && told.stage == Stage::Taken
            && told.got & (1 << who as u32) == 0
    }

    /// Dash is out at the rocket with the first letters.
    pub fn mail_is_out(&self) -> bool {
        self.planet == 0
            && !self.robots.is_empty()
            && self.town.told(Ask::MailRound).stage == Stage::Waiting
    }

    /// Everything asked on the first planet is done.
    pub fn street_is_glad(&self) -> bool {
        self.town.told(Ask::StreetPie).stage == Stage::Done
    }

    /// How many crops a crate holds.
    pub fn crate_room(&self) -> u32 {
        self.tuning.crate_room
            + if self.town.owns(Good::Boards) {
                self.tuning.boards
            } else {
                0
            }
    }

    pub fn price(&self, good: Good) -> u32 {
        self.tuning.prices[good as usize]
    }

    /// The nearest of the townsfolk in reach of a place: whoever has something new to say goes
    /// before the others.
    pub(crate) fn at_hand(&self, from: Vec2) -> Option<(f32, Who)> {
        let wrap = self.globe();
        self.town
            .folk
            .iter()
            .filter(|v| v.place == Where::Out)
            .map(|v| {
                let e = wrap.delta(from, v.pos);
                // a snail is long
                let wide = if v.who == Who::Dash { 24.0 } else { 0.0 };
                let far = vec2((e.x.abs() - wide).max(0.0), e.y * 1.1).length();
                (far, v.who)
            })
            .filter(|(far, _)| *far < NEAR)
            .min_by(|a, b| {
                let news = |who| u32::from(!self.has_news(who));
                (news(a.1).cmp(&news(b.1))).then(a.0.total_cmp(&b.0))
            })
    }

    /// One step of the town while the farm runs.
    pub(crate) fn step_town(&mut self, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        self.town.warm = (self.town.warm - DT).max(0.0);
        self.town.pan_wait = (self.town.pan_wait - DT).max(0.0);
        self.step_life(blocks, events);
        self.pick_up(events);
    }

    /// What the street does for the eye alone, whatever is on the screen.
    pub(crate) fn tick_town(&mut self) {
        self.town.rang = (self.town.rang + DT).min(LONG);
        if let Some((_, age)) = &mut self.town.fell {
            *age += DT;
            if *age > 3.0 {
                self.town.fell = None;
            }
        }
        for v in &mut self.town.folk {
            v.spent = (v.spent + DT).min(LONG);
            let lasts = if v.mood == Mood::Wave { 1.7 } else { 1.0 };
            if v.spent > lasts {
                v.mood = Mood::Own;
            }
            let step = DT * 14.0;
            v.turn += (v.face - v.turn).clamp(-step, step);
        }
    }

    /// What was lost lies about until the farmer walks over it.
    fn pick_up(&mut self, events: &mut Vec<Event>) {
        let Some((ask, places)) = self.finds() else {
            return;
        };
        for (i, &at) in places.iter().enumerate() {
            let there = self.town.told(ask).got & (1 << i) == 0;
            if there && self.globe().distance(at, self.farmer.pos) < 34.0 {
                self.town.told[ask as usize].got |= 1 << i;
                self.stars(at + vec2(0.0, -14.0), 5, 0.0);
                let (n, of) = self.progress(ask);
                events.push(Event::Found {
                    n,
                    of,
                    x: at.x,
                    y: at.y,
                });
            }
        }
    }

    /// The ask that has things lying about here, while it is open, and where they lie.
    pub fn finds(&self) -> Option<(Ask, &'static [Vec2])> {
        self.open_asks()
            .find(|a| matches!(a.card().need, Need::Finds(_)))
            .map(|a| (a, lost(self.planet)))
    }

    /// The farmer takes an ask on.
    pub(crate) fn take_on(&mut self, ask: Ask, events: &mut Vec<Event>) {
        let from = match ask.card().need {
            Need::More(count, _) => count(self),
            _ => 0,
        };
        self.town.told[ask as usize] = Told {
            stage: Stage::Taken,
            from,
            ..Told::default()
        };
        events.push(Event::AskTaken { ask });
    }

    /// Crops out of the basket for who asked for them: how many changed hands.
    pub(crate) fn hand_over(&mut self, ask: Ask) -> u32 {
        if let Need::Quirky(n) = ask.card().need {
            let lacks = n.saturating_sub(self.town.told(ask).got);
            let n = self.hand_odd(ask, None, None, lacks);
            self.town.told[ask as usize].got += n;
            return n;
        }
        let Need::Crops(want) = ask.card().need else {
            return 0;
        };
        let mut all = 0;
        // what does not grow here waits by the rocket, and Dash's cart fetches it
        let far = ask.card().pair != nth(self.planet) as u32;
        for crop in crate::Crop::PAIRS[nth(ask.card().pair)] {
            let i = crop.index();
            let lacks = want[i] - self.town.told(ask).given[i];
            let there = if far {
                self.store[crop as usize]
            } else {
                self.farmer.basket[crop]
            };
            let n = lacks.min(there);
            if n > 0 {
                if far {
                    self.store[crop as usize] -= n;
                } else {
                    self.farmer.basket[crop] -= n;
                }
                self.town.told[ask as usize].given[i] += n;
                let from = self.farmer.pos + vec2(0.0, -100.0);
                self.fly(crop, from, crate::Fly::Folk(ask.card().who), n);
                all += n;
            }
        }
        all
    }

    /// Whether there is anything to hand over of the crops an ask wants.
    pub fn has_some(&self, ask: Ask) -> bool {
        let Need::Crops(want) = ask.card().need else {
            return false;
        };
        let (told, pair) = (self.town.told(ask), nth(ask.card().pair));
        crate::Crop::PAIRS[pair].into_iter().any(|crop| {
            let i = crop.index();
            let there = if pair == nth(self.planet) {
                self.farmer.basket[crop]
            } else {
                self.stored(crop)
            };
            want[i] > told.given[i] && there > 0
        })
    }

    /// The other way through an ask: the basket holds what does as well.
    pub fn has_instead(&self, ask: Ask) -> bool {
        ask.instead().is_some_and(|i| {
            i.n > 0 && self.farmer.odds.count(Some(i.quirk), ask.instead_of()) >= i.n
        })
    }

    /// Hands that over, and tells whether it did.
    pub(crate) fn hand_instead(&mut self, ask: Ask) -> bool {
        let Some(i) = ask.instead().filter(|_| self.has_instead(ask)) else {
            return false;
        };
        self.hand_odd(ask, Some(i.quirk), ask.instead_of(), i.n);
        self.town.cogs += i.more;
        true
    }

    /// Quirky crops out of the basket for who asked: how many changed hands.
    fn hand_odd(
        &mut self,
        ask: Ask,
        quirk: Option<crate::Quirk>,
        crop: Option<usize>,
        n: u32,
    ) -> u32 {
        let gave = self.farmer.odds.take(quirk, crop, n);
        for crop in self.crops().iter().copied() {
            let n = gave[crop];
            if n > 0 {
                self.farmer.basket[crop] -= n;
                let from = self.farmer.pos + vec2(0.0, -100.0);
                self.fly(crop, from, crate::Fly::Folk(ask.card().who), n);
            }
        }
        gave.sum()
    }

    /// An ask is done and paid.
    pub(crate) fn finish_ask(&mut self, ask: Ask, events: &mut Vec<Event>) {
        self.town.told[ask as usize].stage = Stage::Done;
        self.town.cogs += ask.card().pay;
        let who = ask.card().who;
        if ask == Ask::StreetPie {
            for v in &mut self.town.folk {
                v.feel(Mood::Glad);
            }
        } else if let Some(v) = self.town.find_mut(who) {
            v.feel(Mood::Glad);
        }
        if let Some(v) = self.town.find(who) {
            let at = v.pos + vec2(0.0, -60.0);
            self.stars(at, 7, 0.05);
        }
        events.push(Event::AskDone { ask });
    }

    /// Buys a thing, if there are cogs for it.
    pub(crate) fn buy(&mut self, good: Good, events: &mut Vec<Event>) -> bool {
        let price = self.price(good);
        if self.town.owns(good) || self.town.cogs < price {
            events.push(Event::Refused);
            return false;
        }
        self.town.cogs -= price;
        self.town.owns.push(good);
        events.push(Event::Bought { good });
        true
    }

    /// How a new planet's street begins: what was won comes along.
    pub(crate) fn move_town(&mut self, was: Town) {
        self.town = Town {
            folk: Town::new(self.planet).folk,
            hearing: None,
            fell: None,
            ..was
        };
        // the old farm's yard stays there, and nobody speaks of a rocket that has flown
        self.town.yard = None;
        self.town.life.memos.retain(|m| m.deed != crate::Deed::Full);
    }

    pub(crate) fn check_town(&self) -> Result<(), String> {
        let town = &self.town;
        if town.told.len() != Ask::ALL.len() {
            return Err(format!("{} asks", town.told.len()));
        }
        town.life.check()?;
        if town.folk.len() != Who::ALL.len() {
            return Err(format!("{} townsfolk", town.folk.len()));
        }
        for ask in Ask::ALL {
            let told = town.told(ask);
            if let Need::Crops(want) = ask.card().need
                && (told.given[0] > want[0] || told.given[1] > want[1])
            {
                return Err(format!("{ask:?} was given {:?} of {want:?}", told.given));
            }
        }
        for v in &town.folk {
            let p = v.pos;
            if !self.globe().holds(p) {
                return Err(format!("{:?} is off the map at {p:?}", v.who));
            }
        }
        for (i, good) in town.owns.iter().enumerate() {
            if town.owns[..i].contains(good) {
                return Err(format!("{good:?} was bought twice"));
            }
        }
        if self.scene == Scene::Inside && self.inside.is_none()
            || self.scene == Scene::Farm && self.inside.is_some()
        {
            return Err(format!("{:?} with {:?}", self.scene, self.inside));
        }
        if let Some(job) = town.board.taken
            && !town.board.posts.contains(&Some(job))
        {
            return Err(format!("{job:?} is taken and not on the board"));
        }
        if !self.has_overalls(town.wears) {
            return Err(format!("{:?} are worn and not paid for", town.wears));
        }
        if (self.scene == Scene::Talk) != self.talk.is_some() {
            return Err(format!("{:?} with {:?}", self.scene, self.talk));
        }
        Ok(())
    }
}

/// How far one of them goes in a radian of its walk.
pub const STRIDE: f32 = 6.0;

/// The street of each planet.
pub static HOUSES: [&[(House, Vec2)]; PLANETS] = [
    &[
        (House::Tools, vec2(9.7 * T, 25.5 * T)),
        (House::Stop, vec2(15.1 * T, 25.3 * T)),
        (House::Boiler, vec2(20.4 * T, 25.5 * T)),
        (House::Home, vec2(26.2 * T, 25.5 * T)),
    ],
    &[
        (House::Stop, vec2(14.0 * T, 25.0 * T)),
        (House::Home, vec2(35.4 * T, 13.4 * T)),
    ],
    &[
        (House::Pies, vec2(38.6 * T, 37.4 * T)),
        (House::Post, vec2(48.3 * T, 37.4 * T)),
        (House::Melon, vec2(54.5 * T, 37.6 * T)),
        (House::Home, vec2(8.6 * T, 17.6 * T)),
    ],
    &[
        (House::Stop, vec2(14.6 * T, 25.6 * T)),
        (House::Boiler, vec2(22.4 * T, 25.8 * T)),
        (House::Home, vec2(38.0 * T, 12.8 * T)),
    ],
    &[
        (House::Stop, vec2(13.6 * T, 25.6 * T)),
        (House::Tools, vec2(22.6 * T, 25.6 * T)),
        (House::Home, vec2(37.0 * T, 13.6 * T)),
    ],
    &[
        (House::Stop, vec2(14.2 * T, 25.6 * T)),
        (House::Home, vec2(33.0 * T, 13.6 * T)),
    ],
];

pub static PROPS: [&[(Prop, Vec2)]; PLANETS] = [
    &[
        (Prop::Lot, vec2(4.3 * T, 25.3 * T)),
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Lamp, vec2(6.75 * T, 25.6 * T)),
        (Prop::Lamp, vec2(17.35 * T, 25.6 * T)),
        (Prop::Barrel, vec2(29.0 * T, 25.3 * T)),
        (Prop::Pump, vec2(23.3 * T, 25.6 * T)),
        (Prop::Mailbox, MAILBOX),
        // across the street, which is over the top edge
        (Prop::Board, vec2(5.0 * T, 0.9 * T)),
        (Prop::Bench, vec2(1.2 * T, 1.0 * T)),
        (Prop::Stall, vec2(23.6 * T, 1.5 * T)),
        (Prop::Secret, SECRET[0]),
        (Prop::Lab, vec2(18.9 * T, 10.9 * T)),
        // either side of the square
        (Prop::Pole, vec2(1.95 * T, 3.7 * T)),
        (Prop::Pole, vec2(8.65 * T, 3.7 * T)),
    ],
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Lamp, vec2(18.4 * T, 25.2 * T)),
        (Prop::Bench, vec2(9.4 * T, 25.6 * T)),
        (Prop::Mailbox, MAILBOX),
        // he brought it along
        (Prop::Secret, SECRET[1]),
        (Prop::Lab, vec2(10.2 * T, 11.4 * T)),
        (Prop::Pole, vec2(11.25 * T, 27.1 * T)),
        (Prop::Pole, vec2(17.95 * T, 27.1 * T)),
        // in the new land, for whoever goes to look
        (Prop::Caps, vec2(12.0 * T, 35.6 * T)),
        (Prop::Lamp, vec2(32.4 * T, 14.6 * T)),
    ],
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Mailbox, MAILBOX),
        (Prop::Lab, vec2(23.3 * T, 10.0 * T)),
        // along the road
        // behind the long row, which it would hide
        (Prop::Windmill, vec2(36.4 * T, 18.9 * T)),
        (Prop::Sleeper, vec2(24.0 * T, 28.9 * T)),
        (Prop::Lamp, vec2(27.0 * T, 24.2 * T)),
        (Prop::Lamp, vec2(39.4 * T, 31.4 * T)),
        // in town
        (Prop::Clock, vec2(44.6 * T, 36.8 * T)),
        (Prop::Lamp, vec2(35.6 * T, 37.9 * T)),
        (Prop::Lamp, vec2(51.1 * T, 37.7 * T)),
        (Prop::Pump, vec2(34.6 * T, 40.0 * T)),
        (Prop::Barrel, vec2(57.6 * T, 37.4 * T)),
        (Prop::Stall, vec2(37.8 * T, 42.4 * T)),
        (Prop::Board, vec2(41.4 * T, 45.2 * T)),
        (Prop::Bench, vec2(46.2 * T, 45.8 * T)),
        (Prop::Fountain, vec2(51.6 * T, 44.8 * T)),
        (Prop::Secret, SECRET[2]),
        (Prop::Pole, vec2(42.85 * T, 42.3 * T)),
        (Prop::Pole, vec2(49.55 * T, 42.3 * T)),
        // and farther off
        (Prop::Kettle, vec2(63.0 * T, 56.8 * T)),
        (Prop::Wreck, vec2(69.0 * T, 13.8 * T)),
        // for whoever has been on every planet
        (Prop::Bean, crate::bean::PLOT_AT),
        (Prop::Chimes, vec2(12.0 * T, 47.4 * T)),
    ],
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Mailbox, MAILBOX),
        (Prop::Lab, vec2(8.2 * T, 15.6 * T)),
        (Prop::Lamp, vec2(18.4 * T, 25.6 * T)),
        (Prop::Bench, vec2(25.9 * T, 26.2 * T)),
        // he brought this one along too
        (Prop::Secret, SECRET[3]),
        (Prop::Pole, vec2(15.05 * T, 29.1 * T)),
        (Prop::Pole, vec2(21.75 * T, 29.1 * T)),
        (Prop::Lamp, vec2(35.0 * T, 14.2 * T)),
        // where the lake was, and what the wind made
        (Prop::Boat, vec2(38.4 * T, 31.2 * T)),
        (Prop::Arch, vec2(47.6 * T, 27.6 * T)),
    ],
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Mailbox, MAILBOX),
        (Prop::Lab, vec2(13.0 * T, 8.4 * T)),
        (Prop::Rack, vec2(19.4 * T, 9.6 * T)),
        (Prop::Lamp, vec2(18.4 * T, 25.6 * T)),
        (Prop::Lamp, vec2(33.6 * T, 14.6 * T)),
        (Prop::Bench, vec2(28.6 * T, 26.2 * T)),
        (Prop::Secret, SECRET[4]),
        (Prop::Pole, vec2(14.65 * T, 28.7 * T)),
        (Prop::Pole, vec2(21.35 * T, 28.7 * T)),
        (Prop::Lighthouse, vec2(26.4 * T, 9.0 * T)),
        (Prop::Dozer, vec2(44.0 * T, 33.0 * T)),
    ],
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Mailbox, MAILBOX),
        (Prop::Lab, vec2(8.8 * T, 16.4 * T)),
        (Prop::Machine, vec2(20.6 * T, 10.0 * T)),
        (Prop::Lamp, vec2(17.3 * T, 25.2 * T)),
        (Prop::Lamp, vec2(30.0 * T, 14.6 * T)),
        (Prop::Bench, vec2(24.6 * T, 26.4 * T)),
        (Prop::Secret, SECRET[5]),
        (Prop::Pole, vec2(15.05 * T, 29.1 * T)),
        (Prop::Pole, vec2(21.75 * T, 29.1 * T)),
        // what somebody left lying about who sews, and is a good deal larger than anybody here
        (Prop::Spools, vec2(48.0 * T, 12.8 * T)),
        (Prop::Pins, vec2(43.4 * T, 33.2 * T)),
        (Prop::Shears, vec2(9.6 * T, 47.8 * T)),
        (Prop::Thimble, vec2(56.4 * T, 31.0 * T)),
    ],
];

/// How many asks there are on a planet, and how many are done.
pub fn tally(w: &World) -> (u32, u32) {
    let done = w
        .asks()
        .filter(|&a| w.town.told(a).stage == Stage::Done)
        .count();
    (done as u32, w.asks().count() as u32)
}
