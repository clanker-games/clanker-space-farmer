//! The page before a flight that asks who stays: the robots who come along stand by the rocket,
//! above, and those who stay on their farm, below. It comes by itself before the first flight
//! from each farm, and after that from the star map. Whoever stays belongs to that farm until
//! the farmer takes them along again.

use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art::Rocket;
use crate::planet::*;
use crate::robot_art::{Kind, Pose};
use crate::{Event, Fares, Left, Robot, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// The page while it is open.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Staying {
    /// What is chosen: 0 for everybody at once, and then each robot.
    pub at: u32,
    /// Steps since each robot last changed sides.
    pub since: Vec<u32>,
}

/// Who stays, in one press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    AllCome,
    OneOfEach,
    AllStay,
}

impl Split {
    pub const ALL: [Split; 3] = [Split::AllCome, Split::OneOfEach, Split::AllStay];

    fn says(self) -> [&'static str; 2] {
        match self {
            Split::AllCome => ["Everybody", "comes along"],
            Split::OneOfEach => ["One for each", "job stays"],
            Split::AllStay => ["Everybody", "stays"],
        }
    }
}

/// The jobs a farm has, in the order a crop meets them.
const JOBS: [Kind; 4] = [Kind::Planter, Kind::Waterer, Kind::Picker, Kind::Hauler];

/// Steps a robot is in the air from one side to the other.
const HOP: u32 = 24;

const UP: f32 = 262.0;
const DOWN: f32 = 470.0;
const FIRST: f32 = 236.0;
const LAST: f32 = 1244.0;

/// The middle of a robot's column.
fn column(i: usize, n: usize) -> f32 {
    let step = ((LAST - FIRST) / n.max(1) as f32).min(128.0);
    (FIRST + LAST) / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * step
}

fn wide(n: usize) -> f32 {
    ((LAST - FIRST) / n.max(1) as f32).min(128.0)
}

/// Where a press moves a robot from one side to the other.
pub fn stay_place(i: usize, n: usize) -> Rect {
    Rect::new(
        column(i, n) - wide(n) / 2.0,
        UP - 118.0,
        wide(n),
        DOWN - UP + 160.0,
    )
}

/// One of the three ways to split them at once.
pub fn stay_split(i: usize) -> Rect {
    Rect::new(28.0, 178.0 + i as f32 * 108.0, 176.0, 74.0)
}

pub fn stay_go() -> Rect {
    Rect::new(1052.0, 552.0, 192.0, 50.0)
}

fn back_button() -> Rect {
    Rect::new(908.0, 552.0, 132.0, 50.0)
}

impl World {
    /// Whether this farm's robots were ever asked who stays, or there is nobody to ask.
    pub(crate) fn has_asked(&self) -> bool {
        self.robots.is_empty() || self.asked & (1 << nth(self.planet)) != 0
    }

    /// How many of the robots the farmer built and takes along find no light on another farm.
    pub fn too_many_for(&self, planet: u32) -> usize {
        let there = (self.away.iter().filter(|l| l.planet == planet)).flat_map(|l| &l.robots);
        let come = self.robots.iter().filter(|r| !r.stays);
        let built = there.chain(come).filter(|r| r.made.is_some()).count();
        built.saturating_sub(self.most_built(planet) as usize)
    }

    pub(crate) fn open_stay(&mut self, events: &mut Vec<Event>) {
        self.asked |= 1 << nth(self.planet);
        self.staying = Some(Staying {
            at: 1,
            since: vec![1000; self.robots.len()],
        });
        self.go(Scene::Stay);
        events.push(Event::PanelOpened);
    }

    /// Who would stay by one of the three ways.
    fn split(&self, split: Split) -> Vec<bool> {
        let first = |i: usize, r: &Robot| !self.robots[..i].iter().any(|o| o.kind == r.kind);
        let each = self.robots.iter().enumerate();
        each.map(|(i, r)| match split {
            Split::AllCome => false,
            Split::OneOfEach => first(i, r),
            Split::AllStay => true,
        })
        .collect()
    }

