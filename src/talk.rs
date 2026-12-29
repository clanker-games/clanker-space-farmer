//! What stops the farm for a moment in town: a talk, a present, a letter, the shop's shelf and
//! the notebook.

use crate::asks::{self, Ask, Need};
use crate::folk_art::{self, Folk, Mood, Who, folk};
use crate::letters::{self, Face};
use crate::life::post::{self, From, With};
use crate::life::words::{Quiz, voice};
use crate::life::{Find, LEVELS, Spot, Taste, Thing, Weekday, Where};
use crate::pen::{pal::*, *};
use crate::town::{Good, Stage, tally};
use crate::{Event, Scene, World, life_art, town_art};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// A bit of a talk. Its words are looked up when they are shown, so a talk is only names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Beat {
    Hello,
    Letter,
    Offer(Ask),
    Remind(Ask),
    /// Part of the load came.
    Partly,
    Thanks(Ask),
    /// The other way through an ask, and thanks to whoever took it.
    Instead(Ask),
    ThanksInstead(Ask),
    /// The farmer said no.
    Declined,
    /// One of their own lines, by its place.
    Say(u32),
    /// You are closer than before: this close, from 1.
    Closer(u32),
    Quiz(Quiz),
    Answer(Quiz, bool),
    /// How a present went down, and which of the thanks for it.
    Present(Taste, u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Talk {
    pub who: Who,
    /// What is still to be said, the first of it now.
    pub beats: Vec<Beat>,
    /// The line of the first beat, and the steps since it began.
    pub line: u32,
    pub age: u32,
    /// The last thing you gave them, as they call it.
    pub gift: Option<Thing>,
    /// Which present is looked at, while they wait for one.
    pub giving: Option<u32>,
}

/// Letters that appear in a second.
const PACE: u32 = 52;
const SIZE: f32 = 29.0;
const BOX: Rect = Rect::new(40.0, 496.0, 1200.0, 200.0);
const WORDS_X: f32 = 372.0;
const WORDS_W: f32 = 830.0;

impl Beat {
    fn lines(self, who: Who, planet: u32) -> Vec<&'static str> {
        match self {
            Beat::Hello => asks::hello(who, planet).to_vec(),
            Beat::Letter => asks::letter(who).to_vec(),
            Beat::Offer(ask) => ask.card().offer.to_vec(),
            Beat::Remind(ask) => vec![ask.card().remind],
            Beat::Partly => vec![asks::partly(who)],
            Beat::Thanks(ask) => ask.card().thanks.to_vec(),
            Beat::Instead(ask) => ask.instead().map(|i| i.hint).into_iter().collect(),
            Beat::ThanksInstead(ask) => ask.instead().map_or(Vec::new(), |i| i.thanks.to_vec()),
            Beat::Declined => vec![asks::declined(who)],
            Beat::Say(i) => {
                let says = voice(who).says;
                says[i as usize % says.len()].2.to_vec()
            }
            Beat::Closer(level) => voice(who).closer[(level.clamp(1, 4) - 1) as usize].to_vec(),
            Beat::Quiz(quiz) => vec![quiz.asked().words],
            Beat::Answer(quiz, first) => vec![quiz.asked().replies[usize::from(!first)]],
            Beat::Present(taste, n) => vec![voice(who).thanks(taste, n)],
        }
    }
}

impl Talk {
    pub fn new(who: Who, beats: Vec<Beat>, gift: Option<Thing>) -> Talk {
        Talk {
            who,
            beats,
            line: 0,
            age: 0,
            gift,
            giving: None,
        }
    }

    /// The words on the screen now.
    pub fn words(&self, planet: u32) -> String {
        let words = self
            .beats
            .first()
            .and_then(|b| b.lines(self.who, planet).get(self.line as usize).copied())
            .unwrap_or("");
        if !words.contains("<gift>") {
            return words.to_string();
        }
        let gift = self.gift.map_or("your present".to_string(), |gift| {
            let told = gift.told();
            let name = told.split_once(' ').map_or(told.as_str(), |(_, name)| name);
            format!("the {name}")
        });
        words.replace("<gift>", &gift)
    }

    fn shown(&self) -> usize {
        (self.age * PACE / 60) as usize
    }

    fn told(&self, planet: u32) -> bool {
        self.shown() >= self.words(planet).len()
    }

    /// The last line of an ask waits for a yes or a no.
    pub fn asks(&self, planet: u32) -> Option<Ask> {
        match self.beats.first() {
            Some(&Beat::Offer(ask))
                if self.line as usize + 1 == ask.card().offer.len() && self.told(planet) =>
            {
                Some(ask)
            }
            _ => None,
        }
    }

    /// A question of theirs waits for one of two answers.
    pub fn quiz(&self, planet: u32) -> Option<Quiz> {
        match self.beats.first() {
            Some(&Beat::Quiz(quiz)) if self.told(planet) => Some(quiz),
            _ => None,
        }
    }

    /// The very last thing they have to say is said.
    fn is_last(&self, planet: u32) -> bool {
        let Some(&beat) = self.beats.first() else {
            return true;
        };
        let last = self.line as usize + 1 >= beat.lines(self.who, planet).len();
        let waits = matches!(beat, Beat::Offer(_) | Beat::Quiz(_));
        self.beats.len() == 1 && last && !waits && self.told(planet)
    }
}

/// The pills of a yes and a no.
fn pills() -> [Rect; 2] {
    wide_pills(196.0)
}

fn wide_pills(wide: f32) -> [Rect; 2] {
    let y = BOX.bottom() - 62.0;
    [
        Rect::new(BOX.right() - wide * 2.0 - 40.0, y, wide, 46.0),
        Rect::new(BOX.right() - wide - 26.0, y, wide, 46.0),
    ]
}

/// The pill that gives a present at the end of a talk.
fn gift_pill() -> Rect {
    Rect::new(BOX.right() - 390.0, BOX.bottom() - 62.0, 282.0, 46.0)
}

/// The place of the `i`th present on the tray.
fn tray(i: u32) -> Rect {
    Rect::new(WORDS_X - 6.0 + i as f32 * 82.0, BOX.y + 26.0, 76.0, 72.0)
}

