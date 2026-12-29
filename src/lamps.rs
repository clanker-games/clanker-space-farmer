//! Light, on the planet where it is always night. A crop in the dark sleeps: it neither grows
//! nor dries, and nothing is lost by it. The farmer takes lamps from a rack and stands them where
//! they like, or sends one strolling along its row, and the lighthouse looks round over one of
//! the fields by itself. A bluetip grows for as long as a lamp is on it, and faster under two; a
//! moonleek soaks light up and goes on growing by it for a while, so one that is passed now and
//! then never stops.

use crate::lab::Quirk;
use crate::planet::*;
use crate::town_art::Prop;
use crate::{Crop, Event, Left, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// How many lenses the lighthouse can have: its own, and those to buy.
pub const LENSES: usize = 4;
/// How many lamps there are to buy, over those that hang in the rack from the start.
pub const MORE_LAMPS: usize = 14;
/// Where the light of the lighthouse falls, from its foot: a ring this wide and this deep.
pub const RING_OF_LIGHT: Vec2 = vec2(420.0, 372.0);
/// What the farmer's own helmet lights: whatever they are at.
const HELMET: Vec2 = vec2(84.0, 58.0);
/// How far a lamp that strolls hops at a time.
pub const HOP: f32 = 16.0;
/// How near a lamp the farmer's hands are on it.
const NEAR: f32 = 38.0;
/// How far apart two lamps stand at least.
const APART: f32 = 30.0;
/// How far one of the farmer's own lanterns lights a crop.
const LANTERN: Vec2 = vec2(92.0, 60.0);
/// A bluetip nods off this long after its light has gone, so nothing flickers.
const NODS: f32 = 0.3;

/// A lamp that stands somewhere, or strolls about there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lamp {
    pub at: Vec2,
    pub strolls: bool,
    /// The farm's own count of steps as it set off.
    pub since: u32,
    /// How far its stroll goes to the left and to the right.
    pub ends: [f32; 2],
}

/// What a farm keeps of it, wherever the farmer is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lights {
    pub lamps: Vec<Lamp>,
    /// How many were bought, and how many larger lenses.
    pub more: u32,
    pub lens: u32,
    /// Steps, by which the lighthouse goes round and lamps stroll.
    pub turn: u32,
    /// It was news once that nothing here is asleep.
    pub woke: bool,
    /// Where the farmer's own lanterns shine on the ground, while they are away.
    pub(crate) lit: Vec<Vec2>,
    /// The young moths who moved up from the cave, each with a light of its own.
    pub moths: Vec<crate::moths::Moth>,
}

/// All of it, with what is in hand.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Night {
    pub works: Lights,
    /// The farmer carries a lamp.
    pub held: bool,
}

/// A pool of light that crops grow by: its middle, and how far it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pool {
    pub at: Vec2,
    pub reach: Vec2,
}

impl Pool {
    pub fn covers(&self, globe: Globe, at: Vec2) -> bool {
        self.far(globe, at) < 1.0
    }

    /// How far out a place is: 0 in the middle, 1 on its edge.
    pub fn far(&self, globe: Globe, at: Vec2) -> f32 {
        let e = globe.delta(self.at, at);
        vec2(e.x / self.reach.x, e.y / self.reach.y).length()
    }
}

/// How far along its stroll a lamp is that has gone so far: to its right end, to its left one,
/// and round again. And which way it goes.
fn to_and_fro([left, right]: [f32; 2], gone: f32) -> (f32, f32) {
    let round = (left + right) * 2.0;
    if round < HOP {
        return (0.0, 1.0);
    }
    let s = gone.rem_euclid(round);
    if s < right {
        (s, 1.0)
    } else if s < right * 2.0 + left {
        (right * 2.0 - s, -1.0)
    } else {
        (s - round, 1.0)
    }
}

impl World {
    /// Whether it is night here for good.
    pub fn is_dark(&self) -> bool {
        self.planet == DARK
    }

    /// Where the lamps hang that nobody has taken.
    pub fn rack(&self) -> Option<Vec2> {
        self.map().prop(Prop::Rack)
    }

