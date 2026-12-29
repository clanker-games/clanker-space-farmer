//! Starts on the planet that is all the farmer's own: the first landing on it, and what somebody
//! has made of it who has been there for weeks.

use crate::crop_art::Crop;
use crate::looks::LONG;
use crate::parts::{Body::*, Make, Mover::*};
use crate::planet::*;
use crate::robot_art::Kind;
use crate::{Then, What, World};
use engine::prelude::*;

/// A piece of a field: from which column and row of the net to which, and what grows there by
/// turns.
type Bed = ([u8; 4], &'static [Crop]);

/// Fields as somebody lays them out who may do it anywhere: long ones by the rocket, a round one
/// about a pond, and a small one here and there where the ground looked good.
const BEDS: &[Bed] = &[
    ([23, 12, 32, 12], &[Crop::Melon]),
    ([23, 13, 32, 13], &[Crop::Berry]),
    ([23, 14, 32, 14], &[Crop::Vine]),
    ([23, 15, 32, 15], &[Crop::Root]),
    ([3, 13, 13, 13], &[Crop::Stalk, Crop::Cloud]),
    ([3, 14, 13, 14], &[Crop::Cloud, Crop::Stalk]),
    ([2, 16, 9, 17], &[Crop::Bulb]),
    ([36, 7, 44, 8], &[Crop::Tip]),
    ([36, 12, 45, 13], &[Crop::Leek, Crop::Blue]),
    ([24, 5, 31, 5], &[Crop::Cloud]),
    ([49, 17, 57, 19], &[Crop::Stalk, Crop::Berry, Crop::Tip]),
    ([28, 24, 37, 25], &[Crop::Melon, Crop::Vine]),
];

/// The grounds on the patches of that planet, a row of them for each line: 0 is bare cloth, and
/// the rest a planet's number and one more.
const LANDS: [[u8; crate::ACROSS]; 7] = [
    [2, 0, 3, 3, 0, 4, 4, 0],
    [3, 0, 2, 2, 4, 5, 0, 1],
    [4, 4, 0, 1, 2, 5, 5, 3],
    [0, 1, 1, 0, 2, 0, 3, 3],
    [5, 5, 0, 2, 0, 1, 1, 0],
    [0, 3, 3, 4, 4, 0, 2, 2],
    [1, 0, 5, 0, 1, 3, 0, 4],
];

/// Whoever has seen all five planets and the skybean in flower lands on a sixth.
pub(crate) fn lands(world: &mut World) {
    world.quilt.open = true;
    world.fly_to(YOURS, [0; crate::CROPS]);
    world.news = None;
    world.lessons.taken.retain(|t| t.lesson != "quilt");
}

fn sown(world: &mut World, beds: &[Bed]) {
    for &([a, top, b, bottom], crops) in beds {
        for (c, r) in (top..=bottom).flat_map(|r| (a..=b).map(move |c| (c, r))) {
            let Ok(i) = world.plow_cell((c, r)) else {
                continue;
            };
            let tile = &mut world.tiles[i];
            tile.plant(crops[usize::from(c + r) % crops.len()]);
            tile.stage = ((usize::from(c) * 3 + usize::from(r) * 5) % 7).min(4) as u8;
            tile.since = LONG;
            tile.wet = f32::from((c % 18 * 7 + r) % 18);
        }
    }
}

/// Everybody has a field of their own to see to.
fn told(world: &mut World) {
    let fields = world.own_fields();
    for i in 0..world.robots.len() {
        let field = fields[i % fields.len()];
        let tiles: Vec<usize> = world.tiles_of(field).collect();
        let at = world.tile_at(tiles[(i * 29 + 7) % tiles.len()]) + vec2(24.0, 36.0);
        let at = world.globe().norm(at);
        let r = &mut world.robots[i];
        (r.ordered, r.nap, r.age, r.can, r.pos) = (true, None, 1000, 3, at);
        r.order.what = What::Either;
        r.order.field = field;
        r.order.own = true;
        r.order.then = Some(Then::Rest);
        r.order.crate_ = (i / 4 % 2) as u8;
    }
}

/// So many robots of parts more, each of another shape than the last.
fn built(world: &mut World, n: usize) {
    for i in 0..n {
        let make = Make {
            body: [Tin, Barrel, Thimble][i / 2 % 3],
            mover: [Legs, Wheel, Spring, Balloon][(i + i / 4) % 4],
            coat: (i * 5 % 6) as u8,
            name: 8 + i as u8,
            clean: 0.9,
            irons: [0.0; 3],
        };
        let kind = [Kind::Waterer, Kind::Picker, Kind::Planter, Kind::Hauler][i % 4];
        let id = world.ids.next_id();
        world
            .robots
            .push(crate::Robot::built(id, kind, make, TRACTOR));
    }
    world.forge.mills = 5;
    world.forge.built = world.forge.built.max(n as u32);
}

/// The planet after some weeks.
pub(crate) fn grown(world: &mut World) {
    world.quilt.grounds = 0b11111;
    for (k, &land) in LANDS.iter().flatten().enumerate() {
        world.quilt.patches[k].land = land;
    }
    world.quilt.name = 1;
    sown(world, BEDS);
    world.robots.retain(|r| r.made.is_none());
    built(world, 8);
    told(world);
    for (i, crop) in Crop::ALL.into_iter().enumerate() {
        world.crates[i % 2][crop] = [3, 1, 4, 2, 5, 2, 6, 1, 2, 3][i];
        world.store[i] = [64, 41, 38, 52, 70, 33, 21, 44, 18, 26][i];
    }
    crate::scenarios::own_garden(world);
    world.farmer.pos = vec2(21.0 * T, 16.6 * T);
}

/// As much as it can hold, all of it round one place.
pub(crate) fn full(world: &mut World) {
    grown(world);
    world.robots.retain(|r| r.made.is_none());
    built(world, crate::MOST_BUILT[YOURS as usize]);
    let open = world.map().open_cells();
    let near = world.farmer.pos + vec2(260.0, 40.0);
    let mut cells: Vec<(u8, u8)> = open.to_vec();
    let (map, wrap) = (world.map(), world.globe());
    let far = |c: &(u8, u8)| {
        let e = wrap.delta(near, map.cell_at(*c));
        vec2(e.x, e.y * 1.6).length()
    };
    cells.sort_by(|a, b| far(a).total_cmp(&far(b)));
    // what lies far off first makes room for it
    let mut tiles: Vec<usize> = (0..world.tiles.len()).collect();
    tiles.sort_by_key(|&t| std::cmp::Reverse(wrap.distance(near, world.tile_at(t)) as u32));
    for t in tiles.into_iter().take(150) {
        world.tiles[t].crop = None;
        world.tiles[t].stage = 0;
        world.let_go(t);
    }
    for (n, cell) in cells.into_iter().enumerate() {
        if let Ok(i) = world.plow_cell(cell) {
            let tile = &mut world.tiles[i];
            tile.plant(Crop::ALL[(usize::from(cell.1) + usize::from(cell.0) / 6) % 10]);
            tile.stage = (n % 7).min(4) as u8;
            tile.since = LONG;
            tile.wet = (n * 7 % 18) as f32;
        }
    }
    told(world);
}
