//! The way from one place to another round whatever stands between them, over any edge of the
//! planet. A grid of half tiles is laid over the map, and the straightest way through it taken.

use crate::planet::*;
use engine::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const CELL: f32 = T / 2.0;
const GW: usize = (W / CELL) as usize;
const GH: usize = (H / CELL) as usize;
/// How far they keep from what stands about.
const ROOM: f32 = 9.0;

pub struct Grid<'a> {
    wrap: Wrap,
    blocks: &'a [(Vec2, Vec2)],
    /// What a step into each cell costs: 0 where nobody goes.
    cost: Vec<u32>,
}

fn middle(cell: usize) -> Vec2 {
    vec2(
        ((cell % GW) as f32 + 0.5) * CELL,
        ((cell / GW) as f32 + 0.5) * CELL,
    )
}

impl<'a> Grid<'a> {
    /// `fields` are walked round where that is not much longer.
    pub fn new(wrap: Wrap, blocks: &'a [(Vec2, Vec2)], map: &Places) -> Grid<'a> {
        let mut grid = Grid {
            wrap,
            blocks,
            cost: vec![2; GW * GH],
        };
        for cell in 0..GW * GH {
            let at = middle(cell);
            if !grid.free(at, ROOM) {
                grid.cost[cell] = 0;
            } else if soil(map, at) {
                grid.cost[cell] = 7;
            }
        }
        grid
    }

    fn free(&self, at: Vec2, room: f32) -> bool {
        self.blocks.iter().all(|&(middle, r)| {
            let e = self.wrap.delta(middle, at);
            // most are far off
            e.x.abs() > r.x + room
                || e.y.abs() > r.y + room
                || vec2(e.x / (r.x + room), e.y / (r.y + room)).length() > 1.0
        })
    }

    fn cell(&self, at: Vec2) -> usize {
        let at = self.wrap.norm(at);
        let (x, y) = ((at.x / CELL) as usize, (at.y / CELL) as usize);
        y.min(GH - 1) * GW + x.min(GW - 1)
    }

    /// The nearest cell to a place that can be stood in.
    fn near(&self, at: Vec2) -> usize {
        let here = self.cell(at);
        if self.cost[here] > 0 {
            return here;
        }
        (0..GW * GH)
            .filter(|&c| self.cost[c] > 0)
            .min_by(|&a, &b| {
                let far = |c| self.wrap.distance(at, middle(c));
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
        let mut far = vec![u32::MAX; GW * GH];
        let mut back = vec![usize::MAX; GW * GH];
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
            let at = middle(cell);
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
            while j > i && !self.sees(at, middle(cells[j])) {
                j -= 1;
            }
            at = middle(cells[j]);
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
    if (at.y - RING_Y).abs() < 28.0 {
        return true;
    }
    map.fields.iter().any(|f| {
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
        let wrap = Wrap::Hexagon;
        for planet in 0..2 {
            let map = map(planet);
            let blocks = map.blocks();
            let grid = Grid::new(wrap, &blocks, map);
            let places: Vec<Vec2> = (0..12)
                .map(|i| vec2((i * 5 % 32) as f32 * T, (i * 11 % 28) as f32 * T))
                .map(|at| middle(grid.near(at)))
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