    pub fn lighthouse(&self) -> Option<Vec2> {
        self.map().prop(Prop::Lighthouse)
    }

    /// How many lamps hang in the rack.
    pub fn racked(&self) -> u32 {
        let all = self.tuning.lamps + self.night.works.more;
        let out = self.night.works.lamps.len() as u32 + u32::from(self.night.held);
        all.saturating_sub(out)
    }

    /// The cogs for one lamp more, if there is one.
    pub fn next_lamp(&self) -> Option<u32> {
        self.rack()?;
        (self.tuning.lamp_prices.get(self.night.works.more as usize)).copied()
    }

    /// The cogs for the next larger lens, if there is one.
    pub fn next_lens(&self) -> Option<u32> {
        self.lighthouse()?;
        (self.tuning.lenses.get(self.night.works.lens as usize)).copied()
    }

    /// How far a lamp has gone on its stroll since it was sent on it.
    pub(crate) fn strolled(&self, lamp: &Lamp) -> f32 {
        let steps = self.night.works.turn.wrapping_sub(lamp.since);
        steps as f32 * DT * self.tuning.lamp_speed
    }

    /// Where a lamp is just now, and which way it goes if it strolls.
    pub fn lamp_at(&self, lamp: &Lamp) -> (Vec2, f32) {
        if !lamp.strolls {
            return (lamp.at, 0.0);
        }
        let (dx, way) = to_and_fro(lamp.ends, self.strolled(lamp));
        (self.globe().norm(lamp.at + vec2(dx, 0.0)), way)
    }

    /// The same as it is drawn: it goes by hops, and stands still between two. The last number
    /// is how high it is in one, 0 to 1.
    pub fn lamp_hops(&self, lamp: &Lamp) -> (Vec2, f32, f32) {
        if !lamp.strolls {
            return (lamp.at, 0.0, 0.0);
        }
        let hops = self.strolled(lamp) / HOP;
        let hop = crate::lamps_art::Hop::at(hops.fract());
        let gone = (hops.floor() + hop.gone) * HOP;
        let (dx, way) = to_and_fro(lamp.ends, gone);
        let at = self.globe().norm(lamp.at + vec2(dx, 0.0));
        (at, way, hop.up)
    }

    /// Which way the lighthouse looks, in radians, and where its light falls.
    pub fn beam(&self) -> Option<(f32, Pool)> {
        let foot = self.lighthouse()?;
        let round = (self.tuning.beam_round / DT) as u32;
        let way = (self.night.works.turn % round.max(1)) as f32 / round.max(1) as f32 * TAU;
        let (s, c) = trig::sin_cos(way);
        let lens = self.tuning.beams[(self.night.works.lens as usize).min(LENSES - 1)];
        let at = foot + vec2(c * RING_OF_LIGHT.x, s * RING_OF_LIGHT.y);
        Some((
            way,
            Pool {
                at: self.globe().norm(at),
                reach: vec2(lens, lens * 0.65),
            },
        ))
    }

    /// How far a lamp's light reaches.
    pub fn lamp_reach(&self) -> Vec2 {
        vec2(self.tuning.lamp_reach[0], self.tuning.lamp_reach[1])
    }

    /// Where the farmer's own lanterns light the ground.
    pub(crate) fn lanterns(&self) -> Vec<Vec2> {
        let wrap = self.globe();
        let placed = self.decor.placed.iter();
        placed.filter_map(|it| Some(it.light(wrap)?.0)).collect()
    }

    /// The light as it stays behind when the farmer flies.
    pub(crate) fn leave_lights(&mut self) -> Lights {
        let lit = if self.is_dark() {
            self.lanterns()
        } else {
            Vec::new()
        };
        Lights {
            lit,
            ..std::mem::take(&mut self.night).works
        }
    }

