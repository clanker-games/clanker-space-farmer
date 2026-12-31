//! The menu Esc opens (the engine's A201), as the owner picked it on 2026-12-31: a packet of the
//! seeds in the farmer's hand, with its rows on the label and the planet on a card beside it.

use crate::crop_art::{Crop, Plant, crop, picked};
use crate::folk_art::cog;
use crate::later_art::{self, Later};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::World;
use engine::prelude::*;
use std::f32::consts::TAU;

/// The packet, its edges left and right and top and foot, and how many teeth its edges have.
const PACKET: Rect = Rect::new(214.0, 14.0, 760.0, 686.0);
const TEETH: usize = 38;
/// The label with the rows on it is this much larger than they are at the top and the foot, and
/// a row's own plate this much smaller than the row at each side.
const LABEL: (f32, f32) = (6.0, 10.0);
const INSET: f32 = 12.0;
/// Room for the title over the label, and for what the menu says under it.
const TITLE: Rect = Rect::new(254.0, 76.0, 680.0, 96.0);
const NOTE: Rect = Rect::new(470.0, 613.0, 470.0, 42.0);
/// The window with the plant in it: its middle, and how far it reaches from there.
const WINDOW: (Vec2, Vec2) = (vec2(338.0, 380.0), vec2(104.0, 176.0));
/// The card of the planet.
const CARD: Rect = Rect::new(1012.0, 150.0, 236.0, 356.0);
/// The height of a row that is as high as it gets, which its words are drawn for.
const PITCH: f32 = 78.0;

/// The packet's colors, for the title screen and the controls, and where the rows are.
pub(crate) const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0xf8ebcb,
    row: 0xefdfb8,
    chosen: 0xf8d583,
    edge: 0x3f978f,
    ink: 0x211815,
    dim: 0x6f3e29,
    warn: 0xa83523,
    rows: Some(MenuRows {
        at: (470.0, 208.0),
        wide: 470.0,
        pitch: PITCH,
        gap: 0.0,
        foot: 598.0,
    }),
};

/// What the packet and its card tell.
#[derive(Clone, Debug, PartialEq)]
pub struct Packet {
    /// The seed in the farmer's hand.
    pub seed: Crop,
    pub planet: &'static str,
    pub cogs: u32,
    /// Two crops of this planet, how many are in the rocket and how many fill it. Once it has
    /// flown nothing is left to fill, and it is how many lie in store.
    pub crops: [(Crop, u32, Option<u32>); 2],
}

impl World {
    /// What the menu's packet tells of the farm.
    pub fn packet(&self) -> Packet {
        let crops = if self.on_own() {
            // all ten grow there: the two there are most of
            let mut all = self.crops().to_vec();
            all.sort_by_key(|&crop| std::cmp::Reverse(self.stored(crop)));
            [all[0], all[1]]
        } else {
            self.pair()
        };
        Packet {
            seed: self.farmer.seed,
            planet: self.name_of(self.planet),
            cogs: self.town.cogs,
            crops: crops.map(|crop| match self.has_flown() {
                true => (crop, self.stored(crop), None),
                false => (crop, self.cargo[crop].min(self.goal()), Some(self.goal())),
            }),
        }
    }
}

/// The largest size up to `size` at which `words` are no wider than `room`.
fn fitted(face: Face, words: &str, size: f32, room: f32) -> f32 {
    size * (room / letters::width(face, words, size).max(1.0)).min(1.0)
}

pub fn draw(w: &World, menu: &MenuView, d: &mut DrawList) {
    let told = w.packet();
    let p = &mut Pen::new(d, (w.clock / 5) as f32 / 12.0);
    p.tag("menu", 0);
    packet(p);
    title(p, &menu.title);
    window(p, told.seed);
    rows(p, &menu.rows);
    if let Some((note, warns)) = &menu.note {
        let size = fitted(Face::Plain, note, 32.0, NOTE.w - 8.0);
        let (x, y) = (NOTE.center().x, NOTE.center().y + size * 0.34);
        let color = if *warns { GOLD_L } else { GLOVE };
        letters::centered(p.d, Face::Plain, x, y, size, color, note);
    }
    card(p, &told);
}

/// The packet itself: its edges cut in teeth, and its two seams.
fn packet(p: &mut Pen) {
    let (left, right) = (PACKET.x, PACKET.right());
    let shade = rr(left + 12.0, 40.0, PACKET.w + 4.0, 676.0, 0.0);
    p.fill_a(INK, 0.35, &shade);
    let tooth = |i: usize, y: f32, out: f32| {
        let x = left + PACKET.w * i as f32 / TEETH as f32;
        vec2(x, y + if i % 2 == 1 { out } else { 0.0 })
    };
    let top = (0..=TEETH).map(|i| tooth(i, PACKET.y, 9.0));
    let foot = (0..=TEETH).rev().map(|i| tooth(i, PACKET.bottom(), -9.0));
    p.sh1(TEAL, 6.0, top.chain(foot).collect());
    p.fill(TEAL_S, &rr(left, 34.0, PACKET.w, 32.0, 0.0));
    for i in 0..30 {
        let x = left + 12.0 + i as f32 * 25.0;
        p.fill(TEAL, &rr(x, 40.0, 9.0, 20.0, 0.0));
    }
    p.fill(TEAL_S, &rr(left, 660.0, PACKET.w, 26.0, 0.0));
    p.fill(TEAL_L, &rr(left + 10.0, 70.0, 16.0, 586.0, 0.0));
    // the ink of its sides goes over the seams' ends
    for x in [left - 3.0, right + 3.0] {
        p.line(&[(x, PACKET.y + 4.0), (x, PACKET.bottom() - 4.0)], 6.0, INK);
    }
}

