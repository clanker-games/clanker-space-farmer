//! What metal is for: pieces cut out of a sheet along a chalk line and welded on. A robot of
//! parts takes three, a belly, one for its way to move and a grip, and the tractor takes wheels
//! and a seed hopper. How well a piece was cut and welded says how much it does. Nothing here is
//! needed to get on, and nothing is paid before it holds. The page is `irons_art.rs`, the cutting
//! and welding `weld.rs`, and the numbers are under `# Metal` in tuning.toml.

use crate::forge::Told;
use crate::lab::toward;
use crate::mender::Knack;
use crate::parts::{Make, Mover};
use crate::robot_art::Kind;
use crate::weld::Weld;
use crate::{Event, Ore, Scene, Tuning, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Iron {
    Belly,
    Feet,
    Grip,
    Wheels,
    Hopper,
}

/// What a piece that fits so well does of all it could: a poor one still does half of it.
pub fn worth(fit: f32) -> f32 {
    if fit > 0.0 {
        0.5 + 0.5 * fit.min(1.0)
    } else {
        0.0
    }
}

impl Iron {
    pub const ROBOT: [Iron; 3] = [Iron::Belly, Iron::Feet, Iron::Grip];
    pub const TRACTOR: [Iron; 2] = [Iron::Wheels, Iron::Hopper];

    /// Its place on what it goes on.
    pub fn slot(self) -> usize {
        match self {
            Iron::Belly | Iron::Wheels => 0,
            Iron::Feet | Iron::Hopper => 1,
            Iron::Grip => 2,
        }
    }

    pub fn name(self, mover: Option<Mover>) -> &'static str {
        match (self, mover) {
            (Iron::Belly, _) => "Metal belly",
            (Iron::Feet, Some(Mover::Wheel)) => "Metal rim",
            (Iron::Feet, Some(Mover::Spring)) => "Metal foot",
            (Iron::Feet, Some(Mover::Balloon)) => "Propeller",
            (Iron::Feet, _) => "Metal shoes",
            (Iron::Grip, _) => "Metal grip",
            (Iron::Wheels, _) => "Metal wheels",
            (Iron::Hopper, _) => "Seed hopper",
        }
    }

    /// What it does, in two short lines.
    pub fn does(self, k: &Tuning) -> [String; 2] {
        let share = |of: f32| format!("{:.0}%", of * 100.0);
        match self {
            Iron::Belly => [
                format!("Holds up to {} more,", share(k.iron_room)),
                format!("and {} more hearts in a cave.", k.iron_hearts),
            ],
            Iron::Feet => [
                format!("Gets about up to {} faster,", share(k.iron_pace)),
                "over open ground and in beds.".into(),
            ],
            Iron::Grip => [
                format!("Does its job up to {}", share(k.iron_hands)),
                "faster.".into(),
            ],
            Iron::Wheels => [
                format!("Drives up to {} faster,", share(k.iron_drive)),
                "and plowing never cracks it.".into(),
            ],
            Iron::Hopper => [
                "The plow sows the seed in your".into(),
                "hand along the long row.".into(),
            ],
        }
    }

    /// The chalk line round it on the sheet: from the middle of its right side down, along its
    /// foot and back over its top. The first half of it is the seam it is welded on by.
    pub fn outline(self, mover: Option<Mover>) -> Vec<Vec2> {
        const MIDDLE: Vec2 = vec2(640.0, 400.0);
        let round = |n: usize, r: &dyn Fn(f32) -> Vec2| -> Vec<Vec2> {
            (0..n)
                .map(|i| {
                    let a = i as f32 * TAU / n as f32;
                    let (s, c) = trig::sin_cos(a);
                    let r = r(a);
                    vec2(c * r.x, s * r.y)
                })
                .collect()
        };
        let wide = |r: f32| vec2(r, r);
        let of = |points: &[(f32, f32)]| -> Vec<Vec2> {
            points.iter().map(|&(x, y)| vec2(x, y)).collect()
        };
        let turns = match (self, mover) {
            (Iron::Belly, _) => of(&[
                (200.0, 0.0),
                (188.0, 74.0),
                (120.0, 122.0),
                (0.0, 138.0),
                (-120.0, 122.0),
                (-188.0, 74.0),
                (-200.0, 0.0),
                (-184.0, -84.0),
                (-120.0, -104.0),
                (0.0, -86.0),
                (120.0, -104.0),
                (184.0, -84.0),
            ]),
            (Iron::Feet, Some(Mover::Wheel)) => {
                round(48, &|a| wide(140.0 + trig::sin(a * 12.0) * 7.0))
            }
            (Iron::Feet, Some(Mover::Spring)) => round(24, &|_| vec2(220.0, 92.0)),
            (Iron::Feet, Some(Mover::Balloon)) => round(48, &|a| {
                // two blades about a hub
                let c = trig::cos(a);
                vec2(74.0 + 168.0 * c * c, 96.0)
            }),
            (Iron::Feet, _) => of(&[
                (212.0, 40.0),
                (196.0, 88.0),
                (80.0, 98.0),
                (-60.0, 98.0),
                (-160.0, 94.0),
                (-176.0, 30.0),
                (-168.0, -60.0),
                (-120.0, -104.0),
                (-50.0, -92.0),
                (-14.0, -40.0),
                (70.0, -28.0),
                (166.0, -10.0),
            ]),
            (Iron::Grip, _) => of(&[
                (196.0, 10.0),
                (150.0, 92.0),
                (30.0, 128.0),
                (-110.0, 112.0),
                (-186.0, 30.0),
                (-170.0, -70.0),
                (-80.0, -120.0),
                (30.0, -112.0),
                (92.0, -64.0),
                (30.0, -30.0),
                (20.0, 24.0),
                (108.0, 20.0),
            ]),
            (Iron::Wheels, _) => round(64, &|a| {
                let lug = (trig::sin(a * 8.0) * 3.0).clamp(-1.0, 1.0);
                wide(146.0 + lug * 13.0)
            }),
            (Iron::Hopper, _) => of(&[
                (196.0, -40.0),
                (120.0, 40.0),
                (56.0, 84.0),
                (48.0, 132.0),
                (-48.0, 132.0),
                (-56.0, 84.0),
                (-120.0, 40.0),
                (-196.0, -40.0),
                (-212.0, -112.0),
                (-90.0, -122.0),
                (90.0, -122.0),
                (212.0, -112.0),
            ]),
        };
        let mut line = if turns.len() < 20 {
            crate::pen::spline(&closed(&turns))
        } else {
            turns
        };
        let first = line[0];
        line.push(first);
        evenly(&line, 11.0)
            .into_iter()
            .map(|q| q + MIDDLE)
            .collect()
    }
}