    /// Every light that crops grow by, here and now. None where there is a day.
    pub fn pools(&self) -> Vec<Pool> {
        if !self.is_dark() {
            return Vec::new();
        }
        let reach = self.lamp_reach();
        let lamps = self.night.works.lamps.iter();
        let mut out: Vec<Pool> = lamps
            .map(|lamp| Pool {
                at: self.lamp_at(lamp).0,
                reach,
            })
            .collect();
        out.extend(self.beam().map(|b| b.1));
        let own = |at: Vec2| Pool { at, reach: LANTERN };
        out.extend(self.night.works.moths.iter().map(|m| self.moth_pool(m)));
        if self.afar {
            out.extend(self.night.works.lit.iter().copied().map(own));
        } else {
            out.extend(self.lanterns().into_iter().map(own));
        }
        if !self.afar && self.inside.is_none() {
            out.push(Pool {
                at: self.farmer.pos,
                reach: if self.night.held { reach } else { HELMET },
            });
        }
        out
    }

    /// Whether what grows on a tile has nodded off for want of light.
    pub fn sleeps(&self, tile: usize) -> bool {
        let t = &self.tiles[tile];
        self.is_dark() && t.crop.is_some() && t.lit <= 0.0 && !t.quirks.has(Quirk::Glowing)
    }

    /// How many crops are asleep.
    pub fn asleep(&self) -> usize {
        (0..self.tiles.len()).filter(|&i| self.sleeps(i)).count()
    }

    /// Whether light that crops grow by falls on a tile just now.
    pub fn is_lit(&self, tile: usize) -> bool {
        let at = self.tile_at(tile);
        self.pools().iter().any(|p| p.covers(self.globe(), at))
    }

    /// How many crops a lamp of the farmer's shines on.
    pub fn by_lamplight(&self) -> usize {
        let (globe, reach) = (self.globe(), self.lamp_reach());
        let lamps = self.night.works.lamps.iter();
        let pools: Vec<Pool> = lamps
            .map(|lamp| Pool {
                at: self.lamp_at(lamp).0,
                reach,
            })
            .collect();
        let lit = |i: usize| (pools.iter()).any(|p| p.covers(globe, self.tile_at(i)));
        (0..self.tiles.len())
            .filter(|&i| self.tiles[i].crop.is_some() && lit(i))
            .count()
    }

    /// One step of the light on a tile: how fast what stands there grows by it, 0 if it sleeps.
    pub(crate) fn light_on(&mut self, tile: usize, pools: &[Pool]) -> f32 {
        let (at, globe) = (self.tile_at(tile), self.globe());
        let on = pools.iter().filter(|p| p.covers(globe, at)).count();
        let (keeps, two, own) = (
            self.tuning.leek_keeps,
            self.tuning.tip_two,
            self.tuning.own_light,
        );
        let tile = &mut self.tiles[tile];
        let lasts = if tile.crop == Some(Crop::Leek) {
            keeps
        } else {
            NODS
        };
        // seed put down in the dark has soaked nothing up
        tile.lit = if on > 0 {
            lasts
        } else {
            (tile.lit - DT).clamp(0.0, lasts)
        };
        if on > 1 && tile.crop == Some(Crop::Blue) {
            two
        } else if tile.lit > 0.0 {
            1.0
        } else if tile.quirks.has(Quirk::Glowing) {
            // a small lamp of its own
            own
        } else {
            0.0
        }
    }

    /// One step of the lighthouse and of whichever lamps stroll, before anything grows by them.
    pub(crate) fn step_lights(&mut self) {
        if self.is_dark() {
            self.night.works.turn = self.night.works.turn.wrapping_add(1);
            self.step_moths();
        }
    }

    /// Once, when a good many crops grow and not one of them sleeps, it is news.
    pub(crate) fn step_awake(&mut self, events: &mut Vec<Event>) {
        if !self.is_dark() || self.night.works.woke || !self.steps.is_multiple_of(30) {
            return;
        }
        let grows = self.tiles.iter().filter(|t| t.crop.is_some()).count();
        if grows >= PLOT * 2 && self.asleep() == 0 {
            self.night.works.woke = true;
            events.push(Event::AllAwake);
        }
    }

