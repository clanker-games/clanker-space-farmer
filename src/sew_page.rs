//! The sewing machine's page: the farmer's own planet laid out flat, every patch of it, and what
//! can be laid there. A ground is chosen on the right and laid on whichever patch the needle is
//! on, for as long as the button is held as it goes. What is laid by hand stays as it is, bare
//! cloth too, until the patch is told to go by the crops again. The planet's name is here as well.

use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::quilt::{ACROSS, DOWN, NAMES, PATCHES, Patch, patch_at, shapes};
use crate::quilt_art;
use crate::talk::{done, pill};
use crate::{Event, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// What the page is at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sewing {
    pub patch: u8,
    /// What is on the needle, a place in `BRUSHES`.
    pub brush: u8,
    /// On the right: 0 for the name, and then the brushes. None on the map.
    pub row: Option<u8>,
}

/// What can be laid on a patch: it goes by its crops, it stays as it is, plain cloth, and then the
/// ground of each planet.
const BRUSHES: usize = 3 + WILD;
const BY_CROPS: u8 = 0;
const STAYS: u8 = 1;
const PLAIN: u8 = 2;

const CARD: Rect = Rect::new(72.0, 28.0, 1136.0, 612.0);
/// How much smaller the planet is laid out here.
const K: f32 = 0.156;
const MAP: Vec2 = vec2(CARD.x + 66.0, CARD.y + 92.0);
const RIGHT: f32 = CARD.x + 646.0;

fn on_map(at: Vec2) -> Vec2 {
    MAP + at * K
}

fn row_at(i: u8) -> Rect {
    if i == 0 {
        return Rect::new(RIGHT, CARD.y + 24.0, 456.0, 52.0);
    }
    Rect::new(
        RIGHT,
        CARD.y + 92.0 + f32::from(i - 1) * 46.0,
        456.0,
        42.0,
    )
}

impl World {
    pub(crate) fn by_the_machine(&self, from: Vec2) -> Option<f32> {
        let at = self.machine()? + vec2(0.0, 16.0);
        Some(self.globe().distance(from, at)).filter(|&far| far < 74.0)
    }

    pub(crate) fn open_sewing(&mut self, events: &mut Vec<Event>) {
        self.farmer.moving = 0.0;
        self.sewing.patch = patch_at(self.farmer.pos) as u8;
        self.sewing.row = None;
        self.go(Scene::Sew);
        events.push(Event::PanelOpened);
    }

    /// Whether there is any of it to lay.
    fn has_brush(&self, brush: u8) -> bool {
        brush <= PLAIN || self.quilt.has(u32::from(brush - PLAIN - 1))
    }

    /// Lays what is on the needle on a patch: whether that changed anything.
    fn sew(&mut self, k: usize, events: &mut Vec<Event>) -> bool {
        let brush = self.sewing.brush;
        let was = self.quilt.patches[k];
        let now = match brush {
            BY_CROPS => Patch {
                pinned: false,
                ..was
            },
            STAYS => Patch {
                pinned: true,
                ..was
            },
            _ => Patch {
                land: brush - PLAIN,
                pinned: true,
                ..Patch::default()
            },
        };
        if now == was {
            return false;
        }
        self.quilt.patches[k] = now;
        if now.land == was.land {
            events.push(Event::Turned);
        } else {
            self.lay_down(k, events);
            if now.land == 0 {
                events.push(Event::Turned);
            }
        }
        true
    }

