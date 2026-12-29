//! Water by pipe, on the planet with no pond. The pump over the one well lifts water into the
//! tower by itself. At the head of every row stands a tap: the farmer takes the end of a hose
//! at the tower and walks it to one, and from then on that row waters itself out of the tower.
//! A hose only stretches so far, so the far rows are reached from tap to tap. More rows drink
//! more, and a larger wheel makes the pump quicker.

use crate::lab::Quirk;
use crate::planet::*;
use crate::plots::{FLAGS, OWN};
use crate::{Event, Left, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};
use std::sync::OnceLock;

/// Where a hose or a pipe begins that begins at the tower.
pub const TOWER: u8 = 255;
/// How many tiles of the long row one tap waters.
const STRETCH: usize = 8;
/// The pipes keep to a net of squares this wide.
const CELL: f32 = 24.0;
/// How near a tap the farmer's hands are on it.
const NEAR: f32 = 46.0;
/// The reel of hose beside the tower, from its foot.
pub const REEL: Vec2 = vec2(76.0, 6.0);
/// The pump's wheel, from the well.
pub const WHEEL: Vec2 = vec2(112.0, 0.0);
/// How many wheels there are: the one it came with, and those to buy.
pub const WHEELS: usize = 4;

/// A tap, and the tiles that hang on it: none where a field of the farmer's own would be, and
/// is not.
#[derive(Clone, Debug, PartialEq)]
pub struct Tap {
    pub at: Vec2,
    /// 1 if its spout looks right.
    pub face: f32,
    pub tiles: Vec<usize>,
}

/// A row that is hooked up: which tap, and what its pipe comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pipe {
    pub tap: u8,
    pub from: u8,
}

/// The way of a pipe: its corners, told from where it begins on the map.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub way: Vec<Vec2>,
    /// How the hose lay as it was let go of, and seconds since: it snaps straight.
    pub lay: Vec<Vec2>,
    pub age: f32,
}

/// The hose in the farmer's hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hose {
    pub from: u8,
    /// How it lies, told from where it begins, the hand's end last.
    pub trail: Vec<Vec2>,
    /// How near it is to its whole length, 0 to 1.
    pub taut: f32,
}

/// What a save keeps of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Works {
    /// What is in the tower: so many tiles' waterings.
    pub level: f32,
    /// How many larger wheels the pump has had.
    pub wheel: u32,
    pub laid: Vec<Pipe>,
    /// Nobody sits on the spring under the planet any more, and how full the lake over it is, 0 to 1.
    pub spring: bool,
    pub lake: f32,
}

/// All of it, with what is worked out from that and what is in hand.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Water {
    pub works: Works,
    pub runs: Vec<Run>,
    pub hose: Option<Hose>,
}

/// To the net of squares the pipes keep to.
fn on_net(at: Vec2) -> Vec2 {
    vec2((at.x / CELL).round() * CELL, (at.y / CELL).round() * CELL)
}

/// Where the tap of a field of the farmer's own stands: at the head of its row.
fn own_tap(head: Vec2) -> Vec2 {
    on_net(head + vec2(-T, 6.0))
}

/// The taps a planet came with: one for each row of both fields, and one for each stretch of the long
/// row. There are none where there are ponds.
pub fn taps(map: &'static Places) -> &'static [Tap] {
    static ALL: OnceLock<Vec<Tap>> = OnceLock::new();
    let Some(well) = map.well else { return &[] };
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        for (f, field) in map.fields.iter().enumerate() {
            // at the end that looks at the tower
            let left = field.x < well.tower.x;
            let middle = field.x + (COLS as f32 - 1.0) * T / 2.0;
            let far = COLS as f32 * T / 2.0 + 24.0;
            for row in 0..ROWS {
                let first = f * PLOT + row * COLS;
                let at = vec2(
                    middle + if left { far } else { -far },
                    field.y + row as f32 * ROW_PITCH + 6.0,
                );
                out.push(Tap {
                    at: on_net(at),
                    face: if left { -1.0 } else { 1.0 },
                    tiles: (first..first + COLS).collect(),
                });
            }
        }
        for k in 0..map.ring() / STRETCH {
            let first = PLOT * 2 + k * STRETCH;
            let x = (k * STRETCH) as f32 * T + STRETCH as f32 * T / 2.0;
            out.push(Tap {
                at: on_net(vec2(x, RING_Y - 46.0)),
                face: 1.0,
                tiles: (first..first + STRETCH).collect(),
            });
        }
        out
    })
}

