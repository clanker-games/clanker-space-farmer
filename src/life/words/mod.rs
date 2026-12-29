//! Everything that is said. Each of them has a file of lines: when a line fits (`On`), how well
//! you have to know each other, and the line. What was never said comes before what was, so a
//! farmer who talks to everybody every day hears new things for a long while. To add a line,
//! add it: tests hold each to the two lines of its box.

mod blip;
mod burr;
mod crumb;
mod dash;
mod gasket;
mod letters;
mod scripts;

pub use letters::{LETTERS, Note};
pub use scripts::{SCRIPTS, Script, When};

use super::bonds::{Deed, FRESH, Taste};
use super::clock::{Part, Weekday};
use super::mark;
use super::rounds::Where;
use super::yard::is_a_sight;
use crate::decor::{Piece, Set};
use crate::folk_art::Who;
use crate::town::Good;
use crate::view::hash;
use crate::{Kind, RIPE, World};
use serde::{Deserialize, Serialize};

/// When a line fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    Any,
    In(Part),
    /// On a day of the week, before its evening.
    Day(Weekday),
    /// While everybody is together.
    Evening(Weekday),
    /// It is this one's birthday.
    Birthday(Who),
    /// The same, before the party.
    Before(Who),
    /// The farmer did it, not long ago, and this one has not spoken of it.
    Did(Deed),
    /// They are at your farm.
    Farm,
    /// The same, on the first planet, where melons and droopberries grow.
    Crops,
    /// The same, with this many robots about, or one of this kind.
    Crew(usize),
    Sort(Kind),
    /// The same, with nothing in the mail.
    NoPost,
    /// They have helped with something there today.
    Helped,
    /// Crops are ripe all over it, or it is all but bare.
    Ripe,
    Bare,
    /// The rocket is over half full.
    Filling,
    /// So many robots are awake.
    Robots(u32),
    CaveShut,
    CaveClear,
    Ribbon,
    Boots,
    /// Another of them is a friend of the farmer's too.
    Knows(Who),
    /// They keep something the farmer gave them.
    Present,
    /// Burr's secret is this far along.
    Secret(u32, u32),
    /// It is a Weldsday, and the secret is out.
    After,
    /// There is something in the mailbox.
    Letters,
    /// On the second planet.
    Moss,
    /// On the main planet, where the town is.
    Main,
    /// On the dry planet, and at the picnic there.
    Dry,
    DryPicnic,
    /// On the dark planet.
    Dark,
    /// At the farmer's place, by a piece of this set, or this very one.
    Sees(Set),
    By(Piece),
    /// So many pieces stand about on the farm.
    Yard(usize),
    /// What was answered to a question of theirs.
    Said(Quiz, bool),
    /// The skybean is in the ground, and has grown so many times.
    Bean(u32),
    /// It is in flower.
    Flower,
}

/// When, how well known, and the words, a box at a time.
pub struct Say(pub On, pub u32, pub &'static [&'static str]);

/// All that one of them says, but for favors.
pub struct Voice {
    pub says: &'static [Say],
    /// As you become neighbors, friends, good friends and old friends.
    pub closer: [&'static [&'static str]; 4],
    pub loves: &'static [&'static str],
    pub likes: &'static [&'static str],
    pub fine: &'static [&'static str],
}

pub fn voice(who: Who) -> &'static Voice {
    match who {
        Who::Crumb => &crumb::VOICE,
        Who::Burr => &burr::VOICE,
        Who::Dash => &dash::VOICE,
        Who::Gasket => &gasket::VOICE,
        Who::Blip => &blip::VOICE,
    }
}

impl Voice {
    pub fn thanks(&self, taste: Taste, n: u32) -> &'static str {
        let lines = match taste {
            Taste::Loves => self.loves,
            Taste::Likes => self.likes,
            Taste::Fine => self.fine,
        };
        lines[n as usize % lines.len()]
    }
}

/// Something one of them asks over a talk, with two answers. They remember which it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quiz {
    Crust,
    Hammer,
    Slow,
    Bench,
    Pet,
    Sky,
    Pie,
    Dark,
    Hat,
    Song,
}

