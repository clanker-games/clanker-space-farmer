//! The planet: one map whose edges meet, and where everything on it is.

use crate::forge::FORGE;
use crate::town::{HOUSE, HOUSES, PROPS};
use crate::town_art::{House, Prop};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// A tile's side.
pub const T: f32 = 48.0;
/// The first planet is 32 by 28 tiles: close to the shape of a wide hexagon's cell. The others
/// are larger, and as wide for their height: `Places::size`.
pub const W: f32 = 32.0 * T;
pub const H: f32 = 28.0 * T;

/// How a map meets itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wrap {
    /// Over the top you come out half the map to the side, as bricks or hexagons lie. Every
    /// way round is about as long, and no corner is farther than another.
    Hexagon,
    /// Over the top you come out straight below.
    Square,
}

/// One planet's ground: how large it is and how its edges meet. Ask `World::globe()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Globe {
    pub wrap: Wrap,
    /// In pixels.
    pub w: f32,
    pub h: f32,
}

impl Globe {
    /// `size` is in tiles.
    pub const fn new(wrap: Wrap, size: (usize, usize)) -> Globe {
        Globe {
            wrap,
            w: size.0 as f32 * T,
            h: size.1 as f32 * T,
        }
    }

    fn shift(self) -> f32 {
        if self.wrap == Wrap::Hexagon {
            self.w / 2.0
        } else {
            0.0
        }
    }

    /// The shortest way from `a` to `b`, over any edge.
    pub fn delta(self, a: Vec2, b: Vec2) -> Vec2 {
        let mut best = Vec2::ZERO;
        let mut least = f32::MAX;
        for j in [0.0, -1.0, 1.0] {
            let dx = b.x - a.x + j * self.shift();
            let way = vec2(dx - (dx / self.w).round() * self.w, b.y - a.y + j * self.h);
            if way.dot(way) < least {
                least = way.dot(way);
                best = way;
            }
        }
        best
    }

    pub fn distance(self, a: Vec2, b: Vec2) -> f32 {
        self.delta(a, b).length()
    }

    /// The same place, on the one real map.
    pub fn norm(self, p: Vec2) -> Vec2 {
        let turns = (p.y / self.h).floor();
        let y = (p.y - turns * self.h).clamp(0.0, self.h - 0.001);
        vec2(
            (p.x - turns * self.shift())
                .rem_euclid(self.w)
                .min(self.w - 0.001),
            y,
        )
    }

    /// Whether a place is on the one real map.
    pub fn holds(self, p: Vec2) -> bool {
        (0.0..self.w).contains(&p.x) && (0.0..self.h).contains(&p.y)
    }

    /// Every place in a view of `size` about `cam` where `p` shows, given a margin.
    pub fn copies(self, p: Vec2, cam: Vec2, size: Vec2, margin: f32) -> Vec<Vec2> {
        let mut out = Vec::new();
        for j in -2..=2 {
            let y = p.y + j as f32 * self.h - cam.y + size.y / 2.0;
            if y < -margin || y > size.y + margin {
                continue;
            }
            let x = p.x + j as f32 * self.shift() - cam.x + size.x / 2.0;
            let mut x = (x + margin).rem_euclid(self.w) - margin;
            while x < size.x + margin {
                out.push(vec2(x, y));
                x += self.w;
            }
        }
        out
    }
}

pub const HOME: Vec2 = vec2(15.6 * T, 13.4 * T);
/// Where a load is tipped into the rocket.
pub const HOPPER: Vec2 = vec2(HOME.x + 68.0, HOME.y + 8.0);
/// Where a robot comes out, and where the farmer climbs in.
pub const DOOR: Vec2 = vec2(HOME.x, HOME.y + 20.0);
pub const TRACTOR: Vec2 = vec2(21.6 * T, 13.4 * T);

/// The fields: two hand sized ones, and the long row that runs round the planet. How long that
/// is, and how many tiles there are, a planet's map says.
pub const COLS: usize = 6;
pub const ROWS: usize = 3;
pub const PLOT: usize = COLS * ROWS;
pub const RING_Y: f32 = 20.6 * T;
/// Rows stand apart, so a robot behind one row does not hide the next.
pub const ROW_PITCH: f32 = 72.0;

/// Which field a tile is in: 0 north, 1 south, 2 the long row.
pub fn field_of(tile: usize) -> usize {
    (tile / PLOT).min(2)
}