    /// The way they are split now, if it is one of the three.
    pub fn split_now(&self) -> Option<Split> {
        let now: Vec<bool> = self.robots.iter().map(|r| r.stays).collect();
        // with one of each there is, all of them staying is the plainer word for it
        [Split::AllCome, Split::AllStay, Split::OneOfEach]
            .into_iter()
            .find(|&s| self.split(s) == now)
    }

    fn set_stays(&mut self, i: usize, stays: bool, events: &mut Vec<Event>) {
        if self.robots[i].stays == stays {
            return;
        }
        self.robots[i].stays = stays;
        if let Some(page) = &mut self.staying {
            page.since[i] = 0;
        }
        events.push(Event::Turned);
    }

    fn split_so(&mut self, split: Split, events: &mut Vec<Event>) {
        for (i, stays) in self.split(split).into_iter().enumerate() {
            self.set_stays(i, stays, events);
        }
    }

    pub(crate) fn step_stay(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let n = self.robots.len();
        let Some(page) = self.staying.as_mut().filter(|p| p.since.len() == n) else {
            self.staying = None;
            self.go(Scene::Stars);
            return;
        };
        for since in &mut page.since {
            *since = since.saturating_add(1);
        }
        let was = page.at;
        let places = n as u32 + 1;
        if pressed.right {
            page.at = (page.at + 1) % places;
        } else if pressed.left {
            page.at = (page.at + places - 1) % places;
        }
        let at = page.at;
        let way = i32::from(pressed.down) - i32::from(pressed.up);
        if way != 0 && at > 0 {
            self.set_stays(at as usize - 1, way > 0, events);
        } else if way != 0 {
            let now = self.split_now();
            let k = Split::ALL.iter().position(|&s| Some(s) == now);
            // from a split of the farmer's own, either end is one press away
            let k = match k {
                Some(k) => (k as i32 + way).clamp(0, 2),
                None => 1 + way,
            };
            self.split_so(Split::ALL[k as usize], events);
        }
        let mut goes = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && pressed.mouse_left
        {
            let at = vec2(x as f32, y as f32);
            if stay_go().contains(at) {
                goes = true;
            } else if back_button().contains(at) {
                leaves = true;
            } else if let Some(k) = (0..3).find(|&k| stay_split(k).contains(at)) {
                self.choose_there(0);
                self.split_so(Split::ALL[k], events);
            } else if let Some(i) = (0..n).find(|&i| stay_place(i, n).contains(at)) {
                self.choose_there(i as u32 + 1);
                self.set_stays(i, !self.robots[i].stays, events);
            }
        }
        if self.staying.as_ref().is_some_and(|p| p.at != was) {
            events.push(Event::Chose);
        }
        if self.scene_age < 10 || !(goes || leaves) {
            return;
        }
        let to = self.stars.as_ref().map(|s| s.to);
        if goes && to.is_some_and(|to| self.too_many_for(to) > 0) {
            events.push(Event::Refused);
            return;
        }
        self.staying = None;
        self.go(Scene::Stars);
        if goes {
            self.lift_off(events);
        } else {
            events.push(Event::Chose);
        }
    }

    fn choose_there(&mut self, at: u32) {
        if let Some(page) = &mut self.staying {
            page.at = at;
        }
    }

    /// Whether every row that waters itself leaves nothing for a waterer.
    fn all_piped(&self) -> bool {
        let taps = self.tap_ids().len();
        taps > 0 && self.water.works.laid.len() == taps
    }

    /// Whether a job is seen to by those who stay.
    fn seen_to(&self, job: Kind) -> bool {
        job == Kind::Waterer && self.all_piped()
            || self.robots.iter().any(|r| r.stays && r.kind == job)
    }

    /// What becomes of the farm with those who stay.
    pub fn stay_says(&self) -> &'static str {
        if !self.robots.iter().any(|r| r.stays) {
            return "Nobody stays: what grows here gets ripe, and waits for you.";
        }
        let lacks = |job| !self.seen_to(job);
        if JOBS.into_iter().all(|job| self.seen_to(job)) {
            "Every job is seen to. This farm works on while you're away."
        } else if lacks(Kind::Picker) {
            "Nobody picks, so ripe crops wait for you."
        } else if lacks(Kind::Hauler) {
            "Nobody hauls: once the crates are full, it all stops."
        } else if lacks(Kind::Waterer) {
            if self.crops().iter().all(|c| c.drinks()) {
                "Nobody waters, so nothing grows for long."
            } else {
                "Nobody waters, so only what never drinks goes on growing."
            }
        } else {
            "Nobody plants: only what drops its own seed comes back."
        }
    }
}