pub struct Asked {
    pub who: Who,
    /// How well you have to know each other.
    pub level: u32,
    pub words: &'static str,
    /// The two answers, and what is said to each.
    pub answers: [&'static str; 2],
    pub replies: [&'static str; 2],
}

impl Quiz {
    pub const ALL: [Quiz; 10] = [
        Quiz::Crust,
        Quiz::Hammer,
        Quiz::Slow,
        Quiz::Bench,
        Quiz::Pet,
        Quiz::Sky,
        Quiz::Pie,
        Quiz::Dark,
        Quiz::Hat,
        Quiz::Song,
    ];

    pub fn asked(self) -> &'static Asked {
        &ASKED[self as usize]
    }
}

/// In the order of `Quiz::ALL`.
static ASKED: [Asked; 10] = [
    Asked {
        who: Who::Crumb,
        level: 1,
        words: "Quick, dear, no thinking. What's the best part of a pie?",
        answers: ["The crust", "The filling"],
        replies: [
            "I KNEW it. I could tell by your boots. That's a crust person's boots.",
            "The filling. Well. Somebody has to eat it, I suppose.",
        ],
    },
    Asked {
        who: Who::Burr,
        level: 1,
        words: "Question. A thing's come loose. Hammer or glue?",
        answers: ["Hammer", "Glue"],
        replies: [
            "Hammer. Hm. Yes. Good. Now it knows who's in charge.",
            "Glue. Hm. You'd wait for it to dry. That says something. Something good.",
        ],
    },
    Asked {
        who: Who::Dash,
        level: 1,
        words: "I need a second opinion! The short way home, or the long way with a view?",
        answers: ["The long way", "The short way"],
        replies: [
            "The LONG way! Of COURSE the long way! I'll see you on it! For ages!",
            "Fair enough! More time at home! I'd get there and just... be there! Imagine!",
        ],
    },
    Asked {
        who: Who::Gasket,
        level: 1,
        words: "Settle something for me. A free hour. Do you sit on the bench, or go and see to things?",
        answers: ["The bench", "See to things"],
        replies: [
            "The bench! That's the stuff. There's hope for the young.",
            "See to things. Ah, well. The things'll be glad. I'll keep your seat.",
        ],
    },
    Asked {
        who: Who::Blip,
        level: 1,
        words: "We're getting a pet! You and me! Is it a DOG, or a REALLY BIG SNAIL?",
        answers: ["A dog", "A big snail"],
        replies: [
            "A DOG! I'm calling it Snail, so nobody's sad!",
            "A big snail! I know one! I KNOW ONE! I have to go and ask!",
        ],
    },
    Asked {
        who: Who::Dash,
        level: 2,
        words: "If you could post one thing to your own self, long ago, would it be a letter or a sandwich?",
        answers: ["A letter", "A sandwich"],
        replies: [
            "A letter! I'd have carried it! I probably did! Did you get it?",
            "A sandwich! You were probably hungry! That's the kindest thing I ever heard!",
        ],
    },
    Asked {
        who: Who::Crumb,
        level: 2,
        words: "I'm naming a new pie after you. Sweet, dear, or a bit salty?",
        answers: ["Sweet", "A bit salty"],
        replies: [
            "Sweet. The Farmer Pie. It'll have a little window in the top, like your hat.",
            "Salty! Ha! The Farmer Pie. People will ask for water, and then for more.",
        ],
    },
    Asked {
        who: Who::Burr,
        level: 2,
        words: "Down there. In the cave. Do you mind the dark?",
        answers: ["A little", "Not at all"],
        replies: [
            "A little. Honest. I'll put a lamp by the way in. For anyone. Not for you especially.",
            "No. Me neither. It's just the light, resting. Never told anybody that.",
        ],
    },
    Asked {
        who: Who::Gasket,
        level: 2,
        words: "Honest answer, now. Is it the hat, or would I look as good without it?",
        answers: ["It's the hat", "You'd look good"],
        replies: [
            "It IS the hat. Thank you. Eleven years they've been sparing my feelings.",
            "You're a terrible liar and a good friend. The hat stays on.",
        ],
    },
    Asked {
        who: Who::Blip,
        level: 2,
        words: "I'm making a song about you! Should it be LOUD, or should it be SO LOUD?",
        answers: ["Loud", "So loud"],
        replies: [
            "Okay! It goes FARMER! That's the first half! The second half is quiet! It goes farmer!",
            "IT GOES FAAAAARMER! Did you like it? They liked it on the MOON!",
        ],
    },
];

impl World {
    /// Whether a line fits the moment, and how well: 0 when it does not.
    pub fn apt(&self, who: Who, on: On) -> u32 {
        let life = &self.town.life;
        let part = self.part();
        let evening = self.gathering().is_some()
            && self
                .town
                .find(who)
                .is_some_and(|v| v.spot == super::Spot::Evening);
        let on_farm = self
            .town
            .find(who)
            .is_some_and(|v| v.spot.on_farm() && v.place == Where::Out);
        let yes = |fits: bool, apt: u32| if fits { apt } else { 0 };
        let out = life.secret >= super::evenings::UNVEILED;
        // together with everybody they speak of that, and little else
        let quiet = if evening { 4 } else { 1 };
        match on {
            On::Any => 100 / quiet,
            // where it is always night nobody speaks of the sun
            On::In(at) => yes(at == part && !evening && !self.is_dark(), 240),
            On::Day(day) => yes(
                day == life.weekday()
                    && !evening
                    && self.birthday().is_none()
                    && part < Part::Evening
                    && !(out && day == Weekday::Weldsday),
                420,
            ),
            On::Evening(day) => yes(
                evening
                    && self.birthday().is_none()
                    && day == life.weekday()
                    && !(out && day == Weekday::Weldsday),
                900,
            ),
            On::Birthday(whose) => yes(self.birthday() == Some(whose), 900),
            On::Before(whose) => yes(self.birthday() == Some(whose) && part < Part::Evening, 900),
            On::After => yes(
                out && life.weekday() == Weekday::Weldsday,
                900 / quiet.min(2),
            ),
            On::Did(deed) => {
                let news = life.memos.iter().any(|m| {
                    m.deed == deed
                        && life.day < m.day + FRESH
                        && m.is_over(life.day)
                        && m.told & (1 << who as u32) == 0
                });
                yes(news, 700)
            }
            On::Farm => yes(on_farm, 650),
            On::Crops => yes(on_farm && self.planet == 0, 650),
            On::Crew(n) => yes(on_farm && self.robots.len() >= n, 650),
            On::Sort(kind) => yes(on_farm && self.robots.iter().any(|r| r.kind == kind), 650),
            On::NoPost => yes(
                on_farm && life.post.bag.is_empty() && life.post.waiting.is_empty(),
                650,
            ),
            On::Helped => yes(on_farm && life.bond(who).helped == life.day + 1, 860),
            On::Ripe => {
                let ripe = self.tiles.iter().filter(|t| t.stage >= RIPE).count();
                yes(on_farm && ripe >= 8, 500)
            }
            On::Bare => {
                let grows = self.tiles.iter().filter(|t| t.crop.is_some()).count();
                yes(on_farm && grows < 6, 500)
            }
            On::Filling => {
                let has: u32 = self.cargo.iter().map(|(_, n)| n.min(self.goal())).sum();
                yes(has > self.goal() && !self.full(), 200)
            }
            On::Robots(n) => yes(self.robots.len() as u32 == n, 220),
            On::CaveShut => yes(!self.mine.cleared && self.planet == 0, 200),
            On::CaveClear => yes(self.mine.cleared, 180),
            On::Ribbon => yes(self.town.owns(Good::Ribbon), 260),
            On::Boots => yes(self.town.owns(Good::Boots), 230),
            On::Knows(other) => yes(life.bond(other).level >= 2, 230),
            On::Present => yes(life.bond(who).last.is_some(), 230),
            On::Secret(from, to) => yes(
                (from..=to).contains(&life.secret),
                if from == super::evenings::UNVEILED {
                    800
                } else {
                    260
                },
            ),
            On::Letters => yes(!life.post.waiting.is_empty(), 600),
            On::Moss => yes(self.planet == 1, 330),
            On::Main => yes(self.planet == 2, 330),
            On::Dry => yes(self.planet == crate::DRY && !evening, 330),
            On::DryPicnic => yes(evening && self.is_dry_picnic(), 700),
            On::Dark => yes(self.is_dark() && !evening, 330),
            On::Sees(set) => yes(self.piece_by(who).is_some_and(|p| p.card().set == set), 720),
            On::By(piece) => yes(self.piece_by(who) == Some(piece), 860),
            On::Yard(n) => {
                let sights = self.pieces().filter(|(it, _)| is_a_sight(it.piece));
                yes(!evening && sights.count() >= n, 380)
            }
            On::Said(quiz, answer) => yes(life.answers.contains(&(quiz, answer)), 280),
            On::Bean(n) => yes(
                !evening && self.bean.planted && !self.in_flower() && self.bean.grown == n,
                340,
            ),
            On::Flower => yes(!evening && self.in_flower(), 340),
        }
    }

