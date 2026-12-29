//! The page the bell opens: the crew's sentence, a seat for each of four robots with a sentence
//! of its own, and the button that sends them. While they are out it says how they are doing.

use crate::crew::{EVERYWHERE, Errand, Refusal, SEATS, Until, called};
use crate::hands::{Pick, Stand, Ways, verb};
use crate::letters::{self, Face};
use crate::parts::{Body, Make, Mover};
use crate::pen::{pal::*, *};
use crate::robot_art::{Kind, Pose};
use crate::{Event, Hand, Robot, Scene, World};
use engine::prelude::*;

const CARD: Rect = Rect::new(80.0, 30.0, 1120.0, 660.0);
const TOP: f32 = 188.0;
const ROW: f32 = 94.0;
const SIZE: f32 = 25.0;
const PAD: f32 = 11.0;
/// The line of the button, after the crew's sentence and the seats.
const SEND: u32 = 1 + SEATS as u32;

/// A blank on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Blank {
    Errand,
    Until,
    Place,
    Again,
    Who(usize),
    Stand(usize),
    Pick(usize),
}

/// A bit of a sentence where it stands.
struct Bit {
    words: String,
    blank: Option<Blank>,
    x: f32,
    y: f32,
    w: f32,
}

impl Bit {
    fn pill(&self) -> Rect {
        match self.blank {
            // the robot itself is the blank
            Some(Blank::Who(_)) => Rect::new(self.x, self.y - 44.0, self.w, 84.0),
            _ => Rect::new(self.x, self.y - 26.0, self.w, 37.0),
        }
    }
}

fn button() -> Rect {
    Rect::new(CARD.right() - 296.0, CARD.bottom() - 66.0, 270.0, 50.0)
}

/// Words one after the other from `x`, those with a blank as wide as their pill.
fn set(x: f32, y: f32, words: Vec<(String, Option<Blank>)>) -> Vec<Bit> {
    let mut x = x;
    let mut out = Vec::new();
    for (words, blank) in words {
        let fills = blank.is_some();
        let w = letters::width(Face::Plain, &words, SIZE) + if fills { PAD * 2.0 } else { 0.0 };
        if words.starts_with([',', '.']) {
            x -= 5.0;
        }
        out.push(Bit {
            words,
            blank,
            x,
            y,
            w,
        });
        x += w + 8.0;
    }
    out
}

impl World {
    /// The lines of the page, each with its blanks.
    fn crew_lines(&self) -> Vec<Vec<Bit>> {
        let plan = self.crew.plan;
        let say = |words: &str| (words.to_string(), None);
        let fill = |words: &str, blank: Blank| (words.to_string(), Some(blank));
        // there is something to choose only where there are both
        let both = self.mine.cleared && self.mine.next().is_some();
        let errand = |words: &str| {
            if both {
                fill(words, Blank::Errand)
            } else {
                say(words)
            }
        };
        let first = match plan.errand {
            Errand::Clear => vec![
                errand("Clear out"),
                say(called(self.mine.next().unwrap_or(0))),
                say("and come home"),
                fill(
                    match plan.until {
                        Until::Done => "once it's done",
                        Until::One => "once one of them is down",
                        Until::Two => "once two of them are down",
                    },
                    Blank::Until,
                ),
                say("."),
            ],
            Errand::Fetch => {
                let place = if plan.place == EVERYWHERE {
                    "every floor"
                } else {
                    called(plan.place.into())
                };
                vec![
                    errand("Fetch the ore"),
                    say("from"),
                    // there is something to choose only where there are floors
                    if self.mine.floors() > 1 {
                        fill(place, Blank::Place)
                    } else {
                        say(called(0))
                    },
                    say(","),
                    fill(
                        if plan.again {
                            "again and again"
                        } else {
                            "just this once"
                        },
                        Blank::Again,
                    ),
                    say("."),
                ]
            }
        };
        let mut lines = vec![set(CARD.x + 40.0, 152.0, first)];
        for seat in 0..SEATS {
            let y = TOP + ROW * seat as f32 + ROW * 0.5;
            let who = Bit {
                words: String::new(),
                blank: Some(Blank::Who(seat)),
                x: CARD.x + 34.0,
                y,
                w: 118.0,
            };
            let mut line = vec![who];
            if let Some(r) = self.crew.who[seat].and_then(|id| self.robot(id)) {
                let ways = self.ways_of(r);
                let name = r.made.map_or("", |make| make.name());
                let fetches = plan.errand == Errand::Fetch;
                let brings = self.brings(r);
                let words = if fetches {
                    // nobody is left to fight
                    vec![say(name), say(&format!("carries {brings} ore at a time."))]
                } else {
                    vec![
                        say(name),
                        fill(ways.stand.says(), Blank::Stand(seat)),
                        say("and"),
                        say(verb(r.kind)),
                        fill(ways.picks(r.kind).says(), Blank::Pick(seat)),
                        say("."),
                    ]
                };
                line.extend(set(CARD.x + 168.0, y + 2.0, words));
            }
            lines.push(line);
        }
        lines
    }

