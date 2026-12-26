//! What stops the farm for a moment in town: a talk, the shop's shelf and the notebook.

use crate::asks::{self, Ask, Need};
use crate::folk_art::{self, Folk, Mood, Who, folk};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::town::{Good, Stage, tally};
use crate::{Event, Scene, World, town_art};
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
    Chat(u32),
    /// The farmer said no.
    Declined,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Talk {
    pub who: Who,
    /// What is still to be said, the first of it now.
    pub beats: Vec<Beat>,
    /// The line of the first beat, and the steps since it began.
    pub line: u32,
    pub age: u32,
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
            Beat::Chat(n) => vec![asks::chat(who, planet, n)],
            Beat::Declined => vec![asks::declined(who)],
        }
    }
}

impl Talk {
    /// The words on the screen now.
    pub fn words(&self, planet: u32) -> &'static str {
        self.beats
            .first()
            .and_then(|b| b.lines(self.who, planet).get(self.line as usize).copied())
            .unwrap_or("")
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
}

/// The pills of a yes and a no.
fn pills() -> [Rect; 2] {
    [
        Rect::new(BOX.right() - 432.0, BOX.bottom() - 62.0, 196.0, 46.0),
        Rect::new(BOX.right() - 222.0, BOX.bottom() - 62.0, 196.0, 46.0),
    ]
}

impl World {
    /// Speaks to somebody: what they say comes from how things stand between you.
    pub(crate) fn begin_talk(&mut self, who: Who, events: &mut Vec<Event>) {
        let planet = self.planet as usize % 2;
        let mut beats = Vec::new();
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
        if let Some(ask) = self.open_ask(who) {
            let gave = self.hand_over(ask);
            if self.ready(ask) {
                self.finish_ask(ask, events);
                beats.push(Beat::Thanks(ask));
            } else if gave > 0 {
                beats.push(Beat::Partly);
            } else if beats.is_empty() || !new {
                beats.push(Beat::Remind(ask));
            }
        } else if let Some(ask) = self.next_ask(who) {
            beats.push(Beat::Offer(ask));
        } else if beats.is_empty() {
            beats.push(Beat::Chat(self.town.chats));
            self.town.chats += 1;
        }
        let farmer = self.farmer.pos;
        let wrap = self.tuning.wrap;
        if let Some(v) = self.town.find_mut(who) {
            let x = wrap.delta(v.pos, farmer).x;
            v.face = if x < 0.0 { -1.0 } else { 1.0 };
            v.moving = 0.0;
        }
        self.farmer.moving = 0.0;
        self.talk = Some(Talk {
            who,
            beats,
            line: 0,
            age: 0,
        });
        self.go(Scene::Talk);
        events.push(Event::Talked { who });
    }