/// That more robots come along than there is light for.
fn no_light(w: &World, to: u32, n: usize) -> String {
    let (name, most) = (planet_name(to), w.most_built(to));
    format!("{name} has light for {most} robots you built, so {n} more must stay here.")
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let (Some(page), Some(s)) = (&w.staying, &w.stars) else {
        return;
    };
    crate::launch::stars(&mut p, w.clock as f32 * 0.08);
    let land = crate::view::land_of(w.planet);
    // the farm's own ground, round as its planet is
    p.tag("ground", 0).sh1(
        land.ground,
        5.0,
        ell_n(740.0, 1130.0, 1080.0, 744.0, 0.0, 96),
    );
    p.fill(land.dim, &ell_n(740.0, 1240.0, 1060.0, 720.0, 0.0, 96));
    for i in 0..7 {
        let x = 180.0 + i as f32 * 182.0;
        let y = 440.0 + ((x - 740.0) / 100.0) * ((x - 740.0) / 100.0) * 3.4;
        p.fill(land.path, &ell(x, y + 58.0, 15.0, 6.0));
    }
    // the way aboard
    p.tag("deck", 0).sh1(
        STEEL,
        3.6,
        rr(FIRST - 24.0, UP - 2.0, LAST - FIRST + 48.0, 22.0, 11.0),
    );
    p.fill(
        CREAM,
        &rr(FIRST - 12.0, UP + 2.0, LAST - FIRST + 24.0, 6.0, 3.0),
    );
    letters::inked(
        p.d,
        Face::Loud,
        740.0,
        58.0,
        42.0,
        GOLD_L,
        6.0,
        &format!("Who stays on {}?", planet_name(w.planet)),
    );
    label(
        &mut p,
        UP - 148.0,
        &format!("Coming along to {}", planet_name(s.to)),
    );
    label(
        &mut p,
        DOWN - 128.0,
        &format!("Staying on {}", planet_name(w.planet)),
    );
    p.tag("rocket", 0).at(116.0, 148.0, 0.0, 0.42, 0.42, |p| {
        crate::place_art::rocket(
            p,
            &Rocket {
                ready: true,
                aboard: Some(w.crops()[0]),
                ..Rocket::STILL
            },
        )
    });
    splits(w, &mut p, page);
    let n = w.robots.len();
    for i in 0..n {
        robot(w, &mut p, page, i, n);
    }
    foot(w, &mut p, s);
}

fn label(p: &mut Pen, y: f32, words: &str) {
    let wide = letters::width(Face::Plain, words, 21.0) + 32.0;
    p.tag("label", y as u32)
        .sh1(CREAM, 2.6, rr(740.0 - wide / 2.0, y, wide, 34.0, 13.0));
    letters::centered(p.d, Face::Plain, 740.0, y + 24.0, 21.0, INK, words);
}

fn splits(w: &World, p: &mut Pen, page: &Staying) {
    let now = w.split_now();
    for (i, split) in Split::ALL.into_iter().enumerate() {
        let at = stay_split(i);
        p.tag("split", i as u32);
        if page.at == 0 {
            p.sh1(
                GOLD,
                2.6,
                rr(at.x - 5.0, at.y - 5.0, at.w + 10.0, at.h + 10.0, 20.0),
            );
        }
        let on = now == Some(split);
        p.sh1(
            if on { TEAL_L } else { GLOVE },
            2.8,
            rr(at.x, at.y, at.w, at.h, 16.0),
        );
        for (k, words) in split.says().into_iter().enumerate() {
            let y = at.y + 32.0 + k as f32 * 26.0;
            letters::centered(p.d, Face::Plain, at.center().x, y, 21.0, INK, words);
        }
    }
}

