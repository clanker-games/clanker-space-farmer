//! The page where the pups get their routes: the planets with every pup where it is on its way,
//! and a sentence for each, with blanks to fill. The same routes show on the star map, and as a
//! sign in the corner of the farm.

use crate::crop_art::picked;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::pup_art::{COATS, Pose, pup};
use crate::pups::{At, Doing, FILLED, Freight, PUPS, Waits};
use crate::stars_art::ball;
use crate::{Crop, Event, Routes, Scene, World};
use engine::prelude::*;

const CARD: Rect = Rect::new(70.0, 306.0, 1140.0, 396.0);
const SIZE: f32 = 23.0;
const PAD_X: f32 = 10.0;
/// Where the sentences end, and what is said of each pup begins.
const SIDE: f32 = CARD.x + 850.0;

/// How the card lies for so many pups: there are rows for three from the first, and a fourth
/// moves them closer together.
#[derive(Clone, Copy)]
struct Laid {
    card: Rect,
    rows: usize,
    high: f32,
}

impl Laid {
    fn of(pups: usize) -> Laid {
        if pups > FILLED {
            Laid {
                card: Rect::new(CARD.x, CARD.y - 22.0, CARD.w, CARD.h + 22.0),
                rows: PUPS,
                high: 77.0,
            }
        } else {
            Laid {
                card: CARD,
                rows: FILLED,
                high: 94.0,
            }
        }
    }

    fn top(&self, row: usize) -> f32 {
        let title = if self.rows > FILLED { 52.0 } else { 58.0 };
        self.card.y + title + self.high * row as f32
    }

    /// What was made for a row of the usual height, on one of these.
    fn k(&self) -> f32 {
        self.high / 94.0
    }

    fn go_button(&self, row: usize) -> Rect {
        let k = self.k();
        Rect::new(SIDE + 20.0, self.top(row) + 8.0 * k, 244.0, 40.0 * k)
    }
}

/// A blank in a pup's sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Blank {
    What,
    From,
    To,
    Full,
    Until,
    /// The button that sends it, or stops it.
    Go,
}

/// A bit of a sentence where it stands.
struct Bit {
    words: String,
    blank: Option<Blank>,
    x: f32,
    y: f32,
    w: f32,
    high: f32,
}

impl Bit {
    fn pill(&self) -> Rect {
        Rect::new(self.x, self.y - 7.0 - self.high * 0.5, self.w, self.high)
    }
}

fn done_button() -> Rect {
    Rect::new(CARD.right() - 214.0, CARD.bottom() - 52.0, 190.0, 42.0)
}

/// Where a planet hangs over the page, and how large it is.
fn small(w: &World) -> impl Fn(u32) -> (Vec2, f32) + use<> {
    let open = w.quilt.open;
    move |planet| {
        if planet == YOURS {
            return (vec2(1124.0, 154.0), 46.0);
        }
        let (at, r) = ball(planet);
        // a little closer together, as what lies on each is told beside it, and closer still to
        // make room for one more
        let x = if open {
            46.0 + at.x * 0.755
        } else {
            64.0 + at.x * 0.9
        };
        (vec2(x, 100.0 + at.y * 0.28), r * 0.72)
    }
}

impl World {
    fn laid(&self) -> Laid {
        Laid::of(self.pups.len())
    }