/// What a friend gives you, the day you become one.
fn keepsake(who: Who) -> Find {
    match who {
        Who::Crumb => Find::Button,
        Who::Burr => Find::Spring,
        Who::Dash => Find::Ticket,
        Who::Gasket => Find::Sock,
        Who::Blip => Find::Feather,
    }
}

impl World {
    /// Speaks to somebody: what they say comes from how things stand between you.
    pub(crate) fn begin_talk(&mut self, who: Who, events: &mut Vec<Event>) {
        let planet = crate::nth(self.planet);
        let mut beats = Vec::new();
        self.hush_up(8.0);
        self.has_talked(who);
        let today = self.town.life.day + 1;
        let (chats, declined) = {
            let bond = self.town.life.bond(who);
            (bond.chats, bond.declined == today)
        };
        let new = self.town.met[planet] & (1 << who as u32) == 0;
        if new {
            self.town.met[planet] |= 1 << who as u32;
            beats.push(Beat::Hello);
        }
        if self.letter_for(who) {
            self.town.told[Ask::MailRound as usize].got |= 1 << who as u32;
            events.push(Event::LetterGiven { who });
            beats.push(Beat::Letter);
        }
        if !new && self.town.life.bond(who).is_closer() {
            beats.push(Beat::Closer(self.town.life.bond(who).level + 1));
        }
        if let Some(ask) = self.open_ask(who) {
            let instead = self.hand_instead(ask);
            let gave = if instead { 0 } else { self.hand_over(ask) };
            if instead {
                self.finish_ask(ask, events);
                beats.push(Beat::ThanksInstead(ask));
            } else if self.ready(ask) {
                self.finish_ask(ask, events);
                beats.push(Beat::Thanks(ask));
            } else if gave > 0 {
                beats.push(Beat::Partly);
            } else if beats.is_empty() && chats == 2 {
                // once a day, after the time of day; there are other things to talk about
                beats.push(Beat::Remind(ask));
                if self.lab.open && ask.instead().is_some() {
                    beats.push(Beat::Instead(ask));
                }
            }
        } else if let Some(ask) = self.next_ask(who)
            && !(declined && chats.is_multiple_of(2))
        {
            beats.push(Beat::Offer(ask));
        }
        if beats.is_empty() {
            if let Some(quiz) = self.quiz_for(who) {
                beats.push(Beat::Quiz(quiz));
            } else {
                let line = self.line_for(who);
                self.has_said(who, line);
                beats.push(Beat::Say(line as u32));
            }
        }
        let farmer = self.farmer.pos;
        let wrap = self.globe();
        if let Some(v) = self.town.find_mut(who) {
            let x = wrap.delta(v.pos, farmer).x;
            v.face = if x < 0.0 { -1.0 } else { 1.0 };
            v.moving = 0.0;
        }
        self.farmer.moving = 0.0;
        let gift = self.town.life.bond(who).last;
        self.talk = Some(Talk::new(who, beats, gift));
        self.go(Scene::Talk);
        events.push(Event::Talked { who });
        self.enter_beat(events);
    }

    /// Whether somebody has more for the farmer than a chat they had already today.
    pub(crate) fn has_news(&self, who: Who) -> bool {
        let bond = self.town.life.bond(who);
        crate::view::calls(self, who).is_some()
            || bond.talked != self.town.life.day + 1
            || bond.is_closer()
    }

    /// What happens as a beat begins: you are closer from the first word of it.
    fn enter_beat(&mut self, events: &mut Vec<Event>) {
        let Some(talk) = &self.talk else { return };
        let who = talk.who;
        let Some(&Beat::Closer(level)) = talk.beats.first() else {
            return;
        };
        let bond = &mut self.town.life.bonds[who as usize];
        if bond.level >= level || level as usize > LEVELS.len() {
            return;
        }
        bond.level = level;
        if let Some(v) = self.town.find_mut(who) {
            v.feel(Mood::Glad);
        }
        if level == 2 {
            self.pocket(keepsake(who), events);
        }
        events.push(Event::Closer { who, level });
    }

    fn end_talk(&mut self) {
        let who = self.talk.take().map(|t| t.who);
        // whoever was on their way goes on
        if let Some(v) = who.and_then(|who| self.town.find_mut(who)) {
            v.patience = 0.0;
        }
        self.back();
        // the press that ended it does no chore
        self.farmer.busy = self.farmer.busy.max(0.3);
    }

    pub(crate) fn step_talk(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let pressed = input.newly_pressed(&self.prev);
        let planet = self.planet;
        let Some(talk) = &mut self.talk else {
            self.back();
            return;
        };
        talk.age += 1;
        let told = talk.told(planet);
        if !told && talk.age.is_multiple_of(5) {
            events.push(Event::Said { who: talk.who });
        }
        if self.scene_age < 8 {
            return;
        }
        if talk.giving.is_some() {
            self.step_giving(input, events);
            return;
        }
        let mut yes = pressed.a || pressed.start;
        let mut no = pressed.b;
        let asked = talk.asks(planet);
        let quiz = talk.quiz(planet);
        let who = talk.who;
        let gives = self.could_give();
        if pressed.mouse_left {
            let at = input.pointer.map(|(x, y)| vec2(x as f32, y as f32));
            let [go, stop] = wide_pills(if quiz.is_some() { QUIZ_W } else { 196.0 });
            match at {
                Some(at) if asked.is_some() || quiz.is_some() => {
                    yes |= go.contains(at);
                    no |= stop.contains(at);
                }
                Some(at) if gives && gift_pill().contains(at) => no = true,
                _ => yes = true,
            }
        }
        let Some(talk) = &mut self.talk else { return };
        if !yes && !no {
            return;
        }
        if !told {
            // a press while it speaks shows the whole line
            talk.age = 10_000;
            return;
        }
        if gives && no {
            talk.giving = Some(0);
            self.scene_age = 0;
            events.push(Event::Chose);
            return;
        }
        if let Some(quiz) = quiz {
            talk.line = 0;
            talk.age = 0;
            talk.beats[0] = Beat::Answer(quiz, yes);
            self.town.life.answers.push((quiz, yes));
            self.warm_to(who, 1);
            events.push(Event::Chose);
            return;
        }
        if let Some(ask) = asked {
            talk.line = 0;
            talk.age = 0;
            talk.beats.remove(0);
            if yes {
                let left = !talk.beats.is_empty();
                self.take_on(ask, events);
                if let Some(v) = self.town.find_mut(who) {
                    v.feel(Mood::Glad);
                }
                // what is already so is thanked for at once
                if self.ready(ask) && !matches!(ask.card().need, Need::Crops(_) | Need::Quirky(_)) {
                    self.finish_ask(ask, events);
                    if let Some(talk) = &mut self.talk {
                        talk.beats.push(Beat::Thanks(ask));
                    }
                    return;
                }
                if !left {
                    self.end_talk();
                }
            } else {
                talk.beats.insert(0, Beat::Declined);
                let today = self.town.life.day + 1;
                self.town.life.bonds[who as usize].declined = today;
            }
            return;
        }
        let lines = talk
            .beats
            .first()
            .map_or(0, |b| b.lines(talk.who, planet).len());
        talk.age = 0;
        talk.line += 1;
        if talk.line as usize >= lines {
            talk.line = 0;
            talk.beats.remove(0);
            if talk.beats.is_empty() {
                self.end_talk();
            } else {
                self.enter_beat(events);
            }
        }
    }

