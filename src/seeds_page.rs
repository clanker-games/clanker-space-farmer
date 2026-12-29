//! The seed tray, for a planet where more than two crops grow: a drawer for each, and below it
//! the quirky seed there is of it. One press opens it, and the next one picks.

use crate::crop_art::{Crop, picked};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::{Event, Scene, World};
use engine::prelude::*;

const WIDE: f32 = 104.0;
const HIGH: f32 = 86.0;
const BOTTOM: f32 = 634.0;

/// A drawer: the crop, and whether it is the quirky seed.
type Drawer = (Crop, bool);

impl World {
    /// The drawers by their rows: the first crop of each planet, the second, and then the quirky
    /// ones, with a gap where there is none.
    fn drawers(&self) -> Vec<[Option<Drawer>; WILD]> {
        let there = self.quirky_seeds();
        let row = |k: usize, quirky: bool| {
            Crop::PAIRS.map(|pair| {
                let crop = pair[k];
                (!quirky || there[crop as usize]).then_some((crop, quirky))
            })
        };
        let all = [(0, false), (1, false), (0, true), (1, true)];
        all.map(|(k, quirky)| row(k, quirky))
            .into_iter()
            .filter(|row| row.iter().any(Option::is_some))
            .collect()
    }

    pub(crate) fn open_seeds(&mut self, events: &mut Vec<Event>) {
        self.farmer.moving = 0.0;
        let now = (self.farmer.seed, self.farmer.quirky);
        let at = self.drawers().iter().enumerate().find_map(|(r, row)| {
            let c = row.iter().position(|&d| d == Some(now))?;
            Some(r * WILD + c)
        });
        self.pick = at.unwrap_or(0) as u32;
        self.go(Scene::Seeds);
        events.push(Event::Chose);
    }

    pub(crate) fn step_seeds(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let pressed = input.newly_pressed(&self.prev);
        let rows = self.drawers();
        let (n, was) = (rows.len(), self.pick as usize);
        let (mut r, mut c) = ((was / WILD).min(n - 1), was % WILD);
        // on over the gaps
        let (dr, dc) = (
            if pressed.down {
                1
            } else if pressed.up {
                n - 1
            } else {
                0
            },
            if pressed.right {
                1
            } else if pressed.left {
                WILD - 1
            } else {
                0
            },
        );
        if dr + dc > 0 {
            for _ in 0..n * WILD {
                (r, c) = ((r + dr) % n, (c + dc) % WILD);
                if rows[r][c].is_some() {
                    break;
                }
            }
        }
        let mut takes = pressed.a || pressed.b;
        let mut leaves = pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let q = vec2(x as f32, y as f32);
            let mut hit = false;
            for (i, _) in rows.iter().flatten().enumerate().filter(|d| d.1.is_some()) {
                if drawer(i, n).contains(q) {
                    (r, c, hit) = (i / WILD, i % WILD, true);
                }
            }
            takes |= hit && pressed.mouse_left;
            leaves |= !hit && pressed.mouse_left;
        }
        self.pick = (r * WILD + c) as u32;
        if self.pick as usize != was {
            events.push(Event::Chose);
        }
        if self.scene_age < 4 || !takes && !leaves {
            return;
        }
        if takes && let Some((crop, quirky)) = rows[r][c] {
            self.farmer.seed = crop;
            self.farmer.quirky = quirky;
            events.push(Event::Swapped { crop });
        }
        self.go(Scene::Farm);
        self.farmer.busy = self.farmer.busy.max(0.2);
    }
}

fn card(rows: usize) -> Rect {
    let (w, h) = (WILD as f32 * WIDE + 36.0, rows as f32 * HIGH + 86.0);
    Rect::new(640.0 - w / 2.0, BOTTOM - h, w, h)
}

fn drawer(i: usize, rows: usize) -> Rect {
    let card = card(rows);
    Rect::new(
        card.x + 18.0 + (i % WILD) as f32 * WIDE + 4.0,
        card.y + 18.0 + (i / WILD) as f32 * HIGH + 4.0,
        WIDE - 8.0,
        HIGH - 8.0,
    )
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let p = &mut p;
    let rows = w.drawers();
    let at = card(rows.len());
    p.tag("seeds", 0)
        .sh1(WOOD, 4.0, rr(at.x, at.y, at.w, at.h, 22.0));
    // the two that are at home on the patch underfoot
    let land = w.quilt.land(crate::patch_at(w.farmer.pos));
    for (i, it) in rows.iter().flatten().enumerate() {
        let at = drawer(i, rows.len());
        p.tag("drawer", i as u32);
        let Some((crop, quirky)) = *it else {
            p.fill(WOOD_S, &rr(at.x, at.y, at.w, at.h, 12.0));
            continue;
        };
        let here = w.pick as usize == i;
        let home = land == Some(crop.planet() as u32);
        p.sh1(
            if here { GOLD_L } else { CREAM },
            2.6,
            rr(at.x, at.y, at.w, at.h, 12.0),
        );
        let hop = if here { bounce(t).abs() * 4.0 } else { 0.0 };
        let q = vec2(at.center().x, at.bottom() - 16.0 - hop);
        p.at(q.x, q.y, 0.0, 1.35, 1.35, |p| picked(p, crop));
        if quirky {
            // a jar's label, as on the table
            p.sh1(TEAL, 1.8, ell(at.x + 14.0, at.y + 14.0, 7.0, 7.0));
            letters::centered(p.d, Face::Loud, at.x + 14.0, at.y + 19.5, 14.0, GLOVE, "!");
        }
        if home {
            let c = vec2(at.right() - 14.0, at.y + 13.0);
            let star: Vec<Vec2> = (0..10)
                .map(|i| {
                    let way = trig::sin_cos(i as f32 * std::f32::consts::PI / 5.0);
                    c + vec2(way.0, -way.1) * if i % 2 == 0 { 9.0 } else { 4.0 }
                })
                .collect();
            p.sh1(GOLD, 1.6, star);
        }
    }
    let n = rows.len();
    let Some((crop, quirky)) = rows
        .get(w.pick as usize / WILD)
        .and_then(|row| row[w.pick as usize % WILD])
    else {
        return;
    };
    let quirks = if quirky {
        w.lab.mix(crop)
    } else {
        crate::Quirks::NONE
    };
    p.tag("seeds", 1);
    let name = quirks.name(crop);
    let home = land == Some(crop.planet() as u32);
    let words = if home {
        format!("{name}: at home on this patch")
    } else {
        name
    };
    let y = card(n).bottom() - 24.0;
    letters::inked(p.d, Face::Plain, 640.0, y, 25.0, GLOVE, 4.0, &words);
    crate::hud::pill(p, 640.0, "Arrows choose    {a} Take these seeds");
}
