//! The last planet, which is all the farmer's own. The skybean's seed comes to rest and swells up
//! into it: a ball of plain cloth, stitched together out of patches. Nothing is staked out and no
//! bed is made, so the plow goes wherever the farmer likes, and all ten crops grow.
//!
//! What it looks like is up to the farmer. A patch where enough of one planet's crops were picked
//! takes on that planet's ground, with what stands and grows on it, and from then on the farmer
//! has that ground to lay on any patch, by the sewing machine (`sew_page.rs`). One laid by hand
//! stays as it is until the farmer says otherwise. Crops grow a little faster on their own ground,
//! which is the only thing about it that any rule reads. Nothing here draws from `World::rng`.

use crate::forge::FORGE;
use crate::looks::LONG;
use crate::planet::*;
use crate::town::{HOUSES, PROPS};
use crate::view::hash;
use crate::{Crop, Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// How many patches there are across and down, and a patch's side in tiles.
pub const ACROSS: usize = 8;
pub const DOWN: usize = 7;
pub const PATCHES: usize = ACROSS * DOWN;
pub(crate) const SIDE: f32 = 8.0 * T;

pub const PLACES: Places = Places {
    planet: YOURS,
    size: (64, 56),
    // each a button that somebody lost in the rain
    ponds: &[
        (vec2(8.4 * T, 8.0 * T), vec2(2.8 * T, 1.45 * T)),
        (vec2(27.4 * T, 8.6 * T), vec2(2.1 * T, 1.1 * T)),
        (vec2(46.6 * T, 20.6 * T), vec2(2.6 * T, 1.35 * T)),
        (vec2(12.6 * T, 40.4 * T), vec2(2.6 * T, 1.35 * T)),
        (vec2(41.0 * T, 45.4 * T), vec2(2.6 * T, 1.35 * T)),
    ],
    crates: [vec2(11.8 * T, 12.4 * T), vec2(24.8 * T, 15.4 * T)],
    // there are none: `has_beds`
    fields: [vec2(6.0 * T, 6.0 * T), vec2(6.0 * T, 12.0 * T)],
    yard: None,
    rocks: &[
        (vec2(14.4 * T, 8.0 * T), 0.8, 1),
        (vec2(33.8 * T, 9.8 * T), 0.75, 2),
        (vec2(2.4 * T, 17.4 * T), 1.0, 3),
        (vec2(38.2 * T, 18.6 * T), 0.8, 4),
        (vec2(54.6 * T, 9.4 * T), 1.1, 5),
        (vec2(57.8 * T, 25.4 * T), 0.9, 6),
        (vec2(4.6 * T, 33.4 * T), 1.1, 7),
        (vec2(25.6 * T, 38.0 * T), 0.9, 8),
        (vec2(33.4 * T, 51.0 * T), 1.0, 9),
        (vec2(56.4 * T, 41.8 * T), 1.0, 10),
        (vec2(8.8 * T, 51.4 * T), 0.8, 11),
        (vec2(48.4 * T, 52.0 * T), 0.9, 12),
        (vec2(20.6 * T, 47.0 * T), 0.75, 13),
        (vec2(61.0 * T, 50.6 * T), 0.8, 14),
    ],
    trees: &[
        (3.4, 4.0),
        (4.8, 5.4),
        (20.2, 3.6),
        (34.8, 5.2),
        (36.4, 6.2),
        (41.6, 9.4),
        (60.4, 4.6),
        (61.8, 13.6),
        (1.4, 24.4),
        (3.0, 25.6),
        (34.4, 24.2),
        (52.4, 16.4),
        (53.8, 17.6),
        (60.6, 33.0),
        (62.0, 34.6),
        (6.4, 45.4),
        (19.8, 35.6),
        (21.2, 34.4),
        (31.6, 42.6),
        (49.8, 36.4),
        (50.8, 38.0),
        (28.4, 47.6),
        (15.2, 53.2),
        (38.6, 53.4),
        (55.2, 48.6),
        (45.6, 28.6),
    ],
    ways: &[
        &[
            STEP,
            vec2(STEP.x + 70.0, STEP.y + 50.0),
            vec2(20.0 * T, 14.6 * T),
            vec2(TRACTOR.x, TRACTOR.y + 14.0),
        ],
        // home
        &[
            vec2(TRACTOR.x + 90.0, TRACTOR.y + 40.0),
            vec2(28.4 * T, 14.9 * T),
            vec2(33.0 * T, 14.9 * T),
        ],
        // to the mail
        &[
            vec2(20.0 * T, 14.7 * T),
            vec2(19.4 * T, 18.6 * T),
            vec2(18.6 * T, 22.6 * T),
            vec2(18.6 * T, 26.6 * T),
        ],
        // to the cushion and its pins
        &[
            vec2(33.0 * T, 14.9 * T),
            vec2(36.6 * T, 21.4 * T),
            vec2(39.6 * T, 27.4 * T),
            vec2(40.6 * T, 32.4 * T),
        ],
    ],
    roads: &[],
    houses: HOUSES[YOURS as usize],
    props: PROPS[YOURS as usize],
    cave: None,
    forge: FORGE[YOURS as usize],
    bell: None,
    pad: vec2(HOME.x + 142.0, HOME.y + 118.0),
    square: vec2(18.4 * T, 29.0 * T),
    hatch: Some(vec2(14.2 * T, 26.3 * T)),
    well: None,
};

/// A patch, and what lies on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Patch {
    /// Whose ground it has: 0 for bare cloth, or a planet's number and one more.
    pub land: u8,
    /// Of which planet the crops are that were picked here lately, and how many more than others.
    pub turns: u8,
    pub picked: u8,
    /// The farmer laid it by hand, so it stays.
    pub pinned: bool,
}