/// A tile's row in its field.
pub fn row_of(tile: usize) -> usize {
    if tile < PLOT * 2 {
        tile % PLOT / COLS
    } else {
        0
    }
}

/// What stands where on one planet. The rocket, the tractor and the long row are where they are
/// on every one.
pub struct Places {
    /// Which planet it is, from 0.
    pub planet: u32,
    /// In tiles.
    pub size: (usize, usize),
    /// Each a middle and how far it reaches. The first two are the star pond and the little
    /// one, which the robots know.
    pub ponds: &'static [(Vec2, Vec2)],
    /// The red crate and the blue one.
    pub crates: [Vec2; 2],
    /// The first tile of the north field and of the south one.
    pub fields: [Vec2; 2],
    /// The staked ground about the farm, from one corner to the other: there the farmer plows
    /// fields of their own. A planet without stakes is all theirs: `Tuning::own` says how many
    /// tiles, and with none there is nothing to plow.
    pub yard: Option<(Vec2, Vec2)>,
    /// Rocks: where, how large, and which.
    pub rocks: &'static [(Vec2, f32, u32)],
    /// In tiles.
    pub(crate) trees: &'static [(f32, f32)],
    /// The ways worn between the door, the fields and the tractor.
    pub ways: &'static [&'static [Vec2]],
    /// Those worn wide by many feet.
    pub roads: &'static [&'static [Vec2]],
    /// The street's houses, and what stands about in it.
    pub houses: &'static [(House, Vec2)],
    pub props: &'static [(Prop, Vec2)],
    /// The sleeping rock whose mouth is the way into a cave: its foot.
    pub cave: Option<Vec2>,
    /// The foot of the robot bench.
    pub forge: Vec2,
    /// The bell that calls a crew to the cave, where there is one.
    pub bell: Option<Vec2>,
    /// The middle of the rings the rocket's pups come down on.
    pub pad: Vec2,
    /// The middle of town, where there is room.
    pub square: Vec2,
    /// Where Burr's goods are sold.
    pub hatch: Option<Vec2>,
    /// Where there are no ponds: the one well, and what stands about it.
    pub well: Option<Well>,
}

/// The water of the dry planet.
#[derive(Clone, Copy)]
pub struct Well {
    /// The well itself, with the pump beside it to the right.
    pub pump: Vec2,
    pub tower: Vec2,
    /// The bed of the lake there once was: its middle and how far it reaches.
    pub lake: (Vec2, Vec2),
}

/// How far the rim of the well reaches, the pump's legs and wheel, and the tower's.
pub const WELL_FOOT: Vec2 = vec2(34.0, 13.0);
pub const PUMP_FOOT: Vec2 = vec2(54.0, 13.0);
pub const TOWER_FOOT: Vec2 = vec2(48.0, 15.0);

impl Well {
    /// What nobody walks through.
    pub fn blocks(&self) -> [(Vec2, Vec2); 3] {
        [
            (self.pump + vec2(0.0, -2.0), WELL_FOOT),
            (self.pump + vec2(90.0, -6.0), PUMP_FOOT),
            (self.tower + vec2(0.0, -6.0), TOWER_FOOT),
        ]
    }
}

/// How far the pups' landing rings reach, all together, and how far apart they lie.
pub const PAD: Vec2 = vec2(70.0, 21.0);
pub const RING: f32 = 43.0;

/// How far the bell's posts reach.
pub const BELL_FOOT: Vec2 = vec2(26.0, 10.0);

/// How far the robot bench reaches.
pub const FORGE_FOOT: Vec2 = vec2(62.0, 18.0);

pub(crate) const STEP: Vec2 = vec2(HOME.x, HOME.y + 14.0);

/// The way worn to the sleeping rock.
const CAVE: &[Vec2] = &[
    vec2(22.4 * T, 14.5 * T),
    vec2(25.8 * T, 12.9 * T),
    vec2(28.0 * T, 10.4 * T),
    vec2(28.5 * T, 8.0 * T),
];

/// How many planets there are to land on.
pub const PLANETS: usize = 6;
/// Those with a land and two crops of their own: all but the farmer's own, which comes last.
pub const WILD: usize = 5;
/// The main one, where the town moved to.
pub const MAIN: u32 = 2;
/// The dry one, with its pump and pipes.
pub const DRY: u32 = 3;
/// The one where it is always night.
pub const DARK: u32 = 4;
/// The last, which is all the farmer's own: `quilt.rs`.
pub const YOURS: u32 = 5;