/// The turns of a loop with two more at each end, so that a curve through them closes smoothly.
fn closed(turns: &[Vec2]) -> Vec<Vec2> {
    // twice through the middles: a loop of its own, with no corner anywhere
    let mut out = turns.to_vec();
    for _ in 0..3 {
        let n = out.len();
        out = (0..n)
            .flat_map(|i| {
                let (a, b) = (out[i], out[(i + 1) % n]);
                [a * 0.75 + b * 0.25, a * 0.25 + b * 0.75]
            })
            .collect();
    }
    // and from the right side on again
    let n = out.len();
    let first = (0..n)
        .max_by(|&a, &b| {
            (out[a].x - out[a].y.abs() * 0.2).total_cmp(&(out[b].x - out[b].y.abs() * 0.2))
        })
        .unwrap_or(0);
    out.rotate_left(first);
    out
}

/// Spots along a line, so many pixels apart, the last of them short of the first.
fn evenly(line: &[Vec2], apart: f32) -> Vec<Vec2> {
    let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let n = (long / apart).round().max(8.0);
    let step = long / n;
    let mut out = vec![line[0]];
    let mut left = step;
    for w in line.windows(2) {
        let (mut a, b) = (w[0], w[1]);
        while a.distance(b) > left {
            a = a + (b - a).normalized() * left;
            out.push(a);
            left = step;
        }
        left -= a.distance(b);
    }
    out.truncate(n as usize);
    out
}

