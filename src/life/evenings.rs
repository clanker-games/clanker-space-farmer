//! What the evenings are for: everybody comes together, on the square or by the pond, and there
//! is a place kept for the farmer. And what they say to each other, which anybody may overhear.

use super::bonds::{Deed, EVENING, Find};
use super::clock::{Part, Weekday};
use super::rounds::{SECRET, Spot, Where};
use super::words::{SCRIPTS, Script, When};
use super::{Life, mark};
use crate::decor::Rest;
use crate::folk_art::{Act, Mood, Who};
use crate::planet::*;
use crate::town::Villager;
use crate::view::hash;
use crate::{Event, Facing, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Something said between two or more of them, a line at a time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hearing {
    /// Its place in `SCRIPTS`.
    pub script: u32,
    pub line: u32,
    /// Seconds into the line.
    pub age: f32,
}

impl Hearing {
    pub fn script(&self) -> &'static Script {
        &SCRIPTS[self.script as usize % SCRIPTS.len()]
    }

    /// Who speaks, and their words.
    pub fn now(&self) -> (Who, &'static str) {
        let lines = self.script().lines;
        lines[(self.line as usize).min(lines.len() - 1)]
    }

    fn lasts(&self) -> f32 {
        1.3 + self.now().1.len() as f32 * 0.052
    }
}

/// How near the farmer has to be for words, and how near they are to each other.
const EARSHOT: f32 = 330.0;
const TOGETHER: f32 = 300.0;

/// The band's tune: a note for each half beat, as steps up the scale from 1, 0 for none.
const TUNE: [u8; 64] = [
    1, 0, 3, 5, 0, 5, 3, 0, 4, 0, 6, 8, 0, 6, 4, 0, //
    5, 0, 7, 8, 0, 7, 5, 0, 8, 6, 5, 3, 1, 0, 0, 0, //
    1, 0, 3, 5, 0, 5, 3, 5, 6, 0, 6, 8, 6, 5, 4, 0, //
    5, 5, 3, 3, 4, 4, 2, 2, 1, 0, 5, 0, 1, 0, 0, 0,
];
/// Steps of the farm for half a beat.
const HALF_BEAT: u32 = 13;

/// How high a cushion on the ground is.
pub const CUSHION: f32 = 8.0;

/// The most that is built of Burr's secret: then it is no secret.
pub const UNVEILED: u32 = 6;

impl World {
    /// The middle of town, where there is room.
    pub fn square(&self) -> Vec2 {
        self.map().square
    }

    /// What everybody has come together for, if it is time.
    pub fn gathering(&self) -> Option<Weekday> {
        let day = self.weekday();
        // the first evening there is nobody to come yet
        let is_on = day.gathers(self.part()) || self.part() == Part::Evening && self.comes_over();
        // later on they do not wait for Dash, who waits for you
        let early = self.town.life.day == 0 && self.mail_is_out();
        (is_on && !early).then_some(day)
    }

    /// Whose birthday it is: most Thirstdays are somebody's, once the first has gone by.
    pub fn birthday(&self) -> Option<Who> {
        self.birthday_this_week()
            .filter(|_| self.weekday() == Weekday::Thirstday)
    }

    /// Who has theirs on this week's Thirstday.
    pub fn birthday_this_week(&self) -> Option<Who> {
        const TURNS: [Option<Who>; 6] = [
            None,
            Some(Who::Blip),
            Some(Who::Gasket),
            Some(Who::Crumb),
            Some(Who::Dash),
            Some(Who::Burr),
        ];
        TURNS[self.town.life.day as usize / 7 % TURNS.len()]
    }

    /// Whoever has a birthday wears a paper hat all day, and everybody does at the party.
    pub fn wears_a_hat(&self, who: Who) -> bool {
        self.birthday().is_some_and(|whose| {
            let there = self.town.find(who).is_some_and(|v| v.is_at(Spot::Evening));
            whose == who || there && self.gathering().is_some()
        })
    }

    /// A picnic by the water, where there is none.
    /// The picnic at the lake there was, as long as it is not back.
    pub(crate) fn is_dry_picnic(&self) -> bool {
        self.planet == DRY
            && self.lake() < 1.0
            && self.birthday().is_none()
            && self.gathering() == Some(Weekday::Thirstday)
    }