pub static MAPS: [Places; PLANETS] = [
    PEBBLE,
    CUSHION,
    crate::roundabout::PLACES,
    crate::biscuit::PLACES,
    crate::nightcap::PLACES,
    crate::quilt::PLACES,
];

/// The first planet, so small that a lap of it is a stroll.
const PEBBLE: Places = Places {
    planet: 0,
    size: (32, 28),
    ponds: &[
        (vec2(18.4 * T, 6.6 * T), vec2(3.3 * T, 1.7 * T)),
        (vec2(15.4 * T, 17.0 * T), vec2(1.7 * T, 0.95 * T)),
    ],
    crates: [vec2(13.0 * T, 12.6 * T), vec2(27.4 * T, 19.2 * T)],
    fields: [vec2(6.5 * T, 8.0 * T), vec2(6.5 * T, 14.6 * T)],
    yard: None,
    rocks: &[
        (vec2(0.4 * T, 11.6 * T), 1.25, 1),
        (vec2(31.2 * T, 13.1 * T), 1.1, 2),
        (vec2(1.1 * T, 14.6 * T), 1.2, 3),
        (vec2(31.4 * T, 16.4 * T), 0.9, 4),
        (vec2(15.2 * T, 1.4 * T), 1.25, 5),
        (vec2(17.6 * T, 0.7 * T), 1.0, 6),
        (vec2(13.2 * T, 0.6 * T), 1.0, 7),
        (vec2(24.9 * T, 9.8 * T), 0.7, 8),
        (vec2(3.6 * T, 7.4 * T), 0.75, 9),
    ],
    trees: &[
        (3.6, 10.4),
        (13.7, 9.0),
        (28.7, 13.4),
        (24.4, 17.4),
        (3.2, 18.4),
        (23.2, 8.8),
        (9.4, 5.4),
        (12.4, 24.3),
        (23.4, 24.2),
        (1.0, 24.4),
        (16.2, 22.9),
        (26.4, 2.9),
        (10.6, 2.6),
        (30.4, 25.0),
        (11.8, 5.4),
    ],
    ways: &[
        &[
            STEP,
            vec2(STEP.x - 60.0, STEP.y + 36.0),
            vec2(13.0 * T - 10.0, 12.6 * T + 34.0),
            vec2(12.4 * T, 10.6 * T),
        ],
        &[
            STEP,
            vec2(STEP.x - 70.0, STEP.y + 44.0),
            vec2(12.8 * T, 15.0 * T),
            vec2(12.3 * T, 16.4 * T),
        ],
        &[
            STEP,
            vec2(STEP.x + 70.0, STEP.y + 50.0),
            vec2(20.0 * T, 14.6 * T),
            vec2(TRACTOR.x, TRACTOR.y + 14.0),
        ],
        CAVE,
        // past the long row to town, and along its street
        &[
            vec2(20.0 * T, 14.7 * T),
            vec2(19.7 * T, 17.6 * T),
            vec2(19.0 * T, 20.6 * T),
            vec2(18.7 * T, 23.6 * T),
            vec2(18.4 * T, 26.6 * T),
        ],
        &[
            vec2(3.0 * T, 26.7 * T),
            vec2(9.0 * T, 26.9 * T),
            vec2(15.0 * T, 26.6 * T),
            vec2(21.0 * T, 26.9 * T),
            vec2(28.6 * T, 26.7 * T),
        ],
    ],
    houses: HOUSES[0],
    props: PROPS[0],
    cave: Some(vec2(28.6 * T, 7.2 * T)),
    forge: FORGE[0],
    bell: Some(vec2(25.6 * T, 8.4 * T)),
    pad: vec2(HOME.x + 142.0, HOME.y + 118.0),
    roads: &[],
    square: vec2(5.3 * T, 3.6 * T),
    hatch: Some(vec2(9.1 * T, 26.3 * T)),
    well: None,
};