impl Make {
    /// How much of what a piece can do this one's does, 0 for one it has not got.
    pub fn iron(&self, iron: Iron) -> f32 {
        worth(self.irons[iron.slot()])
    }
}

impl Tuning {
    /// How much a robot of these parts holds for a chore.
    pub fn holds(&self, make: &Make, kind: Kind) -> u32 {
        let plain = self.body_room(make.body, kind);
        let more = plain as f32 * self.iron_room * make.iron(Iron::Belly);
        plain + more.ceil() as u32
    }

    /// Blows it can take in a cave.
    pub fn hearts_of(&self, make: &Make) -> u32 {
        let more = self.iron_hearts as f32 * make.iron(Iron::Belly);
        self.body_hearts[make.body as usize] + more.ceil() as u32
    }

    pub fn iron_costs(&self, iron: Iron) -> u32 {
        self.iron_prices[usize::from(matches!(iron, Iron::Wheels | Iron::Hopper))]
    }
}

/// The page: whom it is about, `None` for the tractor, and what it last said.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Smith {
    pub on: Option<u32>,
    pub said: Option<Told>,
    pub age: u32,
}

/// The places on the page after the pieces and who welds: the tractor, and then each robot.
pub const WHOSE: u32 = 4;
/// And between them, who does the welding.
pub const WHO: u32 = 3;

impl World {
    /// Metal has been carried out of a cave at least once.
    pub fn knows_metal(&self) -> bool {
        self.mine.ore[Ore::Metal as usize] > 0
    }

    /// The metal nothing has been made of.
    pub fn metal_left(&self) -> u32 {
        self.mine.ore[Ore::Metal as usize].saturating_sub(self.forge.metal)
    }

    /// How much of what a piece can do the tractor's does.
    pub fn tractor_iron(&self, iron: Iron) -> f32 {
        worth(self.forge.tractor[iron.slot()])
    }

    /// The robot the page is about.
    pub fn smith_robot(&self) -> Option<&crate::Robot> {
        let id = self.forge.smith.on?;
        self.crew().find(|r| r.id == id)
    }