impl World {
    /// Every tap, by its number: those the planet came with, and one for each flag of the
    /// farmer's own fields, as far as there are any.
    pub fn taps(&self) -> Vec<Tap> {
        let mut out = taps(self.map()).to_vec();
        if self.map().well.is_some() {
            let last = self.own_fields().last().map_or(OWN, |field| field + 1);
            for field in OWN..last {
                out.push(Tap {
                    at: self.head_of(field).map_or(Vec2::ZERO, own_tap),
                    face: 1.0,
                    tiles: self.tiles_of(field).collect(),
                });
            }
        }
        out
    }

    /// The numbers of the taps there are now.
    pub fn tap_ids(&self) -> Vec<u8> {
        let first = taps(self.map()).len() as u8;
        let own = self.own_fields();
        let own = own.iter().map(|field| first + field - OWN);
        let own = own.filter(|_| self.map().well.is_some());
        (0..first).chain(own).collect()
    }

    /// The field of the farmer's own that a tap waters.
    fn own_of(&self, tap: u8) -> Option<u8> {
        let k = usize::from(tap).checked_sub(taps(self.map()).len())?;
        (k < FLAGS && self.map().well.is_some()).then_some(OWN + k as u8)
    }

    /// Two fields have become one: the pipe that led to the other leads to it now, unless it has
    /// one.
    pub(crate) fn taps_join(&mut self, field: u8, other: u8) {
        let first = taps(self.map()).len() as u8;
        let [to, from] = [field, other].map(|f| first + f - OWN);
        let laid = &mut self.water.works.laid;
        if laid.iter().any(|p| p.tap == to) {
            return;
        }
        for pipe in laid {
            for tap in [&mut pipe.tap, &mut pipe.from] {
                if *tap == from {
                    *tap = to;
                }
            }
        }
    }

    /// The farmer's own fields have changed: a tap whose field is gone goes with it, and the
    /// pipes find their way to where the others stand now.
    pub(crate) fn pipes_follow(&mut self) {
        let there = self.tap_ids();
        let laid = &mut self.water.works.laid;
        if !laid
            .iter()
            .any(|p| usize::from(p.tap) >= taps(map(self.planet)).len())
        {
            return;
        }
        while let Some(i) = laid.iter().position(|p| !there.contains(&p.tap)) {
            // what went on from there now comes from where it came from
            let gone = laid.remove(i);
            self.water.runs.remove(i);
            for pipe in laid.iter_mut().filter(|p| p.from == gone.tap) {
                pipe.from = gone.from;
            }
        }
        if (self.water.hose.as_ref()).is_some_and(|h| h.from != TOWER && !there.contains(&h.from)) {
            self.water.hose = None;
        }
        // one after another, as they were laid
        let laid = std::mem::take(&mut self.water.works.laid);
        let runs = std::mem::take(&mut self.water.runs);
        for (pipe, run) in laid.into_iter().zip(runs) {
            self.water.works.laid.push(pipe);
            let way = self.way_of(pipe);
            self.water.runs.push(Run { way, ..run });
        }
    }

    pub fn is_laid(&self, tap: usize) -> bool {
        self.water.works.laid.iter().any(|p| p.tap as usize == tap)
    }

    /// Whether a tile is on a pipe that has water, so nobody else needs to bring it any.
    pub fn is_piped(&self, tile: usize) -> bool {
        self.water.works.level >= 1.0
            && self
                .water
                .works
                .laid
                .iter()
                .any(|p| self.hangs_on(tile, p.tap))
    }

    fn hangs_on(&self, tile: usize, tap: u8) -> bool {
        match self.own_of(tap) {
            Some(field) => self.plot(tile).is_some_and(|plot| plot.field == field),
            None => taps(self.map())
                .get(usize::from(tap))
                .is_some_and(|t| t.tiles.contains(&tile)),
        }
    }

    /// How many waterings the tower holds.
    pub fn tower_full(&self) -> f32 {
        self.level_of(self.water.works.level)
    }

    fn level_of(&self, level: f32) -> f32 {
        (level / self.tuning.tower_holds).clamp(0.0, 1.0)
    }