    /// What somebody says next: of all that fits, what was never said first, and what fits the
    /// moment best. The number is its place among their lines.
    pub fn line_for(&self, who: Who) -> usize {
        let life = &self.town.life;
        let level = life.bond(who).level;
        let says = voice(who).says;
        let turn = life.day * 31 + life.bond(who).chats * 7 + life.heard.len() as u32;
        (0..says.len())
            .filter_map(|i| {
                let Say(on, least, words) = &says[i];
                if level < *least {
                    return None;
                }
                let apt = self.apt(who, *on);
                if apt == 0 {
                    return None;
                }
                let luck = (hash(turn, i as u32 + who as u32 * 200) * 160.0) as u32;
                let fresh = match life.since(mark(words[0])) {
                    None => 1000,
                    // the longer ago, the better
                    Some(n) => (n as u32 * 4).min(700),
                };
                Some((fresh + apt + luck, i))
            })
            .max_by_key(|&(score, i)| (score, std::cmp::Reverse(i)))
            .map_or(0, |(_, i)| i)
    }

    /// A line is said: it is marked, and a deed it speaks of is no longer news to them.
    pub(crate) fn has_said(&mut self, who: Who, line: usize) {
        let Say(on, _, words) = &voice(who).says[line];
        self.town.life.hear(mark(words[0]));
        if let On::Did(deed) = on {
            for memo in &mut self.town.life.memos {
                if memo.deed == *deed {
                    memo.told |= 1 << who as u32;
                }
            }
        }
    }

