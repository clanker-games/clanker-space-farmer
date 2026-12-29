//! The way from one place to another round whatever stands between them, over any edge of the
//! planet. A grid of half tiles is laid over the map, and the straightest way through it taken.

use crate::planet::*;
use engine::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

const CELL: f32 = T / 2.0;
/// How far they keep from what stands about.
const ROOM: f32 = 9.0;

pub struct Grid {
    wrap: Globe,
    /// Cells across and down.
    size: (usize, usize),
    blocks: &'static [(Vec2, Vec2)],
    /// What a step into each cell costs: 0 where nobody goes.
    cost: Vec<u32>,
    /// The blocks that reach into each cell, or near it.
    near: Vec<Vec<u16>>,
}

impl Grid {
    /// The grid of a planet, worked out once: nothing that blocks a way ever moves.
    pub fn of(map: &'static Places, wrap: Wrap) -> &'static Grid {
        static GRIDS: [[OnceLock<Grid>; 2]; PLANETS] =
            [const { [const { OnceLock::new() }; 2] }; PLANETS];
        GRIDS[map.planet as usize][wrap as usize].get_or_init(|| Grid::new(map, wrap))
    }

    /// Fields are walked round where that is not much longer.
    fn new(map: &'static Places, wrap: Wrap) -> Grid {
        let wrap = map.globe(wrap);
        let size = ((wrap.w / CELL) as usize, (wrap.h / CELL) as usize);
        let cells = size.0 * size.1;
        let mut grid = Grid {
            wrap,
            size,
            blocks: map.blocks(),
            cost: vec![2; cells],
            near: vec![Vec::new(); cells],
        };
        // each block goes to the cells it reaches, or comes near
        for (i, &(middle, r)) in grid.blocks.iter().enumerate() {
            let more = ROOM + CELL;
            let first = grid.middle(grid.cell(middle));
            let reach = |r: f32| ((r + more) / CELL).ceil() as i32 + 1;
            for dy in -reach(r.y)..=reach(r.y) {
                for dx in -reach(r.x)..=reach(r.x) {
                    let cell = grid.cell(first + vec2(dx as f32, dy as f32) * CELL);
                    let e = wrap.delta(middle, grid.middle(cell));
                    let new = grid.near[cell].last() != Some(&(i as u16));
                    if new && e.x.abs() < r.x + more && e.y.abs() < r.y + more {
                        grid.near[cell].push(i as u16);
                    }
                }
            }
        }
        for cell in 0..cells {
            let at = grid.middle(cell);
            if !grid.free(at, ROOM) {
                grid.cost[cell] = 0;
            } else if soil(map, at) {
                grid.cost[cell] = 7;
            }
        }
        grid
    }

    fn middle(&self, cell: usize) -> Vec2 {
        vec2(
            ((cell % self.size.0) as f32 + 0.5) * CELL,
            ((cell / self.size.0) as f32 + 0.5) * CELL,
        )
    }

    fn free(&self, at: Vec2, room: f32) -> bool {
        self.near[self.cell(at)].iter().all(|&i| {
            let (middle, r) = self.blocks[i as usize];
            let e = self.wrap.delta(middle, at);
            vec2(e.x / (r.x + room), e.y / (r.y + room)).length() > 1.0
        })
    }

    fn cell(&self, at: Vec2) -> usize {
        let at = self.wrap.norm(at);
        let (x, y) = ((at.x / CELL) as usize, (at.y / CELL) as usize);
        y.min(self.size.1 - 1) * self.size.0 + x.min(self.size.0 - 1)
    }

    /// The nearest cell to a place that can be stood in.
    fn near(&self, at: Vec2) -> usize {
        let here = self.cell(at);
        if self.cost[here] > 0 {
            return here;
        }
        (0..self.cost.len())
            .filter(|&c| self.cost[c] > 0)
            .min_by(|&a, &b| {
                let far = |c| self.wrap.distance(at, self.middle(c));
                far(a).total_cmp(&far(b))
            })
            .unwrap_or(here)
    }

    /// Whether the straight line between two places is free, and over no soil.
    fn sees(&self, a: Vec2, b: Vec2) -> bool {
        let e = self.wrap.delta(a, b);
        let n = (e.length() / 8.0).ceil().max(1.0);
        (0..=n as u32).all(|i| {
            let at = a + e * (i as f32 / n);
            self.cost[self.cell(at)] == 2 && self.free(at, ROOM * 0.5)
        })
    }

    /// The places to walk to in turn, the last of them first. Empty if there is no way.
    pub fn way(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        if self.sees(from, to) {
            return vec![to];
        }
        let (start, goal) = (self.near(from), self.near(to));
        let mut far = vec![u32::MAX; self.cost.len()];
        let mut back = vec![usize::MAX; self.cost.len()];
        let mut open = BinaryHeap::new();
        far[start] = 0;
        open.push(Reverse((0, start)));
        while let Some(Reverse((d, cell))) = open.pop() {
            if cell == goal {
                break;
            }
            if d > far[cell] {
                continue;
            }
            let at = self.middle(cell);
            for (dx, dy, long) in [
                (1.0, 0.0, 5),
                (-1.0, 0.0, 5),
                (0.0, 1.0, 5),
                (0.0, -1.0, 5),
                (1.0, 1.0, 7),
                (1.0, -1.0, 7),
                (-1.0, 1.0, 7),
                (-1.0, -1.0, 7),
            ] {
                let next = self.cell(at + vec2(dx, dy) * CELL);
                if self.cost[next] == 0 {
                    continue;
                }
                let long = d + long * self.cost[next];
                if long < far[next] {
                    far[next] = long;
                    back[next] = cell;
                    open.push(Reverse((long, next)));
                }
            }
        }
        if far[goal] == u32::MAX {
            return Vec::new();
        }
        let mut cells = vec![goal];
        while let Some(&last) = cells.last()
            && last != start
        {
            cells.push(back[last]);
        }
        cells.reverse();
        // straight on for as long as the way is free
        let mut out = Vec::new();
        let mut at = from;
        let mut i = 0;
        while i < cells.len() {
            let mut j = cells.len() - 1;
            while j > i && !self.sees(at, self.middle(cells[j])) {
                j -= 1;
            }
            at = self.middle(cells[j]);
            out.push(at);
            i = j + 1;
        }
        if self.free(to, 0.0) {
            // the cell before the end may lie past it
            if out.len() > 1 && self.sees(out[out.len() - 2], to) {
                out.pop();
            }
            out.push(to);
        }
        out.reverse();
        out
    }
}

/// Whether a place is on a field's soil.
pub(crate) fn soil(map: &Places, at: Vec2) -> bool {
    if map.by_the_long_row(at.y, 28.0) {
        return true;
    }
    map.beds().iter().any(|f| {
        at.x > f.x - 30.0
            && at.x < f.x + (COLS as f32 - 1.0) * T + 30.0
            && at.y > f.y - 28.0
            && at.y < f.y + ROW_PITCH * (ROWS as f32 - 1.0) + 30.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From everywhere to everywhere there is a way, and it goes through nothing.
    #[test]
    fn there_is_a_way_to_everywhere() {
        for planet in 0..PLANETS as u32 {
            let map = map(planet);
            let wrap = map.globe(Wrap::Hexagon);
            let grid = Grid::of(map, Wrap::Hexagon);
            let places: Vec<Vec2> = (0..12)
                .map(|i| {
                    vec2(
                        (i * 5 % 32) as f32 / 32.0 * wrap.w,
                        (i * 11 % 28) as f32 / 28.0 * wrap.h,
                    )
                })
                .map(|at| grid.middle(grid.near(at)))
                .collect();
            for &a in &places {
                for &b in &places {
                    let way = grid.way(a, b);
                    assert!(!way.is_empty(), "no way from {a:?} to {b:?}");
                    let mut at = a;
                    for &next in way.iter().rev() {
                        let e = wrap.delta(at, next);
                        let n = (e.length() / 4.0).ceil().max(1.0);
                        for i in 0..=n as u32 {
                            let q = at + e * (i as f32 / n);
                            assert!(grid.free(q, -1.0), "{q:?} on the way {a:?} to {b:?}");
                        }
                        at = next;
                    }
                    assert!(wrap.distance(at, b) < 1.0);
                }
            }
        }
    }
}