/// All that lasts of the planet beside its farm, and it is the same wherever the farmer is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quilt {
    /// The seed has come to rest, and there is a planet to fly to.
    pub open: bool,
    pub patches: Vec<Patch>,
    /// The grounds the farmer has to lay, a bit for each planet.
    pub grounds: u8,
    /// What it is called, a place in `NAMES`.
    pub name: u8,
    /// Every patch has had a ground, and everybody was told.
    pub whole: bool,
}

impl Default for Quilt {
    fn default() -> Quilt {
        Quilt {
            open: false,
            patches: vec![Patch::default(); PATCHES],
            grounds: 0,
            name: 0,
            whole: false,
        }
    }
}

/// What it can be called. A save keeps the place in here: add new ones at the end.
pub const NAMES: [&str; 16] = [
    "Quilt",
    "Yonder",
    "Homestead",
    "Button",
    "Dumpling",
    "Thimble",
    "Muffin",
    "Pocket",
    "Buttercup",
    "Pickle",
    "Hopscotch",
    "Sunday",
    "Bramble",
    "Marble",
    "Tumbleweed",
    "Mine",
];

/// A corner of a patch, or the middle of one of its sides, a little off where it would be by
/// rights. What is over an edge of the map is the same as on the other side of it.
fn off(kind: u32, i: usize, j: usize) -> Vec2 {
    // over the top one comes out half the planet to the side
    let (i, j) = if j == DOWN {
        (i + ACROSS / 2, 0)
    } else {
        (i, j)
    };
    let id = 7000 + kind * 100 + (j * ACROSS + i % ACROSS) as u32;
    vec2(hash(id, 1) - 0.5, hash(id, 2) - 0.5) * 78.0
}

fn corner(i: usize, j: usize) -> Vec2 {
    vec2(i as f32, j as f32) * SIDE + off(0, i, j)
}

/// The middle of the side to the right of a corner, and of the one below it.
fn beside(i: usize, j: usize) -> Vec2 {
    (corner(i, j) + corner(i + 1, j)) * 0.5 + off(1, i, j) * 0.32
}
fn below(i: usize, j: usize) -> Vec2 {
    (corner(i, j) + corner(i, j + 1)) * 0.5 + off(2, i, j) * 0.32
}

/// A patch as it lies: its middle, and its outline about that.
pub struct Shape {
    pub middle: Vec2,
    pub out: Vec<Vec2>,
}