    /// Ore a robot carries at a time.
    fn brings(&self, r: &Robot) -> u32 {
        let hand = r
            .made
            .map(|make| Hand::new(r, make, &self.tuning, Vec2::ZERO));
        hand.map_or(0, |h| h.room(&self.tuning))
    }

    pub(crate) fn open_crew_page(&mut self, events: &mut Vec<Event>) {
        self.seat_crew();
        self.crew.said = None;
        self.crew.choice = (SEND, 0);
        self.farmer.moving = 0.0;
        self.go(Scene::Crew);
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_crew_page(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let pressed = input.newly_pressed(&self.prev);
        if self.scene_age < 8 {
            return;
        }
        let out = self.crew.out.is_some();
        let lines = self.crew_lines();
        let blanks = |line: u32| -> Vec<Blank> {
            lines
                .get(line as usize)
                .map_or(Vec::new(), |l| l.iter().filter_map(|b| b.blank).collect())
        };
        let (mut line, mut at) = self.crew.choice;
        let mut turn = 0;
        let mut acts = false;
        if !out {
            if pressed.up || pressed.down {
                let rows = SEND + 1;
                line = (line + if pressed.down { 1 } else { rows - 1 }) % rows;
                at = at.min((blanks(line).len() as u32).max(1) - 1);
            } else if pressed.left || pressed.right {
                let n = (blanks(line).len() as u32).max(1);
                at = (at + if pressed.right { 1 } else { n - 1 }) % n;
            }
        }
        if pressed.a {
            if line == SEND {
                acts = true;
            } else {
                turn = 1;
            }
        }
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left || pressed.mouse_right)
        {
            let q = vec2(x as f32, y as f32);
            let clicks = i32::from(pressed.mouse_left) - i32::from(pressed.mouse_right);
            let hit = lines.iter().enumerate().find_map(|(i, l)| {
                let mut fills = l.iter().filter(|b| b.blank.is_some()).enumerate();
                let (k, _) = fills.find(|(_, b)| b.pill().contains(q))?;
                Some((i as u32, k as u32))
            });
            if button().contains(q) {
                (line, at) = (SEND, 0);
                acts |= pressed.mouse_left;
            } else if let Some(hit) = hit.filter(|_| !out) {
                (line, at) = hit;
                turn = clicks;
            } else if pressed.mouse_left && !CARD.contains(q) {
                leaves = true;
            }
        }
        if (line, at) != self.crew.choice {
            self.crew.choice = (line, at);
            self.crew.said = None;
            events.push(Event::Chose);
        }
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if acts {
            if out {
                self.call_home(events);
            } else if !self.send_crew(events) {
                return;
            }
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if turn != 0
            && !out
            && let Some(&blank) = blanks(line).get(at as usize)
        {
            self.turn_crew(blank, turn);
            self.crew.said = None;
            events.push(Event::Turned);
        }
    }

    fn turn_crew(&mut self, blank: Blank, turn: i32) {
        fn next<T: Copy + PartialEq>(all: &[T], now: T, turn: i32) -> T {
            let i = all.iter().position(|&x| x == now).unwrap_or(0) as i32;
            all[(i + turn).rem_euclid(all.len() as i32) as usize]
        }
        let plan = &mut self.crew.plan;
        match blank {
            Blank::Errand => plan.errand = next(&[Errand::Clear, Errand::Fetch], plan.errand, turn),
            Blank::Until => {
                plan.until = next(&[Until::Two, Until::One, Until::Done], plan.until, turn);
            }
            Blank::Place => {
                let clear = (0..self.mine.floors()).filter(|&f| self.mine.clear(f));
                let mut all: Vec<u8> = clear.map(|f| f as u8).collect();
                all.push(EVERYWHERE);
                plan.place = next(&all, plan.place, turn);
            }
            Blank::Again => plan.again = !plan.again,
            Blank::Who(seat) => {
                let taken = |id: u32| {
                    let mut others = self.crew.who.iter().enumerate();
                    others.any(|(i, who)| i != seat && *who == Some(id))
                };
                let mut all: Vec<Option<u32>> = self
                    .crew()
                    .map(|r| r.id)
                    .filter(|&id| !taken(id))
                    .map(Some)
                    .collect();
                all.push(None);
                self.crew.who[seat] = next(&all, self.crew.who[seat], turn);
            }
            Blank::Stand(seat) | Blank::Pick(seat) => {
                let Some(r) = self.crew.who[seat].and_then(|id| self.robot(id)) else {
                    return;
                };
                let (id, kind, ways) = (r.id, r.kind, self.ways_of(r));
                let ways = if matches!(blank, Blank::Stand(_)) {
                    Ways {
                        stand: next(&Stand::ALL, ways.stand, turn),
                        ..ways
                    }
                } else {
                    Ways {
                        pick: next(&Pick::all(kind), ways.picks(kind), turn),
                        ..ways
                    }
                };
                if let Some(r) = self.robots.iter_mut().find(|r| r.id == id) {
                    r.ways = Some(ways);
                }
            }
        }
    }

    /// The blank that is chosen.
    fn crew_blank(&self) -> Option<Blank> {
        let (line, at) = self.crew.choice;
        let lines = self.crew_lines();
        let mut fills = lines.get(line as usize)?.iter().filter_map(|b| b.blank);
        fills.nth(at as usize)
    }

    /// What is said at the foot of the page, in two lines.
    fn crew_says(&self) -> [String; 2] {
        if let Some((said, _)) = self.crew.said {
            return match said {
                Refusal::Nobody => [
                    "Nobody is on the list.".into(),
                    "Pick a robot for a seat.".into(),
                ],
                Refusal::NothingToFetch => [
                    "The glasses are empty just now.".into(),
                    "Give the extractors a minute.".into(),
                ],
            };
        }
        if let Some(trip) = &self.crew.out {
            return if trip.rests {
                [
                    "They're at their farm work for now, and go".into(),
                    "again once the glasses are worth the walk.".into(),
                ]
            } else if trip.home {
                ["They're on their way home.".into(), String::new()]
            } else {
                [
                    format!("They're off to {}. Go in after them", called(trip.floor)),
                    "if you want to help, or farm on.".into(),
                ]
            };
        }
        let seat = |i: usize| {
            let r = self.robot(self.crew.who[i]?)?;
            Some((r.made?, r.kind))
        };
        match self.crew_blank() {
            Some(Blank::Who(i)) => match seat(i) {
                Some((make, _)) => about(&make, &self.tuning),
                None => ["An empty seat.".into(), "Somebody has to farm, too.".into()],
            },
            Some(Blank::Pick(i)) => match seat(i) {
                Some((_, kind)) => tool(kind).map(String::from),
                None => [String::new(), String::new()],
            },
            Some(Blank::Stand(i)) => {
                let stand = seat(i)
                    .and(self.crew.who[i])
                    .and_then(|id| self.robot(id))
                    .map_or(Stand::Among, |r| self.ways_of(r).stand);
                match stand {
                    Stand::Front => [
                        "Whoever is in front is the one they".into(),
                        "go for. That wants hearts.".into(),
                    ],
                    Stand::Among => [
                        "It keeps near the rest,".into(),
                        "and helps with whoever comes.".into(),
                    ],
                    Stand::Back => [
                        "It keeps its distance from everybody".into(),
                        "it isn't busy with.".into(),
                    ],
                }
            }
            Some(Blank::Until) => [
                "Whatever they've cleared by then stays cleared.".into(),
                "Nobody is ever left behind.".into(),
            ],
            Some(Blank::Place) | None if self.crew.plan.errand == Errand::Fetch => [
                "Crate hooks carry the most by far, and a barrel".into(),
                "more than a tin. The rest have pockets.".into(),
            ],
            Some(Blank::Again) => [
                "Again and again: they farm in between, and go".into(),
                "whenever the glasses are worth the walk.".into(),
            ],
            _ => [
                "They leave their farm work until they're back.".into(),
                "You can go in after them, or farm on.".into(),
            ],
        }
    }
}

/// What a body and a way to move are worth in the cave.
fn about(make: &Make, k: &crate::Tuning) -> [String; 2] {
    let hearts = k.hearts_of(make);
    [
        match make.body {
            Body::Thimble => format!("Thimble: {hearts} hearts, and quick to get out of the way."),
            Body::Tin => format!("Tin: {hearts} hearts, and a bit of everything."),
            Body::Barrel => format!("Barrel: {hearts} hearts, and no blow stops what it's doing."),
        },
        match make.mover {
            Mover::Legs => "Hose legs: a blow hardly moves it.",
            Mover::Wheel => "Wheel: fast across the floor.",
            Mover::Spring => "Spring: over whatever runs at it, and fast with its tool.",
            Mover::Balloon => "Balloon: crabs and shells can't get at it. Bats can.",
        }
        .into(),
    ]
}

/// What a tool does there.
fn tool(kind: Kind) -> [&'static str; 2] {
    match kind {
        Kind::Waterer => [
            "Spout: from far off, bats drop, and a crab on",
            "the run slips. Shells don't mind.",
        ],
        Kind::Picker => [
            "Gloves: the fastest there is on crabs and",
            "bats. No good on a shell that's shut.",
        ],
        Kind::Planter => [
            "Seed drill: right through shells, and worst for",
            "him while his claws stick.",
        ],
        Kind::Hauler => [
            "Crate hooks: turn anybody on their back, hold his",
            "claws, and carry the most ore.",
        ],
        Kind::Oiler => [
            "Oil can: gives hearts back, to you as well, and",
            "gets up whoever is down.",
        ],
        Kind::Mender => [
            "Torch: a shell gets too hot to stay shut, and",
            "dust bunnies don't care for it.",
        ],
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let out = w.crew.out.is_some();
    p.tag("crew", 0);
    p.sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 36.0,
        CARD.y + 58.0,
        40.0,
        INK,
        "The cave crew",
    );
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 436.0,
        CARD.y + 54.0,
        21.0,
        BROWN_S,
        if out {
            "They're out. {b} leaves them to it."
        } else {
            "Arrows choose a blank, {a} changes it. Or click it."
        },
    );
    let lines = w.crew_lines();
    let (line, at) = w.crew.choice;
    for (i, bits) in lines.iter().enumerate() {
        p.tag("line", i as u32);
        let here = line as usize == i && !out;
        if i > 0 {
            let top = TOP + ROW * (i - 1) as f32;
            if here {
                p.fill(
                    GROUND_3,
                    &rr(CARD.x + 16.0, top + 2.0, CARD.w - 32.0, ROW - 4.0, 18.0),
                );
            }
            seat(w, &mut p, i - 1, top, here && at == 0);
        }
        let mut k = 0;
        for bit in bits {
            let on = here && bit.blank.is_some() && at == k;
            k += u32::from(bit.blank.is_some());
            match bit.blank {
                Some(Blank::Who(_)) => {}
                Some(blank) if !out => {
                    let q = bit.pill();
                    let color = if on {
                        GOLD
                    } else if matches!(blank, Blank::Pick(_) | Blank::Until | Blank::Again) {
                        TEAL_L
                    } else {
                        GLOVE
                    };
                    p.sh1(
                        color,
                        if on { 3.4 } else { 2.0 },
                        rr(q.x, q.y, q.w, q.h, 13.0),
                    );
                    letters::text(p.d, Face::Plain, bit.x + PAD, bit.y, SIZE, INK, &bit.words);
                }
                blank => {
                    let x = bit.x + if blank.is_some() { PAD } else { 0.0 };
                    letters::text(p.d, Face::Plain, x, bit.y, SIZE, INK, &bit.words);
                }
            }
        }
    }
    let says = w.crew_says();
    let refused = w.crew.said.is_some();
    for (i, words) in says.iter().enumerate() {
        letters::text(
            p.d,
            Face::Plain,
            CARD.x + 40.0,
            CARD.bottom() - 48.0 + i as f32 * 27.0,
            22.0,
            if refused { RED_S } else { BROWN_S },
            words,
        );
    }
    let q = button();
    let on = line == SEND || out;
    p.tag("send", 0);
    if on {
        p.sh1(
            GOLD,
            3.0,
            rr(q.x - 6.0, q.y - 6.0, q.w + 12.0, q.h + 12.0, 21.0),
        );
    }
    p.sh1(
        if out { RED } else { LEAF },
        3.0,
        rr(q.x, q.y, q.w, q.h, 16.0),
    );
    letters::centered(
        p.d,
        Face::Plain,
        q.center().x,
        q.y + 34.0,
        26.0,
        CREAM,
        if out {
            "Call them home"
        } else {
            "Ring the bell!"
        },
    );
}