    /// The middle of the evening.
    pub fn evening_middle(&self) -> Vec2 {
        match self.weekday() {
            Weekday::Thirstday => {
                let (at, r) = self.map().picnic();
                at + vec2(0.0, r.y + 34.0)
            }
            Weekday::Weldsday => SECRET[nth(self.planet)] + vec2(-26.0, 20.0),
            Weekday::Snoozeday => self.town.yard.as_ref().map_or(self.square(), |y| y.at),
            _ => self.square(),
        }
    }

    /// Round the cake: whose day it is before it, Dash on the outside, as he is a long one.
    fn birthday_place(&self, who: Who) -> Vec2 {
        const ROUND: [Vec2; 4] = [
            vec2(-154.0, -12.0),
            vec2(-98.0, -24.0),
            vec2(98.0, -24.0),
            vec2(164.0, -10.0),
        ];
        if self.birthday() == Some(who) {
            return vec2(-108.0, 30.0);
        }
        let before = |other: &Who| {
            let last = |w: Who| (w == Who::Dash, w);
            self.birthday() != Some(*other) && last(*other) < last(who)
        };
        ROUND[Who::ALL.iter().filter(|w| before(w)).count().min(3)]
    }

    /// Where somebody is of an evening, what they do there, and how high they sit.
    pub(crate) fn evening_place(&self, who: Who) -> (Vec2, Act, f32) {
        let i = who as usize;
        if self.weekday() == Weekday::Snoozeday
            && let Some(place) = self.town.yard.as_ref().and_then(|y| y.places.get(i))
        {
            return (place.at, place.act, place.seat);
        }
        let row = [-124.0, -62.0, 0.0, 64.0, 122.0][i];
        let (off, act) = match self.weekday() {
            Weekday::Bunday => (
                [
                    vec2(-96.0, 0.0),
                    vec2(-52.0, 22.0),
                    vec2(104.0, -2.0),
                    vec2(4.0, -26.0),
                    vec2(48.0, 24.0),
                ][i],
                match who {
                    Who::Gasket => Act::Tell,
                    Who::Crumb | Who::Blip => Act::Eat,
                    _ => Act::Sit,
                },
            ),
            Weekday::Tunesday => (
                [
                    vec2(-44.0, 26.0),
                    vec2(84.0, -26.0),
                    vec2(0.0, -34.0),
                    vec2(-88.0, -24.0),
                    vec2(48.0, 30.0),
                ][i],
                match who {
                    Who::Gasket | Who::Burr => Act::Play,
                    _ => Act::Dance,
                },
            ),
            Weekday::Weldsday => (
                [
                    vec2(-134.0, 10.0),
                    vec2(-20.0, -8.0),
                    vec2(-118.0, -34.0),
                    vec2(74.0, -14.0),
                    vec2(-74.0, 24.0),
                ][i],
                match who {
                    Who::Burr => Act::Work,
                    Who::Gasket => Act::Own,
                    _ => Act::Look,
                },
            ),
            Weekday::Thirstday if self.birthday().is_some() => (
                self.birthday_place(who),
                match who {
                    _ if self.birthday() == Some(who) => Act::Dance,
                    Who::Gasket => Act::Play,
                    _ => Act::Eat,
                },
            ),
            Weekday::Thirstday => (
                vec2(row * 1.1, 0.0),
                match who {
                    Who::Blip => Act::Splash,
                    Who::Crumb => Act::Eat,
                    Who::Dash => Act::Gaze,
                    _ => Act::Sit,
                },
            ),
            Weekday::Fryday => (vec2(row, -24.0), Act::Eat),
            Weekday::Starday | Weekday::Snoozeday => (
                vec2(row, if i.is_multiple_of(2) { -14.0 } else { 14.0 }),
                Act::Gaze,
            ),
        };
        (self.evening_middle() + off, act, 0.0)
    }

    /// The place kept for the farmer, once somebody has come.
    pub fn kept_seat(&self) -> Option<Vec2> {
        self.gathering()?;
        let here = self.about().filter(|v| v.is_at(Spot::Evening)).count();
        if here < 2 {
            return None;
        }
        if self.weekday() == Weekday::Snoozeday {
            return self.town.yard.as_ref().map(|y| y.kept);
        }
        let off = match self.weekday() {
            Weekday::Bunday => vec2(-8.0, 46.0),
            Weekday::Tunesday => vec2(2.0, 58.0),
            Weekday::Weldsday => vec2(-26.0, 56.0),
            Weekday::Thirstday if self.birthday().is_some() => vec2(0.0, 44.0),
            Weekday::Thirstday => vec2(34.0, 34.0),
            Weekday::Fryday => vec2(0.0, 44.0),
            Weekday::Starday | Weekday::Snoozeday => vec2(4.0, 52.0),
        };
        Some(self.evening_middle() + off)
    }