/// The outlines of all of them, in the places they have in `Quilt::patches`.
pub fn shapes() -> &'static [Shape] {
    static ALL: OnceLock<Vec<Shape>> = OnceLock::new();
    ALL.get_or_init(|| {
        (0..PATCHES)
            .map(|k| {
                let (i, j) = (k % ACROSS, k / ACROSS);
                let middle = (vec2(i as f32, j as f32) + vec2(0.5, 0.5)) * SIDE;
                let out = [
                    corner(i, j),
                    beside(i, j),
                    corner(i + 1, j),
                    below(i + 1, j),
                    corner(i + 1, j + 1),
                    beside(i, j + 1),
                    corner(i, j + 1),
                    below(i, j),
                ];
                Shape {
                    middle,
                    out: out.map(|q| q - middle).to_vec(),
                }
            })
            .collect()
    })
}

/// Nothing was laid lately.
pub(crate) fn long_ago() -> Vec<f32> {
    vec![LONG; PATCHES]
}

/// How far a patch reaches from its middle.
pub const REACH: f32 = SIDE * 0.5 + 60.0;

/// Which patch a place lies on.
pub fn patch_at(at: Vec2) -> usize {
    let wrap = PLACES.globe(Wrap::Hexagon);
    let shapes = shapes();
    let holds = |s: &Shape| {
        let e = wrap.delta(s.middle, at);
        let mut inside = false;
        for (k, a) in s.out.iter().enumerate() {
            let b = s.out[(k + 1) % s.out.len()];
            if (a.y > e.y) != (b.y > e.y) && e.x < (b.x - a.x) * (e.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
        inside
    };
    (shapes.iter().position(holds)).unwrap_or_else(|| {
        // on a seam, to a hair: the nearest
        let far = |s: &Shape| wrap.distance(s.middle, at);
        (0..PATCHES)
            .min_by(|&a, &b| far(&shapes[a]).total_cmp(&far(&shapes[b])))
            .unwrap_or(0)
    })
}

/// The patch each tile of the net lies on, and each tree and each rock.
pub(crate) struct Under {
    cells: Vec<u8>,
    pub trees: Vec<u8>,
    pub rocks: Vec<u8>,
}

pub(crate) fn under() -> &'static Under {
    static ALL: OnceLock<Under> = OnceLock::new();
    ALL.get_or_init(|| {
        let map = map(YOURS);
        let rows = map.net_rows() as u8;
        let cells = (0..rows).flat_map(|r| (0..map.size.0 as u8).map(move |c| (c, r)));
        Under {
            cells: cells.map(|c| patch_at(map.cell_at(c)) as u8).collect(),
            trees: map.trees().map(|at| patch_at(at) as u8).collect(),
            rocks: map.rocks.iter().map(|r| patch_at(r.0) as u8).collect(),
        }
    })
}

impl Quilt {
    /// Whose ground lies on a patch, None for bare cloth.
    pub fn land(&self, patch: usize) -> Option<u32> {
        let land = self.patches.get(patch)?.land;
        (land > 0).then(|| u32::from(land) - 1)
    }

    /// Whether the farmer has a planet's ground to lay.
    pub fn has(&self, planet: u32) -> bool {
        self.grounds & (1 << planet) != 0
    }

    /// How many patches have a ground.
    pub fn laid(&self) -> usize {
        self.patches.iter().filter(|p| p.land > 0).count()
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        let odd = |p: &Patch| {
            p.land as usize > WILD
                || p.turns as usize > WILD
                || p.land > 0 && !self.has(u32::from(p.land) - 1)
        };
        if self.patches.len() != PATCHES
            || self.patches.iter().any(odd)
            || self.grounds >> WILD != 0
            || self.name as usize >= NAMES.len()
        {
            return Err(format!("the last planet is {self:?}"));
        }
        Ok(())
    }
}

impl World {
    /// Whether the farmer is on the planet that is all their own.
    pub fn on_own(&self) -> bool {
        self.planet == YOURS
    }

    /// What a planet is called: the farmer names their own.
    pub fn name_of(&self, planet: u32) -> &'static str {
        if planet == YOURS {
            NAMES[self.quilt.name as usize % NAMES.len()]
        } else {
            planet_name(planet)
        }
    }

    /// The planets there are by now.
    pub fn there_are(&self) -> impl Iterator<Item = u32> + use<> {
        0..WILD as u32 + u32::from(self.quilt.open)
    }

    /// The patch a tile lies on.
    pub fn patch_of(&self, tile: usize) -> Option<usize> {
        if !self.on_own() {
            return None;
        }
        let (c, r) = self.plot(tile)?.cell;
        let at = usize::from(r) * self.map().size.0 + usize::from(c);
        under().cells.get(at).map(|&p| usize::from(p))
    }

    /// The two that are at home on the ground a tile lies on. Bare cloth suits any two, another
    /// two on each patch.
    pub fn ground_suits(&self, tile: usize) -> [Crop; 2] {
        match self.patch_of(tile) {
            Some(patch) => {
                let land = self.quilt.land(patch);
                Crop::pair(land.unwrap_or((patch * 2 + patch / ACROSS) as u32 % WILD as u32))
            }
            None => self.pair(),
        }
    }

    /// How many times as fast a crop grows on a tile for lying on its own ground.
    pub fn at_home_on(&self, tile: usize, crop: Crop) -> f32 {
        let land = self.patch_of(tile).and_then(|p| self.quilt.land(p));
        if land == Some(crop.planet() as u32) {
            self.tuning.own_ground
        } else {
            1.0
        }
    }

    /// Something was picked: enough of one planet's crops, and the patch takes on its ground.
    pub(crate) fn sew_on(&mut self, tile: usize, crop: Crop, events: &mut Vec<Event>) {
        let Some(k) = self.patch_of(tile) else { return };
        let land = crop.planet() as u8 + 1;
        let needs = self.tuning.patch_picks.clamp(1, 250) as u8;
        let patch = &mut self.quilt.patches[k];
        if patch.pinned {
            return;
        }
        if patch.land == land {
            // what else is picked here has to begin again, sooner or later
            patch.picked = patch.picked.saturating_sub(1);
            return;
        }
        if patch.turns == land {
            patch.picked += 1;
        } else if patch.picked == 0 {
            (patch.turns, patch.picked) = (land, 1);
        } else {
            patch.picked -= 1;
        }
        if patch.picked >= needs {
            patch.picked = 0;
            patch.land = land;
            self.lay_down(k, events);
        }
    }

    /// A patch has another ground: it shows, and one the farmer never had is theirs to lay.
    pub(crate) fn lay_down(&mut self, k: usize, events: &mut Vec<Event>) {
        self.sewn[k] = 0.0;
        let Some(planet) = self.quilt.land(k) else {
            return;
        };
        let new = !self.quilt.has(planet);
        self.quilt.grounds |= 1 << planet;
        events.push(Event::Sewn {
            patch: k as u32,
            ground: planet,
            new,
        });
        if !self.quilt.whole && self.quilt.laid() == PATCHES {
            self.quilt.whole = true;
            events.push(Event::QuiltWhole);
        }
    }

    /// A step of what shows of it.
    pub(crate) fn step_quilt(&mut self) {
        for since in &mut self.sewn {
            *since = (*since + DT).min(LONG);
        }
    }

    /// How far a patch's ground has spread over it, 0 to 1.
    pub(crate) fn spread(&self, patch: usize) -> f32 {
        crate::pen::ease(self.sewn[patch] / 0.9)
    }

    /// Where the sewing machine stands, if this is the planet for it.
    pub fn machine(&self) -> Option<Vec2> {
        self.map().prop(crate::town_art::Prop::Machine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_lies_on_one_patch() {
        let wrap = PLACES.globe(Wrap::Hexagon);
        // the outlines cover the planet once, to a hair
        let area = |s: &Shape| {
            let n = s.out.len();
            let cross = |k: usize| {
                let (a, b) = (s.out[k], s.out[(k + 1) % n]);
                a.x * b.y - a.y * b.x
            };
            (0..n).map(cross).sum::<f32>() / 2.0
        };
        let all: f32 = shapes().iter().map(area).sum();
        assert!((all / (wrap.w * wrap.h) - 1.0).abs() < 1e-3, "{all}");
        for (k, s) in shapes().iter().enumerate() {
            assert_eq!(patch_at(wrap.norm(s.middle)), k);
        }
    }
}
