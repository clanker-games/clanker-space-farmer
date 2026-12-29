//! Fields of the farmer's own. A farm comes with two beds and the long row; on the larger planets
//! there is staked ground about it, and the tractor plows whatever is open there. Tiles that touch
//! are one field, and each field has a flag of its own color, by which the robots' orders name it.
//!
//! The tiles a planet comes with keep the numbers they always had, and those of the farmer's own
//! follow them in `World::tiles`: `World::plots` says where each lies. One that is let go to grass
//! keeps its number for the next that is plowed, so no number of a tile ever changes.

use crate::planet::*;
use crate::{Then, Tile, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// The number of the first field of the farmer's own in an order: 3 is every field.
pub const OWN: u8 = 4;
/// How many of them a farm can have at most: that many on the planet that is all the farmer's
/// own, and half of them elsewhere.
pub const FLAGS: usize = 12;

/// A tile the farmer plowed: its column and its row on the net, and its field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plot {
    pub cell: (u8, u8),
    pub field: u8,
}

/// Where the net's first row lies: its rows go with the long row, and its columns too.
const FIRST_ROW: f32 = RING_Y - RING_ROW as f32 * ROW_PITCH;
/// The long row's own.
const RING_ROW: usize = 13;

/// How far from the middle of a tile of the farmer's own a decoration keeps, to the sides and up
/// and down.
pub(crate) const SOIL: Vec2 = vec2(T / 2.0 + 2.0, 27.0);

/// Tiles on each planet right behind something tall, where nobody would see what is ripe: a row,
/// and its first and last column. `tests/fields.rs` looks at every open tile for more of them.
const SHADED: [&[(u8, u8, u8)]; PLANETS] = [
    &[],
    &[],
    &[
        // the skybean, once it is tall
        (3, 25, 26),
        (5, 23, 23),
        (7, 8, 10),
        (10, 6, 10),
        (10, 34, 38),
        (17, 22, 25),
    ],
    &[
        (6, 37, 38),
        (8, 25, 27),
        (14, 23, 23),
        (15, 14, 15),
        (15, 20, 24),
    ],
    &[
        (3, 26, 26),
        (4, 26, 26),
        (7, 30, 32),
        (6, 37, 37),
        (7, 35, 38),
        (12, 9, 9),
        (14, 22, 22),
        (15, 13, 13),
        (15, 20, 24),
    ],
    &[],
];

/// Why a tile cannot be plowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// Past the stakes, or on a planet with no ground for it.
    Outside,
    /// Plowed already, by the farmer or before they came.
    Plowed,
    /// Something stands there, or people walk there.
    Taken,
    /// As much is plowed as one farm can hold, or there are flags for no more fields.
    Enough,
    Flags,
}

impl Places {
    /// How many rows the net has.
    pub(crate) fn net_rows(&self) -> usize {
        ((self.size.1 as f32 * T - 36.0 - FIRST_ROW) / ROW_PITCH) as usize + 1
    }

    /// The middle of a tile of the net.
    pub fn cell_at(&self, cell: (u8, u8)) -> Vec2 {
        vec2(
            (f32::from(cell.0) + 0.5) * T,
            FIRST_ROW + f32::from(cell.1) * ROW_PITCH,
        )
    }

    /// The tile of the net a place on the map lies in.
    pub fn cell_of(&self, at: Vec2) -> Option<(u8, u8)> {
        let row = ((at.y - FIRST_ROW) / ROW_PITCH).round();
        let col = (at.x / T).floor();
        ((0.0..self.net_rows() as f32).contains(&row) && (0.0..self.size.0 as f32).contains(&col))
            .then_some((col as u8, row as u8))
    }

    fn within(&self, at: Vec2) -> bool {
        self.yard.is_none_or(|(a, b)| {
            at.x > a.x + 20.0 && at.x < b.x - 20.0 && at.y > a.y + 20.0 && at.y < b.y - 20.0
        })
    }