    pub fn has_joined(&self) -> bool {
        self.town.life.joined == self.town.life.day + 1
    }

    /// Whether the farmer has joined a dance and is still at it.
    pub fn dances(&self) -> bool {
        let day = self.gathering();
        (day == Some(Weekday::Tunesday) || day.is_some() && self.birthday().is_some())
            && self.has_joined()
            && self
                .kept_seat()
                .is_some_and(|at| self.globe().distance(at, self.farmer.pos) < 46.0)
    }

    /// The farmer joins in, once an evening.
    pub(crate) fn join_in(&mut self, events: &mut Vec<Event>) {
        let day = self.weekday();
        self.town.life.joined = self.town.life.day + 1;
        self.town.life.evenings += 1;
        self.farmer.facing = Facing::Down;
        let stands = day == Weekday::Weldsday || self.dances();
        if let (false, Some(at)) = (stands, self.kept_seat()) {
            // a cushion among everybody
            self.farmer.begin(crate::farmer_art::Act::Sit);
            self.rest = Some(Rest {
                at,
                facing: Facing::Down,
                high: CUSHION,
                held: true,
                down: 0.0,
            });
        } else {
            self.farmer.wave = 1.5;
        }
        let there: Vec<Who> = self
            .about()
            .filter(|v| v.is_at(Spot::Evening))
            .map(|v| v.who)
            .collect();
        for &who in &there {
            self.warm_to(who, EVENING);
        }
        for v in &mut self.town.folk {
            if there.contains(&v.who) {
                v.feel(Mood::Glad);
            }
        }
        let k = &self.tuning;
        match day {
            Weekday::Bunday => self.town.warm = self.town.warm.max(k.pie_lasts * 0.5),
            Weekday::Fryday => self.town.warm = self.town.warm.max(k.pie_lasts),
            Weekday::Thirstday => self.farmer.can = self.can_room(),
            Weekday::Snoozeday => {
                let (piece, n) = self.guests_leave();
                self.give_pieces(piece, n, events);
            }
            _ => {}
        }
        self.stars(self.farmer.pos + vec2(0.0, -70.0), 7, 0.0);
        self.remember(match self.birthday() {
            Some(who) => Deed::Party(who),
            None => Deed::Joined(day),
        });
        events.push(Event::Joined { day });
    }

    /// What an evening brings of itself: the tune, the hammer, the stars that come down.
    pub(crate) fn step_evening(&mut self, events: &mut Vec<Event>) {
        let Some(day) = self.gathering() else { return };
        let beat = self.steps / HALF_BEAT;
        let on_beat = self.steps.is_multiple_of(HALF_BEAT);
        let plays = |w: &World, act: Act| {
            w.about()
                .find(|v| v.is_at(Spot::Evening) && v.act == act)
                .map(|v| v.pos)
        };
        match day {
            _ if on_beat && (day == Weekday::Tunesday || self.birthday().is_some()) => {
                let Some(at) = plays(self, Act::Play) else {
                    return;
                };
                let note = TUNE[beat as usize % TUNE.len()];
                if note > 0 {
                    events.push(Event::Note {
                        note,
                        x: at.x,
                        y: at.y,
                    });
                }
                if beat.is_multiple_of(2) {
                    events.push(Event::Drum {
                        high: beat % 4 == 2,
                        x: at.x,
                        y: at.y,
                    });
                }
            }
            Weekday::Weldsday if on_beat && beat % 4 == 1 && beat % 24 < 14 => {
                if let Some(at) = plays(self, Act::Work) {
                    self.stars(at + vec2(20.0, -34.0), 3, 0.0);
                    events.push(Event::Hammer { x: at.x, y: at.y });
                }
            }
            Weekday::Starday if self.part() == Part::Night => self.star_falls(events),
            Weekday::Snoozeday => self.step_yard(events),
            _ => {}
        }
    }