fn title(p: &mut Pen, words: &str) {
    let size = fitted(Face::Loud, words, 92.0, TITLE.w - 24.0);
    let (x, y) = (TITLE.center().x, TITLE.center().y + size * 0.36);
    let ink = 3.0 + size * 0.055;
    letters::inked(p.d, Face::Loud, x, y, size, GOLD, ink, words);
}

/// The window in the packet, with what grows from its seeds.
fn window(p: &mut Pen, seed: Crop) {
    let (at, wide) = WINDOW;
    p.sh1(GOLD_L, 5.0, ell(at.x, at.y, wide.x, wide.y));
    for i in 0..14 {
        let way = Vec2::from_angle(i as f32 * TAU / 14.0);
        let ray = |x: f32, y: f32| (at.x + way.x * x, at.y - 8.0 + way.y * y);
        p.line(&[ray(66.0, 104.0), ray(90.0, 152.0)], 6.0, GOLD);
    }
    p.fill(SOIL, &ell(at.x, 520.0, 66.0, 16.0));
    // those that spread wide are smaller, so that all stay on the packet
    let k = match seed {
        Crop::Blue | Crop::Tip => 2.9,
        Crop::Leek => 3.1,
        _ => 3.5,
    };
    let plant = Plant::ripe(seed, 0);
    p.at(at.x, 512.0, 0.0, k, k, |p| match seed {
        // without its glow, which is wider than the window
        Crop::Cloud => later_art::crop(p, Later::Cloudberry, &plant),
        _ => crop(p, &plant),
    });
    let name = seed.plural();
    let size = fitted(Face::Plain, name, 38.0, 188.0);
    letters::centered(p.d, Face::Plain, at.x, 606.0, size, CREAM, name);
}

fn rows(p: &mut Pen, rows: &[MenuRow]) {
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
        return;
    };
    let [x, top, wide, _] = first.at;
    let foot = last.at[1] + last.at[3];
    let high = foot + LABEL.1 - (top - LABEL.0);
    p.sh1(CREAM, 5.0, rr(x, top - LABEL.0, wide, high, 26.0));
    let after_chosen = |i: usize| i > 0 && rows[i - 1].chosen;
    for (i, row) in rows.iter().enumerate() {
        let [x, y, w, h] = row.at;
        let k = h / PITCH;
        let size = 54.0 * k;
        let (mut left, mut ink) = (x + 40.0, BROWN_S);
        if row.chosen {
            let plate = rr(x + INSET, y + 6.0 * k, w - INSET * 2.0, h - 10.0 * k, 20.0 * k);
            p.sh1(GOLD_L, 4.0, plate);
            // a seed for the row picked
            p.at(x + 54.0, y + 40.0 * k, 0.49, k, k, |p| {
                p.sh1(SEED, 4.0, ell(0.0, 0.0, 12.0, 18.0));
                p.fill(Color::WHITE, &ell(-4.0, -6.0, 4.0, 8.0));
            });
            (left, ink) = (x + 88.0, INK);
        } else if i > 0 && !after_chosen(i) {
            p.fill(GLOVE_S, &rr(x + 34.0, y, w - 68.0, 3.0, 0.0));
        }
        let line = y + h / 2.0 + size * 0.36;
        let mut room = x + w - 36.0 - left;
        if let Some(value) = &row.value {
            let value = format!("< {value} >");
            let small = size * 0.85;
            let long = letters::width(Face::Plain, &value, small);
            let color = if row.chosen { RED_S } else { ink };
            let from = x + w - 32.0 - long;
            letters::text(p.d, Face::Plain, from, line, small, color, &value);
            room -= long;
        }
        let size = fitted(Face::Plain, &row.words, size, room);
        letters::text(p.d, Face::Plain, left, line, size, ink, &row.words);
    }
}

/// The planet's name, the cogs, and how far its two crops are.
fn card(p: &mut Pen, told: &Packet) {
    p.sh1(CREAM, 5.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    let (middle, right) = (CARD.center().x, CARD.right() - 22.0);
    let size = fitted(Face::Loud, told.planet, 36.0, CARD.w - 40.0);
    letters::inked(p.d, Face::Loud, middle, 201.0, size, GOLD, 4.5, told.planet);
    let to_right = |p: &mut Pen, y: f32, size: f32, room: f32, words: &str| {
        let size = fitted(Face::Loud, words, size, room);
        let from = right - letters::width(Face::Loud, words, size);
        letters::text(p.d, Face::Loud, from, y, size, INK, words);
    };
    cog(p, 1062.0, 262.0, 0.2, 2.6);
    to_right(p, 278.0, 46.0, 124.0, &told.cogs.to_string());
    for (i, (crop, n, goal)) in told.crops.into_iter().enumerate() {
        let y = 330.0 + i as f32 * 86.0;
        p.at(1052.0, y + 32.0, 0.0, 1.1, 1.1, |p| picked(p, crop));
        let Some(goal) = goal else {
            to_right(p, y + 32.0, 38.0, 140.0, &n.to_string());
            continue;
        };
        p.sh1(GLOVE_S, 4.0, rr(1084.0, y, 142.0, 26.0, 12.0));
        let full = 142.0 * n as f32 / goal.max(1) as f32;
        if full > 6.0 {
            let color = if n >= goal { LEAF } else { crop.color() };
            p.fill(color, &rr(1084.0, y, full.min(142.0), 26.0, 12.0));
        }
        to_right(p, y + 61.0, 32.0, 150.0, &format!("{n}/{goal}"));
    }
}