    /// Whether nothing of the planet's own is in the way of a tile of the net.
    fn is_open(&self, cell: (u8, u8)) -> Result<(), Bar> {
        // worked out once: nothing of it ever moves
        static OPEN: [OnceLock<Vec<Result<(), Bar>>>; PLANETS] =
            [const { OnceLock::new() }; PLANETS];
        let all = OPEN[nth(self.planet)].get_or_init(|| {
            let rows = 0..self.net_rows() as u8;
            rows.flat_map(|r| (0..self.size.0 as u8).map(move |c| (c, r)))
                .map(|cell| self.look_at(cell))
                .collect()
        });
        (all.get(usize::from(cell.1) * self.size.0 + usize::from(cell.0))
            .copied())
        .unwrap_or(Err(Bar::Outside))
    }

    /// Every tile of the net that nothing of the planet's own is in the way of.
    pub fn open_cells(&self) -> Vec<(u8, u8)> {
        let rows = 0..self.net_rows() as u8;
        rows.flat_map(|r| (0..self.size.0 as u8).map(move |c| (c, r)))
            .filter(|&cell| self.is_open(cell).is_ok())
            .collect()
    }

    fn look_at(&self, cell: (u8, u8)) -> Result<(), Bar> {
        let wrap = self.globe(Wrap::Hexagon);
        let at = self.cell_at(cell);
        if !self.within(at) {
            return Err(Bar::Outside);
        }
        let (c, r) = cell;
        let shaded = |&(row, a, b): &(u8, u8, u8)| row == r && (a..=b).contains(&c);
        if SHADED[nth(self.planet)].iter().any(shaded) {
            return Err(Bar::Taken);
        }
        // as far from another row as rows are apart, or all but
        let near = |t: usize| {
            let e = wrap.delta(self.tile_at(t), at);
            e.x.abs() < T + 3.0 && e.y.abs() < 60.0
        };
        if (0..self.tiles()).any(near) {
            return Err(Bar::Plowed);
        }
        let half = vec2(T / 2.0, 26.0);
        let blocked = (self.blocks().iter())
            .chain(self.kept_clear().iter())
            .any(|&(middle, r)| {
                crate::decor::meets(wrap.delta(at, middle), half, r + vec2(6.0, 6.0))
            });
        let road = crate::ground::grounds(self.planet).near_road(wrap, at, 34.0);
        if blocked || road {
            return Err(Bar::Taken);
        }
        Ok(())
    }

    /// Where feet, wheels and rockets need the ground.
    fn kept_clear(&self) -> Vec<(Vec2, Vec2)> {
        let mut out = vec![
            // the doorstep, the hopper, and where robots wait for their first order
            (DOOR + vec2(-20.0, 34.0), vec2(130.0, 40.0)),
            (HOPPER, vec2(40.0, 34.0)),
            (TRACTOR, vec2(110.0, 34.0)),
            (self.pad, PAD),
            (self.forge + vec2(0.0, 26.0), vec2(70.0, 34.0)),
        ];
        out.extend(self.crates.map(|at| (at, vec2(66.0, 34.0))));
        out.extend(
            self.cave
                .map(|at| (at + vec2(0.0, 40.0), vec2(120.0, 50.0))),
        );
        out.extend(self.bell.map(|at| (at + vec2(0.0, 20.0), vec2(50.0, 40.0))));
        out.extend(
            self.hatch
                .map(|at| (at + vec2(0.0, 30.0), vec2(60.0, 40.0))),
        );
        out.extend((self.houses.iter()).map(|&(_, at)| (at + vec2(0.0, 40.0), vec2(70.0, 40.0))));
        out.extend(
            (self.props.iter())
                .map(|&(what, at)| (at + vec2(0.0, 12.0), what.foot() + vec2(24.0, 30.0))),
        );
        for tap in crate::water::taps(map(self.planet)) {
            out.push((tap.at, vec2(30.0, 26.0)));
        }
        if let Some(well) = self.well {
            out.push((well.tower + crate::water::REEL, vec2(44.0, 34.0)));
            out.push((well.pump + crate::water::WHEEL, vec2(50.0, 44.0)));
        }
        out
    }
}

impl World {
    /// How many of `tiles` the planet came with.
    pub fn first_own(&self) -> usize {
        self.map().tiles()
    }

