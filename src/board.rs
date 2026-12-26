//! The notice board: three small jobs at a time, for a few cogs each. One is taken on at once.
//! Each counts what the farmer does from then on, and pays the moment it is done, wherever
//! that is. None is ever in the way: a job left alone stays on its pin.

use crate::crop_art::{Crop, Plant, crop, picked};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::robot_art::{self, Kind};
use crate::talk::{done, pill, purse, wrapped};
use crate::{Event, Scene, World, town_art};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OddJob {
    Water,
    Stretch,
    Visit,
    Plant,
    Trade,
    Pan,
    Pick,
    Load,
    Oil,
    Order,
}

/// A job as it is written.
pub struct Notice {
    pub title: &'static str,
    pub words: &'static str,
    /// Who signed it.
    pub by: &'static str,
    /// A few words for the corner of the screen.
    pub short: &'static str,
    /// How many times it wants the thing done.
    pub of: u32,
    /// Cogs.
    pub pay: u32,
    /// Whether it can be done yet.
    opens: fn(&World) -> bool,
}

fn always(_: &World) -> bool {
    true
}

fn has_robots(w: &World) -> bool {
    !w.robots.is_empty()
}

impl OddJob {
    pub const ALL: [OddJob; 10] = [
        OddJob::Water,
        OddJob::Stretch,
        OddJob::Visit,
        OddJob::Plant,
        OddJob::Trade,
        OddJob::Pan,
        OddJob::Pick,
        OddJob::Load,
        OddJob::Oil,
        OddJob::Order,
    ];

    pub fn notice(self) -> &'static Notice {
        &NOTICES[self as usize]
    }
}

/// In the order of `OddJob::ALL`.
static NOTICES: [Notice; 10] = [
    Notice {
        title: "Thirsty!",
        words: "Water fifteen tiles by hand. The robots splash.",
        by: "The droopberries",
        short: "Water by hand",
        of: 15,
        pay: 5,
        opens: always,
    },
    Notice {
        title: "Stretch your legs",
        words: "Take seventy steps. That's twice round the planet!",
        by: "Blip",
        short: "Seventy steps",
        of: 70,
        pay: 3,
        opens: always,
    },
    Notice {
        title: "Just say hello",
        words: "Have a word with three of us. Any three.",
        by: "Auntie Crumb",
        short: "Talk to three folk",
        of: 3,
        pay: 3,
        opens: always,
    },
    Notice {
        title: "Seeds going spare",
        words: "Plant ten seeds with your own two gloves.",
        by: "Dash",
        short: "Plant by hand",
        of: 10,
        pay: 4,
        opens: always,
    },
    Notice {
        title: "Ring me!",
        words: "Trade three times at the stall. I do love to ding.",
        by: "The till",
        short: "Trade at the stall",
        of: 3,
        pay: 4,
        opens: always,
    },
    Notice {
        title: "Cracked pan",
        words: "Mend a pan at the bench in my shop. Mind the handle.",
        by: "Burr",
        short: "Mend a pan",
        of: 1,
        pay: 3,
        opens: always,
    },
    Notice {
        title: "Ripe and ready",
        words: "Pick ten crops by hand. They like to be asked.",
        by: "The gold melons",
        short: "Pick by hand",
        of: 10,
        pay: 5,
        opens: always,
    },
    Notice {
        title: "Heave ho",
        words: "Tip sixteen crops into your rocket yourself.",
        by: "Gasket",
        short: "Tip crops yourself",
        of: 16,
        pay: 7,
        opens: always,
    },
    Notice {
        title: "Squeak, squeak",
        words: "Oil one robot that has started to puff.",
        by: "Gasket",
        short: "Oil a worn robot",
        of: 1,
        pay: 4,
        opens: has_robots,
    },
    Notice {
        title: "Something new",
        words: "Give one of your robots a different order.",
        by: "A bored robot",
        short: "A new order",
        of: 1,
        pay: 3,
        opens: has_robots,
    },
];

/// What hangs on the board, and the job in hand.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Board {
    pub posts: [Option<OddJob>; 3],
    pub taken: Option<OddJob>,
    /// How far along it is.
    pub n: u32,
    /// Who has been spoken to for it, a bit for each.
    seen: u32,
    /// The last one done, which is not asked for again at once.
    last: Option<OddJob>,
    /// Which job is pinned up next.
    turn: u32,
    /// Jobs done so far.
    pub done: u32,
}

