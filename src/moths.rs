//! The young moths of the lamp works, once their aunt has gone and it is light down there: they
//! move up to the farm on Nightcap. Each has a small lamp of its own under it, and settles over
//! whatever stretch of a row has the most crops with no other light on them. With nothing to
//! light they go round a lamp, as moths do. They see to it whether or not the farmer is there.

use crate::lamps::Pool;
use crate::planet::*;
use crate::{RIPE, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Steps from one time a moth looks round to the next.
const LOOKS: u32 = 90;

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Moth {
    pub at: Vec2,
    /// Where it is going, or hovers.
    pub to: Vec2,
    /// It has crops to light there, and does not only go round a lamp.
    pub shines: bool,
}

/// Places a moth could hover over: each half of each row, and every third tile of the long one.
fn perches(w: &World) -> Vec<Vec2> {
    let map = w.map();
    let half = COLS / 2;
    let short = (0..PLOT * 2 / half).map(|k| k * half + half / 2);
    let long = (0..map.ring()).step_by(3).map(|k| PLOT * 2 + k);
    // and every third of the farmer's own, rows apart in turns
    let own = (map.tiles()..w.tiles.len()).filter(|&i| {
        w.tiles[i].tilled
            && w.plot(i)
                .is_some_and(|p| (p.cell.0 + p.cell.1 % 3).is_multiple_of(3))
    });
    short.chain(long).chain(own).map(|i| w.tile_at(i)).collect()
}

impl World {
    /// They come up out of the cave, as many as there are.
    pub(crate) fn moths_move_up(&mut self) {
        if !self.is_dark() || !self.night.works.moths.is_empty() {
            return;
        }
        let door = self.map().cave.unwrap_or(HOME);
        self.night.works.moths = (0..self.tuning.moths)
            .map(|i| {
                let at = self.globe().norm(door + vec2(i as f32 * 26.0 - 26.0, 20.0));
                Moth {
                    at,
                    to: at,
                    shines: false,
                }
            })
            .collect();
    }

    pub(crate) fn moth_pool(&self, moth: &Moth) -> Pool {
        let [x, y] = self.tuning.moth_light;
        Pool {
            at: moth.at,
            reach: vec2(x, y),
        }
    }

    /// One step of them all.
    pub(crate) fn step_moths(&mut self) {
        let n = self.night.works.moths.len();
        if n == 0 {
            return;
        }
        let globe = self.globe();
        for i in 0..n {
            let looks = self.night.works.turn + i as u32 * (LOOKS / 3);
            if looks.is_multiple_of(LOOKS) {
                self.moth_looks(i);
            }
            let moth = &mut self.night.works.moths[i];
            let e = globe.delta(moth.at, moth.to);
            let step = e.normalized() * (self.tuning.moth_flies * DT).min(e.length());
            moth.at = globe.norm(moth.at + step);
        }
    }

    /// Where it is needed most, as long as that is worth the way.
    fn moth_looks(&mut self, i: usize) {
        let (map, globe) = (self.map(), self.globe());
        let [x, y] = self.tuning.moth_light;
        let reach = vec2(x, y);
        let own = &self.night.works.moths;
        // the light there is without this one: lamps that stay, and where the others go
        let lamps = self.night.works.lamps.iter();
        let mut others: Vec<Pool> = lamps
            .filter(|l| !l.strolls)
            .map(|l| Pool {
                at: l.at,
                reach: self.lamp_reach(),
            })
            .collect();
        let rest = own.iter().enumerate().filter(|(k, m)| *k != i && m.shines);
        others.extend(rest.map(|(_, m)| Pool { at: m.to, reach }));
        let wants: Vec<(Vec2, f32)> = (0..self.tiles.len())
            .filter(|&t| {
                let tile = &self.tiles[t];
                tile.crop.is_some() && tile.stage < RIPE
            })
            .map(|t| {
                // light does nothing for who is dry, and may never be watered
                let tile = &self.tiles[t];
                let dry = tile.thirsty() && tile.wet <= 0.0;
                (self.tile_at(t), if dry { 0.2 } else { 1.0 })
            })
            .filter(|&(at, _)| !others.iter().any(|p| p.covers(globe, at)))
            .collect();
        let was = own[i];
        let worth = |at: Vec2| {
            let pool = Pool { at, reach };
            let there = wants.iter().filter(|q| pool.covers(globe, q.0));
            there.map(|q| q.1).sum::<f32>()
        };
        // a little is not worth leaving for
        let best = perches(self)
            .into_iter()
            .map(|at| (worth(at) - globe.distance(was.to, at) * 0.0012, at))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let stays = if was.shines { worth(was.to) + 1.0 } else { 0.0 };
        let moth = match best {
            _ if stays > 1.0 && best.is_none_or(|b| b.0 <= stays) => was,
            Some((n, at)) if worth(at) > 0.0 && n > -1.0 => Moth {
                to: at,
                shines: true,
                ..was
            },
            _ => {
                // round the nearest lamp with it
                let lamps = self.night.works.lamps.iter().map(|l| l.at);
                let home = map.cave.unwrap_or(HOME);
                let far = |at: &Vec2| globe.distance(was.at, *at);
                let to = lamps.min_by(|a, b| far(a).total_cmp(&far(b)));
                Moth {
                    to: globe.norm(to.unwrap_or(home) + vec2(i as f32 * 30.0 - 30.0, 8.0)),
                    shines: false,
                    ..was
                }
            }
        };
        self.night.works.moths[i] = moth;
    }
}