    /// The pieces there are for it.
    pub fn smith_irons(&self) -> &'static [Iron] {
        if self.smith_robot().is_some() {
            &Iron::ROBOT
        } else {
            &Iron::TRACTOR
        }
    }

    /// How well a piece fits that it has already, or 0.
    pub fn has_iron(&self, iron: Iron) -> f32 {
        match self.smith_robot().and_then(|r| r.made) {
            Some(make) => make.irons[iron.slot()],
            None => self.forge.tractor[iron.slot()],
        }
    }

    pub fn smith_places(&self) -> u32 {
        WHOSE + 1 + self.crew().count() as u32
    }

    pub(crate) fn open_smith(&mut self, events: &mut Vec<Event>) {
        let smith = &mut self.forge.smith;
        (smith.said, smith.age) = (None, 1000);
        if self.smith_robot().is_none() {
            self.forge.smith.on = None;
        }
        self.pick = 0;
        self.go(Scene::Smith);
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_smith(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        self.forge.smith.age = self.forge.smith.age.saturating_add(1);
        let pressed = input.newly_pressed(&self.prev);
        let places = self.smith_places();
        let there = |w: &World, i: u32| match i {
            WHO => w.mender().is_some(),
            _ => i >= WHOSE || i < w.smith_irons().len() as u32,
        };
        let was = self.pick.min(places - 1);
        self.pick = was;
        let way = [
            (pressed.left, vec2(-1.0, 0.0)),
            (pressed.right, vec2(1.0, 0.0)),
            (pressed.up, vec2(0.0, -1.0)),
            (pressed.down, vec2(0.0, 1.0)),
        ];
        if let Some((_, way)) = way.into_iter().find(|w| w.0) {
            self.pick = toward(self.pick, way, places, crate::irons_art::place);
        }
        let mut acts = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let at = vec2(x as f32, y as f32);
            if let Some(i) = (0..places).find(|&i| crate::irons_art::place(i).contains(at))
                && there(self, i)
            {
                self.pick = i;
                acts |= pressed.mouse_left;
            } else if pressed.mouse_left && crate::forge_art::done_pill().contains(at) {
                leaves = true;
            }
        }
        if !there(self, self.pick) {
            // the tractor has no third piece, and there may be nobody to leave it to
            self.pick = if was < WHO { WHOSE } else { 1 };
        }
        if self.pick != was {
            self.forge.smith.said = None;
            if let Some(i) = self.pick.checked_sub(WHOSE) {
                let on = i.checked_sub(1).and_then(|i| self.crew().nth(i as usize));
                self.forge.smith.on = on.map(|r| r.id);
                self.forge.smith.age = 0;
            }
            events.push(Event::Chose);
        }
        if self.scene_age < 8 {
            return;
        }
        if leaves {
            self.go(Scene::Forge);
            self.pick = crate::forge::SMITH;
        } else if acts && self.pick == WHO {
            self.forge.smith.said = None;
            self.leave_or_not(events);
        } else if acts && self.pick < WHO {
            self.begin_iron(self.smith_irons()[self.pick as usize], events);
        } else if acts {
            // up to its pieces
            self.pick = 0;
            events.push(Event::Turned);
        }
    }

    fn begin_iron(&mut self, iron: Iron, events: &mut Vec<Event>) {
        let (costs, has) = (self.tuning.iron_costs(iron), self.metal_left());
        let robot = self.smith_robot().map(|r| (r.id, r.made, r.trip.is_some()));
        let refuses = if robot.is_some_and(|r| r.2) {
            Some(Told::Below)
        } else if has < costs {
            Some(Told::Metal(costs - has))
        } else if self.has_iron(iron) > 0.97 {
            Some(Told::Fits)
        } else if self.wants_iron(iron) {
            Some(Told::LeftIt)
        } else if self.leaves_it() {
            let sees_to_it = (self.has_iron(iron) > 0.0).then_some(Told::ByItself);
            self.cannot_leave(Knack::Metal).or(sees_to_it)
        } else {
            None
        };
        if refuses.is_some() {
            self.forge.smith.said = refuses;
            events.push(Event::Refused);
            return;
        }
        if self.leaves_it() {
            // the metal is laid out for it
            self.forge.metal += costs;
            match robot.map(|r| r.0) {
                Some(id) => {
                    if let Some(r) = self.robots.iter_mut().find(|r| r.id == id) {
                        r.wanted[iron.slot()] = true;
                    }
                }
                None => self.forge.wanted[iron.slot()] = true,
            }
            self.forge.smith.said = Some(Told::LeftIt);
            self.forge.smith.age = 0;
            events.push(Event::LeftToWeld);
            return;
        }
        let make = robot.and_then(|r| r.1);
        let piece = Piece {
            iron,
            on: robot.map(|r| r.0),
            make,
            cut: None,
            edge: Vec::new(),
        };
        self.weld = Some(Weld::iron(piece));
        self.go(Scene::Weld);
        events.push(Event::WeldBegan);
    }

    /// The piece holds: it is paid for, and does what it does from now on.
    pub(crate) fn finish_iron(&mut self, piece: &Piece, clean: f32, events: &mut Vec<Event>) {
        let fit = fits(piece.cut.unwrap_or(0.0), clean);
        self.forge.metal += self.tuning.iron_costs(piece.iron);
        let slot = piece.iron.slot();
        match piece.on {
            Some(id) => {
                let r = self.robots.iter_mut().find(|r| r.id == id);
                if let Some(make) = r.and_then(|r| r.made.as_mut()) {
                    // one that is made anew is never worse than it was
                    make.irons[slot] = make.irons[slot].max(fit);
                }
            }
            None => self.fit_tractor(piece.iron, fit),
        }
        self.show_weld(Knack::Metal, fit, events);
        self.forge.smith.age = 0;
        events.push(Event::IronOn { iron: piece.iron });
    }

    /// A piece on the tractor.
    pub(crate) fn fit_tractor(&mut self, iron: Iron, fit: f32) {
        let there = &mut self.forge.tractor[iron.slot()];
        *there = there.max(fit);
        if iron == Iron::Wheels {
            self.tractor.strength = self.tractor.strength.max(1);
        }
    }

    /// Whether somebody with a torch has been left a piece to make for it.
    pub fn wants_iron(&self, iron: Iron) -> bool {
        match self.smith_robot() {
            Some(r) => r.wanted[iron.slot()],
            None => self.forge.wanted[iron.slot()],
        }
    }

    /// The metal in a robot, and what is laid out for it, which it gives back when it is taken apart.
    pub(crate) fn metal_in(&self, make: &Make, wanted: [bool; 3]) -> u32 {
        let on = |iron: &Iron| make.irons[iron.slot()] > 0.0 || wanted[iron.slot()];
        let all = Iron::ROBOT.iter().filter(|iron| on(iron));
        all.map(|&iron| self.tuning.iron_costs(iron)).sum()
    }

    /// The plow has come to a tile of the long row: with a hopper on it, seed falls in.
    pub(crate) fn sows(&mut self, tile: usize, events: &mut Vec<Event>) {
        let share = self.tractor_iron(Iron::Hopper);
        if share <= 0.0 || self.forge.over == tile as u32 {
            return;
        }
        self.forge.over = tile as u32;
        if !self.tiles[tile].tilled || self.tiles[tile].crop.is_some() {
            return;
        }
        // a poor one spills some of it: every so many tiles one is missed
        self.forge.spilt += share;
        if self.forge.spilt < 1.0 - 0.001 {
            return;
        }
        self.forge.spilt -= 1.0;
        let (crop, quirks) = (self.farmer.seed, self.in_hand());
        self.tiles[tile].plant_quirky(crop, quirks);
        self.tiles[tile].since = -0.16;
        let at = self.map().tile_at(tile);
        events.push(Event::Planted {
            crop,
            by_hand: true,
            x: at.x,
            y: at.y,
        });
    }
}