    pub fn tile_at(&self, tile: usize) -> Vec2 {
        match self.plot(tile) {
            Some(plot) => self.map().cell_at(plot.cell),
            None => self.map().tile_at(tile),
        }
    }

    /// What there is to know of a tile of the farmer's own.
    pub fn plot(&self, tile: usize) -> Option<&Plot> {
        self.plots.get(tile.checked_sub(self.first_own())?)
    }

    /// The field a tile is in, as an order names it: 0 north, 1 south, 2 the long row, and from
    /// `OWN` on the farmer's own.
    pub fn field_of(&self, tile: usize) -> usize {
        self.plot(tile)
            .map_or_else(|| field_of(tile), |plot| plot.field.into())
    }

    /// The tile of the farmer's own that is plowed at a place of the net.
    pub fn plowed_at(&self, cell: (u8, u8)) -> Option<usize> {
        let first = self.first_own();
        (0..self.plots.len())
            .find(|&k| self.plots[k].cell == cell && self.tiles[first + k].tilled)
            .map(|k| first + k)
    }

    /// The tiles next to one in its row, first the one after it.
    pub fn next_to(&self, tile: usize) -> [Option<usize>; 2] {
        let map = self.map();
        if let Some(plot) = self.plot(tile) {
            let wide = map.size.0;
            let (c, r) = (usize::from(plot.cell.0), plot.cell.1);
            return [c + 1, c + wide - 1].map(|c| self.plowed_at(((c % wide) as u8, r)));
        }
        if tile >= PLOT * 2 {
            return map.along(tile - PLOT * 2).map(Some);
        }
        let c = tile % COLS;
        [
            (c + 1 < COLS).then_some(tile + 1),
            tile.checked_sub(1).filter(|_| c > 0),
        ]
    }

    /// Which row a planter counts a tile in: the long row is one for each of its tiles.
    pub(crate) fn planters_row(&self, tile: usize) -> usize {
        match self.plot(tile) {
            Some(plot) => plot.cell.1.into(),
            None if field_of(tile) == 2 => tile,
            None => row_of(tile),
        }
    }

    /// Where a tile comes for whoever goes along one row after another, whenever it was plowed.
    pub(crate) fn row_by_row(&self, tile: usize) -> usize {
        self.plot(tile).map_or(tile, |plot| {
            let row = usize::from(plot.cell.1) * self.map().size.0;
            self.first_own() + row + usize::from(plot.cell.0)
        })
    }

    /// How many tiles the farmer has plowed of their own, and how many there can be.
    pub fn own_tiles(&self) -> (usize, usize) {
        let n = self.tiles[self.first_own()..]
            .iter()
            .filter(|t| t.tilled)
            .count();
        (n, self.tuning.own[nth(self.planet)])
    }

    /// The fields of the farmer's own that there are, by their number in an order.
    pub fn own_fields(&self) -> Vec<u8> {
        let mut there = [false; FLAGS];
        for (plot, tile) in self.plots.iter().zip(&self.tiles[self.first_own()..]) {
            if tile.tilled {
                there[usize::from(plot.field - OWN)] = true;
            }
        }
        (OWN..OWN + FLAGS as u8)
            .filter(|&f| there[usize::from(f - OWN)])
            .collect()
    }

    /// Whether a place is on soil the farmer plowed for a field of their own, or so near it, to
    /// the sides and up and down from the middle of a tile.
    pub(crate) fn on_own_soil(&self, at: Vec2, near: Vec2) -> bool {
        let (map, wrap, first) = (self.map(), self.globe(), self.first_own());
        self.plots
            .iter()
            .zip(&self.tiles[first..])
            .any(|(plot, tile)| {
                let e = wrap.delta(map.cell_at(plot.cell), at);
                tile.tilled && e.x.abs() < near.x && e.y.abs() < near.y
            })
    }

    /// The tiles of one of the farmer's own fields.
    pub fn tiles_of(&self, field: u8) -> impl Iterator<Item = usize> {
        let first = self.first_own();
        (self.plots.iter().enumerate())
            .filter(move |&(k, plot)| plot.field == field && self.tiles[first + k].tilled)
            .map(move |(k, _)| first + k)
    }

