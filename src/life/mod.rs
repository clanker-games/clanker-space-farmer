//! The life of the town: its days, where everybody goes in them, what they remember of the
//! farmer and how fond of them they grow. Nothing here draws from `World::rng`, and nothing
//! here can be missed: the day stands still while nobody plays, and no friendship ever falls.
//!
//! `clock.rs` is the day, `paths.rs` the way round what stands about, `rounds.rs` who goes
//! where, `bonds.rs` friendship, presents and memory, `evenings.rs` what a whole evening is
//! for, `yard.rs` what they make of decorations, `post.rs` the letters, and `words/` everything that is said.

pub mod bonds;
pub mod clock;
pub mod evenings;
pub mod paths;
pub mod post;
pub mod rounds;
pub mod words;
pub mod yard;

pub use bonds::{Bond, Deed, Find, LEVELS, Memo, Taste, Thing};
pub use clock::{Part, Weekday, daylight};
pub use evenings::Hearing;
pub use post::{Letter, Post};
pub use rounds::{Spot, Where};
pub use yard::Yard;

use crate::folk_art::Who;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// What lasts of the town's life, and all of it is saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Life {
    /// Days since the rocket first came down, and seconds into this one.
    pub day: u32,
    pub time: f32,
    /// One for each of `Who::ALL`.
    pub bonds: Vec<Bond>,
    /// What they remember of the farmer, the newest last.
    pub memos: Vec<Memo>,
    /// The marks of lines already said, the latest last: what was not said yet comes first.
    pub heard: Vec<u32>,
    /// The answers given to what they asked over a talk.
    pub answers: Vec<(words::Quiz, bool)>,
    /// Letters on their way, in the box and read.
    pub post: Post,
    /// How many of each find is in the farmer's pocket, and a bit for each ever found.
    pub pocket: [u32; Find::ALL.len()],
    pub known: u32,
    /// What lies about to be found on each planet.
    #[serde(deserialize_with = "crate::kept::padded")]
    pub lying: [Vec<(Find, Vec2)>; crate::PLANETS],
    /// How far along Burr's secret is, and the day he last worked on it.
    pub secret: u32,
    /// The day, from 1, that the farmer last joined in an evening, and all of them so far.
    pub joined: u32,
    pub evenings: u32,
    /// Crops picked by hand today.
    pub picked: u32,
}

impl Default for Life {
    fn default() -> Life {
        Life {
            day: 0,
            // the rocket comes down on a bright morning
            time: 20.0,
            bonds: vec![Bond::default(); Who::ALL.len()],
            memos: Vec::new(),
            heard: Vec::new(),
            answers: Vec::new(),
            post: Post::default(),
            pocket: [0; Find::ALL.len()],
            known: 0,
            lying: Default::default(),
            secret: 0,
            joined: 0,
            evenings: 0,
            picked: 0,
        }
    }
}

/// The most lines whose marks are kept.
const HEARD: usize = 700;

/// The mark of a line: the same words have the same mark, whatever is written round them.
pub fn mark(words: &str) -> u32 {
    words.bytes().fold(0x811c_9dc5, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

impl Life {
    pub fn bond(&self, who: Who) -> &Bond {
        &self.bonds[who as usize]
    }

    /// How long ago a line was said, in lines: `None` if it never was.
    pub fn since(&self, mark: u32) -> Option<usize> {
        self.heard.iter().rev().position(|&m| m == mark)
    }

    pub(crate) fn hear(&mut self, mark: u32) {
        self.heard.retain(|&m| m != mark);
        self.heard.push(mark);
        if self.heard.len() > HEARD {
            self.heard.remove(0);
        }
    }

    /// Everybody is as fond of the farmer as can be.
    pub fn all_old_friends(&self) -> bool {
        self.bonds.iter().all(|b| b.level as usize == LEVELS.len())
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        if self.bonds.len() != Who::ALL.len() {
            return Err(format!("{} bonds", self.bonds.len()));
        }
        if !self.time.is_finite() || self.time < 0.0 {
            return Err(format!("it is {} s into the day", self.time));
        }
        if self.day > 100_000_000 {
            return Err(format!("it is day {}", self.day));
        }
        for (who, bond) in Who::ALL.into_iter().zip(&self.bonds) {
            if bond.level as usize > LEVELS.len() {
                return Err(format!("{who:?} is at {}", bond.level));
            }
        }
        for (i, lying) in self.lying.iter().enumerate() {
            for (find, at) in lying {
                let globe = crate::map(i as u32).globe(crate::Wrap::Hexagon);
                if !globe.holds(*at) {
                    return Err(format!("{find:?} lies off planet {i} at {at:?}"));
                }
            }
        }
        Ok(())
    }
}

impl World {
    /// The part of the day it is.
    pub fn part(&self) -> Part {
        Part::of(self.town.life.share(self.tuning.day))
    }

    pub fn weekday(&self) -> Weekday {
        self.town.life.weekday()
    }

    /// Seconds left of this part of the day.
    pub(crate) fn part_left(&self) -> f32 {
        let life = &self.town.life;
        (self.part().ends() * self.tuning.day - life.time).max(0.0)
    }

    /// One step of the day, for all of the town.
    pub(crate) fn step_life(&mut self, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let was = self.part();
        self.town.life.time += DT;
        if self.town.life.time >= self.tuning.day {
            self.town.life.time = 0.0;
            self.town.life.day += 1;
            self.dawn(events);
        } else if self.part() != was && self.town_is_known() {
            let part = self.part();
            if part == Part::Evening {
                self.find_yard();
            }
            if part == Part::Evening && self.gathering().is_some() {
                events.push(Event::Evening {
                    day: self.weekday(),
                });
            }
        }
        self.step_folk(blocks, events);
        self.step_hearing(events);
        self.step_evening(events);
        self.pick_finds(events);
    }

    /// Whether the farmer has met anybody yet: before that, nobody tells them of the day.
    pub(crate) fn town_is_known(&self) -> bool {
        self.town.met.iter().any(|&met| met != 0)
    }

    /// What a new day brings: things to find, letters, and the news of it.
    fn dawn(&mut self, events: &mut Vec<Event>) {
        self.town.life.picked = 0;
        self.find_yard();
        self.scatter();
        self.work_on_secret(events);
        self.write_letters();
        if self.town_is_known() {
            events.push(Event::NewDay {
                day: self.town.life.day,
            });
        }
    }
}