/// How well a piece fits, by how clean it was cut and how clean it was welded.
pub fn fits(cut: f32, weld: f32) -> f32 {
    ((cut + weld) * 0.5).clamp(0.05, 1.0)
}

/// What is on the bench: the piece, what it goes on, how clean it was cut, once it is, and where
/// the flame really went.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub iron: Iron,
    pub on: Option<u32>,
    pub make: Option<Make>,
    pub cut: Option<f32>,
    pub edge: Vec<Vec2>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every chalk line is a loop that a torch can follow: even steps, no sharp turn, and all of
    /// it on the sheet and off what is written round it.
    #[test]
    fn every_outline_can_be_followed() {
        let robot = Iron::ROBOT
            .into_iter()
            .flat_map(|iron| Mover::ALL.map(|m| (iron, Some(m))));
        for (iron, mover) in robot.chain(Iron::TRACTOR.map(|iron| (iron, None))) {
            let line = iron.outline(mover);
            let n = line.len();
            assert!((60..150).contains(&n), "{iron:?} {mover:?}: {n} spots");
            for i in 0..n {
                let (a, b, c) = (line[i], line[(i + 1) % n], line[(i + 2) % n]);
                let step = a.distance(b);
                assert!(
                    (5.0..17.0).contains(&step),
                    "{iron:?} {mover:?} {i}: {step}"
                );
                let turn = (b - a).normalized().dot((c - b).normalized());
                assert!(turn > 0.2, "{iron:?} {mover:?} {i}: a corner of {turn}");
                assert!(
                    (390.0..890.0).contains(&a.x) && (230.0..570.0).contains(&a.y),
                    "{a:?}"
                );
            }
        }
    }

    #[test]
    fn a_poor_piece_does_half_of_what_a_good_one_does() {
        assert_eq!(worth(0.0), 0.0);
        assert!(worth(0.05) > 0.5);
        assert_eq!(worth(1.0), 1.0);
    }
}