/// The mossy one, half as large again. The fields lie apart, one each side of the rocket, and
/// each has its own crate.
const CUSHION: Places = Places {
    planet: 1,
    size: (48, 42),
    ponds: &[
        (vec2(8.4 * T, 7.4 * T), vec2(3.3 * T, 1.7 * T)),
        (vec2(24.8 * T, 17.0 * T), vec2(1.7 * T, 0.95 * T)),
        // a long one in the new land, that is good for nothing but looking at
        (vec2(36.0 * T, 30.6 * T), vec2(3.8 * T, 1.8 * T)),
    ],
    crates: [vec2(17.3 * T, 9.8 * T), vec2(12.2 * T, 15.4 * T)],
    fields: [vec2(18.6 * T, 6.2 * T), vec2(4.8 * T, 14.2 * T)],
    yard: None,
    rocks: &[
        (vec2(2.6 * T, 11.8 * T), 1.25, 1),
        (vec2(30.9 * T, 14.2 * T), 1.1, 2),
        (vec2(0.8 * T, 15.6 * T), 1.2, 3),
        (vec2(31.2 * T, 11.2 * T), 0.9, 4),
        (vec2(20.4 * T, 1.6 * T), 1.25, 5),
        (vec2(22.8 * T, 0.8 * T), 1.0, 6),
        (vec2(18.2 * T, 0.7 * T), 1.0, 7),
        (vec2(14.6 * T, 8.8 * T), 0.7, 8),
        (vec2(2.2 * T, 6.2 * T), 0.75, 9),
        (vec2(44.0 * T, 16.5 * T), 0.7, 10),
        (vec2(3.5 * T, 31.6 * T), 1.1, 11),
        (vec2(41.8 * T, 29.8 * T), 1.0, 12),
        (vec2(32.6 * T, 38.6 * T), 1.25, 13),
        (vec2(27.2 * T, 29.8 * T), 0.75, 14),
        (vec2(46.9 * T, 11.5 * T), 0.7, 15),
        (vec2(34.5 * T, 37.1 * T), 1.1, 16),
        (vec2(42.0 * T, 16.6 * T), 0.75, 17),
    ],
    trees: &[
        (3.4, 9.4),
        (13.6, 5.0),
        (28.4, 12.0),
        (28.6, 17.8),
        (13.8, 18.4),
        (25.2, 2.8),
        (16.4, 4.2),
        (10.4, 24.6),
        (21.4, 24.2),
        (4.6, 25.2),
        (17.0, 23.4),
        (28.2, 2.2),
        (6.2, 3.0),
        (27.0, 24.8),
        (0.8, 2.6),
        (46.6, 14.4),
        (44.6, 12.6),
        (41.4, 13.6),
        (17.1, 29.5),
        (42.4, 15.0),
        (40.2, 11.3),
        (5.4, 33.8),
        (41.0, 9.8),
        (45.1, 28.2),
        (44.5, 14.8),
        (47.5, 27.7),
        (27.5, 35.9),
        (4.4, 36.3),
        (44.1, 9.6),
        (40.8, 40.3),
        (43.9, 37.3),
        (37.9, 23.7),
        (37.9, 38.7),
        (42.6, 11.2),
        (44.1, 35.6),
        (38.5, 37.1),
        (39.5, 24.4),
        (6.2, 35.1),
        (6.4, 37.3),
        (42.8, 32.9),
        (42.1, 36.7),
    ],
    ways: &[
        &[
            STEP,
            vec2(STEP.x - 60.0, STEP.y + 44.0),
            vec2(12.2 * T + 8.0, 15.4 * T + 34.0),
            vec2(10.6 * T, 16.6 * T),
        ],
        &[
            STEP,
            vec2(STEP.x + 96.0, STEP.y + 8.0),
            vec2(18.2 * T, 11.6 * T),
            vec2(20.6 * T, 10.6 * T),
        ],
        &[
            STEP,
            vec2(STEP.x + 70.0, STEP.y + 50.0),
            vec2(20.0 * T, 14.6 * T),
            vec2(TRACTOR.x, TRACTOR.y + 14.0),
        ],
        CAVE,
        // past the long row to town, and along its street
        &[
            vec2(20.0 * T, 14.7 * T),
            vec2(19.7 * T, 17.6 * T),
            vec2(19.0 * T, 20.6 * T),
            vec2(18.7 * T, 23.6 * T),
            vec2(18.4 * T, 26.6 * T),
        ],
        &[
            vec2(11.0 * T, 26.1 * T),
            vec2(14.6 * T, 26.3 * T),
            vec2(18.4 * T, 26.4 * T),
        ],
        // to the farmer's house, and to the ring of caps
        &[
            vec2(TRACTOR.x + 90.0, TRACTOR.y + 40.0),
            vec2(27.4 * T, 15.8 * T),
            vec2(31.4 * T, 15.6 * T),
            vec2(35.4 * T, 14.4 * T),
        ],
        &[
            vec2(18.4 * T, 26.4 * T),
            vec2(18.6 * T, 29.8 * T),
            vec2(16.4 * T, 32.8 * T),
            vec2(13.4 * T, 34.6 * T),
        ],
    ],
    houses: HOUSES[1],
    props: PROPS[1],
    cave: Some(vec2(28.4 * T, 8.0 * T)),
    forge: FORGE[1],
    bell: Some(vec2(25.5 * T, 9.4 * T)),
    pad: vec2(HOME.x + 142.0, HOME.y + 118.0),
    roads: &[],
    square: vec2(14.6 * T, 27.0 * T),
    hatch: Some(vec2(14.0 * T, 25.7 * T)),
    well: None,
};