/// A seat: who has it, and how they are.
fn seat(w: &World, p: &mut Pen, i: usize, top: f32, on: bool) {
    let (x, y) = (CARD.x + 92.0, top + ROW * 0.5 - 2.0);
    let r = w.crew.who[i].and_then(|id| w.robot(id));
    if on {
        p.fill(INK, &ell(x, y, 47.0, 44.0));
        p.fill(GOLD, &ell(x, y, 44.4, 41.4));
    }
    p.sh1(
        if r.is_some() { WATER } else { GROUND_2 },
        2.6,
        ell(x, y, 40.0, 37.0),
    );
    let Some(r) = r else {
        letters::centered(p.d, Face::Loud, x, y + 13.0, 36.0, BROWN, "+");
        letters::text(
            p.d,
            Face::Plain,
            CARD.x + 168.0,
            y + 8.0,
            SIZE,
            BROWN,
            "An empty seat.",
        );
        return;
    };
    let hand = w.hands().find(|h| h.robot == r.id);
    portrait(p, r, hand, x, y + 24.0, 1.0);
    let most = r.made.map_or(0, |make| w.tuning.hearts_of(&make));
    let hearts = hand.map_or(most, |h| h.hearts);
    if w.crew.plan.errand == Errand::Fetch {
        return;
    }
    // how many hearts it goes in with, or has left
    for k in 0..most {
        let (hx, hy) = (CARD.right() - 40.0 - (most - 1 - k) as f32 * 20.0, y);
        crate::den_view::heart(p, hx, hy, k < hearts, 0.5);
    }
}

