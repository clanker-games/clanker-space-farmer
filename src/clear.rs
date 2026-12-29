//! What keeps a busy field easy to read: who stands in front of a crop goes behind it or lets it
//! peek out, and whoever naps with somebody else moves over a little. All of it is only how the
//! farm is drawn. No rule reads any of it, so a farm brings in the same with or without.

use crate::planet::*;
use crate::{Robot, World};
use engine::prelude::*;

/// How far before the middle of a row its bed goes on.
const BED: f32 = 28.0;
/// The room a crop needs over the front edge of its bed: its leaves may be hidden, its fruit not.
const ROOM: f32 = 26.0;

/// The rows' middles near a place, up or down from it: the three of each field it is beside,
/// and the long one.
fn rows(w: &World, at: Vec2, margin: f32) -> impl Iterator<Item = f32> {
    let wrap = w.globe();
    let fields = w.map().beds().iter().flat_map(move |f| {
        let half = (COLS as f32 - 1.0) * T / 2.0;
        let e = wrap.delta(*f + vec2(half, 0.0), at);
        let beside = e.x.abs() < half + T / 2.0 + margin;
        (0..ROWS)
            .filter(move |_| beside)
            .map(move |k| e.y - k as f32 * ROW_PITCH)
    });
    let long = wrap.delta(vec2(at.x, RING_Y), at).y;
    // the farmer's own, each row once
    let near = move |(plot, tile): (&crate::Plot, &crate::Tile)| {
        let e = wrap.delta(w.map().cell_at(plot.cell), at);
        (tile.tilled && e.x.abs() < T / 2.0 + margin).then_some(e.y)
    };
    let own = w
        .plots
        .iter()
        .zip(&w.tiles[w.first_own()..])
        .filter_map(near);
    fields.chain(w.map().has_beds().then_some(long)).chain(own)
}

/// What to add to a robot's place in the order things are drawn in. One that crosses a bed right
/// before a ripe crop, or naps there, wades behind it: the robot is taller, and the crop is what
/// a player looks for.
pub fn wade(w: &World, r: &Robot) -> f32 {
    let before = |(i, tile): (usize, &crate::Tile)| {
        if tile.crop.is_none() || tile.stage < crate::RIPE {
            return None;
        }
        let e = w.globe().delta(w.tile_at(i), r.pos);
        (e.x.abs() < 46.0 && (0.0..BED).contains(&e.y)).then_some(e.y)
    };
    // two behind one crop keep their order
    let y = w.tiles.iter().enumerate().find_map(before);
    y.map_or(0.0, |y| -y - 1.0 + y / BED * 0.9)
}

/// How far a crop leans to look past the robots before it, whose heads would hide it.
pub fn peek(w: &World, at: Vec2) -> f32 {
    let mut lean = 0.0;
    for r in &w.robots {
        if r.flies() || !r.here() {
            continue;
        }
        let e = w.globe().delta(r.pos, at);
        let (x, down) = (e.x, -e.y);
        if x.abs() > 44.0 || !(18.0..100.0).contains(&down) {
            continue;
        }
        // from where it no longer wades to where its head is under the crop
        let high = crate::view::above(r);
        let hides = ((down - 18.0) / 10.0).min(1.0) * ((high - down) / 24.0).clamp(0.0, 1.0);
        // nothing for one right behind it, so it swings over as a robot goes by
        let aside = (x / 11.0).clamp(-1.0, 1.0) * ((44.0 - x.abs()) / 18.0).min(1.0);
        lean += hides * aside * 0.5;
    }
    lean.clamp(-0.55, 0.55)
}

/// How far to one side each robot should nap from where it is, when another naps in the same
/// place: they would look like one.
fn asides(w: &World) -> Vec<f32> {
    // whoever is oiled or welded stands where the spout or the flame goes
    let held = |r: &Robot| w.robots.iter().any(|o| o.mate == Some(r.id));
    let naps = |r: &Robot| r.nap.is_some() && r.moving <= 0.0 && r.here() && !held(r);
    let aside = |r: &Robot| {
        let mut over = 0.0;
        for o in w.robots.iter().filter(|o| o.id != r.id && naps(o)) {
            let e = w.globe().delta(o.pos, r.pos);
            let near = 1.0 - (vec2(e.x / 52.0, e.y / 46.0).length() - 0.4).max(0.0) / 0.6;
            // with one right behind the other, the one who came first goes left
            let first = if r.id < o.id { -0.5 } else { 0.5 };
            over += (e.x / 14.0 + first).clamp(-1.0, 1.0) * near.max(0.0) * 15.0;
        }
        over.clamp(-22.0, 22.0)
    };
    let each = w.robots.iter();
    each.map(|r| if naps(r) { aside(r) } else { 0.0 }).collect()
}

/// The most it shuffles in a step, slower than anybody walks: no foot may seem to go backwards.
const SHUFFLE: f32 = 0.7;

/// They move over a little at a time, and back as they set out again.
pub fn move_over(w: &mut World) {
    let to = asides(w);
    for (r, to) in w.robots.iter_mut().zip(to) {
        r.over += (to - r.over).clamp(-SHUFFLE, SHUFFLE);
    }
}

/// How high something may be drawn that stands before a row for good, so that it hides no fruit.
/// Nothing if no row is near enough behind it.
pub fn room_before(w: &World, at: Vec2, wide: f32) -> Option<f32> {
    rows(w, at, wide)
        .filter(|y| (BED..190.0).contains(y))
        .map(|y| y - ROOM)
        .min_by(f32::total_cmp)
}

/// How far down a lamp hangs its head, 0 to 1: one that stands before a row would have it right
/// in the crops.
pub fn bow(w: &World, i: usize) -> f32 {
    let at = w.lamp_hops(&w.night.works.lamps[i]).0;
    f32::from(rows(w, at, 10.0).any(|y| (BED..76.0).contains(&y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Event, Tuning};

    #[test]
    fn who_naps_together_moves_apart_a_little_at_a_time() {
        for start in ["busy", "busy_moss", "busy_dark"] {
            let tuning = Tuning {
                start: start.into(),
                ..Tuning::default()
            };
            let mut w = World::new(1, tuning);
            let mut events: Vec<Event> = Vec::new();
            let mut far = 0.0f32;
            for _ in 0..90 * 60 {
                let was: Vec<f32> = w.robots.iter().map(|r| r.over).collect();
                w.step(&Input::NONE, &mut events);
                for (a, r) in was.iter().zip(&w.robots) {
                    assert!((a - r.over).abs() < SHUFFLE + 0.01, "{start}: it jumped");
                    far = far.max(r.over.abs());
                }
            }
            assert!(far > 5.0, "{start}: nobody ever moved over");
        }
    }
}