/// A planet's place in what is written down for each of them.
pub fn nth(planet: u32) -> usize {
    planet as usize % PLANETS
}

pub fn map(planet: u32) -> &'static Places {
    &MAPS[nth(planet)]
}

/// What a planet is called. The last has the name the farmer gives it: `World::name_of`.
pub fn planet_name(planet: u32) -> &'static str {
    [
        "Pebble",
        "Cushion",
        "Roundabout",
        "Biscuit",
        "Nightcap",
        "Quilt",
    ][nth(planet)]
}

impl Places {
    /// The planet's ground, with its edges meeting so.
    pub fn globe(&self, wrap: Wrap) -> Globe {
        Globe::new(wrap, self.size)
    }

    /// Whether it comes with beds and a long row. On the farmer's own there is only what they plow.
    pub fn has_beds(&self) -> bool {
        self.planet != YOURS
    }

    /// The first tile of each bed it comes with.
    pub fn beds(&self) -> &[Vec2] {
        if self.has_beds() { &self.fields } else { &[] }
    }

    /// Whether so much lies between a height on the map and the long row, or less.
    pub fn by_the_long_row(&self, y: f32, near: f32) -> bool {
        self.has_beds() && (y - RING_Y).abs() < near
    }

    /// How many tiles long the long row is: once round.
    pub fn ring(&self) -> usize {
        if self.has_beds() { self.size.0 } else { 0 }
    }

    /// All the tiles there are: both fields, and the long row after them.
    pub fn tiles(&self) -> usize {
        if self.has_beds() {
            PLOT * 2 + self.ring()
        } else {
            0
        }
    }

    /// The tiles left and right of the `k`th of the long row, which meets itself.
    pub fn along(&self, k: usize) -> [usize; 2] {
        let ring = self.ring();
        [PLOT * 2 + (k + 1) % ring, PLOT * 2 + (k + ring - 1) % ring]
    }

    pub fn tile_at(&self, tile: usize) -> Vec2 {
        if tile < PLOT * 2 {
            let in_field = tile % PLOT;
            self.fields[tile / PLOT]
                + vec2(
                    (in_field % COLS) as f32 * T,
                    (in_field / COLS) as f32 * ROW_PITCH,
                )
        } else {
            vec2(((tile - PLOT * 2) as f32 + 0.5) * T, RING_Y)
        }
    }

    /// The two places robots know to fill up at, and how far each reaches: the ponds, or the
    /// well and the tower.
    pub fn water(&self, i: usize) -> (Vec2, Vec2) {
        match self.well {
            Some(well) if i.is_multiple_of(2) => (well.pump, WELL_FOOT),
            Some(well) => (well.tower, TOWER_FOOT),
            None => self.ponds[i % 2],
        }
    }

    /// Where the picnic is: by the pond, or by the lake that was.
    pub fn picnic(&self) -> (Vec2, Vec2) {
        self.well.map_or_else(|| self.ponds[0], |well| well.lake)
    }

    /// Where a thing of the street's stands, if there is one here.
    pub fn prop(&self, what: Prop) -> Option<Vec2> {
        self.props.iter().find(|p| p.0 == what).map(|p| p.1)
    }

    /// How many times the first planet's ground this one has.
    pub fn times(&self) -> f32 {
        (self.size.0 * self.size.1) as f32 / (32.0 * 28.0)
    }

    pub fn tree(&self, i: usize) -> Vec2 {
        vec2(self.trees[i].0 * T, self.trees[i].1 * T)
    }

