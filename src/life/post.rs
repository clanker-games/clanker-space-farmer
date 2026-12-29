//! Letters to the farmer: Dash puts them in the mailbox by the rocket of a morning, and they
//! wait there for as long as they have to.

use super::Life;
use super::bonds::Find;
use super::words::{LETTERS, Note};
use crate::decor::Piece;
use crate::folk_art::Who;
use crate::{Ask, Event, Scene, Stage, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Who a letter is from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum From {
    Folk(Who),
    /// Somebody a long way off.
    Far(&'static str),
}

/// What is in the envelope besides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum With {
    Nothing,
    Cogs(u32),
    A(Find),
    Pieces(Piece, u32),
}

/// Letters by their names, so that a letter reworded breaks no save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Post {
    /// In Dash's bag, for the next morning.
    pub bag: Vec<String>,
    /// In the mailbox, not read yet.
    pub waiting: Vec<String>,
    /// Read, the newest last.
    pub kept: Vec<String>,
}

/// The page a letter is read on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Letter {
    pub name: String,
    /// Read for the first time, with whatever was in it.
    pub new: bool,
}

/// How many letters are kept to be read again.
const KEEPS: usize = 60;

pub fn note(name: &str) -> Option<&'static Note> {
    LETTERS.iter().find(|n| n.name == name)
}

impl Post {
    fn knows(&self, name: &str) -> bool {
        [&self.bag, &self.waiting, &self.kept]
            .iter()
            .any(|pile| pile.iter().any(|n| n == name))
    }
}

impl Life {
    /// Letters that are no longer written are forgotten, and not the save with them.
    pub(crate) fn sort_post(&mut self) {
        for pile in [
            &mut self.post.bag,
            &mut self.post.waiting,
            &mut self.post.kept,
        ] {
            pile.retain(|name| note(name).is_some());
        }
    }
}

impl World {
    /// Whether Dash carries letters to the farmer yet: once the first round is done.
    pub(crate) fn has_mail(&self) -> bool {
        self.town.told(Ask::MailRound).stage == Stage::Done || self.planet > 0
    }

    /// Whoever has a reason to write does, two of them a day at most.
    pub(crate) fn write_letters(&mut self) {
        if !self.has_mail() {
            return;
        }
        for _ in 0..2 {
            if self.town.life.post.bag.len() >= 3 {
                return;
            }
            let next = LETTERS
                .iter()
                .find(|n| !self.town.life.post.knows(n.name) && (n.when)(self));
            let Some(next) = next else { return };
            self.town.life.post.bag.push(next.name.into());
        }
    }

    /// Dash is at the box.
    pub(crate) fn bring_letters(&mut self, events: &mut Vec<Event>) {
        let post = &mut self.town.life.post;
        let n = post.bag.len() as u32;
        if n == 0 {
            return;
        }
        let bag = std::mem::take(&mut post.bag);
        post.waiting.extend(bag);
        self.stars(super::rounds::MAILBOX + vec2(0.0, -70.0), 5, 0.0);
        events.push(Event::Post { n });
    }

    /// Whether A at the mailbox opens anything.
    pub(crate) fn has_letters(&self) -> bool {
        let post = &self.town.life.post;
        !post.waiting.is_empty() || !post.kept.is_empty()
    }

    pub(crate) fn open_letter(&mut self, events: &mut Vec<Event>) {
        let post = &mut self.town.life.post;
        let (name, new) = if post.waiting.is_empty() {
            let Some(name) = post.kept.last() else { return };
            (name.clone(), false)
        } else {
            let name = post.waiting.remove(0);
            post.kept.push(name.clone());
            if post.kept.len() > KEEPS {
                post.kept.remove(0);
            }
            (name, true)
        };
        if new {
            match note(&name).map(|n| n.with) {
                Some(With::Cogs(n)) => self.town.cogs += n,
                Some(With::A(find)) => {
                    self.town.life.pocket[find as usize] += 1;
                    self.town.life.known |= 1 << find as u32;
                }
                Some(With::Pieces(piece, n)) => self.give_pieces(piece, n, events),
                _ => {}
            }
        }
        self.letter = Some(Letter { name, new });
        self.farmer.moving = 0.0;
        self.go(Scene::Letter);
        events.push(Event::LetterRead { new });
    }

    pub(crate) fn step_letter(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let pressed = input.newly_pressed(&self.prev);
        if self.scene_age < 12 {
            return;
        }
        let kept = &self.town.life.post.kept;
        let at = self
            .letter
            .as_ref()
            .and_then(|l| kept.iter().position(|n| *n == l.name))
            .unwrap_or(0);
        // back and forth through what was read
        let to = if pressed.left {
            at.checked_sub(1)
        } else if pressed.right {
            Some(at + 1).filter(|&i| i < kept.len())
        } else {
            None
        };
        if let Some(name) = to.and_then(|i| kept.get(i)).cloned() {
            self.letter = Some(Letter { name, new: false });
            events.push(Event::Chose);
            return;
        }
        if pressed.a && !self.town.life.post.waiting.is_empty() {
            self.open_letter(events);
        } else if pressed.a || pressed.b || pressed.start || pressed.mouse_left {
            self.letter = None;
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        }
    }
}