    /// Whether a lamp can stand at a place: beside the beds and not in one, and in nothing that
    /// stands about.
    pub fn lamp_fits(&self, at: Vec2) -> bool {
        let wrap = self.globe();
        let at = wrap.norm(at);
        let far = |lamp: &Lamp| {
            let e = wrap.delta(lamp.at, at);
            vec2(e.x, e.y * 1.4).length()
        };
        !self.on_a_bed(at)
            && !in_the_way(self.map(), wrap, at)
            && self.night.works.lamps.iter().all(|l| far(l) > APART)
    }

    /// Whether a place is on one of the rows, and not between two.
    fn on_a_bed(&self, at: Vec2) -> bool {
        let row = |y: f32| (-24.0..30.0).contains(&(at.y - y));
        self.map().has_beds() && row(RING_Y)
            || self.map().beds().iter().any(|f| {
                (-34.0..(COLS as f32 - 1.0) * T + 34.0).contains(&(at.x - f.x))
                    && (0..ROWS).any(|k| row(f.y + k as f32 * ROW_PITCH))
            })
            || self.on_own_soil(at + vec2(0.0, -3.0), vec2(T / 2.0 + 10.0, 27.0))
    }

    /// Where the lamp in hand would go: at the farmer's feet, or beside the row they stand on.
    pub fn lamp_spot(&self) -> Option<Vec2> {
        let at = self.farmer.pos;
        [0.0, 8.0, -8.0, 16.0, -16.0, 24.0, -24.0, 32.0, -32.0]
            .into_iter()
            .map(|dy| self.globe().norm(at + vec2(0.0, dy)))
            .find(|&at| self.lamp_fits(at))
    }

    /// How far a lamp could stroll from a place, each way: up to so many tiles, and as far as
    /// nothing is in its way.
    pub(crate) fn stroll_from(&self, at: Vec2) -> [f32; 2] {
        let (map, wrap) = (self.map(), self.globe());
        [-1.0, 1.0].map(|way: f32| {
            let mut far = 0.0;
            while far < self.tuning.lamp_stroll * T {
                let next = wrap.norm(at + vec2(way * (far + HOP), 0.0));
                if self.on_a_bed(next) || in_the_way(map, wrap, next) {
                    break;
                }
                far += HOP;
            }
            far
        })
    }