/// A robot in a round of its own.
fn portrait(p: &mut Pen, r: &Robot, hand: Option<&Hand>, x: f32, y: f32, k: f32) {
    let Some(make) = &r.made else { return };
    let pose = Pose {
        seed: r.id,
        wear: r.wear,
        asleep: hand.is_some_and(|h| !h.up()),
        ..Pose::STILL
    };
    let k = k * (58.0 / crate::build_art::tall(make)).min(1.0);
    p.at(x, y, 0.0, k, k, |p| crate::view::figure(p, r, &pose));
}

/// How the crew does while it is out, in a corner of the screen: a face each, with the hearts
/// it has left.
pub fn chip(w: &World, p: &mut Pen) {
    let Some(trip) = w.crew.out.as_ref().filter(|t| !t.rests) else {
        return;
    };
    // what is told goes where it is
    if w.news.is_some_and(|(news, _)| !news.is_small()) && !(w.den.is_some() && w.brawls()) {
        return;
    }
    let out: Vec<&Robot> = w.goers().filter(|r| r.trip.is_some()).collect();
    let words = if trip.home {
        "Coming home".to_string()
    } else if w.hands().next().is_none() {
        format!("Off to {}", called(trip.floor))
    } else {
        format!("In {}", called(trip.floor))
    };
    let wide = letters::width(Face::Plain, &words, 18.0).max(out.len() as f32 * 54.0) + 28.0;
    let (x, y) = (1262.0 - wide, 92.0);
    p.tag("crew", 1)
        .sh1(CREAM, 3.0, rr(x, y, wide, 104.0, 16.0));
    letters::centered(
        p.d,
        Face::Plain,
        x + wide * 0.5,
        y + 24.0,
        18.0,
        BROWN_S,
        &words,
    );
    let first = x + wide * 0.5 - (out.len() as f32 - 1.0) * 27.0;
    for (i, r) in out.iter().enumerate() {
        let x = first + i as f32 * 54.0;
        let hand = w.hands().find(|h| h.robot == r.id);
        let up = hand.is_none_or(Hand::up);
        p.tag("crew", 2 + i as u32);
        p.sh1(
            if up { WATER } else { GLOVE_S },
            2.0,
            ell(x, y + 55.0, 22.0, 21.0),
        );
        portrait(p, r, hand, x, y + 69.0, 0.56);
        // full, or as much of it as it has left
        let k = hand.map_or(1.0, |h| h.hearts as f32 / h.most as f32);
        p.sh1(GLOVE_S, 1.8, rr(x - 20.0, y + 82.0, 40.0, 10.0, 5.0));
        if k > 0.12 {
            p.fill(RED, &rr(x - 18.6, y + 83.6, 37.2 * k, 6.8, 3.4));
        }
    }
}