    /// Whether the farmer could hand something over at this point of the talk.
    pub fn could_give(&self) -> bool {
        self.talk
            .as_ref()
            .is_some_and(|t| t.giving.is_none() && t.is_last(self.planet) && self.may_give(t.who))
    }

    /// The tray of what could be a present.
    fn step_giving(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let things = self.presents();
        let Some(talk) = &mut self.talk else { return };
        let n = things.len() as u32;
        let who = talk.who;
        let was = talk.giving.unwrap_or(0).min(n.saturating_sub(1));
        let mut now = was;
        let mut gives = pressed.a || pressed.start;
        let mut keeps = pressed.b || n == 0;
        if pressed.right {
            now = (now + 1) % n.max(1);
        } else if pressed.left {
            now = (now + n.max(1) - 1) % n.max(1);
        }
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let at = vec2(x as f32, y as f32);
            let [go, stop] = pills();
            if let Some(i) = (0..n).find(|&i| tray(i).contains(at)) {
                gives |= pressed.mouse_left && now == i;
                now = i;
            } else if pressed.mouse_left {
                gives |= go.contains(at);
                keeps |= stop.contains(at);
            }
        }
        talk.giving = Some(now);
        if now != was {
            events.push(Event::Chose);
        }
        if keeps {
            self.end_talk();
        } else if gives {
            let thing = things[now as usize];
            let n = self.town.life.bond(who).gifts;
            let taste = self.give(who, thing, events);
            let mut beats = vec![Beat::Present(taste, n)];
            if self.town.life.bond(who).is_closer() {
                beats.push(Beat::Closer(self.town.life.bond(who).level + 1));
            }
            self.talk = Some(Talk::new(who, beats, Some(thing)));
        }
    }

    pub(crate) fn open_shop(&mut self, events: &mut Vec<Event>) {
        self.pick = 0;
        self.farmer.moving = 0.0;
        self.go(Scene::Shop);
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_shop(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let pressed = input.newly_pressed(&self.prev);
        let n = Good::ALL.len() as u32;
        let was = self.pick;
        if pressed.down {
            self.pick = (self.pick + 1) % n;
        } else if pressed.up {
            self.pick = (self.pick + n - 1) % n;
        }
        let mut buys = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let at = vec2(x as f32, y as f32);
            if let Some(i) = (0..n).find(|&i| shelf(i).contains(at)) {
                self.pick = i;
                buys |= pressed.mouse_left;
            } else if pressed.mouse_left && (!SHOP.contains(at) || done(SHOP).contains(at)) {
                leaves = true;
            }
        }
        if self.pick != was {
            events.push(Event::Chose);
        }
        if self.scene_age < 8 {
            return;
        }
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if buys {
            let good = Good::ALL[self.pick as usize];
            if self.buy(good, events)
                && let Some(v) = self.town.find_mut(Who::Burr)
            {
                v.feel(Mood::Glad);
            }
        }
    }

    pub(crate) fn step_notes(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        if pressed.left || pressed.right {
            self.pick = 1 - self.pick.min(1);
            events.push(Event::Chose);
            return;
        }
        let shut = pressed.a
            || pressed.b
            || pressed.start
            || pressed.mouse_left
            || pressed.held(crate::NOTES);
        if shut && self.scene_age > 8 {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.2);
        }
    }
}

/// Words in lines no wider than `wide`.
pub(crate) fn wrapped(words: &str, size: f32, wide: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in words.split(' ') {
        match out.last_mut() {
            Some(line) if letters::width(Face::Plain, &format!("{line} {word}"), size) <= wide => {
                line.push(' ');
                line.push_str(word);
            }
            _ => out.push(word.to_string()),
        }
    }
    out
}

/// A pill to press.
pub(crate) fn pill(p: &mut Pen, at: Rect, color: Color, words: &str) {
    p.sh1(color, 3.0, rr(at.x, at.y, at.w, at.h, 16.0));
    let ink = if color == LEAF { GLOVE } else { INK };
    letters::centered(
        p.d,
        Face::Plain,
        at.center().x,
        at.y + 31.0,
        25.0,
        ink,
        words,
    );
}

/// Cogs, and how many.
pub fn purse(p: &mut Pen, x: f32, y: f32, size: f32, color: Color, words: &str) {
    folk_art::cog(p, x, y - size * 0.34, 0.2, size / 24.0);
    letters::text(p.d, Face::Loud, x + size * 0.62, y, size, color, words);
}