    fn end_talk(&mut self) {
        self.talk = None;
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
        let mut yes = pressed.a || pressed.start;
        let mut no = pressed.b;
        let asked = talk.asks(planet);
        if pressed.mouse_left {
            let at = input.pointer.map(|(x, y)| vec2(x as f32, y as f32));
            let [go, stop] = pills();
            match (asked, at) {
                (Some(_), Some(at)) => {
                    yes |= go.contains(at);
                    no |= stop.contains(at);
                }
                _ => yes = true,
            }
        }
        if !yes && !no {
            return;
        }
        if !told {
            // a press while it speaks shows the whole line
            talk.age = 10_000;
            return;
        }
        if let Some(ask) = asked {
            talk.line = 0;
            talk.age = 0;
            talk.beats.remove(0);
            if yes {
                let who = talk.who;
                let left = !talk.beats.is_empty();
                self.take_on(ask, events);
                if let Some(v) = self.town.find_mut(who) {
                    v.feel(Mood::Glad);
                }
                // what is already so is thanked for at once
                if self.ready(ask) && !matches!(ask.card().need, Need::Crops(_)) {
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
            }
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

    pub(crate) fn step_notes(&mut self, input: &Input) {
        let pressed = input.newly_pressed(&self.prev);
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
    // the name on the box's edge
    let name = talk.who.name();
    let wide = letters::width(Face::Loud, name, 24.0) + 40.0;
    p.tag("talk", 1).sh1(
        talk.who.color(),
        3.4,
        rr(WORDS_X - 14.0, BOX.y - 24.0, wide, 44.0, 16.0),
    );
    letters::text(p.d, Face::Loud, WORDS_X + 6.0, BOX.y + 7.0, 24.0, INK, name);
    let mut left = talk.shown();
    for (i, line) in wrapped(words, SIZE, WORDS_W).iter().enumerate() {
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

/// Everybody here, what they have asked, and how far along it is.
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
    let (n, of) = tally(w);
    letters::text(
        p.d,
        Face::Loud,
        card.x + 56.0,
        card.y + 60.0,
        38.0,
        INK,
        "Notebook",
    );
    letters::text(
        p.d,
        Face::Plain,
        card.x + 322.0,
        card.y + 56.0,
        23.0,
        BROWN_S,
        &format!("{n} of {of} favors done here"),
    );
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
    for (i, v) in w.town.folk.iter().enumerate() {
        let top = card.y + 82.0 + i as f32 * 110.0;
        let met = w.town.met[w.planet as usize % 2] & (1 << v.who as u32) != 0;
        p.tag("note", i as u32);
        if i > 0 {
            p.path(
                &[vec2(card.x + 50.0, top), vec2(card.right() - 30.0, top)],
                2.0,
                GLOVE_S,
            );
        }
        let (px, py) = (card.x + 104.0, top + 56.0);
        p.sh1(
            if met { WATER } else { GROUND_2 },
            2.4,
            ell(px, py, 45.0, 45.0),
        );
        if !met {
            letters::centered(p.d, Face::Loud, px, py + 16.0, 44.0, BROWN, "?");
            letters::text(
                p.d,
                Face::Plain,
                card.x + 176.0,
                top + 64.0,
                24.0,
                BROWN,
                if w.planet == 0 {
                    "Somebody in town you haven't met yet."
                } else {
                    "Somebody you haven't met here yet."
                },
            );
            continue;
        }
        let (k, x) = match v.who {
            Who::Dash => (0.72, px - 2.0),
            Who::Blip => (0.98, px),
            _ => (0.68, px),
        };
        p.at(x, py + 36.0, 0.0, k, k, |p| folk(p, &Folk::still(v.who)));
        letters::text(
            p.d,
            Face::Loud,
            card.x + 176.0,
            top + 34.0,
            21.0,
            INK,
            v.who.name(),
        );
        // what is done, small, after the name
        let mut x = card.x + 176.0 + letters::width(Face::Loud, v.who.name(), 21.0) + 22.0;
        for ask in w.asks().filter(|a| a.card().who == v.who) {
            if w.town.told(ask).stage != Stage::Done {
                continue;
            }
            tick(&mut p, x + 7.0, top + 27.0);
            x = letters::text(
                p.d,
                Face::Plain,
                x + 20.0,
                top + 33.0,
                18.0,
                BROWN,
                ask.card().title,
            ) + 20.0;
        }
        let (words, count, color) = if let Some(ask) = w.open_ask(v.who) {
            let (n, of) = w.progress(ask);
            if w.ready(ask) {
                (
                    format!("{}: done! Go and tell them.", ask.card().title),
                    String::new(),
                    LEAF,
                )
            } else {
                let count = if of > 1 {
                    format!("{n}/{of}")
                } else {
                    String::new()
                };
                (ask.card().todo.to_string(), count, INK)
            }
        } else if w.letter_for(v.who) {
            ("Has a letter coming.".to_string(), String::new(), BROWN_S)
        } else if w.next_ask(v.who).is_some() {
            (
                "Has something to ask you.".to_string(),
                String::new(),
                BROWN_S,
            )
        } else if w
            .asks()
            .any(|a| a.card().who == v.who && w.town.told(a).stage != Stage::Done)
        {
            ("Wants nothing just now.".to_string(), String::new(), BROWN)
        } else {
            (
                "All done, and glad of it.".to_string(),
                String::new(),
                BROWN,
            )
        };
        letters::text(
            p.d,
            Face::Plain,
            card.x + 176.0,
            top + 76.0,
            26.0,
            color,
            &words,
        );
        if !count.is_empty() {
            let wide = letters::width(Face::Loud, &count, 25.0);
            letters::text(
                p.d,
                Face::Loud,
                card.right() - 54.0 - wide,
                top + 76.0,
                25.0,
                INK,
                &count,
            );
        }
    }
    letters::text(
        p.d,
        Face::Plain,
        card.right() - 104.0,
        card.bottom() - 14.0,
        20.0,
        BROWN,
        "{notes} Close",
    );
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
            for planet in [0, 1] {
                asks::hello(who, planet).iter().for_each(|w| fits(w));
                (0..3).for_each(|n| fits(asks::chat(who, planet, n)));
            }
            asks::letter(who).iter().for_each(|w| fits(w));
            fits(asks::declined(who));
            fits(asks::partly(who));
        }
    }

    #[test]
    fn what_is_done_fits_beside_a_name() {
        for who in Who::ALL {
            for planet in [0, 1] {
                let mut x = 176.0 + letters::width(Face::Loud, who.name(), 21.0) + 22.0;
                for ask in Ask::ALL {
                    if ask.card().who == who && ask.card().planet == planet {
                        x += 40.0 + letters::width(Face::Plain, ask.card().title, 18.0);
                    }
                }
                assert!(x < NOTEBOOK.w - 20.0, "{who:?} ends at {x}");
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