    /// How many waterings the pump lifts in a second.
    pub fn pump_lifts(&self) -> f32 {
        let spring = if self.water.works.spring {
            self.tuning.spring
        } else {
            0.0
        };
        self.tuning.pump[(self.water.works.wheel as usize).min(WHEELS - 1)] + spring
    }

    /// How full the lake is that was dry, 0 to 1.
    pub fn lake(&self) -> f32 {
        self.water.works.lake
    }

    /// The cogs for the next larger wheel, if there is one.
    pub fn next_wheel(&self) -> Option<u32> {
        self.map().well?;
        (self.tuning.wheels.get(self.water.works.wheel as usize)).copied()
    }

    /// Where a pipe or a hose begins.
    pub fn source(&self, from: u8) -> Vec2 {
        let tower = || self.map().well.map_or(HOME, |w| on_net(w.tower));
        match self.own_of(from) {
            Some(field) if from != TOWER => self.head_of(field).map_or_else(tower, own_tap),
            _ => (taps(self.map()).get(from as usize)).map_or_else(tower, |tap| tap.at),
        }
    }

    /// Where the farmer takes hold of it.
    fn handle(&self, from: u8) -> Vec2 {
        match (from, self.map().well) {
            (TOWER, Some(well)) => well.tower + REEL,
            _ => self.source(from),
        }
    }

    /// How far a hose reaches.
    pub fn hose_reach(&self) -> f32 {
        self.tuning.hose * T
    }

    /// Whether a hose from there gets to a tap that has none yet.
    fn leads_on(&self, from: u8) -> bool {
        let (at, reach) = (self.source(from), self.hose_reach() - NEAR * 0.5);
        (self.tap_ids().into_iter())
            .any(|i| !self.is_laid(i.into()) && self.globe().distance(at, self.source(i)) < reach)
    }