/// Where the first planet's board is read.
pub const BOARD: Vec2 = vec2(5.0 * crate::planet::T, 0.9 * crate::planet::T + 24.0);

impl World {
    /// Where the board is read here, if there is one.
    pub fn board(&self) -> Option<Vec2> {
        let at = self.map().prop(crate::town_art::Prop::Board)?;
        Some(at + vec2(0.0, 24.0))
    }

    /// Pins up a new job wherever a pin is free.
    fn pin_up(&mut self) {
        for i in 0..3 {
            if self.town.board.posts[i].is_some() {
                continue;
            }
            for _ in 0..OddJob::ALL.len() {
                let job = OddJob::ALL[self.town.board.turn as usize % OddJob::ALL.len()];
                self.town.board.turn += 1;
                let board = &self.town.board;
                if board.last != Some(job)
                    && !board.posts.contains(&Some(job))
                    && (job.notice().opens)(self)
                {
                    self.town.board.posts[i] = Some(job);
                    break;
                }
            }
        }
    }

    pub(crate) fn open_board(&mut self, events: &mut Vec<Event>) {
        self.pin_up();
        self.pick = 0;
        self.farmer.moving = 0.0;
        self.go(Scene::Board);
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_board(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let (acts, leaves) = self.choose(input, 3, CARD, paper, true, events);
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if acts && let Some(job) = self.town.board.posts[self.pick as usize] {
            if self.town.board.taken == Some(job) {
                events.push(Event::Refused);
                return;
            }
            // another job in hand goes back on its pin, not begun
            self.town.board.taken = Some(job);
            self.town.board.n = 0;
            self.town.board.seen = 0;
            events.push(Event::JobTaken { job });
        }
    }

    /// The job in hand counts what has just happened, and is paid once that is enough.
    pub(crate) fn count_job(&mut self, events: &mut Vec<Event>, from: usize) {
        let Some(job) = self.town.board.taken else {
            return;
        };
        for event in &events[from..] {
            let board = &mut self.town.board;
            let more = match (job, event) {
                (OddJob::Water, Event::Watered { by_hand: true, .. })
                | (OddJob::Stretch, Event::Stepped)
                | (OddJob::Plant, Event::Planted { by_hand: true, .. })
                | (OddJob::Trade, Event::Traded { .. })
                | (OddJob::Pan, Event::PanMended { .. })
                | (OddJob::Pick, Event::Picked { by_hand: true, .. })
                | (OddJob::Oil, Event::Oiled { .. } | Event::OiledAll | Event::Greased { .. })
                | (OddJob::Order, Event::Turned) => 1,
                // what goes by mail was not tipped in by hand
                (OddJob::Load, Event::Delivered { n, by_hand: true }) if self.inside.is_none() => {
                    *n
                }
                (OddJob::Visit, Event::Talked { who }) => {
                    let bit = 1 << *who as u32;
                    let new = board.seen & bit == 0;
                    board.seen |= bit;
                    u32::from(new)
                }
                _ => 0,
            };
            board.n += more;
        }
        let notice = job.notice();
        if self.town.board.n < notice.of {
            return;
        }
        let board = &mut self.town.board;
        board.taken = None;
        board.n = 0;
        board.done += 1;
        board.last = Some(job);
        for post in &mut board.posts {
            if *post == Some(job) {
                *post = None;
            }
        }
        self.town.cogs += notice.pay;
        events.push(Event::JobDone { job });
    }
}

const CARD: Rect = Rect::new(120.0, 104.0, 1040.0, 556.0);

fn paper(i: u32) -> Rect {
    Rect::new(
        CARD.x + 44.0 + i as f32 * 324.0,
        CARD.y + 34.0,
        304.0,
        420.0,
    )
}

/// What a job is about, about the middle of its foot.
fn picture(p: &mut Pen, job: OddJob) {
    match job {
        OddJob::Water => {
            p.line(&[(14.0, -10.0), (30.0, -28.0)], 9.0, INK);
            p.line(&[(14.0, -10.0), (30.0, -28.0)], 4.4, TEAL);
            let tin = p.sh1(TEAL, 2.4, rr(-20.0, -34.0, 38.0, 34.0, 8.0));
            p.shade(TEAL_S, &tin, &rr(4.0, -40.0, 20.0, 44.0, 0.0));
            p.line(&[(-16.0, -35.0), (0.0, -48.0), (15.0, -35.0)], 5.0, INK);
            for (x, y) in [(38.0, -22.0), (44.0, -10.0), (34.0, -6.0)] {
                p.sh1(WATER, 1.6, ell(x, y, 3.4, 5.0));
            }
        }
        OddJob::Stretch => p.at(-4.0, 0.0, 0.0, 1.9, 1.9, town_art::boot),
        OddJob::Visit => {
            for (x, turn, flip) in [(-22.0, -1.2, false), (22.0, -1.94, true)] {
                p.glove(x, -14.0, turn, 1.5, flip, Hand::Open, RED);
            }
        }
        OddJob::Plant => {
            p.fill(SOIL, &ell(0.0, -2.0, 34.0, 9.0));
            let sprout = |x: f32, stage: u8, p: &mut Pen| {
                p.at(x, -2.0, 0.0, 1.0, 1.0, |p| {
                    crop(
                        p,
                        &Plant {
                            stage,
                            ..Plant::ripe(Crop::Melon, 0)
                        },
                    )
                })
            };
            sprout(-16.0, 1, p);
            sprout(14.0, 2, p);
        }
        OddJob::Trade => p.at(0.0, 0.0, 0.0, 1.1, 1.1, |p| {
            town_art::till(p, crate::looks::LONG, (0.0, 0.0))
        }),
        OddJob::Pan => p.at(-8.0, -20.0, 0.0, 1.5, 1.5, |p| town_art::pan(p, true)),
        OddJob::Pick => {
            for (x, y, kind) in [(-15.0, 0.0, Crop::Melon), (17.0, 1.0, Crop::Berry)] {
                p.at(x, y, 0.0, 1.15, 1.15, |p| picked(p, kind));
            }
        }
        OddJob::Load => p.at(0.0, 0.0, 0.0, 0.42, 0.42, |p| {
            crate::place_art::rocket(p, &crate::place_art::Rocket::STILL)
        }),
        OddJob::Oil => p.at(0.0, 0.0, 0.0, 1.9, 1.9, town_art::grease),
        OddJob::Order => p.at(0.0, 0.0, 0.0, 0.92, 0.92, |p| {
            robot_art::robot(p, Kind::Waterer, &robot_art::Pose::STILL)
        }),
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let board = &w.town.board;
    p.tag("board", 0);
    for x in [CARD.x + 70.0, CARD.right() - 70.0] {
        p.path(&[vec2(x, 780.0), vec2(x, 120.0)], 44.0, INK);
        p.path(&[vec2(x, 780.0), vec2(x, 120.0)], 34.0, WOOD_S);
    }
    p.sh1(WOOD, 4.5, rr(CARD.x, CARD.y, CARD.w, CARD.h, 14.0));
    let back = rr(
        CARD.x + 20.0,
        CARD.y + 16.0,
        CARD.w - 40.0,
        CARD.h - 32.0,
        8.0,
    );
    p.fill(WOOD_S, &back);
    let roof = p.sh1(
        RED,
        4.5,
        poly(&[
            (CARD.x - 46.0, CARD.y + 8.0),
            (640.0, 22.0),
            (CARD.right() + 46.0, CARD.y + 8.0),
        ]),
    );
    p.shade(RED_S, &roof, &rr(0.0, CARD.y - 8.0, 1280.0, 30.0, 0.0));
    letters::inked(p.d, Face::Loud, 640.0, 88.0, 36.0, CREAM, 4.0, "Odd jobs");
    for i in 0..3 {
        let at = paper(i);
        let here = w.pick == i;
        p.tag("notice", i);
        let Some(job) = board.posts[i as usize] else {
            // only its pin is left
            p.sh1(RED, 2.0, ell(at.center().x, at.y + 16.0, 7.0, 7.0));
            continue;
        };
        let notice = job.notice();
        let mine = board.taken == Some(job);
        let lift = if here { -8.0 } else { 0.0 };
        let c = vec2(at.center().x, at.y + 16.0 + lift);
        // the paper hangs from its pin and stirs
        let turn = [-0.022, 0.014, 0.03][i as usize]
            + trig::sin(t * 1.6 + i as f32 * 2.0) * 0.008
            + if here { bounce(t * 0.5) * 0.006 } else { 0.0 };
        let sheet = |p: &mut Pen, dx: f32, dy: f32, f: &dyn Fn(&mut Pen)| {
            p.at(c.x + dx, c.y + dy, turn, 1.0, 1.0, |p| f(p));
        };
        let (wide, high) = (at.w, at.h);
        sheet(&mut p, 7.0, 9.0, &|p| {
            p.fill_a(INK, 0.3, &rr(-wide / 2.0, -16.0, wide, high, 5.0))
        });
        sheet(&mut p, 0.0, 0.0, &|p| {
            let page = p.sh1(
                if here { GLOVE } else { CREAM },
                if here { 5.0 } else { 3.0 },
                rr(-wide / 2.0, -16.0, wide, high, 5.0),
            );
            // a dog's ear
            p.shade(
                GLOVE_S,
                &page,
                &poly(&[
                    (wide / 2.0 - 34.0, high - 16.0),
                    (wide / 2.0, high - 50.0),
                    (wide / 2.0, high - 16.0),
                ]),
            );
            p.at(0.0, 140.0, 0.0, 1.45, 1.45, |p| picture(p, job));
            p.sh1(RED, 2.0, ell(0.0, 0.0, 8.0, 8.0));
            p.fill(RED_L, &ell(-2.4, -2.6, 2.4, 2.0));
        });
        // letters are not turned, only moved with the sheet
        let x = |y: f32| c.x - y * turn;
        letters::centered(
            p.d,
            Face::Loud,
            x(184.0),
            c.y + 184.0,
            title_size(notice.title),
            INK,
            notice.title,
        );
        for (k, line) in wrapped(notice.words, 22.0, WORDS).iter().enumerate() {
            let y = 220.0 + k as f32 * 28.0;
            letters::centered(p.d, Face::Plain, x(y), c.y + y, 22.0, BROWN_S, line);
        }
        letters::centered(
            p.d,
            Face::Plain,
            x(330.0),
            c.y + 330.0,
            19.0,
            BROWN,
            notice.by,
        );
        // how far along it is stands beside the pay
        let counts = mine && notice.of > 1;
        purse(
            &mut p,
            x(376.0) - if counts { 78.0 } else { 26.0 },
            c.y + 382.0,
            30.0,
            INK,
            &notice.pay.to_string(),
        );
        if mine {
            // a stamp across it
            p.at(c.x + 78.0, c.y + 50.0, 0.24, 1.0, 1.0, |p| {
                p.sh1(LEAF, 2.6, rr(-62.0, -21.0, 124.0, 42.0, 10.0));
                for out in letters::outlines(Face::Loud, 0.0, 8.0, 23.0, "YOURS") {
                    p.fill(GLOVE, &out);
                }
            });
            if counts {
                letters::centered(
                    p.d,
                    Face::Loud,
                    x(382.0) + 52.0,
                    c.y + 382.0,
                    25.0,
                    LEAF,
                    &format!("{}/{}", board.n, notice.of),
                );
            }
        }
    }
    p.tag("board", 1);
    let words = "{a} Take it on    Cogs come the moment it's done.";
    let y = CARD.bottom() - 60.0;
    p.sh1(
        CREAM,
        3.0,
        rr(
            CARD.x + 36.0,
            y,
            letters::width(Face::Plain, words, 23.0) + 36.0,
            44.0,
            15.0,
        ),
    );
    letters::text(p.d, Face::Plain, CARD.x + 54.0, y + 31.0, 23.0, INK, words);
    pill(&mut p, done(CARD), LEAF, "Done {b}");
}

const WORDS: f32 = 262.0;

/// A long title is written smaller.
fn title_size(title: &str) -> f32 {
    let wide = letters::width(Face::Loud, title, 27.0);
    27.0 * (WORDS / wide).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_notice_fits_its_paper() {
        for job in OddJob::ALL {
            let notice = job.notice();
            let lines = wrapped(notice.words, 22.0, WORDS);
            assert!(lines.len() <= 3, "{} lines: {}", lines.len(), notice.words);
            assert!(title_size(notice.title) > 18.0, "{}", notice.title);
            assert!(letters::width(Face::Plain, notice.short, 18.0) < 180.0);
        }
    }
}