    /// A pup's sentence, set in two lines beside it.
    fn route_bits(&self, i: usize) -> Vec<Bit> {
        let r = self.pups[i].route;
        let [first, second] = Crop::pair(r.from);
        let what = match r.what {
            Freight::Both => "whatever grows there",
            Freight::First => first.plural(),
            Freight::Second => second.plural(),
            Freight::Asked => "whatever is asked for",
            Freight::Of(crop) => crop.plural(),
        };
        let say = |words: &str| (words.to_string(), None);
        let fill = |words: &str, blank: Blank| (words.to_string(), Some(blank));
        let mut lines = [
            vec![
                say("Carry"),
                fill(what, Blank::What),
                say("from"),
                fill(self.name_of(r.from), Blank::From),
                say("to"),
                fill(self.name_of(r.to), Blank::To),
            ],
            Vec::new(),
        ];
        if r.what == Freight::Asked {
            lines[0].push(say("."));
        } else {
            lines[0].push(say(","));
            let full = if r.full {
                "a full load at a time"
            } else {
                "as soon as there's any"
            };
            let until = match self.until(&r) {
                Some(n) if r.what == Freight::Both => format!("until {n} of each are there"),
                Some(n) => format!("until {n} are there"),
                None => "and never stop".to_string(),
            };
            lines[1] = vec![
                fill(full, Blank::Full),
                say(","),
                fill(&until, Blank::Until),
                say("."),
            ];
        }
        let laid = self.laid();
        let (top, big) = (laid.top(i), laid.k());
        // one line alone stands in the middle
        let first = if lines[1].is_empty() { 53.0 } else { 34.0 } * big;
        let mut out = Vec::new();
        for (k, line) in lines.into_iter().enumerate() {
            let mut x = CARD.x + 128.0;
            for (words, blank) in line {
                let more = if blank.is_some() { PAD_X * 2.0 } else { 0.0 };
                let w = letters::width(Face::Plain, &words, SIZE) + more;
                if words.starts_with([',', '.']) {
                    x -= 5.0;
                }
                let y = top + first + k as f32 * 39.0 * big;
                out.push(Bit {
                    words,
                    blank,
                    x,
                    y,
                    w,
                    high: if laid.rows > FILLED { 30.0 } else { 34.0 },
                });
                x += w + 7.0;
            }
        }
        out
    }

    fn route_blanks(&self, i: usize) -> Vec<Blank> {
        let bits = self.route_bits(i);
        let mut all: Vec<Blank> = bits.iter().filter_map(|b| b.blank).collect();
        all.push(Blank::Go);
        all
    }

    /// Whether the farmer stands where the pups are told what to do.
    pub(crate) fn by_the_rings(&self, at: Vec2) -> bool {
        let e = self.globe().delta(self.map().pad, at);
        // the fourth ring lies east of the others
        let more = if self.pups.len() > FILLED {
            RING * 0.5
        } else {
            0.0
        };
        vec2((e.x - more) / (PAD.x + more + 26.0), e.y / 50.0).length() < 1.0
    }

    pub(crate) fn open_routes(&mut self, map: Option<u32>, events: &mut Vec<Event>) {
        // whoever was not told anything yet comes first, with its button chosen
        let row = self.pups.iter().position(|p| !p.on).unwrap_or(0);
        self.stars = None;
        self.routes = Routes {
            choice: (row as u32, self.route_blanks(row).len() as u32 - 1),
            map,
        };
        self.farmer.moving = 0.0;
        self.go(Scene::Routes);
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_routes(&mut self, input: &Input, events: &mut Vec<Event>) {
        // the farm waits, as it does for any order, and the pups fly on to be looked at
        self.tick_looks();
        self.step_pups(events);
        let pressed = input.newly_pressed(&self.prev);
        if self.pups.is_empty() {
            self.go(Scene::Farm);
            return;
        }
        if self.scene_age < 8 {
            return;
        }
        let rows = self.pups.len() as u32;
        let (mut row, mut at) = self.routes.choice;
        row = row.min(rows - 1);
        let mut turn = 0;
        if pressed.up || pressed.down {
            // from button to button, and from blank to blank
            let last = at + 1 >= self.route_blanks(row as usize).len() as u32;
            row = (row + if pressed.down { 1 } else { rows - 1 }) % rows;
            if last {
                at = u32::MAX;
            }
        } else if pressed.left || pressed.right {
            let n = self.route_blanks(row as usize).len() as u32;
            at = (at + if pressed.right { 1 } else { n - 1 }) % n;
        } else if pressed.a {
            turn = 1;
        }
        at = at.min(self.route_blanks(row as usize).len() as u32 - 1);
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left || pressed.mouse_right)
        {
            let q = vec2(x as f32, y as f32);
            let hit = (0..self.pups.len()).find_map(|i| {
                let bits = self.route_bits(i);
                let mut fills = bits.iter().filter(|b| b.blank.is_some());
                let k = fills.position(|b| b.pill().contains(q));
                let go = self.laid().go_button(i).contains(q);
                let last = self.route_blanks(i).len() - 1;
                Some((i as u32, k.or(go.then_some(last))? as u32))
            });
            if let Some(hit) = hit {
                (row, at) = hit;
                turn = i32::from(pressed.mouse_left) - i32::from(pressed.mouse_right);
            } else if pressed.mouse_left && done_button().contains(q) {
                leaves = true;
            }
        }
        if (row, at) != self.routes.choice {
            self.routes.choice = (row, at);
            events.push(Event::Chose);
        }
        if leaves {
            events.push(Event::PanelClosed { ordered: false });
            if let Some(to) = self.routes.map {
                self.go(Scene::Stars);
                self.open_stars_to(to, false, &mut Vec::new());
                self.scene_age = 0;
            } else {
                self.go(Scene::Farm);
                self.farmer.busy = self.farmer.busy.max(0.3);
            }
        } else if turn != 0 {
            let blank = self.route_blanks(row as usize)[at as usize];
            self.turn_route(row as usize, blank, turn);
            events.push(Event::Turned);
        }
    }