    pub(crate) fn step_sew(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        self.step_quilt();
        let pressed = input.newly_pressed(&self.prev);
        if self.scene_age < 8 {
            return;
        }
        let was = self.sewing;
        let mut s = was;
        let mut lays = false;
        let (mut c, mut r) = (s.patch as usize % ACROSS, s.patch as usize / ACROSS);
        match s.row {
            None => {
                if pressed.right && c == ACROSS - 1 {
                    s.row = Some(s.brush + 1);
                } else if pressed.right {
                    c += 1;
                } else if pressed.left {
                    c = (c + ACROSS - 1) % ACROSS;
                }
                // over the top it goes on half the planet to the side
                if pressed.up {
                    if r == 0 {
                        c = (c + ACROSS / 2) % ACROSS;
                    }
                    r = (r + DOWN - 1) % DOWN;
                } else if pressed.down {
                    if r == DOWN - 1 {
                        c = (c + ACROSS / 2) % ACROSS;
                    }
                    r = (r + 1) % DOWN;
                }
                s.patch = (r * ACROSS + c) as u8;
                // held, it lays patch after patch
                lays = pressed.a || input.a && s.patch != was.patch;
            }
            Some(row) => {
                let n = BRUSHES as u8 + 1;
                if pressed.left {
                    s.row = None;
                } else if pressed.up {
                    s.row = Some((row + n - 1) % n);
                } else if pressed.down {
                    s.row = Some((row + 1) % n);
                }
                if pressed.a && row == 0 {
                    self.quilt.name = (self.quilt.name + 1) % NAMES.len() as u8;
                    events.push(Event::Turned);
                } else if pressed.a && self.has_brush(row - 1) {
                    // with that on the needle, back to the patches
                    s.brush = row - 1;
                    s.row = None;
                    events.push(Event::Turned);
                } else if pressed.a {
                    events.push(Event::Refused);
                }
            }
        }
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let q = vec2(x as f32, y as f32);
            let at = (q - MAP) * (1.0 / K);
            let globe = self.globe();
            if (0.0..globe.w).contains(&at.x) && (0.0..globe.h).contains(&at.y) {
                s.patch = patch_at(at) as u8;
                s.row = None;
                lays |= pressed.mouse_left || input.mouse_left && s.patch != was.patch;
            } else if let Some(row) = (0..=BRUSHES as u8).find(|&i| row_at(i).contains(q)) {
                if pressed.mouse_left && row == 0 {
                    self.quilt.name = (self.quilt.name + 1) % NAMES.len() as u8;
                    events.push(Event::Turned);
                } else if pressed.mouse_left && self.has_brush(row - 1) {
                    s.brush = row - 1;
                    events.push(Event::Turned);
                } else if pressed.mouse_left {
                    events.push(Event::Refused);
                }
            } else if pressed.mouse_left && (!CARD.contains(q) || done(CARD).contains(q)) {
                leaves = true;
            }
        }
        self.sewing = s;
        if (s.patch, s.row) != (was.patch, was.row) {
            events.push(Event::Chose);
        }
        if lays && !leaves {
            self.sew(s.patch.into(), events);
        }
        if leaves {
            self.go(Scene::Farm);
            self.farmer.busy = self.farmer.busy.max(0.3);
            events.push(Event::PanelClosed { ordered: true });
        }
    }

    /// What is to be said of the patch the needle is on, in two short lines.
    fn patch_says(&self, k: usize) -> [String; 2] {
        let patch = &self.quilt.patches[k];
        let is = match self.quilt.land(k) {
            Some(planet) => format!(
                "{}'s ground: {} and {} grow a little faster.",
                planet_name(planet),
                crate::Crop::pair(planet)[0].plural(),
                crate::Crop::pair(planet)[1].plural()
            ),
            None => "Plain cloth. Everything grows on it just as well.".to_string(),
        };
        let will = if patch.pinned {
            "It stays as it is, whatever you grow there.".to_string()
        } else if patch.picked > 0 && patch.turns > 0 && patch.turns != patch.land {
            let of = self.tuning.patch_picks.max(1);
            let left = of.saturating_sub(patch.picked.into());
            let planet = planet_name(u32::from(patch.turns) - 1);
            format!("Pick {left} more of {planet}'s crops there, and it turns to that ground.")
        } else {
            "It goes by the crops you pick there.".to_string()
        };
        [is, will]
    }
}