    /// The head of one of the farmer's own fields, where its flag stands: the first tile of the
    /// row in it that was plowed first.
    pub fn head_of(&self, field: u8) -> Option<Vec2> {
        let mut tile = self.tiles_of(field).next()?;
        for _ in 0..self.map().size.0 {
            let [_, before] = self.next_to(tile);
            match before {
                Some(next) if self.field_of(next) == usize::from(field) => tile = next,
                _ => break,
            }
        }
        Some(self.tile_at(tile))
    }

    /// Whether a tile of the net can be plowed.
    pub fn may_plow(&self, cell: (u8, u8)) -> Result<(), Bar> {
        let (n, most) = self.own_tiles();
        if most == 0 {
            return Err(Bar::Outside);
        }
        self.map().is_open(cell)?;
        if self.plowed_at(cell).is_some() {
            return Err(Bar::Plowed);
        }
        let (wrap, at) = (self.globe(), self.map().cell_at(cell));
        let half = vec2(T / 2.0, 26.0);
        let pieces = self.decor.placed.iter().any(|it| {
            let (e, r) = (wrap.delta(at, it.at(wrap)), it.half());
            // as near as `has_room` lets a piece come to soil, or a save would put it in the box
            e.x.abs() < SOIL.x + r.x && e.y.abs() < SOIL.y + r.y
        });
        let lamps = self.night.works.lamps.iter().any(|lamp| {
            let e = wrap.delta(lamp.at, at);
            e.x.abs() < T / 2.0 + 14.0 && e.y.abs() < 32.0
        });
        let ways = self.ways_in();
        let way = (ways.iter()).any(|&(way, r)| crate::decor::meets(wrap.delta(at, way), half, r));
        if pieces || lamps || way {
            return Err(Bar::Taken);
        }
        if n >= most {
            return Err(Bar::Enough);
        }
        if self.field_for(cell).is_none() {
            return Err(Bar::Flags);
        }
        Ok(())
    }

    /// How many fields of the farmer's own there can be here.
    pub fn flags(&self) -> u8 {
        FLAGS as u8 / if self.on_own() { 1 } else { 2 }
    }

    /// The field a tile would be part of: that of a tile it touches, or a new one.
    fn field_for(&self, cell: (u8, u8)) -> Option<u8> {
        if let Some(&field) = self.touching(cell).first() {
            return Some(field);
        }
        let there = self.own_fields();
        (OWN..OWN + self.flags()).find(|f| !there.contains(f))
    }

    /// The farmer's own fields that a tile touches, the largest first.
    fn touching(&self, (c, r): (u8, u8)) -> Vec<u8> {
        let wide = self.map().size.0 as u8;
        let around = [
            Some(((c + 1) % wide, r)),
            Some(((c + wide - 1) % wide, r)),
            r.checked_sub(1).map(|r| (c, r)),
            Some((c, r + 1)),
        ];
        let mut fields: Vec<u8> = (around.into_iter().flatten())
            .filter_map(|cell| self.plowed_at(cell))
            .filter_map(|tile| self.plot(tile))
            .map(|plot| plot.field)
            .collect();
        fields.sort_unstable();
        fields.dedup();
        // of two as large, the one that was there first
        fields.sort_by_key(|&f| std::cmp::Reverse(self.tiles_of(f).count()));
        fields
    }

    /// Two fields that meet are one from then on, the larger one, and whoever was told to see
    /// to the other sees to that.
    fn takes_in(&mut self, field: u8, other: u8) {
        for plot in self.plots.iter_mut().filter(|p| p.field == other) {
            plot.field = field;
        }
        for r in &mut self.robots {
            for order in std::iter::once(&mut r.order).chain(&mut r.also) {
                if order.field == other {
                    order.field = field;
                }
                // what is past the crates' numbers is a field, whoever it was told to
                if order.then == Some(Then::Go(other)) {
                    order.then = Some(Then::Go(field));
                }
                if order.then == Some(Then::Go(order.field)) {
                    order.then = Some(Then::Rest);
                }
            }
        }
        self.taps_join(field, other);
    }