    fn turn_route(&mut self, i: usize, blank: Blank, turn: i32) {
        let known = self.known();
        let limits = self.tuning.pup_until.len() as i32 + 1;
        let pup = &mut self.pups[i];
        let r = &mut pup.route;
        let next = |now: u32| {
            let k = known.iter().position(|&p| p == now).unwrap_or(0) as i32;
            known[(k + turn).rem_euclid(known.len() as i32) as usize]
        };
        match blank {
            Blank::What => {
                let all = Freight::all(r.from);
                let k = all.iter().position(|&w| w == r.what).unwrap_or(0) as i32;
                r.what = all[(k + turn).rem_euclid(all.len() as i32) as usize];
            }
            // the other end makes room: a route never leads back to where it begins
            Blank::From => {
                let was = r.from;
                r.from = next(was);
                if r.from == r.to {
                    r.to = was;
                }
            }
            Blank::To => {
                let was = r.to;
                r.to = next(was);
                if r.to == r.from {
                    r.from = was;
                }
            }
            Blank::Full => r.full = !r.full,
            Blank::Until => r.until = (i32::from(r.until) + turn).rem_euclid(limits) as u8,
            Blank::Go => pup.on = !pup.on,
        }
        r.what = r.what.read(r.from);
    }

    /// How one is doing, in two short lines beside its sentence.
    fn pup_says(&self, i: usize) -> [String; 2] {
        let pup = &self.pups[i];
        let r = pup.route;
        let (from, to) = (self.name_of(r.from), self.name_of(r.to));
        let so_far = if pup.brought > 0 {
            format!("{} crops brought so far", pup.brought)
        } else {
            String::new()
        };
        let first = match self.pup_does(i) {
            Doing::NoRoute => return ["It doesn't fly yet.".into(), String::new()],
            Doing::Rests => {
                let at = pup.down_on().unwrap_or(r.to);
                format!("It rests on {}", self.name_of(at))
            }
            Doing::Loads => format!("It loads on {from}"),
            Doing::Flies => {
                let to = match pup.at {
                    At::Up { to, .. } => self.name_of(to),
                    At::Down { .. } => to,
                };
                format!("It brings {} to {to}", pup.aboard())
            }
            Doing::FliesBack => format!("Off to {from} for a load"),
            Doing::Waits(Waits::Empty) => format!("Nothing to load on {from}"),
            Doing::Waits(Waits::Short { n, of }) => format!("Waits on {from}: {n} of {of}"),
            Doing::Waits(Waits::Enough) => format!("There's enough on {to}"),
            Doing::Waits(Waits::NobodyAsks) => format!("Nobody asks on {to}"),
        };
        [first, so_far]
    }