/// What a brush does, and the color it is shown in.
fn brush_says(w: &World, brush: u8) -> (String, Color) {
    match brush {
        BY_CROPS => ("Goes by its crops".into(), GOLD_L),
        STAYS => ("Stays as it is".into(), STEEL),
        PLAIN => ("Plain cloth".into(), Color::hex(0xefe4d0)),
        _ => {
            let planet = u32::from(brush - PLAIN - 1);
            let words = if w.has_brush(brush) {
                format!("{}'s ground", planet_name(planet))
            } else {
                format!("{}: pick its crops first", planet_name(planet))
            };
            (words, crate::view::land_of(planet).ground)
        }
    }
}

/// A small pin, for a patch that stays.
fn small_pin(p: &mut Pen, at: Vec2, color: Color) {
    p.path(&[at, at + vec2(3.0, -12.0)], 3.6, INK);
    p.path(&[at, at + vec2(3.0, -12.0)], 1.4, STEEL);
    p.sh1(color, 1.8, ell(at.x + 3.4, at.y - 14.0, 4.4, 4.4));
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let p = &mut p;
    let s = w.sewing;
    p.tag("sew", 0)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    let title = "The sewing machine";
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 34.0,
        CARD.y + 58.0,
        34.0,
        INK,
        title,
    );
    quilt_art::flat(w, p, MAP, K);
    let of = |k: usize, grow: f32| -> Vec<Vec2> {
        let s = &shapes()[k];
        (s.out.iter())
            .map(|&q| on_map(s.middle + q * grow))
            .collect()
    };
    for k in 0..PATCHES {
        if w.quilt.patches[k].pinned {
            p.tag("pinned", k as u32);
            let at = on_map(shapes()[k].middle) + vec2(-19.0, -8.0);
            small_pin(p, at, RED);
        }
    }
    // the farmer, on the way they stand
    p.tag("here", 0);
    let me = on_map(w.farmer.pos);
    p.sh1(GOLD, 2.2, ell(me.x, me.y, 7.5, 4.6));
    p.sh1(GOLD_L, 2.0, ell(me.x, me.y - 3.0, 4.2, 4.0));
    // the patch the needle is on
    let k = usize::from(s.patch) % PATCHES;
    p.tag("needle", 0);
    let mut out = of(k, 1.0);
    out.push(out[0]);
    let on = s.row.is_none();
    p.path(&out, 8.0, INK);
    p.path(&out, 4.2, if on { GOLD } else { GLOVE_S });
    if on {
        let dip = trig::sin(t * 5.0).abs() * 5.0;
        let tip = on_map(shapes()[k].middle) + vec2(0.0, -dip);
        let head = tip + vec2(12.0, -40.0);
        p.path(&[tip, head], 6.4, INK);
        p.path(&[tip, head], 2.8, STEEL);
        let (_, color) = brush_says(w, s.brush);
        p.sh1(color, 2.4, ell(head.x, head.y, 9.0, 9.0));
    }
    // the name
    let at = row_at(0);
    let here = s.row == Some(0);
    p.tag("name", 0).sh1(
        if here { GOLD_L } else { GROUND_3 },
        2.6,
        rr(at.x, at.y, at.w, at.h, 16.0),
    );
    let y = at.y + 36.0;
    letters::text(p.d, Face::Plain, at.x + 16.0, y, 22.0, BROWN_S, "Called");
    let name = w.name_of(YOURS);
    letters::text(p.d, Face::Loud, at.x + 100.0, y, 27.0, INK, name);
    letters::text(
        p.d,
        Face::Plain,
        at.right() - 118.0,
        y,
        20.0,
        BROWN_S,
        "{a} another",
    );
    for brush in 0..BRUSHES as u8 {
        let at = row_at(brush + 1);
        let has = w.has_brush(brush);
        let (words, color) = brush_says(w, brush);
        p.tag("brush", brush.into());
        let here = s.row == Some(brush + 1);
        if s.brush == brush || here {
            let color = if here { GOLD_L } else { GROUND_3 };
            p.fill(color, &rr(at.x, at.y, at.w, at.h, 14.0));
        }
        let q = vec2(at.x + 32.0, at.center().y);
        let swatch = rr(q.x - 16.0, q.y - 14.0, 32.0, 28.0, 6.0);
        p.sh1(if has { color } else { GLOVE_S }, 2.4, swatch.clone());
        match brush {
            BY_CROPS => p.at(q.x - 1.0, q.y + 10.0, 0.0, 0.62, 0.62, |p| {
                crate::crop_art::picked(p, crate::Crop::Root)
            }),
            STAYS => small_pin(p, q + vec2(-3.0, 10.0), RED),
            PLAIN => {
                for (x, y) in [(-8.0, -6.0), (0.0, 0.0), (8.0, 6.0), (8.0, -6.0), (-8.0, 6.0)] {
                    p.fill(Color::hex(0xe0d1b8), &ell(q.x + x, q.y + y, 2.6, 2.2));
                }
            }
            _ if has => {
                let planet = u32::from(brush - PLAIN - 1);
                for (x, crop) in [-8.0, 8.0].into_iter().zip(crate::Crop::pair(planet)) {
                    p.at(q.x + x, q.y + 9.0, 0.0, 0.5, 0.5, |p| {
                        crate::crop_art::picked(p, crop)
                    });
                }
            }
            _ => letters::centered(p.d, Face::Loud, q.x, q.y + 8.0, 20.0, BROWN, "?"),
        }
        let ink = if has { INK } else { BROWN };
        letters::text(
            p.d,
            Face::Plain,
            at.x + 64.0,
            q.y + 8.0,
            23.0,
            ink,
            &words,
        );
        if s.brush == brush {
            crate::talk::tick(p, at.right() - 26.0, q.y);
        }
    }
    p.tag("says", 0);
    for (i, words) in w.patch_says(k).iter().enumerate() {
        let y = CARD.bottom() - 58.0 + i as f32 * 28.0;
        let ink = if i == 0 { INK } else { BROWN_S };
        letters::text(p.d, Face::Plain, CARD.x + 36.0, y, 21.0, ink, words);
    }
    let words = match s.row {
        None => "Arrows go over the patches    Hold {a} to lay it    {b} Done",
        Some(0) => "{a} Another name    Left for the patches    {b} Done",
        Some(_) => "{a} Put it on the needle    Left for the patches    {b} Done",
    };
    crate::hud::pill(p, 640.0, words);
    p.tag("sew", 1);
    pill(p, done(CARD), LEAF, "Done {b}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tuning;
    use crate::quilt::SIDE;

    #[test]
    fn what_it_says_fits_the_page() {
        let mut w = World::new(
            1,
            Tuning {
                start: "quilt".into(),
                ..Tuning::default()
            },
        );
        for land in 0..=WILD as u8 {
            for turns in 0..=WILD as u8 {
                for pinned in [false, true] {
                    w.quilt.patches[3] = Patch {
                        land,
                        turns,
                        picked: u8::from(turns > 0),
                        pinned,
                    };
                    for words in w.patch_says(3) {
                        let wide = letters::width(Face::Plain, &words, 21.0);
                        assert!(wide < done(CARD).x - CARD.x - 46.0, "{words}: {wide}");
                    }
                }
            }
        }
        for grounds in [0, 0b11111] {
            w.quilt.grounds = grounds;
            for brush in 0..BRUSHES as u8 {
                let (words, _) = brush_says(&w, brush);
                assert!(letters::width(Face::Plain, &words, 23.0) < 350.0, "{words}");
            }
        }
        for name in NAMES {
            assert!(letters::width(Face::Loud, name, 27.0) < 226.0, "{name}");
        }
        assert!(on_map(vec2(64.0 * T, 56.0 * T)).x < RIGHT - 40.0);
    }

    #[test]
    fn every_patch_is_as_large_on_the_page() {
        let far = on_map(vec2(ACROSS as f32, DOWN as f32) * SIDE);
        assert!(far.y < CARD.bottom() - 80.0, "{far:?}");
    }
}