fn robot(w: &World, p: &mut Pen, page: &Staying, i: usize, n: usize) {
    let r = &w.robots[i];
    let x = column(i, n);
    let since = page.since.get(i).copied().unwrap_or(1000);
    let u = (since as f32 / HOP as f32).min(1.0);
    let (from, to) = if r.stays { (UP, DOWN) } else { (DOWN, UP) };
    let hop = trig::sin(u * PI);
    let e = u * u * (3.0 - 2.0 * u);
    let y = from + (to - from) * e - hop * 46.0;
    let chosen = page.at as usize == i + 1;
    p.tag("robot", i as u32);
    if chosen {
        // a ring to stand in, and which way it can go
        p.sh1(GOLD, 2.8, ell(x, to + 2.0, 42.0, 12.0));
        let bob = trig::sin(w.clock as f32 * 0.12) * 3.0;
        let (tip, way) = if r.stays {
            (DOWN - 92.0 + bob, -1.0)
        } else {
            (UP + 52.0 + bob, 1.0)
        };
        p.sh1(
            GOLD,
            2.6,
            poly(&[
                (x - 13.0, tip - way * 10.0),
                (x + 13.0, tip - way * 10.0),
                (x, tip + way * 8.0),
            ]),
        );
    } else if u >= 1.0 {
        p.shadow(x, y + 2.0, 24.0, 6.0);
    }
    let pose = Pose {
        seed: i as u32,
        ..Pose::STILL
    };
    let k = match (&r.made, r.kind) {
        (Some(make), _) => (74.0 / crate::build_art::tall(make)).min(1.0),
        (None, Kind::Hauler) => 0.72,
        (None, _) => 0.95,
    };
    // drawn out long as it goes, and squashed as it lands
    let land = if u >= 1.0 {
        0.16 * (1.0 - ((since - HOP) as f32 / 9.0).min(1.0))
    } else {
        -0.12 * hop
    };
    p.at(x, y, 0.0, k * (1.0 + land), k * (1.0 - land), |p| {
        crate::view::figure(p, r, &pose)
    });
    let size = if wide(n) < 92.0 { 16.0 } else { 19.0 };
    let name_y = to + if r.stays { 31.0 } else { 39.0 };
    let mut words = vec![r.kind.name()];
    if let Some(make) = &r.made {
        words.insert(0, make.name());
    }
    if wide(n) < 70.0 && !chosen {
        // side by side there is no room for all their names
        words.clear();
    }
    for (k, words) in words.into_iter().enumerate() {
        letters::inked(
            p.d,
            Face::Plain,
            x,
            name_y + k as f32 * (size + 2.0),
            size,
            if k == 0 { GLOVE } else { GOLD_L },
            3.4,
            words,
        );
    }
}

fn foot(w: &World, p: &mut Pen, s: &crate::Stars) {
    p.tag("foot", 0)
        .sh1(CREAM, 3.4, rr(28.0, 540.0, 1224.0, 100.0, 20.0));
    let mut x = 48.0;
    for (i, job) in JOBS.into_iter().enumerate() {
        let word = ["Planting", "Watering", "Picking", "Hauling"][i];
        let there = w.robots.iter().filter(|r| r.stays && r.kind == job).count();
        let piped = job == Kind::Waterer && w.all_piped();
        let words = match there {
            0 if piped => format!("{word}: pipes"),
            0 => format!("{word}: nobody"),
            n => format!("{word}: {n}"),
        };
        let wide = letters::width(Face::Plain, &words, 20.0) + 28.0;
        let on = there > 0 || piped;
        p.tag("job", i as u32).sh1(
            if on { LEAF } else { GLOVE_S },
            2.2,
            rr(x, 551.0, wide, 36.0, 12.0),
        );
        let ink = if on { GLOVE } else { BROWN };
        letters::text(p.d, Face::Plain, x + 14.0, 576.0, 20.0, ink, &words);
        x += wide + 12.0;
    }
    match w.too_many_for(s.to) {
        0 => {
            letters::text(p.d, Face::Plain, 50.0, 621.0, 22.0, INK, w.stay_says());
        }
        n => {
            let words = no_light(w, s.to, n);
            letters::text(p.d, Face::Plain, 50.0, 621.0, 22.0, RED, &words);
        }
    }
    for (at, words, color, ink) in [
        (
            stay_go(),
            format!("{{a}} To {}", planet_name(s.to)),
            LEAF,
            GLOVE,
        ),
        (back_button(), "{b} Back".to_string(), GLOVE_S, INK),
    ] {
        p.sh1(color, 2.8, rr(at.x, at.y, at.w, at.h, 14.0));
        // the longest name still fits its button
        let size = 24.0f32.min(24.0 * (at.w - 20.0) / letters::width(Face::Plain, &words, 24.0));
        let y = at.center().y + 9.0;
        letters::centered(p.d, Face::Plain, at.center().x, y, size, ink, &words);
    }
    crate::hud::pill(
        p,
        640.0,
        "Arrows: whom, and up to come along or down to stay    {a} Fly",
    );
}