    /// What the chosen blank is about, at the foot of the page.
    fn route_help(&self) -> [&'static str; 2] {
        let (row, at) = self.routes.choice;
        let i = (row as usize).min(self.pups.len() - 1);
        let pup = &self.pups[i];
        let dry = matches!(
            self.pup_does(i),
            Doing::Waits(Waits::Empty | Waits::Short { .. })
        );
        if dry && pup.route.from != self.planet {
            return [
                "It carries what the robots there bring to the rocket, and waits for more.",
                "No robots there, or too slow? Fly there and leave some behind.",
            ];
        }
        match self.route_blanks(i).get(at as usize) {
            Some(Blank::What) if pup.route.what == Freight::Asked => [
                "What the neighbors there want for their favors, and no more,",
                "out of whatever lies in store.",
            ],
            Some(Blank::Full) => [
                "A full load is quicker for a lot of crops.",
                "The other way brings the first few sooner.",
            ],
            Some(Blank::Until) => [
                "It stops when there's enough, and goes on",
                "as soon as there's room for more.",
            ],
            Some(Blank::Go) if pup.on => [
                "Told to stop, it lands what it carries first.",
                "Nothing gets lost.",
            ],
            _ => [
                "It takes from the store by the rocket there. Your own rocket",
                "stays with you, so fly wherever you like meanwhile.",
            ],
        }
    }
}

/// The way from the middle of one planet to another's, in a high curve.
fn curve(ball: &dyn Fn(u32) -> (Vec2, f32), from: u32, to: u32, i: usize) -> impl Fn(f32) -> Vec2 {
    let (a, b) = (ball(from).0, ball(to).0);
    let up = ((a.x - b.x).abs() * 0.42).min(216.0) + i as f32 * 42.0;
    let up = up.min(250.0);
    let over = (a + b) * 0.5 - vec2(0.0, up);
    move |u: f32| {
        let v = 1.0 - u;
        a * (v * v) + over * (2.0 * u * v) + b * (u * u)
    }
}

/// The routes between the planets as dots that run the way the load goes: drawn before the
/// planets, which hide both ends.
pub fn lines(w: &World, p: &mut Pen, ball: &dyn Fn(u32) -> (Vec2, f32)) {
    for (i, pup) in w.pups.iter().enumerate().filter(|(_, p)| p.on) {
        let on = curve(ball, pup.route.from, pup.route.to, i);
        let far = (ball(pup.route.from).0 - ball(pup.route.to).0).length();
        let n = (far / 24.0) as u32;
        let run = (w.clock as f32 / 50.0).fract();
        p.tag("route", i as u32);
        for k in 0..n {
            let q = on((k as f32 + run) / n as f32);
            p.sh1(COATS[i], 1.4, ell(q.x, q.y, 3.0, 3.0));
        }
    }
}