    /// What somebody would like to know, once in a while: never two questions on one day.
    pub(crate) fn quiz_for(&self, who: Who) -> Option<Quiz> {
        let life = &self.town.life;
        let bond = life.bond(who);
        if !(life.day + who as u32).is_multiple_of(3) || bond.chats != 1 {
            return None;
        }
        Quiz::ALL.into_iter().find(|&q| {
            let asked = q.asked();
            asked.who == who
                && bond.level >= asked.level
                && !life.answers.iter().any(|(a, _)| *a == q)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_lines_have_one_mark() {
        let mut marks: Vec<u32> = Who::ALL
            .into_iter()
            .flat_map(|who| voice(who).says)
            .map(|say| mark(say.2[0]))
            .chain(SCRIPTS.iter().map(|s| mark(s.lines[0].1)))
            .collect();
        let n = marks.len();
        marks.sort_unstable();
        marks.dedup();
        assert_eq!(marks.len(), n);
        println!("{n} lines and scripts");
    }

    /// Whatever happens, everybody has a good many things to say of it.
    #[test]
    fn everybody_has_enough_to_say() {
        for who in Who::ALL {
            let says = voice(who).says;
            let any = says.iter().filter(|s| s.0 == On::Any).count();
            assert!(any >= 16, "{who:?} has {any} lines for any day");
            for day in Weekday::ALL {
                assert!(says.iter().any(|s| s.0 == On::Day(day)), "{who:?} {day:?}");
            }
            for part in Part::ALL {
                assert!(says.iter().any(|s| s.0 == On::In(part)), "{who:?} {part:?}");
            }
        }
    }

    #[test]
    fn letters_have_names_of_their_own() {
        for (i, a) in LETTERS.iter().enumerate() {
            assert!(LETTERS[..i].iter().all(|b| b.name != a.name), "{}", a.name);
        }
    }
}