    /// The lamp the farmer could take up, by its number.
    pub(crate) fn lamp_at_hand(&self, from: Vec2, near: f32) -> Option<usize> {
        let far = |l: &Lamp| self.globe().distance(from, self.lamp_at(l).0);
        let lamps = self.night.works.lamps.iter().enumerate();
        lamps
            .map(|(i, lamp)| (i, far(lamp)))
            .filter(|&(_, d)| d < near.min(NEAR))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Whether the farmer is at the rack.
    pub(crate) fn by_the_rack(&self, from: Vec2) -> bool {
        let far = |at: Vec2| self.globe().distance(from, at + vec2(0.0, 14.0));
        self.rack().is_some_and(|at| far(at) < 52.0)
    }

    /// A lamp out of the rack, or off the ground.
    pub(crate) fn take_lamp(&mut self, standing: Option<usize>, events: &mut Vec<Event>) {
        if let Some(i) = standing {
            self.night.works.lamps.remove(i);
        } else if self.racked() == 0 {
            return;
        }
        self.night.held = true;
        let at = self.farmer.pos;
        events.push(Event::LampTaken { x: at.x, y: at.y });
    }

    /// The lamp in hand goes back on its hook.
    pub(crate) fn hang_lamp(&mut self, events: &mut Vec<Event>) {
        if std::mem::take(&mut self.night.held) {
            let at = self.farmer.pos;
            events.push(Event::LampHung { x: at.x, y: at.y });
        }
    }

    /// The lamp in hand is stood on the ground, or sent strolling from there.
    pub(crate) fn stand_lamp(&mut self, strolls: bool, events: &mut Vec<Event>) {
        let Some(at) = self.lamp_spot().filter(|_| self.night.held) else {
            return;
        };
        self.night.held = false;
        self.set_lamp(at, strolls);
        self.stars(at + vec2(16.0, -58.0), 6, 0.05);
        self.dust(at);
        events.push(Event::LampStood {
            strolls,
            x: at.x,
            y: at.y,
        });
    }

    /// One more lamp stands there, wherever it came from.
    pub(crate) fn set_lamp(&mut self, at: Vec2, strolls: bool) {
        self.night.works.lamps.push(Lamp {
            at,
            strolls,
            since: self.night.works.turn,
            ends: self.stroll_from(at),
        });
    }

    pub(crate) fn buy_lamp(&mut self, events: &mut Vec<Event>) {
        let Some(cogs) = self.next_lamp().filter(|&n| n <= self.town.cogs) else {
            return;
        };
        self.town.cogs -= cogs;
        self.night.works.more += 1;
        if let Some(at) = self.rack() {
            self.stars(at + vec2(0.0, -60.0), 7, 0.0);
        }
        events.push(Event::LampBought {
            n: self.night.works.more,
        });
    }

    pub(crate) fn buy_lens(&mut self, events: &mut Vec<Event>) {
        let Some(cogs) = self.next_lens().filter(|&n| n <= self.town.cogs) else {
            return;
        };
        self.town.cogs -= cogs;
        self.night.works.lens += 1;
        if let Some(at) = self.lighthouse() {
            self.stars(at + vec2(0.0, -200.0), 9, 0.0);
        }
        events.push(Event::Lensed {
            n: self.night.works.lens,
        });
    }

    /// The lamps of a save, or of a farm come back to. One that has nowhere to stand by now
    /// hangs in the rack.
    pub(crate) fn take_lights(&mut self, works: Lights) {
        let lamps = works.lamps.clone();
        self.night = Night {
            works: Lights {
                lamps: Vec::new(),
                lit: Vec::new(),
                ..works
            },
            held: false,
        };
        for mut lamp in lamps {
            if self.lamp_fits(lamp.at) {
                lamp.ends = self.stroll_from(lamp.at);
                self.night.works.lamps.push(lamp);
            }
        }
    }

    /// What must hold of the lamps.
    pub(crate) fn check_lights(&self) -> Result<(), String> {
        let farms = std::iter::once((self.planet, &self.night.works));
        for (planet, works) in farms.chain(self.away.iter().map(|l: &Left| (l.planet, &l.lights))) {
            let all = self.tuning.lamps + works.more;
            let held = u32::from(self.night.held && planet == self.planet);
            let globe = map(planet).globe(self.tuning.wrap);
            if works.lamps.len() as u32 + held > all
                || works.more as usize > MORE_LAMPS
                || works.lens as usize >= LENSES
                || planet != DARK && *works != Lights::default()
                || !works.lamps.iter().all(|l| globe.holds(l.at))
                || !works
                    .moths
                    .iter()
                    .all(|m| globe.holds(m.at) && globe.holds(m.to))
            {
                return Err(format!("the lamps on planet {planet} are {works:?}"));
            }
        }
        Ok(())
    }
}

/// Whether something that nobody walks through is at a place, or right beside it.
fn in_the_way(map: &'static Places, wrap: Globe, at: Vec2) -> bool {
    map.blocks().iter().any(|&(middle, r)| {
        let e = wrap.delta(middle, at);
        vec2(e.x / (r.x + 14.0), e.y / (r.y + 8.0)).length() < 1.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It goes to its right end, to its left one and back, and never past either.
    #[test]
    fn a_stroll_comes_back() {
        let ends = [48.0, 96.0];
        let at = |gone| to_and_fro(ends, gone).0;
        assert_eq!(
            [at(0.0), at(96.0), at(192.0), at(240.0), at(288.0)],
            [0.0, 96.0, 0.0, -48.0, 0.0]
        );
        let mut was = 0.0;
        for i in 0..3000 {
            let now = at(i as f32 * 0.5);
            assert!((-48.0..=96.0).contains(&now) && (now - was).abs() <= 0.5);
            was = now;
        }
        assert_eq!(to_and_fro([0.0, 0.0], 900.0), (0.0, 1.0));
    }
}