    /// Plows a tile of the net, if it can be: its number.
    pub(crate) fn plow_cell(&mut self, cell: (u8, u8)) -> Result<usize, Bar> {
        self.may_plow(cell)?;
        let field = self.field_for(cell).ok_or(Bar::Flags)?;
        for other in self.touching(cell).into_iter().skip(1) {
            self.takes_in(field, other);
        }
        let plot = Plot { cell, field };
        let first = self.first_own();
        let mut bare = Tile::bare();
        bare.tilled = true;
        // the place of one that is grass again, or a new one
        let k = (0..self.plots.len()).find(|&k| !self.tiles[first + k].tilled);
        let k = match k {
            Some(k) => {
                self.plots[k] = plot;
                self.tiles[first + k] = bare;
                k
            }
            None => {
                self.plots.push(plot);
                self.tiles.push(bare);
                self.plots.len() - 1
            }
        };
        Ok(first + k)
    }

    /// Lets an empty tile of the farmer's own go to grass again.
    pub(crate) fn let_go(&mut self, tile: usize) -> bool {
        let goes =
            self.plot(tile).is_some() && self.tiles[tile].tilled && self.tiles[tile].crop.is_none();
        if goes {
            self.tiles[tile] = Tile::bare();
        }
        goes
    }
}

/// So many tiles on end in one row of soil.
pub(crate) struct Stretch {
    /// The first of them, and where the middle of it all lies.
    pub first: usize,
    pub middle: Vec2,
    pub n: usize,
    /// It meets itself round the planet.
    pub round: bool,
}

impl World {
    /// Every stretch of soil that is as long as what is plowed: of the long row, and of the
    /// farmer's own fields.
    pub(crate) fn stretches(&self) -> Vec<Stretch> {
        let map = self.map();
        let wide = map.size.0;
        let first = self.first_own();
        // which tile lies where on the net, the long row first
        let mut net = vec![usize::MAX; wide * map.net_rows()];
        for k in 0..map.ring() {
            if self.tiles[PLOT * 2 + k].tilled {
                net[RING_ROW * wide + k] = PLOT * 2 + k;
            }
        }
        for (k, plot) in self.plots.iter().enumerate() {
            if self.tiles[first + k].tilled {
                net[usize::from(plot.cell.1) * wide + usize::from(plot.cell.0)] = first + k;
            }
        }
        let mut out = Vec::new();
        for row in net.chunks(wide) {
            let there = |c: usize| row[c % wide] != usize::MAX;
            let round = (0..wide).all(there);
            for (c, &tile) in row.iter().enumerate() {
                if !there(c) || !round && there(c + wide - 1) || round && c > 0 {
                    continue;
                }
                let n = (0..wide).take_while(|k| there(c + k)).count();
                let at = self.tile_at(tile);
                out.push(Stretch {
                    first: tile,
                    middle: self.globe().norm(at + vec2((n - 1) as f32 * T / 2.0, 0.0)),
                    n,
                    round,
                });
            }
        }
        out
    }
}

/// What must hold of the farmer's own tiles on a planet.
pub(crate) fn check(plots: &[Plot], tiles: &[Tile], planet: u32) -> Result<(), String> {
    let map = map(planet);
    let first = map.tiles();
    if tiles.len() != first + plots.len() {
        return Err(format!(
            "{} tiles on planet {planet}, not {first} and {} more",
            tiles.len(),
            plots.len()
        ));
    }
    for (k, plot) in plots.iter().enumerate() {
        let there =
            usize::from(plot.cell.0) < map.size.0 && usize::from(plot.cell.1) < map.net_rows();
        let named = (OWN..OWN + FLAGS as u8).contains(&plot.field);
        let twice = tiles[first + k].tilled
            && (0..k).any(|j| tiles[first + j].tilled && plots[j].cell == plot.cell);
        if !there || !named || twice {
            return Err(format!("tile {} on planet {planet} is {plot:?}", first + k));
        }
    }
    Ok(())
}