/// The pups where they are: on their way, or on top of a planet.
pub fn fleet(w: &World, p: &mut Pen, ball: &dyn Fn(u32) -> (Vec2, f32), k: f32) {
    let mut brings = Vec::new();
    for (i, it) in w.pups.iter().enumerate() {
        let does = w.pup_does(i);
        let mut pose = Pose {
            coat: COATS[i],
            asleep: does == Doing::Rests,
            asks: does == Doing::NoRoute,
            seed: i as u32,
            ..Pose::STILL
        };
        let (at, turn) = match it.at {
            At::Down { planet } => {
                let (c, r) = ball(planet);
                // the big one stands in the middle of the planet the farmer is on
                let place = [-0.52, 0.52, 0.9, -0.9][i] * (70.0 / r).min(1.0);
                let (s, co) = trig::sin_cos(place);
                (c + vec2(s, -co) * (r + 1.0), place)
            }
            At::Up { from, to, gone } => {
                let on = curve(ball, from, to, i);
                let u = gone as f32 / w.crossing() as f32;
                let u = u * u * (3.0 - 2.0 * u);
                // from the edge of the one to the edge of the other
                let far = (ball(from).0 - ball(to).0).length() * 1.25;
                let (lo, hi) = (ball(from).1 / far, 1.0 - ball(to).1 / far);
                let u = lo + (hi - lo) * u;
                pose.burn = 0.8;
                let way = on(u + 0.01) - on(u - 0.01);
                (on(u), vec2(-way.y, way.x).angle())
            }
        };
        pose.load = it.shows().map(|crop| (crop, it.aboard()));
        p.tag("pup", i as u32)
            .at(at.x, at.y, turn, k, k, |p| pup(p, &pose));
        if let (At::Up { .. }, Some(crop)) = (it.at, it.shows()) {
            // the middle of it, which its feet are not
            let middle = at + Vec2::from_angle(turn - std::f32::consts::PI / 2.0) * (30.0 * k);
            brings.push((i, middle + vec2(0.0, 38.0 * k + 13.0), crop, it.aboard()));
        }
    }
    // over all of them, what each brings and how much of it
    for (i, q, crop, n) in brings {
        p.tag("pup", 30 + i as u32);
        let words = n.to_string();
        let wide = letters::width(Face::Loud, &words, 15.0) + 34.0;
        p.sh1(
            CREAM,
            2.0,
            rr(q.x - wide / 2.0, q.y - 12.0, wide, 24.0, 11.0),
        );
        p.at(q.x - wide / 2.0 + 14.0, q.y + 8.0, 0.0, 0.5, 0.5, |p| {
            picked(p, crop)
        });
        letters::text(
            p.d,
            Face::Loud,
            q.x - wide / 2.0 + 26.0,
            q.y + 5.5,
            15.0,
            INK,
            &words,
        );
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    crate::launch::stars(&mut p, w.clock as f32 * 0.08);
    let small = small(w);
    lines(w, &mut p, &small);
    for planet in w.there_are() {
        let (c, r) = small(planet);
        p.tag("planet", planet);
        crate::space_art::planet(&mut p, w, planet, c, r);
        let here = planet == w.planet;
        let (words, color) = if w.been(planet) {
            (w.name_of(planet), if here { GOLD_L } else { CREAM })
        } else {
            ("Not seen yet", GLOVE_S)
        };
        let side = c.y + r + 27.0;
        letters::inked(p.d, Face::Loud, c.x, side, 21.0, color, 4.0, words);
        if planet == YOURS && w.been(planet) {
            // of all ten kinds, only how many there are
            let n: u32 = Crop::ALL.iter().map(|&c| w.stored_on(planet, c)).sum();
            let (x, n) = (c.x + r + 22.0, n.to_string());
            letters::inked(p.d, Face::Loud, x + 26.0, c.y + 2.0, 20.0, CREAM, 4.0, &n);
            letters::inked(
                p.d,
                Face::Plain,
                x + 26.0,
                c.y + 26.0,
                18.0,
                CREAM,
                4.0,
                "crops",
            );
        } else if w.been(planet) {
            // what lies there of its own crops
            let crops = Crop::pair(planet);
            for (k, crop) in crops.into_iter().enumerate() {
                // on the side where fewer pups go by
                let x = if planet > 0 {
                    c.x + r + 28.0
                } else {
                    c.x - r - 74.0
                };
                let y = c.y - 8.0 + k as f32 * 32.0 + if planet == 2 { 22.0 } else { 0.0 };
                p.at(x, y + 9.0, 0.0, 0.66, 0.66, |p| picked(p, crop));
                let n = w.stored_on(planet, crop).to_string();
                letters::inked(p.d, Face::Loud, x + 32.0, y + 6.0, 18.0, CREAM, 4.0, &n);
            }
        }
    }
    fleet(w, &mut p, &small, 0.6);
    let laid = w.laid();
    let card = laid.card;
    p.tag("routes", 0)
        .sh1(CREAM, 4.0, rr(card.x, card.y, card.w, card.h, 24.0));
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 30.0,
        card.y + 42.0,
        32.0,
        INK,
        "Rocket pups",
    );
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 330.0,
        card.y + 39.0,
        20.0,
        BROWN_S,
        "Arrows choose a blank, {a} changes it. Or click it.",
    );
    for i in 0..laid.rows {
        row(w, &mut p, i);
    }
    for (k, words) in w.route_help().into_iter().enumerate() {
        letters::text(
            p.d,
            Face::Plain,
            CARD.x + 32.0,
            CARD.bottom() - 32.0 + k as f32 * 22.0,
            19.0,
            BROWN,
            words,
        );
    }
    let q = done_button();
    p.tag("routes", 1)
        .sh1(LEAF, 2.8, rr(q.x, q.y, q.w, q.h, 14.0));
    letters::centered(
        p.d,
        Face::Plain,
        q.center().x,
        q.y + 29.0,
        24.0,
        GLOVE,
        "Done {b}",
    );
}

