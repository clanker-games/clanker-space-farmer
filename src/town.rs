//! The town: who lives in it, where they stand and walk, what each has asked and what is paid
//! for it. Nothing here draws from `World::rng`, so a farm grows the same with or without it.

use crate::asks::{Ask, Need};
use crate::board::Board;
use crate::folk_art::{Mood, Who};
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
    /// Where it is off to, and the seconds it stands before it goes.
    to: Vec2,
    wait: f32,
    /// How many times it has set out: where it goes next comes from this.
    trips: u32,
    pub phase: f32,
    pub moving: f32,
    pub mood: Mood,
    pub spent: f32,
    /// Seconds until it waves again at who comes near.
    waved: f32,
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
    pub met: [u32; 2],
    /// Turns taken at small talk.
    pub chats: u32,
    /// Times a worn robot was oiled.
    pub oiled: u32,
    /// Seconds left of a warm pie, and until Burr has a pan to mend.
    pub warm: f32,
    pub pan_wait: f32,
    /// The overalls paid for, and those worn.
    pub trunk: Vec<Overalls>,
    pub wears: Overalls,
    pub board: Board,
    /// For the eye alone: seconds since the till last rang.
    pub rang: f32,
}

impl Villager {
    pub(crate) fn new(who: Who, pos: Vec2) -> Villager {
        Villager {
            who,
            pos,
            face: 1.0,
            to: pos,
            wait: 1.0 + who as u32 as f32 * 0.7,
            trips: who as u32 * 31,
            phase: 0.0,
            moving: 0.0,
            mood: Mood::Own,
            spent: LONG,
            waved: 0.0,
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

/// Who lives where on a planet: their spot, and how far to either side they stroll.
fn homes(planet: u32) -> &'static [(Who, Vec2, f32)] {
    const STREET: f32 = 26.55 * T;
    static HOMES: [&[(Who, Vec2, f32)]; 2] = [
        &[
            (Who::Crumb, vec2(6.6 * T, STREET), 60.0),
            (Who::Burr, vec2(12.2 * T, STREET + 4.0), 30.0),
            (Who::Dash, vec2(16.9 * T, STREET), 50.0),
            (Who::Gasket, vec2(22.4 * T, STREET + 2.0), 40.0),
            (Who::Blip, vec2(29.6 * T, STREET + 8.0), 44.0),
        ],
        &[
            (Who::Dash, vec2(16.6 * T, STREET - 24.0), 46.0),
            (Who::Blip, vec2(11.6 * T, STREET - 16.0), 80.0),
        ],
    ];
    HOMES[planet as usize % 2]
}

/// Where Dash waits by the rocket with the first mail.
pub const DOORSTEP: Vec2 = vec2(19.0 * T, 15.2 * T);

/// Where things are sold.
pub fn hatch(planet: u32) -> Vec2 {
    if planet == 0 {
        vec2(9.1 * T, 26.3 * T)
    } else {
        vec2(14.0 * T, 25.7 * T)
    }
}

/// What rolled or blew away on each planet.
pub fn lost(planet: u32) -> &'static [Vec2] {
    static LOST: [&[Vec2]; 2] = [
        &[
            vec2(2.2 * T, 13.2 * T),
            vec2(25.6 * T, 5.4 * T),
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
    ];
    LOST[planet as usize % 2]
}

impl Town {
    pub fn new(planet: u32) -> Town {
        Town {
            folk: homes(planet)
                .iter()
                .map(|&(who, at, _)| Villager::new(who, at))
                .collect(),
            told: vec![Told::default(); Ask::ALL.len()],
            cogs: 0,
            owns: Vec::new(),
            met: [0; 2],
            chats: 0,
            oiled: 0,
            warm: 0.0,
            pan_wait: 0.0,
            trunk: Vec::new(),
            wears: Overalls::Denim,
            board: Board::default(),
            rang: LONG,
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

    pub(crate) fn find_mut(&mut self, who: Who) -> Option<&mut Villager> {
        self.folk.iter_mut().find(|v| v.who == who)
    }
}

impl World {
    /// The asks on this planet, in the order they are written.
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        Ask::ALL
            .into_iter()
            .filter(|a| a.card().planet == self.planet % 2)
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
            Need::Letters => (told.got.count_ones(), 4),
            Need::Finds(n) => (told.got.count_ones(), n),
            Need::So(is) => (u32::from(is(self)), 1),
            Need::More(count, n) => (count(self).saturating_sub(told.from), n),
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
            && who != Who::Dash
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

    /// The nearest of the townsfolk in reach of a place.
    pub(crate) fn at_hand(&self, from: Vec2) -> Option<(f32, Who)> {
        let wrap = self.tuning.wrap;
        self.town
            .folk
            .iter()
            .map(|v| {
                let e = wrap.delta(from, v.pos);
                // a snail is long
                let wide = if v.who == Who::Dash { 24.0 } else { 0.0 };
                let far = vec2((e.x.abs() - wide).max(0.0), e.y * 1.1).length();
                (far, v.who)
            })
            .filter(|(far, _)| *far < NEAR)
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// One step of the street while the farm runs.
    pub(crate) fn step_town(&mut self, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let wrap = self.tuning.wrap;
        let farmer = self.farmer.pos;
        let out = self.mail_is_out();
        self.town.warm = (self.town.warm - DT).max(0.0);
        self.town.pan_wait = (self.town.pan_wait - DT).max(0.0);
        for (i, v) in self.town.folk.iter_mut().enumerate() {
            let (_, home, reach) = homes(self.planet)[i];
            v.waved = (v.waved - DT).max(0.0);
            let near = wrap.distance(v.pos, farmer);
            let errand = out && v.who == Who::Dash;
            // whoever has mail for you comes all the way; the rest stop to look
            let looks = near < 105.0 && !(errand && wrap.distance(v.pos, DOORSTEP) > 8.0);
            if looks {
                let x = wrap.delta(v.pos, farmer).x;
                if x.abs() > 12.0 {
                    v.face = x.signum();
                }
                if v.waved <= 0.0 && v.moving < 0.2 {
                    v.feel(Mood::Wave);
                    v.waved = 25.0;
                }
            }
            let spot = if errand { DOORSTEP } else { v.to };
            let way = wrap.delta(v.pos, spot);
            let stands = looks || !errand && v.wait > 0.0 || way.length() < 5.0;
            if stands {
                v.moving = (v.moving - DT * 5.0).max(0.0);
                if !looks {
                    v.wait -= DT;
                }
                if v.wait <= 0.0 && !errand && way.length() < 5.0 {
                    v.set_out(home, reach, i as u32);
                }
                continue;
            }
            let far = wrap.distance(v.pos, home) > reach + 60.0;
            let speed = self.tuning.folk_speed * if errand || far { 1.6 } else { 1.0 };
            let step = way * ((speed * DT).min(way.length()) / way.length());
            let was = v.pos;
            v.pos = walk(wrap, blocks, v.pos, step);
            if errand && way.length() >= 5.0 && wrap.distance(v.pos, DOORSTEP) < 5.0 {
                events.push(Event::MailOut);
            }
            v.moving = (v.moving + DT * 5.0).min(1.0);
            // it steps just as far as it goes
            v.phase += wrap.distance(was, v.pos) / STRIDE;
            if way.x.abs() > 6.0 {
                v.face = way.x.signum();
            }
        }
        self.pick_up(events);
    }

    /// What the street does for the eye alone, whatever is on the screen.
    pub(crate) fn tick_town(&mut self) {
        self.town.rang = (self.town.rang + DT).min(LONG);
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
            if there && self.tuning.wrap.distance(at, self.farmer.pos) < 34.0 {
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
        let Need::Crops(want) = ask.card().need else {
            return 0;
        };
        let mut all = 0;
        for crop in self.crops() {
            let i = crop.index();
            let lacks = want[i] - self.town.told(ask).given[i];
            let n = lacks.min(self.farmer.basket[i]);
            if n > 0 {
                self.farmer.basket[i] -= n;
                self.town.told[ask as usize].given[i] += n;
                let from = self.farmer.pos + vec2(0.0, -100.0);
                self.fly(crop, from, crate::Fly::Folk(ask.card().who), n);
                all += n;
            }
        }
        all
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
            ..was
        };
        // a job from the board, which is at home, does too
        self.town.board.taken = None;
        self.town.board.n = 0;
        // whatever else was asked at home stays there
        for ask in Ask::ALL {
            if ask.card().planet != self.planet % 2 && self.town.told(ask).stage == Stage::Taken {
                self.town.told[ask as usize].stage = Stage::Waiting;
            }
        }
    }

    pub(crate) fn check_town(&self) -> Result<(), String> {
        let town = &self.town;
        if town.told.len() != Ask::ALL.len() {
            return Err(format!("{} asks", town.told.len()));
        }
        if town.folk.len() != homes(self.planet).len() {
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
            if !((0.0..W).contains(&p.x) && (0.0..H).contains(&p.y)) {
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
pub static HOUSES: [&[(House, Vec2)]; 2] = [
    &[
        (House::Pies, vec2(4.3 * T, 25.5 * T)),
        (House::Tools, vec2(9.7 * T, 25.5 * T)),
        (House::Post, vec2(15.1 * T, 25.5 * T)),
        (House::Boiler, vec2(20.4 * T, 25.5 * T)),
        (House::Melon, vec2(26.2 * T, 25.5 * T)),
    ],
    &[(House::Stop, vec2(14.0 * T, 25.0 * T))],
];

pub static PROPS: [&[(Prop, Vec2)]; 2] = [
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Lamp, vec2(6.75 * T, 25.6 * T)),
        (Prop::Lamp, vec2(17.35 * T, 25.6 * T)),
        (Prop::Barrel, vec2(29.0 * T, 25.3 * T)),
        (Prop::Pump, vec2(23.3 * T, 25.6 * T)),
        // across the street, which is over the top edge
        (Prop::Board, vec2(5.0 * T, 0.9 * T)),
        (Prop::Bench, vec2(1.2 * T, 1.0 * T)),
        (Prop::Stall, vec2(23.6 * T, 1.5 * T)),
    ],
    &[
        (Prop::Signpost, vec2(20.9 * T, 18.2 * T)),
        (Prop::Lamp, vec2(18.4 * T, 25.2 * T)),
        (Prop::Bench, vec2(9.4 * T, 25.6 * T)),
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