pub fn draw_talk(w: &World, d: &mut DrawList) {
    let Some(talk) = &w.talk else { return };
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let words = talk.words(w.planet);
    let told = talk.told(w.planet);
    // it comes up from below
    let late = 1.0 - ease(w.scene_age as f32 / 12.0);
    let down = late * 260.0;
    p.tag("talk", 0)
        .sh1(CREAM, 4.0, rr(BOX.x, BOX.y + down, BOX.w, BOX.h, 28.0));
    p.fill(
        GROUND_3,
        &rr(BOX.x + 10.0, BOX.y + 10.0 + down, 296.0, BOX.h - 20.0, 20.0),
    );
    // who speaks stands in front of the box, large
    let (x, k) = match talk.who {
        Who::Dash => (186.0, 2.35),
        Who::Blip => (198.0, 3.3),
        Who::Gasket => (192.0, 2.6),
        _ => (198.0, 2.6),
    };
    let mood = w.town.find(talk.who).map_or(Mood::Own, |v| v.mood);
    let spent = w.town.find(talk.who).map_or(9.0, |v| v.spent);
    p.tag("speaker", talk.who as u32)
        .at(x, 716.0 + down, 0.0, k, k, |p| {
            folk(
                p,
                &Folk {
                    talks: !told,
                    mood,
                    spent,
                    look: (0.45, 0.1),
                    ..Folk::still(talk.who)
                },
            )
        });
    if late > 0.02 {
        return;
    }
    // the name on the box's edge, and how close you are
    let name = talk.who.name();
    let bond = w.town.life.bond(talk.who);
    let named = letters::width(Face::Loud, name, 24.0);
    let wide = named + 40.0 + if bond.level > 0 { 100.0 } else { 0.0 };
    p.tag("talk", 1).sh1(
        talk.who.color(),
        3.4,
        rr(WORDS_X - 14.0, BOX.y - 24.0, wide, 44.0, 16.0),
    );
    letters::text(p.d, Face::Loud, WORDS_X + 6.0, BOX.y + 7.0, 24.0, INK, name);
    if bond.level > 0 {
        let x = WORDS_X + named + 32.0;
        life_art::hearts(&mut p, x, BOX.y - 1.0, 9.0, bond.level, 4);
    }
    if let Some(now) = talk.giving {
        draw_tray(w, &mut p, talk.who, now);
        return;
    }
    let mut left = talk.shown();
    for (i, line) in wrapped(&words, SIZE, WORDS_W).iter().enumerate() {
        let n = left.min(line.len());
        left -= n;
        letters::text(
            p.d,
            Face::Plain,
            WORDS_X,
            BOX.y + 66.0 + i as f32 * 38.0,
            SIZE,
            INK,
            &line[..n],
        );
        // the space the line was broken at
        left = left.saturating_sub(1);
    }
    if !told {
        return;
    }
    p.tag("talk", 2);
    if let Some(ask) = talk.asks(w.planet) {
        let [go, stop] = pills();
        purse(
            &mut p,
            WORDS_X + 14.0,
            BOX.bottom() - 28.0,
            24.0,
            BROWN_S,
            &format!("{}", ask.card().pay),
        );
        pill(&mut p, go, LEAF, "{a} Sure!");
        pill(&mut p, stop, GLOVE_S, "{b} Not now");
        return;
    }
    if let Some(quiz) = talk.quiz(w.planet) {
        let [one, two] = wide_pills(QUIZ_W);
        let answers = quiz.asked().answers;
        pill(&mut p, one, GOLD_L, &format!("{{a}} {}", answers[0]));
        pill(&mut p, two, GLOVE_S, &format!("{{b}} {}", answers[1]));
        return;
    }
    if w.could_give() {
        pill(&mut p, gift_pill(), GOLD_L, "{b} Give a present");
    }
    if let Some(Beat::Thanks(ask)) = talk.beats.first() {
        purse(
            &mut p,
            WORDS_X + 14.0,
            BOX.bottom() - 28.0,
            24.0,
            BROWN_S,
            &format!("+{}", ask.card().pay),
        );
    }
    let bob = trig::sin(w.clock as f32 * 0.14) * 2.5;
    letters::text(
        p.d,
        Face::Plain,
        BOX.right() - 74.0,
        BOX.bottom() - 26.0 + bob,
        25.0,
        INK,
        "{a}",
    );
}

/// How wide an answer's pill is.
const QUIZ_W: f32 = 262.0;

/// What is in the pocket and the basket, to give one of.
fn draw_tray(w: &World, p: &mut Pen, who: Who, now: u32) {
    let things = w.presents();
    let bond = w.town.life.bond(who);
    for (i, &thing) in things.iter().enumerate() {
        let at = tray(i as u32);
        let here = now == i as u32;
        p.tag("present", i as u32).sh1(
            if here { GOLD_L } else { GLOVE },
            if here { 3.4 } else { 2.0 },
            rr(at.x, at.y, at.w, at.h, 14.0),
        );
        let lift = if here { bounce(p.t) * 1.6 } else { 0.0 };
        p.at(
            at.center().x,
            at.bottom() - 16.0 + lift,
            0.0,
            1.35,
            1.35,
            |p| life_art::thing(p, thing),
        );
        let n = match thing {
            Thing::Find(find) => w.town.life.pocket[find as usize],
            Thing::Crop(crop) => w.farmer.basket[crop.index()],
        };
        if n > 1 {
            let words = n.to_string();
            letters::inked(
                p.d,
                Face::Loud,
                at.right() - 14.0,
                at.bottom() - 6.0,
                18.0,
                CREAM,
                4.0,
                &words,
            );
        }
        if let Some(taste) = bond.knows(who, thing) {
            let n = match taste {
                Taste::Fine => 0,
                Taste::Likes => 1,
                Taste::Loves => 2,
            };
            for k in 0..n {
                life_art::hearts(p, at.x + 13.0 + k as f32 * 17.0, at.y + 12.0, 7.0, 1, 1);
            }
        }
    }
    let Some(&thing) = things.get(now as usize) else {
        return;
    };
    let says = match thing {
        Thing::Find(find) => find.says(),
        Thing::Crop(_) => "Fresh from your own field.",
    };
    p.tag("talk", 3);
    let x = letters::text(
        p.d,
        Face::Loud,
        WORDS_X,
        BOX.bottom() - 74.0,
        21.0,
        INK,
        &thing.name(),
    );
    letters::text(
        p.d,
        Face::Plain,
        x + 14.0,
        BOX.bottom() - 74.0,
        22.0,
        BROWN_S,
        says,
    );
    let [go, stop] = pills();
    pill(p, go, LEAF, "{a} Give it");
    pill(p, stop, GLOVE_S, "{b} Keep it");
}