    /// Whether a place is under a house, or within `margin` of one, or on the street before it.
    pub fn built(&self, wrap: Globe, at: Vec2, margin: f32) -> bool {
        self.houses.iter().any(|&(house, middle)| {
            let e = wrap.delta(middle, at);
            let r = house.foot() * HOUSE + vec2(margin, margin);
            vec2(e.x / r.x, (e.y + 6.0) / r.y).length() < 1.0
        }) || self.props.iter().any(|&(prop, middle)| {
            let e = wrap.delta(middle, at);
            let r = prop.foot() + vec2(margin, margin) * 0.6;
            vec2(e.x / r.x, e.y / r.y).length() < 1.0
        }) || {
            let e = wrap.delta(self.forge, at);
            let r = FORGE_FOOT + vec2(margin, margin) * 0.6;
            vec2(e.x / r.x, e.y / r.y).length() < 1.0
        } || {
            let e = wrap.delta(self.pad, at);
            let r = PAD + vec2(margin, margin) * 0.6;
            vec2(e.x / r.x, e.y / r.y).length() < 1.0
        } || self.bell.is_some_and(|bell| {
            let e = wrap.delta(bell, at);
            let r = BELL_FOOT + vec2(margin, margin) * 0.6;
            vec2(e.x / r.x, e.y / r.y).length() < 1.0
        }) || self.well.is_some_and(|well| {
            let mut all = well.blocks().to_vec();
            all.push(well.lake);
            all.into_iter().any(|(middle, r)| {
                let e = wrap.delta(middle, at);
                let r = r + vec2(margin, margin) * 0.6;
                vec2(e.x / r.x, e.y / r.y).length() < 1.0
            })
        }) || self.cave.is_some_and(|foot| {
            let e = wrap.delta(foot, at);
            e.x.abs() < 176.0 + margin && (-150.0..50.0 + margin).contains(&e.y)
        })
    }

    /// Whether a place is on a bed: soft going for a wheel.
    pub fn in_beds(&self, at: Vec2) -> bool {
        self.beds().iter().any(|f| {
            at.x > f.x - 24.0
                && at.x < f.x + (COLS as f32 - 0.5) * T
                && at.y > f.y - 34.0
                && at.y < f.y + ROW_PITCH * 2.0 + 24.0
        }) || self.by_the_long_row(at.y, 26.0)
    }

    pub fn trees(&self) -> impl Iterator<Item = Vec2> + '_ {
        (0..self.trees.len()).map(|i| self.tree(i))
    }

    /// What nobody walks through: a middle and how far it reaches.
    pub fn blocks(&self) -> &'static [(Vec2, Vec2)] {
        // worked out once: nothing of it ever moves
        static SOLID: [OnceLock<Vec<(Vec2, Vec2)>>; PLANETS] = [const { OnceLock::new() }; PLANETS];
        SOLID[nth(self.planet)].get_or_init(|| self.work_out())
    }

    fn work_out(&self) -> Vec<(Vec2, Vec2)> {
        let mut out: Vec<(Vec2, Vec2)> = self
            .ponds
            .iter()
            .map(|&(at, r)| (at, r + vec2(8.0, 10.0)))
            .collect();
        out.push((HOME + vec2(0.0, -12.0), vec2(80.0, 24.0)));
        out.extend(
            self.crates
                .iter()
                .map(|&at| (at + vec2(0.0, -5.0), vec2(24.0, 12.0))),
        );
        out.extend(
            self.rocks
                .iter()
                .map(|&(at, s, _)| (at + vec2(0.0, -8.0), vec2(42.0, 20.0) * s)),
        );
        out.extend(self.trees().map(|at| (at, vec2(14.0, 8.0))));
        out.extend(
            self.houses
                .iter()
                .map(|&(house, at)| (at + vec2(0.0, -12.0), house.foot() * HOUSE)),
        );
        for &(prop, at) in self.props {
            let foot = (at + vec2(0.0, -3.0), prop.foot());
            // one walks under the arch, between its legs
            if prop == Prop::Arch {
                out.extend([-90.0, 92.0].map(|x| (foot.0 + vec2(x, 0.0), vec2(40.0, 13.0))));
            } else {
                out.push(foot);
            }
        }
        out.extend(self.well.iter().flat_map(|well| well.blocks()));
        out.push((self.forge + vec2(0.0, -4.0), FORGE_FOOT));
        out.extend(self.bell.map(|at| (at + vec2(0.0, -3.0), BELL_FOOT)));
        out.extend(
            self.cave
                .map(|at| (at + vec2(4.0, -22.0), vec2(178.0, 34.0))),
        );
        if self.planet == MAIN {
            // the bin that the cart of the old mine fills
            out.extend(
                self.cave
                    .map(|at| (at + crate::cart::BIN, vec2(42.0, 13.0))),
            );
        }
        out
    }
}