fn row(w: &World, p: &mut Pen, i: usize) {
    let laid = w.laid();
    let (top, big) = (laid.top(i), laid.k());
    let (row, at) = w.routes.choice;
    let here = row as usize == i && i < w.pups.len();
    p.tag("pup", 20 + i as u32);
    if here {
        p.fill(
            GROUND_3,
            &rr(CARD.x + 14.0, top, CARD.w - 28.0, laid.high - 6.0, 18.0),
        );
    }
    let (x, y) = (CARD.x + 72.0, top + 44.0 * big);
    let there = i < w.pups.len();
    p.sh1(
        if there { WATER } else { GROUND_2 },
        2.4,
        ell(x, y, 40.0 * big, 38.0 * big),
    );
    if !there {
        letters::centered(p.d, Face::Loud, x, y + 13.0, 36.0, BROWN, "?");
        letters::text(
            p.d,
            Face::Plain,
            CARD.x + 128.0,
            y + 8.0,
            SIZE,
            BROWN,
            "Another pup comes with the next rocket you fill, on any planet.",
        );
        return;
    }
    let pup_ = &w.pups[i];
    let does = w.pup_does(i);
    p.at(x, y + 29.0 * big, 0.0, 0.8 * big, 0.8 * big, |p| {
        pup(
            p,
            &Pose {
                coat: COATS[i],
                asleep: does == Doing::Rests,
                asks: does == Doing::NoRoute,
                load: pup_.shows().map(|crop| (crop, pup_.aboard())),
                seed: i as u32,
                ..Pose::STILL
            },
        )
    });
    let mut k = 0;
    for bit in w.route_bits(i) {
        let Some(blank) = bit.blank else {
            letters::text(p.d, Face::Plain, bit.x, bit.y, SIZE, INK, &bit.words);
            continue;
        };
        let on = here && at == k;
        k += 1;
        let q = bit.pill();
        let color = if on {
            GOLD
        } else if matches!(blank, Blank::Full | Blank::Until) {
            TEAL_L
        } else {
            GLOVE
        };
        p.sh1(
            color,
            if on { 3.2 } else { 2.0 },
            rr(q.x, q.y, q.w, q.h, 12.0),
        );
        letters::text(
            p.d,
            Face::Plain,
            bit.x + PAD_X,
            bit.y,
            SIZE,
            INK,
            &bit.words,
        );
    }
    let q = laid.go_button(i);
    if here && at == k {
        p.sh1(
            GOLD,
            2.6,
            rr(q.x - 5.0, q.y - 5.0, q.w + 10.0, q.h + 10.0, 18.0),
        );
    }
    p.sh1(
        if pup_.on { RED } else { LEAF },
        2.6,
        rr(q.x, q.y, q.w, q.h, 14.0),
    );
    let words = if pup_.on { "Stop" } else { "Off you go!" };
    letters::centered(
        p.d,
        Face::Plain,
        q.center().x,
        q.center().y + 8.0,
        23.0,
        CREAM,
        words,
    );
    let says = w.pup_says(i);
    let y = if says[1].is_empty() { 73.0 } else { 65.0 } * big;
    for (k, words) in says.iter().enumerate() {
        let y = top + y + k as f32 * 18.0 * big.max(0.85);
        letters::centered(p.d, Face::Plain, q.center().x, y, 17.0, BROWN_S, words);
    }
}

/// Where the sign of the routes begins, or would.
pub fn chip_top(w: &World) -> f32 {
    match w.pups.iter().filter(|p| p.on).count() {
        0 => 500.0,
        n => 500.0 - 10.0 - n as f32 * 32.0,
    }
}