/// The farms the farmer is not on, in a corner of this one: a line for each that somebody stayed
/// on, with what came in there since, or what stops it.
pub fn chip(w: &World, p: &mut Pen) {
    let there = |l: &&Left| !matches!(w.fares(l), Fares::Alone);
    let mut farms: Vec<&Left> = w.away.iter().filter(there).collect();
    if farms.is_empty() {
        return;
    }
    // in one order, however they were left
    farms.sort_by_key(|l| l.planet);
    let wide = 154.0;
    let high = 10.0 + farms.len() as f32 * 30.0;
    let (x, y) = (1262.0 - wide, crate::pups_page::chip_top(w) - 10.0 - high);
    p.tag("farms", 0)
        .sh1(CREAM, 3.0, rr(x, y, wide, high, 14.0));
    for (k, left) in farms.into_iter().enumerate() {
        let y = y + 20.0 + k as f32 * 30.0;
        let how = w.fares(left);
        p.tag("farms", 1 + left.planet);
        let r = [8.0, 9.5, 12.0, 10.5, 10.0][nth(left.planet)];
        p.sh1(
            crate::view::land_of(left.planet).ground,
            2.0,
            ell(x + 21.0, y, r, r),
        );
        let (words, ink) = match how {
            Fares::Works => {
                let came: u32 = left.came_in().iter().sum();
                (format!("+{came}"), INK)
            }
            Fares::Full => ("Full!".into(), GOLD_S),
            _ => (how.says().to_string(), RED),
        };
        if how == Fares::Works {
            // a cog goes round as long as they work
            let turn = w.clock as f32 * 0.05;
            for n in 0..6 {
                let (s, co) = trig::sin_cos(turn + n as f32 * PI / 3.0);
                p.fill(INK, &ell(x + 134.0 + co * 7.0, y + s * 7.0, 3.0, 3.0));
            }
            p.sh1(GOLD, 1.8, ell(x + 134.0, y, 6.5, 6.5));
        }
        let size = 19.0f32.min(19.0 * 106.0 / letters::width(Face::Plain, &words, 19.0));
        letters::text(p.d, Face::Plain, x + 40.0, y + 6.5, size, ink, &words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tuning;

    /// Whoever stays, and however many there are, all that is said has its place.
    #[test]
    fn every_line_of_the_page_fits() {
        let mut w = World::new(
            1,
            Tuning {
                start: "crew".into(),
                ..Tuning::default()
            },
        );
        assert_eq!(w.robots.len(), 12);
        for i in 0..w.robots.len() {
            let at = stay_place(i, w.robots.len());
            assert!(at.x >= 204.0 && at.right() <= 1280.0, "{at:?}");
        }
        for who in 0..1u32 << 4 {
            for (i, r) in w.robots.iter_mut().enumerate() {
                r.stays = who & (1 << (r.kind as usize % 4)) != 0 && i > 3;
            }
            let wide = letters::width(Face::Plain, w.stay_says(), 22.0);
            assert!(wide < 840.0, "{} is {wide} wide", w.stay_says());
        }
        for to in 0..PLANETS as u32 {
            let wide = letters::width(Face::Plain, &no_light(&w, to, 16), 22.0);
            assert!(wide < 840.0, "{} is {wide} wide", no_light(&w, to, 16));
        }
    }
}