/// A walk of `step` from `at`, sliding round what is in the way.
pub fn walk(wrap: Globe, blocks: &[(Vec2, Vec2)], at: Vec2, step: Vec2) -> Vec2 {
    let mut to = at + step;
    for &(middle, r) in blocks {
        let e = wrap.delta(middle, to);
        let q = vec2(e.x / r.x, e.y / r.y).length();
        if q >= 1.0 {
            continue;
        }
        let e = if q < 0.05 { vec2(0.0, r.y * 0.05) } else { e };
        let q = q.max(0.05);
        // out to the edge, and a little along it, the way the walk leans
        let side = if e.x * step.y / r.x - e.y * step.x / r.y > 0.0 {
            1.0
        } else {
            -1.0
        };
        let along = vec2(-e.y / r.y * r.x, e.x / r.x * r.y) * (side / q);
        let along = along.normalized() * (step.length() * 0.8);
        to = to + e * (1.0 / q - 1.0) + along;
    }
    wrap.norm(to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn over_the_top_is_half_the_planet_to_the_side() {
        let up = Globe::new(Wrap::Hexagon, (32, 28)).norm(vec2(100.0, -10.0));
        assert_eq!(up, vec2(100.0 + W / 2.0, H - 10.0));
        assert_eq!(
            Globe::new(Wrap::Square, (32, 28)).norm(vec2(100.0, -10.0)),
            vec2(100.0, H - 10.0)
        );
    }

    #[test]
    fn the_shortest_way_leads_there_and_no_place_is_far() {
        for wrap in [Wrap::Hexagon, Wrap::Square].map(|w| Globe::new(w, (32, 28))) {
            let a = vec2(37.0, 90.0);
            let mut far: f32 = 0.0;
            for i in 0..32 {
                for j in 0..28 {
                    let b = vec2(i as f32 * T + 5.0, j as f32 * T + 5.0);
                    let way = wrap.delta(a, b);
                    let end = wrap.norm(a + way);
                    assert!(wrap.distance(end, b) < 0.1, "{b:?} {end:?}");
                    assert!((end - b).length() < 0.1, "{b:?} {end:?}");
                    far = far.max(way.length());
                }
            }
            // a hexagon has no far corner: the farthest place is nearer than a square's
            assert!(
                if wrap.wrap == Wrap::Hexagon {
                    far < 900.0
                } else {
                    far > 980.0
                },
                "{far}"
            );
        }
    }

    #[test]
    fn nothing_stands_in_the_way() {
        for map in &MAPS {
            let wrap = map.globe(Wrap::Hexagon);
            let blocks = map.blocks();
            let clear = |at: Vec2, who: &str| {
                for &(middle, r) in blocks {
                    let e = wrap.delta(middle, at);
                    assert!(
                        vec2(e.x / r.x, e.y / r.y).length() > 1.2,
                        "{who} at {at:?} is in the block at {middle:?}"
                    );
                }
            };
            for tile in 0..map.tiles() {
                clear(map.tile_at(tile), "a tile");
                let far = wrap.distance(map.tile_at(tile), TRACTOR);
                assert!(far > 110.0, "the tractor stands on tile {tile}");
            }
            // where the farmer lands, where robots wait, the hopper and the tractor
            for at in [74.0, -38.0, -67.0, -96.0, -125.0] {
                clear(DOOR + vec2(at, 42.0), "a doorstep");
            }
            clear(HOPPER + vec2(20.0, 24.0), "the hopper");
            clear(TRACTOR, "the tractor");
            // no two things stand in each other
            for (i, &(a, r)) in blocks.iter().enumerate() {
                for &(b, q) in &blocks[..i] {
                    let e = wrap.delta(a, b);
                    let near = vec2(e.x / (r.x + q.x), e.y / (r.y + q.y)).length();
                    assert!(near > 1.0, "{a:?} and {b:?} overlap");
                }
            }
        }
    }
}