    /// Three stars a night come down near by, one after another, and lie there.
    fn star_falls(&mut self, events: &mut Vec<Event>) {
        let life = &self.town.life;
        let night = life.time - Part::Night.begins() * self.tuning.day;
        let planet = nth(self.planet);
        for k in 0..3 {
            let at = 6.0 + k as f32 * 11.0;
            if !(at..at + DT).contains(&night) {
                continue;
            }
            let day = self.town.life.day;
            let nooks = super::bonds::nooks(self.planet);
            let mut near: Vec<Vec2> = nooks
                .iter()
                .copied()
                .filter(|there| self.town.life.lying[planet].iter().all(|l| l.1 != *there))
                .filter(|there| !self.stands_on(*there))
                .collect();
            let middle = self.evening_middle();
            let far = |a: &Vec2| self.globe().distance(*a, middle);
            near.sort_by(|a, b| far(a).total_cmp(&far(b)));
            // never twice in one place
            let i = (hash(day, 60) * 3.0) as usize + k as usize * 2;
            if self.town.life.lying[planet].len() >= 7 {
                continue;
            }
            let Some(&place) = near.get(i).or(near.first()) else {
                continue;
            };
            self.town.life.lying[planet].push((Find::Crumb, place));
            self.town.fell = Some((place, 0.0));
            events.push(Event::StarFell {
                x: place.x,
                y: place.y,
            });
        }
    }

    /// Whether Burr's secret is a secret no more.
    pub fn is_unveiled(&self) -> bool {
        self.town.life.secret >= UNVEILED
    }