/// The routes in a corner of the farm: for each pup the planet it loads on, the one it brings it
/// to, and the load or the empty pup between them.
pub fn chip(w: &World, p: &mut Pen) {
    let on: Vec<usize> = (0..w.pups.len()).filter(|&i| w.pups[i].on).collect();
    if on.is_empty() {
        return;
    }
    let high = 10.0 + on.len() as f32 * 32.0;
    let (x, wide) = (1108.0, 154.0);
    let y = chip_top(w);
    p.tag("routes", 2)
        .sh1(CREAM, 3.0, rr(x, y, wide, high, 14.0));
    for (k, i) in on.into_iter().enumerate() {
        let pup_ = &w.pups[i];
        let y = y + 21.0 + k as f32 * 32.0;
        let (a, b) = (x + 21.0, x + wide - 21.0);
        // they run the way the load goes
        let run = (w.clock as f32 / 50.0).fract();
        for n in 0..6 {
            let q = a + 14.0 + (n as f32 + run) * (b - a - 28.0) / 6.0;
            p.fill(COATS[i], &ell(q, y, 2.0, 2.0));
        }
        for (at, planet) in [(a, pup_.route.from), (b, pup_.route.to)] {
            let r = [8.0, 9.5, 12.0, 10.5, 10.0, 9.5][nth(planet)];
            p.sh1(crate::view::land_of(planet).ground, 2.0, ell(at, y, r, r));
        }
        let (lo, hi) = (a + 13.0, b - 13.0);
        let u = match pup_.at {
            At::Up { to, gone, .. } => {
                let u = gone as f32 / w.crossing() as f32;
                if to == pup_.route.to { u } else { 1.0 - u }
            }
            At::Down { planet } if planet == pup_.route.to => 1.0,
            At::Down { .. } => 0.0,
        };
        let q = lo + (hi - lo) * u;
        p.tag("routes", 3 + i as u32);
        if let Some(crop) = pup_.shows() {
            p.at(q, y + 10.0, 0.0, 0.66, 0.66, |p| picked(p, crop));
        } else {
            let waits = matches!(w.pup_does(i), Doing::Waits(_));
            p.at(q, y + 10.0, 0.0, 0.3, 0.3, |p| {
                pup(
                    p,
                    &Pose {
                        coat: COATS[i],
                        asleep: waits,
                        seed: i as u32,
                        ..Pose::STILL
                    },
                )
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pup, Route, Tuning};

    /// Every sentence there is, and all that is said beside one, in its place on the card.
    #[test]
    fn every_route_fits_its_row() {
        let mut w = World::new(
            1,
            Tuning {
                start: "routes".into(),
                ..Tuning::default()
            },
        );
        let start = w.pups[0].clone();
        for what in Freight::all(YOURS) {
            for (from, to) in [(0, 1), (1, 0), (1, 2), (2, 1), (2, 0), (0, 2)] {
                for k in 0..8 {
                    w.pups[0] = Pup {
                        route: Route {
                            what,
                            from,
                            to,
                            full: k % 2 == 0,
                            until: k / 2,
                        },
                        ..start.clone()
                    };
                    for bit in w.route_bits(0) {
                        let right = bit.x + bit.w;
                        assert!(right < SIDE, "{} ends at {right}", bit.words);
                    }
                    let on = [false, true];
                    for (at, on) in [At::Down { planet: from }, At::Up { from, to, gone: 9 }]
                        .into_iter()
                        .flat_map(|at| on.map(|on| (at, on)))
                    {
                        (w.pups[0].at, w.pups[0].on) = (at, on);
                        w.pups[0].brought = 12345;
                        for words in w.pup_says(0) {
                            let wide = letters::width(Face::Plain, &words, 17.0);
                            assert!(wide < 262.0, "{words} is {wide} wide");
                        }
                    }
                }
            }
        }
        for at in 0..6 {
            w.routes.choice = (0, at);
            for words in w.route_help() {
                let wide = letters::width(Face::Plain, words, 19.0);
                assert!(CARD.x + 32.0 + wide < done_button().x - 10.0, "{words}");
            }
        }
    }

    #[test]
    fn a_blank_turns_through_all_it_can_say_and_back() {
        let mut w = World::new(
            1,
            Tuning {
                start: "routes".into(),
                ..Tuning::default()
            },
        );
        for blank in w.route_blanks(0) {
            let was = w.pups[0].clone();
            w.turn_route(0, blank, 1);
            assert_ne!(w.pups[0], was, "{blank:?}");
            assert_ne!(w.pups[0].route.from, w.pups[0].route.to);
            for _ in 0..11 {
                w.turn_route(0, blank, 1);
                w.check_pups().unwrap();
            }
        }
    }
}