const PAGE: Rect = Rect::new(272.0, 26.0, 736.0, 660.0);
const PAGE_SIZE: f32 = 27.0;
const PAGE_LINE: f32 = 38.0;

/// The lines of a letter as they lie on its page: an empty one between paragraphs.
fn page_lines(words: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for (i, part) in words.iter().enumerate() {
        if i > 0 {
            out.push(String::new());
        }
        out.extend(wrapped(part, PAGE_SIZE, PAGE.w - 116.0));
    }
    out
}

#[cfg(test)]
/// How high the lines of a page stand: the empty ones are half as high.
fn page_high(lines: &[String]) -> f32 {
    lines
        .iter()
        .map(|l| if l.is_empty() { 16.0 } else { PAGE_LINE })
        .sum()
}

/// A letter, open.
pub fn draw_letter(w: &World, d: &mut DrawList) {
    let Some(letter) = &w.letter else { return };
    let Some(note) = post::note(&letter.name) else {
        return;
    };
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("letter", 0);
    p.fill_a(INK, 0.45, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
    let late = 1.0 - ease(w.scene_age as f32 / 14.0);
    let down = late * 700.0;
    p.at(
        PAGE.center().x,
        PAGE.center().y + down,
        -0.02 - late * 0.3,
        1.0,
        1.0,
        |p| {
            let (hw, hh) = (PAGE.w / 2.0, PAGE.h / 2.0);
            let sheet = p.sh1(CREAM, 4.0, rr(-hw, -hh, PAGE.w, PAGE.h, 10.0));
            // a corner folded over
            p.shade(
                GLOVE_S,
                &sheet,
                &poly(&[(hw - 54.0, -hh), (hw, -hh), (hw, -hh + 54.0)]),
            );
            p.sh1(
                GLOVE,
                2.6,
                poly(&[(hw - 54.0, -hh), (hw, -hh + 54.0), (hw - 50.0, -hh + 50.0)]),
            );
            // the stamp's edge, red and blue by turns
            for i in 0..12 {
                let x = -hw + 14.0 + i as f32 * 60.0;
                let color = if i % 2 == 0 { RED_L } else { BLUE };
                p.shade(
                    color,
                    &sheet,
                    &poly(&[
                        (x, hh - 13.0),
                        (x + 34.0, hh - 13.0),
                        (x + 26.0, hh),
                        (x - 8.0, hh),
                    ]),
                );
            }
        },
    );
    if late > 0.02 {
        return;
    }
    let lines = page_lines(note.words);
    let mut y = PAGE.y + 78.0;
    for line in &lines {
        if line.is_empty() {
            y += 16.0;
            continue;
        }
        letters::text(p.d, Face::Plain, PAGE.x + 58.0, y, PAGE_SIZE, INK, line);
        y += PAGE_LINE;
    }
    // who wrote it, and their face
    let foot = PAGE.bottom() - 60.0;
    let name = match note.from {
        From::Folk(who) => {
            p.tag("sender", who as u32);
            p.sh1(
                who.color(),
                3.0,
                ell(PAGE.right() - 92.0, foot - 32.0, 52.0, 52.0),
            );
            let k = if who == Who::Blip { 1.0 } else { 0.72 };
            p.at(PAGE.right() - 92.0, foot + 8.0, 0.0, k, k, |p| {
                folk(p, &Folk::still(who))
            });
            who.name()
        }
        From::Far(name) => name,
    };
    let wide = letters::width(Face::Loud, name, 25.0);
    let right = match note.from {
        From::Folk(_) => PAGE.right() - 164.0,
        From::Far(_) => PAGE.right() - 58.0,
    };
    p.tag("letter", 1);
    letters::text(p.d, Face::Loud, right - wide, foot - 4.0, 25.0, INK, name);
    // what was in it
    let x = PAGE.x + 58.0;
    match note.with {
        With::Nothing => {}
        With::Cogs(n) => purse(&mut p, x + 14.0, foot, 27.0, BROWN_S, &format!("+{n}")),
        With::A(find) => {
            p.at(x + 20.0, foot + 6.0, 0.0, 1.4, 1.4, |p| {
                life_art::find(p, find)
            });
            letters::text(
                p.d,
                Face::Plain,
                x + 50.0,
                foot - 2.0,
                23.0,
                BROWN_S,
                find.name(),
            );
        }
        With::Pieces(piece, n) => {
            let name = piece.card().name;
            let words = if n > 1 {
                format!("{name} x{n}, in your box")
            } else {
                format!("{name}, in your box")
            };
            letters::text(p.d, Face::Plain, x, foot - 2.0, 23.0, BROWN_S, &words);
        }
    }
    let more = !w.town.life.post.waiting.is_empty();
    let words = if more {
        "{a} Next letter"
    } else {
        "{a} Fold it up"
    };
    let at = Rect::new(PAGE.right() + 20.0, PAGE.bottom() - 66.0, 220.0, 46.0);
    pill(&mut p, at, if more { GOLD_L } else { GLOVE_S }, words);
    if w.town.life.post.kept.len() > 1 {
        letters::inked(
            p.d,
            Face::Plain,
            136.0,
            PAGE.bottom() - 34.0,
            22.0,
            CREAM,
            4.0,
            "<  > Old letters",
        );
    }
}

const SHOP: Rect = Rect::new(240.0, 44.0, 800.0, 632.0);

fn shelf(i: u32) -> Rect {
    Rect::new(
        SHOP.x + 22.0,
        SHOP.y + 96.0 + i as f32 * 90.0,
        SHOP.w - 44.0,
        82.0,
    )
}

pub(crate) fn done(card: Rect) -> Rect {
    Rect::new(card.right() - 206.0, card.bottom() - 60.0, 180.0, 44.0)
}

pub fn draw_shop(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("shop", 0);
    p.fill_a(INK, 0.45, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
    p.sh1(CREAM, 4.0, rr(SHOP.x, SHOP.y, SHOP.w, SHOP.h, 26.0));
    let title = if w.planet == 0 {
        "Burr's shelf"
    } else {
        "Burr's book"
    };
    letters::text(
        p.d,
        Face::Loud,
        SHOP.x + 34.0,
        SHOP.y + 62.0,
        38.0,
        INK,
        title,
    );
    let mine = w.town.cogs.to_string();
    let wide = letters::width(Face::Loud, &mine, 30.0);
    purse(
        &mut p,
        SHOP.right() - 54.0 - wide,
        SHOP.y + 60.0,
        30.0,
        INK,
        &mine,
    );
    for (i, good) in Good::ALL.into_iter().enumerate() {
        let at = shelf(i as u32);
        let here = w.pick == i as u32;
        let owned = w.town.owns(good);
        p.tag("good", i as u32);
        if here {
            p.fill(GROUND_3, &rr(at.x, at.y, at.w, at.h, 18.0));
        }
        p.sh1(
            if here { GOLD_L } else { WATER },
            2.4,
            ell(at.x + 46.0, at.y + 41.0, 34.0, 34.0),
        );
        let lift = if here { bounce(t) * 1.6 } else { 0.0 };
        p.at(at.x + 46.0, at.y + 61.0 + lift, 0.0, 1.55, 1.55, |p| {
            goods(p, good)
        });
        letters::text(
            p.d,
            Face::Loud,
            at.x + 98.0,
            at.y + 36.0,
            23.0,
            INK,
            good.name(),
        );
        letters::text(
            p.d,
            Face::Plain,
            at.x + 98.0,
            at.y + 65.0,
            22.0,
            BROWN_S,
            good.does(),
        );
        let price = w.price(good);
        if owned {
            letters::text(
                p.d,
                Face::Plain,
                at.right() - 92.0,
                at.y + 50.0,
                24.0,
                LEAF,
                "Yours",
            );
        } else {
            let color = if w.town.cogs >= price { INK } else { RED };
            purse(
                &mut p,
                at.right() - 82.0,
                at.y + 50.0,
                25.0,
                color,
                &price.to_string(),
            );
        }
    }
    p.tag("shop", 1);
    letters::text(
        p.d,
        Face::Plain,
        SHOP.x + 36.0,
        SHOP.bottom() - 30.0,
        22.0,
        BROWN_S,
        "{a} Buy    Favors for the town pay in cogs.",
    );
    pill(&mut p, done(SHOP), LEAF, "Done {b}");
}

pub(crate) fn goods(p: &mut Pen, good: Good) {
    match good {
        Good::Boots => p.at(-1.0, 0.0, 0.0, 1.0, 1.0, town_art::boot),
        Good::Grease => town_art::grease(p),
        Good::Rods => town_art::rods(p),
        Good::Boards => town_art::boards(p),
        Good::Ribbon => town_art::ribbon(p, BLUE),
    }
}

const NOTEBOOK: Rect = Rect::new(130.0, 34.0, 1020.0, 652.0);

/// The notebook: everybody you know, and on the page after it the week and what you found.
pub fn draw_notes(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let card = NOTEBOOK;
    p.tag("notes", 0);
    p.fill_a(INK, 0.45, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
    p.sh1(CREAM, 4.0, rr(card.x, card.y, card.w, card.h, 26.0));
    // it is bound on a wire
    for i in 0..9 {
        let y = card.y + 56.0 + i as f32 * 67.0;
        p.fill(INK, &ell(card.x + 22.0, y, 6.0, 6.0));
        p.line(
            &[
                (card.x + 22.0, y),
                (card.x - 4.0, y - 9.0),
                (card.x - 14.0, y + 2.0),
            ],
            5.0,
            STEEL_S,
        );
    }
    let mine = w.town.cogs.to_string();
    let wide = letters::width(Face::Loud, &mine, 30.0);
    purse(
        &mut p,
        card.right() - 54.0 - wide,
        card.y + 58.0,
        30.0,
        INK,
        &mine,
    );
    if w.pick == 0 {
        neighbors(w, &mut p);
    } else {
        almanac(w, &mut p);
    }
    let words = "<  > Turn the page    {notes} Close";
    let wide = letters::width(Face::Plain, words, 20.0);
    let (x, y) = (card.right() - 30.0 - wide, card.bottom() - 14.0);
    letters::text(p.d, Face::Plain, x, y, 20.0, BROWN, words);
}

fn title(p: &mut Pen, words: &str, small: &str) {
    let (x, y) = (NOTEBOOK.x + 56.0, NOTEBOOK.y + 60.0);
    let end = letters::text(p.d, Face::Loud, x, y, 38.0, INK, words);
    letters::text(p.d, Face::Plain, end + 24.0, y - 4.0, 23.0, BROWN_S, small);
}

/// Where somebody is just now, in a few words.
fn whereabouts(w: &World, who: Who) -> &'static str {
    let Some(v) = w.town.find(who) else { return "" };
    match v.place {
        Where::Home => return "At home",
        Where::Away => return "Back in town",
        Where::Out => {}
    }
    match v.spot {
        Spot::Mailbox => "At your mailbox",
        Spot::Rocket | Spot::Doorstep => "By your rocket",
        Spot::Field(_) => "At your fields",
        Spot::Crates => "By your crates",
        Spot::Tractor => "At your tractor",
        Spot::Robots => "With your robots",
        Spot::Pond(_) if w.planet == crate::DRY => "By the water tower",
        Spot::Pond(_) => "By the pond",
        Spot::Lamps => "By your lamps",
        Spot::Lighthouse => "At the lighthouse",
        Spot::Cave => "By the cave",
        Spot::Bean => "By the skybean",
        Spot::Evening if w.comes_over() => "Over at your place",
        Spot::Evening => "Out for the evening",
        Spot::Yard => "At your farm, looking about",
        Spot::By(_) => "Seeing a friend",
        Spot::Bench => "On the bench",
        Spot::Stall => "At the stall",
        Spot::Board => "At the notice board",
        Spot::Secret => "At Burr's secret",
        Spot::Square | Spot::Pump => "On the square",
        Spot::Door | Spot::Indoors | Spot::Gone => "By their house",
    }
}

/// Everybody, how close you are, what they have asked, and how far along it is.
fn neighbors(w: &World, p: &mut Pen) {
    let card = NOTEBOOK;
    let (n, of) = tally(w);
    title(p, "Neighbors", &format!("{n} of {of} favors done here"));
    for (i, v) in w.town.folk.iter().enumerate() {
        let top = card.y + 82.0 + i as f32 * 107.0;
        // whoever you know from another planet you know here
        let met = w.town.met.iter().any(|m| m & (1 << v.who as u32) != 0);
        p.tag("note", i as u32);
        if i > 0 {
            p.path(
                &[vec2(card.x + 50.0, top), vec2(card.right() - 30.0, top)],
                2.0,
                GLOVE_S,
            );
        }
        let (px, py) = (card.x + 104.0, top + 55.0);
        p.sh1(
            if met { WATER } else { GROUND_2 },
            2.4,
            ell(px, py, 45.0, 45.0),
        );
        let left = card.x + 176.0;
        let right = card.right() - 54.0;
        if !met {
            letters::centered(p.d, Face::Loud, px, py + 16.0, 44.0, BROWN, "?");
            let words = "Somebody you haven't met yet.";
            letters::text(p.d, Face::Plain, left, top + 64.0, 24.0, BROWN, words);
            continue;
        }
        let (k, x) = match v.who {
            Who::Dash => (0.72, px - 2.0),
            Who::Blip => (0.98, px),
            _ => (0.68, px),
        };
        p.at(x, py + 36.0, 0.0, k, k, |p| folk(p, &Folk::still(v.who)));
        let bond = w.town.life.bond(v.who);
        let x = letters::text(p.d, Face::Loud, left, top + 33.0, 21.0, INK, v.who.name());
        life_art::hearts(p, x + 26.0, top + 26.0, 9.0, bond.level, 4);
        let x = x + 26.0 + 9.0 * 2.3 * 4.0 + 2.0;
        letters::text(p.d, Face::Plain, x, top + 33.0, 20.0, BROWN_S, bond.name());
        let here = whereabouts(w, v.who);
        let wide = letters::width(Face::Plain, here, 20.0);
        letters::text(
            p.d,
            Face::Plain,
            right - wide,
            top + 33.0,
            20.0,
            BROWN_S,
            here,
        );
        let (words, count, color) = wants(w, v.who);
        letters::text(p.d, Face::Plain, left, top + 66.0, 24.0, color, &words);
        if !count.is_empty() {
            let wide = letters::width(Face::Loud, &count, 24.0);
            letters::text(p.d, Face::Loud, right - wide, top + 66.0, 24.0, INK, &count);
        }
        // what is done, small, and what you know they love
        let known = |find: &Find| bond.knows(v.who, Thing::Find(*find)) == Some(Taste::Loves);
        let loves = Find::ALL.into_iter().filter(known).count() as f32;
        let done = w.asks().filter(|&a| a.card().who == v.who);
        let done: Vec<Ask> = done
            .filter(|&a| w.town.told(a).stage == Stage::Done)
            .collect();
        let size = title_size(done.iter().copied(), right - left - loves * 34.0);
        let mut x = left;
        for ask in done {
            tick(p, x + 7.0, top + 88.0);
            x = letters::text(
                p.d,
                Face::Plain,
                x + 20.0,
                top + 94.0,
                size,
                BROWN,
                ask.card().title,
            ) + 18.0;
        }
        let mut x = right - 12.0;
        for find in Find::ALL {
            if bond.knows(v.who, Thing::Find(find)) == Some(Taste::Loves) {
                p.at(x, top + 100.0, 0.0, 0.85, 0.85, |p| life_art::find(p, find));
                x -= 34.0;
            }
        }
        if x < right - 12.0 {
            life_art::hearts(p, x + 2.0, top + 88.0, 7.0, 1, 1);
        }
    }
}

/// How large the names of what is done are written, so that they all fit in a row.
fn title_size(asks: impl Iterator<Item = Ask> + Clone, room: f32) -> f32 {
    let n = asks.clone().count() as f32;
    let wide = asks.map(|a| letters::width(Face::Plain, a.card().title, 18.0));
    let wide: f32 = wide.sum();
    (18.0 * (room - n * 38.0) / wide.max(1.0)).clamp(11.0, 18.0)
}

/// What somebody waits for, how far along it is, and its color.
fn wants(w: &World, who: Who) -> (String, String, Color) {
    let plain = |words: &str, color: Color| (words.to_string(), String::new(), color);
    if let Some(ask) = w.open_ask(who) {
        let (n, of) = w.progress(ask);
        if w.ready(ask) {
            let words = format!("{}: done! Go and tell them.", ask.card().title);
            return (words, String::new(), LEAF);
        }
        let count = if of > 1 {
            format!("{n}/{of}")
        } else {
            String::new()
        };
        let words = match ask.instead().filter(|_| w.lab.open) {
            Some(instead) => format!("{} {}", ask.card().todo, instead.todo),
            None => ask.card().todo.to_string(),
        };
        return (words, count, INK);
    }
    let bond = w.town.life.bond(who);
    if w.letter_for(who) {
        plain("Has a letter coming.", BROWN_S)
    } else if w.next_ask(who).is_some() {
        plain("Has something to ask you.", BROWN_S)
    } else if bond.is_closer() {
        plain("Would love to see you.", BROWN_S)
    } else if bond.level >= 4 {
        plain("Glad you came, that day.", BROWN)
    } else if bond.talked == w.town.life.day + 1 {
        plain("You've talked today.", BROWN)
    } else {
        plain("You haven't talked yet today.", BROWN)
    }
}

/// The week, and what was ever found.
fn almanac(w: &World, p: &mut Pen) {
    let card = NOTEBOOK;
    let life = &w.town.life;
    title(p, "Almanac", &format!("Day {}", life.day + 1));
    let left = card.x + 56.0;
    for (i, day) in Weekday::ALL.into_iter().enumerate() {
        let y = card.y + 84.0 + i as f32 * 33.0;
        let here = day == life.weekday();
        p.tag("weekday", i as u32);
        if here {
            p.fill(GOLD_L, &rr(left - 12.0, y, card.w - 92.0, 32.0, 11.0));
        }
        letters::text(p.d, Face::Loud, left, y + 23.0, 19.0, INK, day.name());
        letters::text(
            p.d,
            Face::Plain,
            left + 150.0,
            y + 23.0,
            21.0,
            BROWN_S,
            w.plan_of(day),
        );
    }
    let top = card.y + 334.0;
    p.tag("finds", 0).path(
        &[vec2(card.x + 50.0, top), vec2(card.right() - 30.0, top)],
        2.0,
        GLOVE_S,
    );
    let end = letters::text(
        p.d,
        Face::Loud,
        left,
        top + 38.0,
        24.0,
        INK,
        "In your pocket",
    );
    let words = "Give one at the end of a talk.";
    letters::text(
        p.d,
        Face::Plain,
        end + 18.0,
        top + 36.0,
        21.0,
        BROWN_S,
        words,
    );
    for (i, find) in Find::ALL.into_iter().enumerate() {
        let (cx, cy) = (
            left + (i % 4) as f32 * 236.0,
            top + 58.0 + (i / 4) as f32 * 112.0,
        );
        p.tag("find", i as u32);
        let known = life.known & (1 << find as u32) != 0;
        let n = life.pocket[find as usize];
        p.sh1(
            if n > 0 { GOLD_L } else { GROUND_2 },
            2.2,
            rr(cx, cy, 72.0, 72.0, 14.0),
        );
        if !known {
            letters::centered(p.d, Face::Loud, cx + 36.0, cy + 49.0, 36.0, BROWN, "?");
            continue;
        }
        p.at(cx + 36.0, cy + 55.0, 0.0, 1.35, 1.35, |p| {
            life_art::find(p, find)
        });
        for (k, word) in find.name().split(' ').enumerate() {
            let y = cy + 28.0 + k as f32 * 22.0;
            letters::text(p.d, Face::Plain, cx + 84.0, y, 21.0, INK, word);
        }
        if n > 1 {
            let words = n.to_string();
            letters::inked(
                p.d,
                Face::Loud,
                cx + 62.0,
                cy + 70.0,
                19.0,
                CREAM,
                4.0,
                &words,
            );
        }
    }
}

/// A tick, about its middle.
pub fn tick(p: &mut Pen, x: f32, y: f32) {
    let points = [
        vec2(x - 6.0, y),
        vec2(x - 1.6, y + 5.0),
        vec2(x + 7.0, y - 6.0),
    ];
    p.path(&points, 7.0, INK);
    p.path(&points, 3.6, LEAF);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_fits_its_box() {
        let fits = |words: &str| {
            let lines = wrapped(words, SIZE, WORDS_W);
            // the third line would lie under the pills
            assert!(lines.len() <= 2, "{} lines: {words}", lines.len());
        };
        for ask in Ask::ALL {
            let card = ask.card();
            card.offer.iter().chain(card.thanks).for_each(|w| fits(w));
            fits(card.remind);
            let todo = letters::width(Face::Plain, card.todo, 26.0);
            assert!(todo < NOTEBOOK.w - 176.0 - 140.0, "{}", card.todo);
            let ready = format!("{}: done! Go and tell them.", card.title);
            assert!(letters::width(Face::Plain, &ready, 26.0) < NOTEBOOK.w - 210.0);
        }
        for who in Who::ALL {
            for planet in 0..crate::PLANETS as u32 {
                asks::hello(who, planet).iter().for_each(|w| fits(w));
            }
            let voice = voice(who);
            for say in voice.says {
                // the longest name a present has
                say.2
                    .iter()
                    .for_each(|w| fits(&w.replace("<gift>", "the humming spring")));
            }
            voice
                .closer
                .iter()
                .flat_map(|c| c.iter())
                .for_each(|w| fits(w));
            [voice.loves, voice.likes, voice.fine]
                .iter()
                .flat_map(|t| t.iter())
                .for_each(|w| fits(w));
            asks::letter(who).iter().for_each(|w| fits(w));
            fits(asks::declined(who));
            fits(asks::partly(who));
        }
        for quiz in Quiz::ALL {
            let asked = quiz.asked();
            fits(asked.words);
            asked.replies.iter().for_each(|w| fits(w));
            for answer in asked.answers {
                let wide = letters::width(Face::Plain, &format!("{{a}} {answer}"), 25.0);
                assert!(wide < QUIZ_W - 16.0, "{answer}");
            }
        }
    }

    #[test]
    fn every_letter_fits_its_page() {
        for note in crate::life::words::LETTERS {
            let high = page_high(&page_lines(note.words));
            assert!(high < PAGE.h - 78.0 - 110.0, "{} is {high} high", note.name);
        }
    }

    #[test]
    fn every_word_of_theirs_can_be_written() {
        let known = |words: &str, of: &str| {
            for c in words.chars() {
                assert!(letters::has(c), "{c:?} in {of}: {words}");
            }
        };
        for who in Who::ALL {
            for say in voice(who).says {
                say.2.iter().for_each(|w| known(w, who.name()));
            }
        }
        for note in crate::life::words::LETTERS {
            note.words.iter().for_each(|w| known(w, note.name));
        }
        for script in crate::life::words::SCRIPTS {
            script.lines.iter().for_each(|(_, w)| known(w, "a talk"));
        }
    }

    /// Everything a neighbor ever asked on a planet, done, in a row that can still be read.
    #[test]
    fn what_is_done_fits_in_a_row() {
        for who in Who::ALL {
            for planet in 0..crate::PLANETS as u32 {
                let asks = Ask::ALL.into_iter().filter(|a| {
                    let card = a.card();
                    card.who == who && card.planet == planet
                });
                // beside two things they love
                let room = NOTEBOOK.w - 230.0 - 68.0;
                let size = title_size(asks.clone(), room);
                assert!(size >= 13.0, "{who:?} on {planet}: {size}");
            }
        }
    }

    #[test]
    fn a_long_line_is_broken_between_words() {
        let words = "one two three four five six seven eight nine ten";
        let lines = wrapped(words, SIZE, 200.0);
        assert!(lines.len() > 2);
        assert_eq!(lines.join(" "), words);
    }

    #[test]
    fn the_goods_fit_their_shelf() {
        for good in Good::ALL {
            let right = 98.0 + letters::width(Face::Plain, good.does(), 22.0);
            assert!(right < SHOP.w - 44.0 - 96.0, "{}", good.does());
        }
    }
}