    /// What the morning says of a day.
    pub fn plan_of(&self, day: Weekday) -> &'static str {
        if day == Weekday::Thirstday
            && let Some(who) = self.birthday_this_week()
        {
            return match who {
                Who::Crumb => "It's Auntie Crumb's birthday! Cake and a party this evening.",
                Who::Burr => "It's Burr's birthday! Cake and a party this evening.",
                Who::Dash => "It's Dash's birthday! Cake and a party this evening.",
                Who::Gasket => "It's Gasket's birthday! Cake and a party this evening.",
                Who::Blip => "It's Blip's birthday! Cake and a party this evening.",
            };
        }
        if day == Weekday::Snoozeday && self.town.yard.is_some() {
            "No work today. Everybody comes over to yours this evening."
        } else if day == Weekday::Weldsday && self.is_unveiled() {
            "Burr polishes his statue this evening."
        } else if day == Weekday::Thirstday && self.planet == DRY {
            if self.lake() < 1.0 {
                "A picnic at the dry lake this evening."
            } else {
                "A picnic at the lake this evening."
            }
        } else {
            day.plan()
        }
    }

    /// Burr adds to his secret once the town knows the farmer a little better: a piece a day
    /// at most. It is a statue, and it is of you.
    pub(crate) fn work_on_secret(&mut self, events: &mut Vec<Event>) {
        let known: u32 = self.town.life.bonds.iter().map(|b| b.level).sum();
        let stage = [1, 3, 5, 8, 11, 14]
            .iter()
            .filter(|&&at| known >= at)
            .count() as u32;
        let life = &mut self.town.life;
        if life.secret < stage {
            life.secret += 1;
            if life.secret == UNVEILED {
                events.push(Event::Unveiled);
            }
        }
    }

    /// What they say to each other goes on, or somebody begins.
    pub(crate) fn step_hearing(&mut self, _events: &mut Vec<Event>) {
        self.town.hush = (self.town.hush - DT).max(0.0);
        if let Some(mut now) = self.town.hearing {
            let who: Vec<Who> = now.script().who();
            let wrap = self.globe();
            let there = |w: Who| self.about().any(|v| v.who == w && v.is_still());
            let near = who.iter().any(|&w| {
                self.town
                    .find(w)
                    .is_some_and(|v| wrap.distance(v.pos, self.farmer.pos) < EARSHOT * 1.6)
            });
            now.age += DT;
            if now.age > now.lasts() {
                now.age = 0.0;
                now.line += 1;
            }
            let over = now.line as usize >= now.script().lines.len();
            if over || !near || !who.iter().all(|&w| there(w)) {
                self.hush_up(9.0);
            } else {
                self.town.hearing = Some(now);
            }
            return;
        }
        if self.town.hush > 0.0 || self.inside.is_some() || self.steps % 20 != 7 {
            return;
        }
        let Some(script) = self.pick_script() else {
            return;
        };
        let who = SCRIPTS[script].who();
        let wrap = self.globe();
        let first = self.town.find(who[0]).map(|v| v.pos);
        let second = who.get(1).and_then(|&w| self.town.find(w)).map(|v| v.pos);
        for v in &mut self.town.folk {
            if !who.contains(&v.who) {
                continue;
            }
            v.busy_talking = true;
            let other = if v.who == who[0] { second } else { first };
            if let Some(at) = other {
                let x = wrap.delta(v.pos, at).x;
                v.face = if x < 0.0 { -1.0 } else { 1.0 };
            }
        }
        self.town.life.hear(mark(SCRIPTS[script].lines[0].1));
        self.town.hearing = Some(Hearing {
            script: script as u32,
            line: 0,
            age: 0.0,
        });
    }

    /// Whatever they were saying to each other is over.
    pub(crate) fn hush_up(&mut self, quiet: f32) {
        self.town.hearing = None;
        self.town.hush = quiet;
        for v in &mut self.town.folk {
            v.busy_talking = false;
        }
    }

    /// Something for those who stand together near the farmer, what was never said first.
    fn pick_script(&self) -> Option<usize> {
        let wrap = self.globe();
        let near: Vec<&Villager> = self
            .about()
            .filter(|v| v.is_still() && v.act != Act::Nap)
            .filter(|v| wrap.distance(v.pos, self.farmer.pos) < EARSHOT)
            .collect();
        let life: &Life = &self.town.life;
        let fits = |script: &Script| {
            let who = script.who();
            let of: Vec<&&Villager> = near.iter().filter(|v| who.contains(&v.who)).collect();
            // to themselves, or to whatever they stand by
            match script.when {
                When::At(spot) => {
                    return of.first().is_some_and(|v| {
                        std::mem::discriminant(&v.spot) == std::mem::discriminant(&spot)
                    });
                }
                When::Beside(piece) => {
                    return of
                        .first()
                        .is_some_and(|v| self.piece_by(v.who) == Some(piece));
                }
                _ => {}
            }
            of.len() == who.len()
                && of
                    .iter()
                    .all(|v| wrap.distance(v.pos, of[0].pos) < TOGETHER)
                && self.is_time_for(script.when)
        };
        (0..SCRIPTS.len())
            .filter(|&i| {
                // the same again not before a good many others
                let alone = matches!(SCRIPTS[i].when, When::At(_) | When::Beside(_));
                life.since(mark(SCRIPTS[i].lines[0].1))
                    .is_none_or(|n| n > if alone { 60 } else { 24 })
            })
            .filter(|&i| fits(&SCRIPTS[i]))
            .max_by_key(|&i| {
                let script = &SCRIPTS[i];
                let since = life.since(mark(script.lines[0].1)).unwrap_or(9_999) as u32;
                // what belongs to the moment goes before what could be said any day
                let apt = match script.when {
                    When::Any => 0,
                    // a story is told from its beginning
                    When::StoryOfYou => 900 - i as u32,
                    _ => 400,
                };
                (
                    since + apt,
                    (hash(life.day + since, i as u32) * 1000.0) as u32,
                )
            })
    }

    fn is_time_for(&self, when: When) -> bool {
        match when {
            When::Any => self.gathering().is_none(),
            When::At(_) | When::Beside(_) => true,
            When::Birthday(who) => self.gathering().is_some() && self.birthday() == Some(who),
            When::Evening(day) => {
                self.birthday().is_none()
                    && self.gathering() == Some(day)
                    && !self.is_dry_picnic()
                    && !(self.is_unveiled() && day == Weekday::Weldsday)
            }
            When::StoryOfYou => {
                self.gathering() == Some(Weekday::Bunday) && self.town.life.day >= 7
            }
            When::After => self.is_unveiled() && self.gathering() == Some(Weekday::Weldsday),
            When::In(part) => self.part() == part && self.gathering().is_none() && !self.is_dark(),
            When::On(day) => {
                self.weekday() == day
                    && self.gathering().is_none()
                    && !(self.is_unveiled() && day == Weekday::Weldsday)
            }
            When::Moss => self.planet == 1 && self.gathering().is_none(),
            When::Dry => self.planet == DRY && self.gathering().is_none(),
            When::DryPicnic => self.is_dry_picnic(),
            When::Dark => self.is_dark() && self.gathering().is_none(),
            When::Secret(from, to) => (from..=to).contains(&self.town.life.secret),
            When::Did(deed) => {
                let day = self.town.life.day;
                self.town
                    .life
                    .memos
                    .iter()
                    .any(|m| m.deed == deed && m.day + 1 >= day && m.is_over(day))
            }
        }
    }
}

impl Villager {
    /// Come to a stand where they meant to be, or somewhere on the way.
    pub fn is_still(&self) -> bool {
        self.place == Where::Out && self.path.is_empty()
    }

    pub fn is_going(&self) -> bool {
        !self.path.is_empty()
    }

    pub fn is_at(&self, spot: Spot) -> bool {
        self.is_still() && self.spot == spot
    }
}