    /// The tap the hose in hand would go on, from a place.
    pub(crate) fn tap_at_hand(&self, from: Vec2) -> Option<u8> {
        let far = |i: u8| self.globe().distance(from, self.source(i));
        (self.tap_ids().into_iter())
            .filter(|&i| !self.is_laid(i.into()) && far(i) < NEAR)
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    /// Where the farmer could take a hose, from a place: at the reel, or at a tap that has water.
    pub(crate) fn hose_at_hand(&self, from: Vec2) -> Option<u8> {
        self.map().well?;
        let far = |at: Vec2| self.globe().distance(from, at);
        if far(self.handle(TOWER)) < NEAR && self.leads_on(TOWER) {
            return Some(TOWER);
        }
        (self.tap_ids().into_iter()).find(|&i| {
            self.is_laid(i as usize) && far(self.source(i)) < NEAR * 0.8 && self.leads_on(i)
        })
    }

    /// Whether the farmer is back where the hose in hand began.
    pub(crate) fn by_its_start(&self, from: Vec2) -> bool {
        (self.water.hose.as_ref())
            .is_some_and(|h| self.globe().distance(from, self.handle(h.from)) < NEAR)
    }

    /// The nearest tap that wants a pipe, for the lesson that points at it.
    pub fn next_tap(&self) -> Option<Vec2> {
        let from = self.farmer.pos;
        let start = self.water.hose.as_ref().map(|h| self.source(h.from));
        let far = |at: Vec2| self.globe().distance(from, at);
        let reach = self.hose_reach() - NEAR * 0.5;
        (self.tap_ids().into_iter())
            .filter(|&i| !self.is_laid(i.into()))
            .map(|i| self.source(i))
            .filter(|&tap| start.is_none_or(|at| self.globe().distance(at, tap) < reach))
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    /// Water for a can or a robot, out of the pond, the well or the tower: only the tower holds
    /// so much and no more.
    pub(crate) fn draw_from(&mut self, spot: usize, n: u32) -> u32 {
        if self.map().well.is_none() || spot != 1 {
            return n;
        }
        let n = n.min(self.water.works.level as u32);
        self.water.works.level -= n as f32;
        n
    }

    /// Where a robot told to go to one of the two gets its water: at the well while the tower
    /// is dry. On the farmer's own planet the soil may be anywhere, so the first of the two is
    /// whichever pond is nearest to it.
    pub(crate) fn fills_at(&self, spot: u8, from: Vec2) -> usize {
        if self.planet == crate::planet::YOURS {
            let ponds = self.map().ponds;
            let far = |&i: &usize| self.globe().distance(from, ponds[i].0);
            let nearest = (0..ponds.len()).min_by(|a, b| far(a).total_cmp(&far(b)));
            return if spot == 0 { nearest.unwrap_or(0) } else { 0 };
        }
        if self.map().well.is_some() && self.water.works.level < 1.0 {
            0
        } else {
            spot.into()
        }
    }

    pub(crate) fn take_hose(&mut self, from: u8, events: &mut Vec<Event>) {
        self.water.hose = Some(Hose {
            from,
            trail: vec![Vec2::ZERO],
            taut: 0.0,
        });
        let at = self.farmer.pos;
        events.push(Event::HoseTaken { x: at.x, y: at.y });
    }

    pub(crate) fn drop_hose(&mut self, events: &mut Vec<Event>) {
        if self.water.hose.take().is_some() {
            let at = self.farmer.pos;
            events.push(Event::HoseDropped { x: at.x, y: at.y });
        }
    }

    /// The hose in hand goes on a tap, and finds itself a tidy way there.
    pub(crate) fn lay_pipe(&mut self, tap: u8, events: &mut Vec<Event>) {
        let Some(hose) = self.water.hose.take() else {
            return;
        };
        let pipe = Pipe {
            tap,
            from: hose.from,
        };
        self.water.works.laid.push(pipe);
        let way = self.way_of(pipe);
        self.water.runs.push(Run {
            way,
            lay: hose.trail,
            age: 0.0,
        });
        let at = self.source(tap);
        self.splash(at + vec2(0.0, -14.0), 0.3);
        self.stars(at + vec2(0.0, -26.0), 6, 0.1);
        events.push(Event::PipeLaid {
            tap: tap.into(),
            x: at.x,
            y: at.y,
        });
        if self.water.works.laid.len() == self.tap_ids().len() {
            events.push(Event::AllPiped);
        }
    }

    pub(crate) fn buy_wheel(&mut self, events: &mut Vec<Event>) {
        let Some(cogs) = self.next_wheel().filter(|&n| n <= self.town.cogs) else {
            return;
        };
        self.town.cogs -= cogs;
        self.water.works.wheel += 1;
        if let Some(well) = self.map().well {
            self.stars(well.pump + WHEEL + vec2(0.0, -34.0), 8, 0.0);
        }
        events.push(Event::Wheeled {
            n: self.water.works.wheel,
        });
    }

    /// One step of the pump and of every tap.
    pub(crate) fn step_water(&mut self, events: &mut Vec<Event>) {
        if !self.afar {
            for run in &mut self.water.runs {
                run.age = (run.age + DT).min(crate::looks::LONG);
            }
        }
        if self.map().well.is_none() {
            return;
        }
        let holds = self.tuning.tower_holds;
        let lifts = self.pump_lifts() * DT;
        let works = &mut self.water.works;
        works.level = (works.level + lifts).min(holds);
        if works.spring && works.lake < 1.0 {
            works.lake = (works.lake + DT / self.tuning.lake_fills).min(1.0);
            if works.lake >= 1.0 && !self.afar {
                events.push(Event::LakeFull);
            }
        }
        // each tap lets water into its row plant by plant, so it runs along it
        for i in 0..self.water.works.laid.len() {
            let tap = self.water.works.laid[i].tap;
            if !(self.steps + u32::from(tap) * 5).is_multiple_of(12) {
                continue;
            }
            if self.water.works.level < 1.0 {
                break;
            }
            let low = self.tuning.wet * 0.4;
            let mut dry: Vec<usize> = (0..self.tiles.len())
                .filter(|&t| {
                    self.tiles[t].thirsty() && self.tiles[t].wet < low && self.hangs_on(t, tap)
                })
                .collect();
            dry.sort_by(|&a, &b| self.tiles[a].wet.total_cmp(&self.tiles[b].wet));
            // a field of the farmer's own has a tap as wide as it is large
            let wide = (self.own_of(tap)).map_or(1, |f| self.tiles_of(f).count().div_ceil(STRETCH));
            dry.truncate(wide.min(self.water.works.level as usize));
            for tile in dry {
                self.water.works.level -= 1.0;
                self.tiles[tile].wet = self.stays_wet();
                let at = self.tile_at(tile);
                self.splash(at, 0.0);
            }
        }
        if !self.afar {
            self.step_hose();
        }
    }

    /// The hose in hand trails after the farmer, and pulls straight where it can.
    fn step_hose(&mut self) {
        let Some(mut hose) = self.water.hose.take() else {
            return;
        };
        let wrap = self.globe();
        let start = self.source(hose.from);
        let reach = self.hose_reach();
        let mut end = wrap.delta(start, self.farmer.pos);
        // at its whole length it holds the farmer back
        if end.length() > reach {
            end = end.normalized() * reach;
            self.farmer.pos = wrap.norm(start + end);
        }
        let hand = end + vec2(0.0, -30.0);
        hose.taut = ((end.length() / reach - 0.75) * 4.0).clamp(0.0, 1.0);
        let trail = &mut hose.trail;
        if trail.len() > 1 {
            trail.pop();
        }
        if trail.last().is_none_or(|last| last.distance(end) > 16.0) {
            trail.push(end);
        }
        for i in 1..trail.len().max(1) - 1 {
            let middle = (trail[i - 1] + trail[i + 1]) * 0.5;
            trail[i] = trail[i] + (middle - trail[i]) * (0.03 + hose.taut * 0.2);
        }
        let mut i = 1;
        while i + 1 < trail.len() {
            if trail[i].distance(trail[i - 1]) < 8.0 {
                trail.remove(i);
            } else {
                i += 1;
            }
        }
        trail.push(hand);
        self.water.hose = Some(hose);
    }

    /// The pipes of a save, or of a farm come back to.
    pub(crate) fn take_works(&mut self, works: Works) {
        self.water = Water {
            works: Works {
                laid: Vec::new(),
                ..works
            },
            ..Water::default()
        };
        for pipe in works.laid {
            // one after another, so each finds the others where they were
            self.water.works.laid.push(pipe);
            let way = self.way_of(pipe);
            self.water.runs.push(Run {
                way,
                lay: Vec::new(),
                age: crate::looks::LONG,
            });
        }
    }

    /// What must hold of the pipes.
    pub(crate) fn check_water(&self) -> Result<(), String> {
        let farms = std::iter::once((self.planet, &self.water.works));
        for (planet, works) in farms.chain(self.away.iter().map(|l: &Left| (l.planet, &l.water))) {
            let own = if map(planet).well.is_some() { FLAGS } else { 0 };
            let all = taps(map(planet)).len() + own;
            let mut seen: Vec<u8> = Vec::new();
            for pipe in &works.laid {
                let from = pipe.from == TOWER || seen.contains(&pipe.from);
                if pipe.tap as usize >= all || seen.contains(&pipe.tap) || !from {
                    return Err(format!("{pipe:?} on planet {planet}, after {seen:?}"));
                }
                seen.push(pipe.tap);
            }
            if !(0.0..1e4).contains(&works.level)
                || !(0.0..=1.0).contains(&works.lake)
                || works.wheel as usize >= WHEELS
            {
                return Err(format!("the tower and the pump are {works:?}"));
            }
        }
        if self.water.runs.len() != self.water.works.laid.len() {
            return Err(format!("{} ways for the pipes", self.water.runs.len()));
        }
        Ok(())
    }

    /// The tidiest way for a pipe: along the net, round the beds and all that stands about,
    /// with few corners, and beside no pipe that it can join. Its corners, from its start.
    fn way_of(&self, pipe: Pipe) -> Vec<Vec2> {
        let (from, to) = (self.source(pipe.from), self.source(pipe.tap));
        let wrap = self.globe();
        let goal = wrap.delta(from, to);
        let goal = (
            (goal.x / CELL).round() as i32,
            (goal.y / CELL).round() as i32,
        );
        let start = (0, 0);
        let map = self.map();
        let place = |(i, j): (i32, i32)| from + vec2(i as f32, j as f32) * CELL;
        // where pipes lie already
        let key = |at: Vec2| {
            let at = wrap.norm(at + vec2(1.0, 1.0));
            ((at.x / CELL) as i32, (at.y / CELL) as i32)
        };
        let mut taken: BTreeSet<(i32, i32)> = BTreeSet::new();
        for (run, pipe) in self.water.runs.iter().zip(&self.water.works.laid) {
            let base = self.source(pipe.from);
            for pair in run.way.windows(2) {
                let n = (pair[0].distance(pair[1]) / CELL).round().max(1.0);
                for k in 0..=n as u32 {
                    let at = pair[0] + (pair[1] - pair[0]) * (k as f32 / n);
                    taken.insert(key(base + at));
                }
            }
        }
        let near =
            |c: (i32, i32), d: (i32, i32), n: i32| (c.0 - d.0).abs() + (c.1 - d.1).abs() <= n;
        let shut = |c: (i32, i32)| {
            if near(c, goal, 0) || near(c, start, 2) {
                return false;
            }
            let at = wrap.norm(place(c));
            let bed = map.fields.iter().any(|f| {
                at.x > f.x - T / 2.0 - 20.0
                    && at.x < f.x + (COLS as f32 - 0.5) * T + 20.0
                    && at.y > f.y - 36.0
                    && at.y < f.y + ROW_PITCH * 2.0 + 38.0
            }) || (at.y - RING_Y).abs() < 36.0;
            bed || map.blocks().iter().any(|&(middle, r)| {
                let e = wrap.delta(middle, at);
                vec2(e.x / (r.x + 12.0), e.y / (r.y + 12.0)).length() < 1.0
            })
        };
        const WAYS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        const SIDE: i32 = 64;
        let slot = |c: (i32, i32), way: usize| {
            ((c.1 + SIDE) * (2 * SIDE + 1) + c.0 + SIDE) as usize * 4 + way
        };
        let mut best = vec![u32::MAX; ((2 * SIDE + 1) * (2 * SIDE + 1) * 4) as usize];
        // each place is asked about many times, and costs a good deal to look at
        let mut known: Vec<Option<bool>> = vec![None; best.len() / 4];
        let mut shut = |c: (i32, i32)| *known[slot(c, 0) / 4].get_or_insert_with(|| shut(c));
        let mut back = vec![usize::MAX; best.len()];
        let mut open = BinaryHeap::new();
        for way in 0..4 {
            best[slot(start, way)] = 0;
            open.push(Reverse((0u32, start, way)));
        }
        let mut found = None;
        while let Some(Reverse((cost, at, way))) = open.pop() {
            if cost > best[slot(at, way)] {
                continue;
            }
            if at == goal {
                found = Some((at, way));
                break;
            }
            for (next, &(dx, dy)) in WAYS.iter().enumerate() {
                let to = (at.0 + dx, at.1 + dy);
                if next == (way + 2) % 4 || to.0.abs() >= SIDE || to.1.abs() >= SIDE || shut(to) {
                    continue;
                }
                let step = if taken.contains(&key(place(to))) {
                    4
                } else {
                    10
                };
                let turn = if next == way { 0 } else { 14 };
                let cost = cost + step + turn;
                if cost < best[slot(to, next)] {
                    best[slot(to, next)] = cost;
                    back[slot(to, next)] = slot(at, way);
                    open.push(Reverse((cost, to, next)));
                }
            }
        }
        let cell = |s: usize| {
            let c = (s / 4) as i32;
            (c % (2 * SIDE + 1) - SIDE, c / (2 * SIDE + 1) - SIDE)
        };
        let Some((at, way)) = found else {
            // nothing for it but straight there
            return vec![Vec2::ZERO, wrap.delta(from, to)];
        };
        let mut cells = vec![at];
        let mut s = slot(at, way);
        while back[s] != usize::MAX {
            s = back[s];
            cells.push(cell(s));
        }
        cells.reverse();
        // only the corners
        let mut out: Vec<Vec2> = Vec::new();
        for (i, &c) in cells.iter().enumerate() {
            let straight = i > 0 && i + 1 < cells.len() && {
                let (a, b) = (cells[i - 1], cells[i + 1]);
                (c.0 - a.0, c.1 - a.1) == (b.0 - c.0, b.1 - c.1)
            };
            if !straight {
                out.push(vec2(c.0 as f32, c.1 as f32) * CELL);
            }
        }
        out
    }

    /// How much longer a watering lasts a crop for what it is.
    pub(crate) fn holds_water(&self, tile: &crate::Tile) -> f32 {
        let own = match tile.crop {
            // it drinks for two
            Some(crate::Crop::Stalk | crate::Crop::Tip) => 0.5,
            // it keeps a store of its own
            Some(crate::Crop::Bulb) => self.tuning.bulb_keeps,
            _ => 1.0,
        };
        if tile.quirks.has(Quirk::Thrifty) && tile.crop.is_some() {
            own * self.tuning.thrifty
        } else {
            own
        }
    }
}
