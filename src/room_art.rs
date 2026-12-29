//! The insides of the houses in town, cut open like a doll's house: the wall is the house's own
//! shape, and what stands on the floor is drawn back to front with whoever is in.

use crate::asks::Ask;
use crate::crop_art::{self, BERRY, Crop, Plant, RUST, picked};
use crate::decor_art::{self, About, Joins};
use crate::farm::Facing;
use crate::farmer_art::farmer;
use crate::folk_art::{Act, Folk, Who, folk, letter};
use crate::home::INDOORS;
use crate::letters::{self, Face};
use crate::life::{Find, Thing};
use crate::looks::width;
use crate::pen::{pal::*, *};
use crate::rooms::{FLOOR, Inside, MAT, Piece, ROOM};
use crate::town::Good;
use crate::town_art::*;
use crate::view::{call_bubble, calls, farmer_pose, opening};
use crate::{Stage, World};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// A room is drawn this much larger than the farm, from here on the canvas: beside the cards
/// and over the line that says what the buttons do.
const K: f32 = 1.5;
const AT: Vec2 = vec2(312.0, 26.0);
/// The middle of a room.
const X: f32 = ROOM.x / 2.0;

const PLANK: Color = Color::hex(0xb98a55);
const PLANK_S: Color = Color::hex(0x9c7040);

/// What the farmer's floor can be laid with.
pub const BOARDS: [[Color; 2]; 5] = [
    [PLANK, PLANK_S],
    [Color::hex(0x8d5b42), Color::hex(0x6f4330)],
    [Color::hex(0xdcc9a4), Color::hex(0xbda67c)],
    [Color::hex(0x7fa7a4), Color::hex(0x5f8885)],
    [Color::hex(0xc58a94), Color::hex(0xa36a76)],
];
/// How many papers there are for the walls.
pub const PAPERS: u8 = 6;

/// The ring, the wall and the board round it, for each of the farmer's papers.
fn paper(k: u8) -> (Color, Color, Color) {
    match k % PAPERS {
        0 => (SUIT, Color::hex(0xf6e7c4), TEAL),
        1 => (SUIT, Color::hex(0xbfe0d8), TEAL_S),
        2 => (SUIT, Color::hex(0xf3c9b8), RED_S),
        3 => (SUIT, Color::hex(0xd9cbe6), PLUM),
        4 => (SUIT, NIGHT_2, GOLD_S),
        _ => (SUIT, Color::hex(0xd6e2a8), BROWN),
    }
}

/// What is printed on them.
fn papered(p: &mut Pen, wall: &[Vec2], k: u8) {
    for i in 0..60 {
        let (across, down) = ((i % 12) as f32, (i / 12) as f32);
        let x = 40.0 + across * 50.0 + if i / 12 % 2 == 1 { 25.0 } else { 0.0 };
        let y = 34.0 + down * 48.0;
        match k % PAPERS {
            0 => {
                if down == 0.0 {
                    p.shade(Color::hex(0xecd6a4), &rr(x, 0.0, 14.0, 250.0, 0.0), wall);
                }
            }
            1 => p.shade(Color::hex(0xa4d0c6), &ell(x, y, 8.0, 8.0), wall),
            2 => {
                for (dx, dy) in [(-5.0, 0.0), (5.0, 0.0), (0.0, -5.0), (0.0, 5.0)] {
                    p.shade(RED_L, &ell(x + dx, y + dy, 4.0, 4.0), wall);
                }
                p.shade(GOLD_L, &ell(x, y, 3.4, 3.4), wall);
            }
            3 => {
                let leaf = blob(
                    &[(x, y - 12.0), (x + 7.0, y), (x, y + 12.0), (x - 7.0, y)],
                    0.2,
                );
                p.shade(Color::hex(0xbda9d2), &leaf, wall);
            }
            4 => {
                let r = if i % 3 == 0 { 4.4 } else { 2.2 };
                p.shade(
                    if i % 4 == 0 { GOLD_L } else { CREAM },
                    &ell(x, y, r, r),
                    wall,
                );
            }
            _ => {
                if down == 0.0 && (across as u32).is_multiple_of(2) {
                    p.shade(Color::hex(0xc0d088), &rr(x, 0.0, 44.0, 250.0, 0.0), wall);
                }
            }
        }
    }
}

/// How far up the farmer's room is moved while a tray lies under it.
const UP: f32 = 92.0;

/// Where a place in the room is on the canvas.
fn on_canvas(at: Vec2) -> Vec2 {
    AT + at * K
}

/// The place in the farmer's room under one of the canvas, while they decorate it.
pub fn in_room(at: Vec2) -> Vec2 {
    (at - AT + vec2(0.0, UP)) * (1.0 / K)
}

/// Draws over the farmer's room in its own pixels, while they decorate it.
pub fn over<'a>(_w: &World, p: &mut Pen<'a>, f: impl FnOnce(&mut Pen<'a>)) {
    p.at(AT.x, AT.y - UP, 0.0, K, K, f);
}

/// Straight sides, large round corners above and small ones below.
fn tub(x: f32, y: f32, w: f32, h: f32, top: f32, low: f32) -> Out {
    let mut out = Vec::new();
    for (q, (cx, cy, r)) in [
        (x + w - low, y + h - low, low),
        (x + low, y + h - low, low),
        (x + top, y + top, top),
        (x + w - top, y + top, top),
    ]
    .into_iter()
    .enumerate()
    {
        let n = if r > 60.0 { 22 } else { 8 };
        for i in 0..=n {
            let (s, c) = trig::sin_cos((q as f32 + i as f32 / n as f32) * PI / 2.0);
            out.push(vec2(cx + c * r, cy + s * r));
        }
    }
    out
}

/// The wall of a room, as its house is shaped.
fn wall(house: House) -> Out {
    match house {
        House::Pies => {
            // a tin, and a dome of crust on it
            let mut out = vec![vec2(588.0, 396.0), vec2(46.0, 396.0)];
            for i in 0..=44 {
                let (s, c) = trig::sin_cos(PI + i as f32 / 44.0 * PI);
                out.push(vec2(X + c * 291.0, 190.0 + s * 174.0));
            }
            out
        }
        House::Tools => tub(28.0, 18.0, 578.0, 378.0, 46.0, 14.0),
        // under the dome, and under the hat
        House::Home => tub(24.0, 14.0, 586.0, 382.0, 170.0, 20.0),
        House::Post => {
            let mut out = vec![vec2(596.0, 396.0), vec2(38.0, 396.0)];
            for i in 0..=44 {
                let (s, c) = trig::sin_cos(PI + i as f32 / 44.0 * PI);
                out.push(vec2(X + c * 279.0, 236.0 + s * 220.0));
            }
            out
        }
        House::Boiler => tub(24.0, 30.0, 586.0, 366.0, 128.0, 44.0),
        House::Melon | House::Stop => blob(
            &[
                (X, 12.0),
                (510.0, 50.0),
                (604.0, 170.0),
                (606.0, 296.0),
                (556.0, 380.0),
                (X, 396.0),
                (78.0, 380.0),
                (28.0, 296.0),
                (30.0, 170.0),
                (124.0, 50.0),
            ],
            0.17,
        ),
    }
}

/// A window on the night the planet hangs in, with a strip of its ground.
fn window(p: &mut Pen, x: f32, y: f32, r: f32, frame: Color) {
    p.sh1(frame, 2.6, ell(x, y, r + 6.0, r + 6.0));
    let glass = p.sh1(NIGHT_2, 2.0, ell(x, y, r, r));
    for i in 0..5 {
        let (s, c) = trig::sin_cos(i as f32 * 2.4 + x);
        let q = 0.3 + i as f32 * 0.12;
        p.fill(
            if i % 2 == 0 { GOLD_L } else { CREAM },
            &ell(x + c * r * q, y - r * 0.2 + s * r * q * 0.7, 1.5, 1.5),
        );
    }
    p.shade(GROUND, &glass, &ell(x, y + r * 1.15, r * 1.4, r * 0.62));
    p.path(&[vec2(x, y - r), vec2(x, y + r)], 2.6, INK);
    p.path(&[vec2(x - r, y), vec2(x + r, y)], 2.6, INK);
}

fn shelf(p: &mut Pen, x: f32, y: f32, w: f32) {
    for dx in [-w * 0.36, w * 0.36] {
        p.path(&[vec2(x + dx, y + 2.0), vec2(x + dx, y + 13.0)], 6.0, INK);
        p.path(
            &[vec2(x + dx, y + 2.0), vec2(x + dx, y + 11.0)],
            2.6,
            WOOD_S,
        );
    }
    p.sh1(WOOD, 2.0, rr(x - w / 2.0, y, w, 7.0, 2.4));
}

/// A picture in a frame.
fn framed(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, back: Color, f: impl Fn(&mut Pen)) {
    p.path(
        &[
            vec2(x - w * 0.3, y - h / 2.0),
            vec2(x, y - h / 2.0 - 9.0),
            vec2(x + w * 0.3, y - h / 2.0),
        ],
        1.8,
        INK,
    );
    p.sh1(
        GOLD_S,
        2.2,
        rr(x - w / 2.0 - 4.0, y - h / 2.0 - 4.0, w + 8.0, h + 8.0, 3.0),
    );
    p.sh1(back, 1.6, rr(x - w / 2.0, y - h / 2.0, w, h, 1.0));
    p.at(x, y + h / 2.0 - 2.0, 0.0, 1.0, 1.0, |p| f(p));
}

/// A pie in its tin, about the middle of its foot: gold, berry or the size of a street.
pub fn pie(p: &mut Pen, kind: usize) {
    let fill = if kind == 1 { BERRY } else { GOLD };
    p.sh1(
        STEEL,
        2.0,
        poly(&[(-24.0, -13.0), (24.0, -13.0), (17.0, 0.0), (-17.0, 0.0)]),
    );
    let top = p.sh1(
        CRUST,
        2.0,
        blob(
            &[
                (-27.0, -13.0),
                (-16.0, -25.0),
                (0.0, -28.0),
                (16.0, -25.0),
                (27.0, -13.0),
                (0.0, -10.0),
            ],
            0.16,
        ),
    );
    for x in [-10.0, 0.0, 10.0] {
        p.shade(fill, &top, &ell_r(x, -19.5, 2.6, 4.6, x * 0.04));
    }
    p.line(&[(-19.0, -18.0), (-11.0, -23.4)], 2.2, CRUST_L);
}

/// A jar of something, its lid tied down.
fn jar(p: &mut Pen, x: f32, y: f32, color: Color) {
    p.at(x, y, 0.0, 1.0, 1.0, |p| {
        let glass = p.sh1(color, 1.8, rr(-9.0, -21.0, 18.0, 21.0, 5.0));
        p.shade(GLASS, &glass, &rr(-10.0, -22.0, 20.0, 5.0, 0.0));
        p.sh1(RED_L, 1.8, rr(-10.0, -27.0, 20.0, 7.0, 3.0));
        p.fill(GLOVE, &rr(-5.0, -13.0, 10.0, 7.0, 1.0));
    });
}

/// The board floor, its gaps drawn towards a far point.
fn boards_floor(p: &mut Pen, floor: &[Vec2], color: Color, dark: Color) {
    p.fill(color, floor);
    for i in -6..=6 {
        let x = i as f32 * 48.0 + 24.0;
        let gap = poly(&[
            (X + x * 0.92, FLOOR),
            (X + x * 0.92 + 1.8, FLOOR),
            (X + x * 1.12 + 2.6, 396.0),
            (X + x * 1.12, 396.0),
        ]);
        p.shade(dark, &gap, floor);
    }
    for (i, y) in [290.0, 340.0, 312.0, 368.0].into_iter().enumerate() {
        let x = X - 190.0 + i as f32 * 122.0;
        p.path(&[vec2(x, y), vec2(x + 40.0, y)], 2.2, dark);
    }
}

/// The walls, the floor and what hangs on the walls.
fn shell(w: &World, p: &mut Pen, house: House) {
    let wall = wall(house);
    let (ring, inner, dado) = match house {
        House::Pies => (CRUST, CREAM, RED_L),
        House::Tools => (RED, Color::hex(0x8fa9ac), NIGHT_2),
        House::Post => (BLUE, Color::hex(0xdcebe4), BLUE_L),
        House::Boiler => (COPPER, COPPER_L, COPPER_S),
        House::Home => paper(w.home.paper),
        House::Melon | House::Stop => (GOLD_L, Color::hex(0xfae4a8), GOLD),
    };
    p.tag("wall", house as u32);
    p.sh1(ring, 4.0, grown(&wall, 19.0));
    p.sh1(inner, 3.4, wall.clone());
    let floor = clipped(&wall, &rr(0.0, FLOOR, ROOM.x, 200.0, 0.0));
    match house {
        House::Pies => {
            // the crust is lattice overhead, with berries showing between
            let dome = clipped(&wall, &rr(0.0, 0.0, ROOM.x, 96.0, 0.0));
            p.fill(BERRY, &dome);
            for i in -5..=5 {
                for lean in [-60.0, 60.0] {
                    let x = X + i as f32 * 62.0;
                    let strip = |k: f32| {
                        poly(&[
                            (x - k, 100.0),
                            (x + k, 100.0),
                            (x + lean + k, 0.0),
                            (x + lean - k, 0.0),
                        ])
                    };
                    p.shade(INK, &strip(14.0), &dome);
                    p.shade(CRUST, &strip(11.4), &dome);
                }
            }
            for i in 0..12 {
                let x = 56.0 + i as f32 * 47.4;
                p.sh1(CRUST, 2.4, ell(x, 97.0, 26.0, 9.0));
                p.path(&[vec2(x - 10.0, 94.0), vec2(x + 6.0, 92.0)], 2.4, CRUST_L);
            }
            // flutes, as on the tin outside
            for i in 0..13 {
                let x = 62.0 + i as f32 * 42.0;
                p.fill(GLOVE_S, &rr(x, 108.0, 9.0, 156.0, 0.0));
            }
        }
        House::Tools => {
            // steel plates, bolted
            for x in [172.0, 317.0, 462.0] {
                p.path(&[vec2(x, 22.0), vec2(x, 258.0)], 2.6, STEEL_S);
                for y in [40.0, 122.0, 204.0] {
                    for dx in [-8.0, 8.0] {
                        p.fill(INK, &ell(x + dx, y, 1.8, 1.8));
                    }
                }
            }
        }
        House::Post => {
            for i in 0..11 {
                let x = 64.0 + i as f32 * 48.0;
                let stripe = rr(x, 12.0, 22.0, 252.0, 0.0);
                p.shade(Color::hex(0xcfe2dd), &wall, &stripe);
            }
        }
        House::Home => papered(p, &wall, w.home.paper),
        House::Boiler => {
            for x in [118.0, 317.0, 516.0] {
                p.shade(COPPER, &wall, &rr(x - 9.0, 30.0, 18.0, 234.0, 0.0));
                for i in 0..6 {
                    let y = 62.0 + i as f32 * 36.0;
                    p.fill(INK, &ell(x, y, 2.2, 2.2));
                }
            }
        }
        House::Melon | House::Stop => {
            for x in [-0.8f32, -0.45, 0.0, 0.45, 0.8] {
                let rib = ell_r(X + x * 270.0, 170.0, 26.0, 190.0, x * 0.3);
                p.shade(GOLD_L, &rib, &wall);
            }
        }
    }
    p.shade(INK, &wall, &rr(0.0, 243.0, ROOM.x, 24.0, 0.0));
    p.shade(dado, &wall, &rr(0.0, 246.0, ROOM.x, 16.0, 0.0));
    match house {
        House::Pies => {
            let tile = Color::hex(0xf2dfb9);
            p.fill(TEAL_L, &floor);
            let rows = [FLOOR + 1.0, 284.0, 310.0, 344.0, 396.0];
            for (r, pair) in rows.windows(2).enumerate() {
                let at = |i: i32, y: f32| X + (i as f32) * (y + 180.0) * 0.094;
                for i in -8..8 {
                    if (i + r as i32) % 2 != 0 {
                        continue;
                    }
                    let quad = poly(&[
                        (at(i, pair[0]), pair[0]),
                        (at(i + 1, pair[0]), pair[0]),
                        (at(i + 1, pair[1]), pair[1]),
                        (at(i, pair[1]), pair[1]),
                    ]);
                    p.shade(tile, &quad, &floor);
                }
            }
        }
        House::Tools => boards_floor(p, &floor, PLANK_S, BROWN),
        House::Post => {
            p.fill(Color::hex(0x9bb9b4), &floor);
            for y in [286.0, 318.0, 356.0] {
                p.path(&[vec2(44.0, y), vec2(590.0, y)], 2.0, Color::hex(0x7d9f9b));
            }
            // where somebody with one foot goes to and fro
            let shine = [
                (90.0, 350.0),
                (200.0, 338.0),
                (330.0, 312.0),
                (450.0, 316.0),
                (570.0, 366.0),
            ];
            p.line(&shine, 26.0, Color::hex(0xb9d3c8));
            p.line(&shine, 7.0, Color::hex(0xe0f0e4));
        }
        House::Boiler => boards_floor(p, &floor, PLANK, PLANK_S),
        House::Home => {
            let [color, dark] = BOARDS[w.home.boards as usize % BOARDS.len()];
            boards_floor(p, &floor, color, dark)
        }
        House::Melon | House::Stop => {
            p.fill(GOLD, &floor);
            p.sh1(TEAL, 2.6, ell(X, 332.0, 178.0, 48.0));
            p.fill(CREAM, &ell(X, 332.0, 150.0, 39.0));
            p.fill(RED_L, &ell(X, 332.0, 122.0, 31.0));
            p.fill(CREAM, &ell(X, 332.0, 92.0, 22.5));
            p.fill(TEAL_L, &ell(X, 332.0, 62.0, 14.5));
        }
    }
    p.shade(INK, &wall, &rr(0.0, FLOOR, ROOM.x, 2.6, 0.0));
    // the way out: a gap in the wall, and a mat before it
    let sill = floor_color(w, house);
    p.fill(INK, &rr(MAT.x - 52.0, 394.0, 104.0, 24.0, 0.0));
    p.fill(sill, &rr(MAT.x - 48.0, 390.0, 96.0, 28.0, 0.0));
    let mat = p.sh1(RED, 2.4, rr(MAT.x - 42.0, 380.0, 84.0, 22.0, 5.0));
    p.shade(CREAM, &mat, &rr(MAT.x - 44.0, 385.0, 88.0, 3.4, 0.0));
    p.shade(CREAM, &mat, &rr(MAT.x - 44.0, 394.0, 88.0, 3.4, 0.0));
    let nod = bounce(p.t * 0.5).abs() * 2.5;
    p.sh1(
        GOLD_L,
        2.0,
        poly(&[
            (MAT.x - 9.0, 407.0 + nod),
            (MAT.x + 9.0, 407.0 + nod),
            (MAT.x, 417.0 + nod),
        ]),
    );
    p.tag("hung", house as u32);
    hung(w, p, house);
}

fn floor_color(w: &World, house: House) -> Color {
    match house {
        House::Pies => TEAL_L,
        House::Tools => PLANK_S,
        House::Post => Color::hex(0x9bb9b4),
        House::Boiler => PLANK,
        House::Home => BOARDS[w.home.boards as usize % BOARDS.len()][0],
        House::Melon | House::Stop => GOLD,
    }
}

/// What hangs on the walls: some of it is there only because of what the farmer did.
fn hung(w: &World, p: &mut Pen, house: House) {
    let t = p.t;
    let done = |ask: Ask| w.town.told(ask).stage == Stage::Done;
    let mailed =
        |who: Who| done(Ask::MailRound) || w.town.told(Ask::MailRound).got & (1 << who as u32) != 0;
    match house {
        House::Pies => {
            window(p, 334.0, 162.0, 29.0, RED);
            // a spoon and a whisk on a rail, which swing
            p.path(&[vec2(238.0, 124.0), vec2(292.0, 124.0)], 6.0, INK);
            p.path(&[vec2(238.0, 124.0), vec2(292.0, 124.0)], 2.6, STEEL);
            for (i, x) in [252.0, 278.0].into_iter().enumerate() {
                let sway = trig::sin(t * 1.3 + i as f32) * 0.06;
                p.at(x, 125.0, sway, 1.0, 1.0, |p| match i {
                    0 => {
                        p.path(&[vec2(0.0, 0.0), vec2(0.0, 24.0)], 6.4, INK);
                        p.path(&[vec2(0.0, 0.0), vec2(0.0, 24.0)], 3.0, WOOD);
                        p.sh1(WOOD, 2.0, ell(0.0, 32.0, 6.0, 9.0));
                    }
                    _ => {
                        p.path(&[vec2(0.0, 0.0), vec2(0.0, 16.0)], 5.0, INK);
                        for dx in [-6.0, 0.0, 6.0] {
                            p.line(&[(0.0, 15.0), (dx * 1.3, 28.0), (0.0, 42.0)], 2.2, STEEL_S);
                        }
                    }
                });
            }
            // two shelves, as full as you made them
            shelf(p, 484.0, 168.0, 168.0);
            shelf(p, 484.0, 222.0, 168.0);
            for (i, x) in [426.0, 484.0, 542.0].into_iter().enumerate() {
                if done(Ask::FirstPie) {
                    p.at(x, 167.0, 0.0, 0.94, 0.94, |p| pie(p, i % 2));
                } else {
                    // a bare shelf, and a crumb
                    p.fill(CRUST_S, &ell(x + 9.0, 165.6, 2.0, 1.4));
                }
            }
            for i in 0..6 {
                let x = 416.0 + i as f32 * 27.0;
                if done(Ask::Jam) {
                    jar(p, x, 221.0, if i % 3 == 2 { GOLD } else { BERRY });
                } else if i % 2 == 0 {
                    jar(p, x, 221.0, GLASS);
                }
            }
            if mailed(Who::Crumb) {
                // her sister, on the big moon
                framed(p, 268.0, 206.0, 28.0, 28.0, NIGHT_2, |p| {
                    p.at(0.0, 2.0, 0.0, 0.21, 0.21, |p| {
                        folk(p, &Folk::still(Who::Crumb))
                    });
                });
            }
        }
        House::Tools => {
            // a pegboard, every tool in its place
            p.sh1(WOOD, 2.6, rr(66.0, 78.0, 196.0, 116.0, 5.0));
            for i in 0..36 {
                let (x, y) = ((i % 9) as f32, (i / 9) as f32);
                p.fill(WOOD_S, &ell(82.0 + x * 20.6, 92.0 + y * 29.0, 1.6, 1.6));
            }
            for (i, x) in [92.0, 124.0, 152.0].into_iter().enumerate() {
                p.at(x, 178.0, 0.0, 1.0, 1.0, |p| wrench(p, 1.5 + i as f32 * 0.4));
            }
            // a hammer and a saw
            p.path(&[vec2(196.0, 106.0), vec2(196.0, 172.0)], 9.0, INK);
            p.path(&[vec2(196.0, 106.0), vec2(196.0, 172.0)], 4.6, WOOD_S);
            p.sh1(STEEL, 2.2, rr(180.0, 96.0, 32.0, 15.0, 3.0));
            p.sh1(
                STEEL,
                2.0,
                poly(&[
                    (224.0, 112.0),
                    (238.0, 106.0),
                    (250.0, 178.0),
                    (238.0, 178.0),
                ]),
            );
            p.sh1(RED, 2.2, rr(220.0, 94.0, 30.0, 18.0, 7.0));
            // the gears that turn the one on the roof
            for (x, y, r, way, color) in [
                (412.0, 66.0, 34.0, 1.0, GOLD),
                (463.0, 92.0, 25.0, -1.36, TEAL),
                (505.0, 66.0, 24.0, 1.42, STEEL),
            ] {
                p.at(x, y, t * 0.5 * way, 1.0, 1.0, |p| {
                    let teeth: Vec<Vec2> = (0..32)
                        .map(|i| {
                            let r = if i % 4 < 2 { r } else { r * 0.76 };
                            Vec2::from_angle((i as f32 + 0.5) * TAU / 32.0) * r
                        })
                        .collect();
                    p.sh1(color, 2.4, teeth);
                    p.fill(INK, &ell(0.0, 0.0, r * 0.2, r * 0.2));
                });
            }
            window(p, 566.0, 104.0, 20.0, GOLD);
            if mailed(Who::Burr) {
                // not a bill: a drawing of a wrench
                p.at(308.0, 128.0, 0.05, 1.0, 1.0, |p| {
                    p.sh1(GLOVE, 1.8, rr(-19.0, -24.0, 38.0, 48.0, 1.0));
                    p.at(-1.0, 18.0, 0.0, 1.0, 1.0, |p| wrench(p, 1.0));
                    p.fill(RED, &ell(0.0, -20.0, 2.6, 2.6));
                });
            }
            if done(Ask::Furrow) {
                // the furrow that met its own tail
                framed(p, 312.0, 206.0, 30.0, 26.0, GROUND, |p| {
                    p.fill(SOIL, &ell(0.0, -11.0, 11.0, 8.0));
                    p.fill(GROUND, &ell(0.0, -11.0, 6.4, 4.4));
                });
            }
        }
        House::Post => {
            // a pigeonhole for everyone, fuller by the letter
            let (x, y) = (266.0, 82.0);
            p.sh1(WOOD, 2.8, rr(x - 8.0, y - 8.0, 258.0, 146.0, 5.0));
            for i in 0..24u32 {
                let (cx, cy) = ((i % 6) as f32, (i / 6) as f32);
                let q = vec2(x + cx * 41.0, y + cy * 33.6);
                p.fill(crate::town_art::ROOM, &rr(q.x, q.y, 37.0, 29.0, 3.0));
                match i * 7 % 5 {
                    0 | 3 => p.at(q.x + 18.0, q.y + 16.0, 0.0, 1.0, 1.0, |p| {
                        letter(p, 0.0, 0.0, (i as f32 * 1.7).fract() * 0.4 - 0.2, 0.86)
                    }),
                    1 => p.at(q.x + 18.0, q.y + 28.0, 0.0, 0.7, 0.7, |p| {
                        parcel(p, 0.0, 0.0, 1.0)
                    }),
                    _ => {}
                }
            }
            // a clock that is never quite right
            p.sh1(GOLD, 2.6, ell(228.0, 64.0, 27.0, 27.0));
            p.sh1(GLOVE, 1.8, ell(228.0, 64.0, 21.0, 21.0));
            for (long, wide, a) in [(11.0, 4.6, t * 0.02), (16.0, 3.2, t * 0.24)] {
                let tip = vec2(228.0, 64.0) + Vec2::from_angle(a - PI / 2.0) * long;
                p.path(&[vec2(228.0, 64.0), tip], wide, INK);
            }
            window(p, 556.0, 146.0, 22.0, GOLD);
            if done(Ask::MailRound) {
                // the round's best helper
                framed(p, 226.0, 134.0, 34.0, 36.0, GOLD_L, |p| {
                    p.at(0.0, 2.0, 0.0, 0.26, 0.26, |p| {
                        farmer(p, &crate::farmer_art::Farmer::STILL)
                    });
                });
            }
        }
        House::Boiler => {
            window(p, 232.0, 122.0, 34.0, TEAL);
            // curtains
            let drape = |x: f32, side: f32| {
                blob(
                    &[
                        (x, 74.0),
                        (x + side * 30.0, 74.0),
                        (x + side * 30.0, 164.0),
                        (x + side * 12.0, 162.0),
                        (x + side * 18.0, 126.0),
                    ],
                    0.1,
                )
            };
            p.sh1(RED_L, 2.2, drape(212.0, -1.0));
            p.sh1(RED_L, 2.2, drape(252.0, 1.0));
            p.path(&[vec2(174.0, 74.0), vec2(290.0, 74.0)], 7.0, INK);
            p.path(&[vec2(174.0, 74.0), vec2(290.0, 74.0)], 3.0, GOLD);
            // him as he was: a crate on each arm
            framed(p, 344.0, 118.0, 50.0, 56.0, GROUND_2, |p| {
                p.at(0.0, 1.0, 0.0, 0.42, 0.42, |p| {
                    folk(p, &Folk::still(Who::Gasket))
                });
                for x in [-18.0, 18.0] {
                    p.sh1(WOOD, 1.4, rr(x - 6.0, -28.0, 12.0, 10.0, 1.0));
                }
            });
            if mailed(Who::Gasket) {
                p.at(344.0, 186.0, -0.05, 1.0, 1.0, |p| {
                    p.sh1(GOLD_L, 1.8, rr(-24.0, -12.0, 48.0, 24.0, 1.0));
                    for out in letters::outlines(Face::Loud, 0.0, 5.0, 13.0, "OIL") {
                        p.fill(RED, &out);
                    }
                });
            }
            if done(Ask::FeetUp) {
                // slippers, by the stove
                for x in [58.0, 78.0] {
                    p.sh1(PLUM, 2.0, ell(x, 306.0, 9.0, 5.0));
                    p.fill(CREAM, &ell(x + 2.0, 303.4, 4.0, 2.4));
                }
            }
        }
        House::Home => {
            // a round window on each side, and the hat they came in
            window(p, 196.0, 128.0, 34.0, TEAL);
            window(p, 438.0, 128.0, 34.0, TEAL);
            p.path(&[vec2(317.0, 74.0), vec2(317.0, 86.0)], 6.0, INK);
            p.at(317.0, 104.0, trig::sin(t * 0.9) * 0.05, 1.0, 1.0, |p| {
                let hat = p.sh1(STRAW, 2.6, ell(0.0, 8.0, 44.0, 10.0));
                p.shade(STRAW_S, &hat, &ell(6.0, 14.0, 40.0, 6.0));
                p.sh1(STRAW, 2.4, rr(-23.0, -20.0, 46.0, 28.0, 13.0));
                p.fill(RED, &rr(-22.0, -3.0, 44.0, 9.0, 2.0));
            });
        }
        House::Melon | House::Stop => {
            window(p, 296.0, 96.0, 28.0, CREAM);
            window(p, 556.0, 150.0, 22.0, CREAM);
            // the planets, on strings
            p.path(&[vec2(384.0, 58.0), vec2(480.0, 58.0)], 4.6, INK);
            p.path(&[vec2(432.0, 24.0), vec2(432.0, 58.0)], 2.0, INK);
            for (i, (x, y, r, color)) in [
                (388.0, 44.0, 10.0, GROUND),
                (418.0, 62.0, 13.0, Color::hex(0xb3cfc0)),
                (450.0, 36.0, 8.0, RED_L),
                (476.0, 54.0, 11.0, BLUE),
            ]
            .into_iter()
            .enumerate()
            {
                let sway = trig::sin(t * 1.1 + i as f32 * 1.7) * 0.1;
                p.at(x, 58.0, sway, 1.0, 1.0, |p| {
                    p.path(&[vec2(0.0, 0.0), vec2(0.0, y)], 1.8, INK);
                    let ball = p.sh1(color, 2.0, ell(0.0, y + r, r, r));
                    p.shade(
                        mix(color, INK, 0.2),
                        &ball,
                        &ell(r * 0.5, y + r * 1.5, r, r * 0.9),
                    );
                    if i == 2 {
                        p.line(
                            &[(-14.0, y + 11.0), (0.0, y + 9.0), (14.0, y + 5.0)],
                            3.0,
                            GOLD_S,
                        );
                    }
                });
            }
            // drawings, by a hand that holds the crayon like a hammer
            for (i, (x, y, turn)) in [(354.0, 196.0, -0.07), (402.0, 188.0, 0.06)]
                .into_iter()
                .enumerate()
            {
                p.at(x, y, turn, 1.0, 1.0, |p| {
                    p.sh1(GLOVE, 1.8, rr(-20.0, -22.0, 40.0, 40.0, 1.0));
                    p.fill(RED, &ell(0.0, -19.0, 2.4, 2.4));
                    if i == 0 {
                        // the farmer, mostly hat
                        p.path(&[vec2(0.0, -2.0), vec2(0.0, 9.0)], 2.4, BLUE);
                        p.path(&[vec2(-8.0, 3.0), vec2(8.0, 2.0)], 2.4, BLUE);
                        p.path(&[vec2(0.0, 9.0), vec2(-5.0, 15.0)], 2.4, BLUE);
                        p.path(&[vec2(0.0, 9.0), vec2(6.0, 15.0)], 2.4, BLUE);
                        p.fill(SKIN, &ell(0.0, -6.0, 5.0, 5.0));
                        p.path(&[vec2(-11.0, -10.0), vec2(11.0, -11.0)], 3.4, GOLD_S);
                    } else {
                        p.fill(LEAF, &ell(-6.0, 8.0, 10.0, 4.0));
                        p.path(&[vec2(6.0, 12.0), vec2(6.0, -8.0)], 6.0, RED);
                        p.path(&[vec2(1.0, 13.0), vec2(11.0, 13.0)], 2.4, FLAME);
                        p.fill(GOLD, &ell(-10.0, -10.0, 4.0, 4.0));
                    }
                });
            }
            if done(Ask::Friend) {
                framed(p, 240.0, 178.0, 32.0, 36.0, TEAL_L, |p| {
                    p.at(0.0, 0.0, 0.0, 0.62, 0.62, |p| {
                        crop_art::crop(p, &Plant::ripe(Crop::Berry, 4))
                    });
                });
            }
        }
    }
}

/// How the thing in a room is at work: seconds since it was used, and what the world says of it.
struct Use<'w> {
    w: &'w World,
    spent: f32,
}

fn piece(p: &mut Pen, what: Piece, u: &Use) {
    match what {
        Piece::Oven => oven(p, u.spent),
        Piece::Table => table(p, u.w),
        Piece::Sacks => sacks(p),
        Piece::Bench => bench(p, u.w.town.pan_wait <= 0.0),
        Piece::Counter => counter(p, u.w),
        Piece::Rack => rack(p),
        Piece::Tube => tube(p, u.spent),
        Piece::Desk => desk(p),
        Piece::Parcels => {
            p.shadow(2.0, 0.0, 44.0, 10.0);
            parcel(p, -20.0, 0.0, 1.5);
            parcel(p, 22.0, 4.0, 1.2);
        }
        Piece::Switchboard => switchboard(p, u),
        Piece::Chair => chair(p),
        Piece::Stove => stove(p),
        Piece::Bed => bed(p),
        Piece::Trunk => trunk(p),
        Piece::Blocks => blocks(p, u.w),
        Piece::Cot => cot(p),
        Piece::Chest => chest(p),
    }
}

/// The oven has a face, and its mouth is where pies go in.
fn oven(p: &mut Pen, spent: f32) {
    let t = p.t;
    // it chews what it is given, then opens wide
    let chew = if spent < 1.1 {
        trig::sin(spent * 17.0) * (1.0 - spent / 1.1)
    } else {
        0.0
    };
    let sq = 1.0 + chew * 0.05 + bounce(t * 0.6) * 0.004;
    p.shadow(4.0, 2.0, 88.0, 13.0);
    let pipe = [
        (44.0, -150.0),
        (44.0, -184.0),
        (30.0, -198.0),
        (30.0, -256.0),
    ];
    p.line(&pipe, 25.0, INK);
    p.line(&pipe, 18.0, STEEL_S);
    p.sh1(STEEL, 2.4, rr(12.0, -262.0, 36.0, 12.0, 4.0));
    p.sh1(STEEL, 2.4, rr(16.0, -212.0, 28.0, 9.0, 3.0));
    for x in [-56.0, 56.0] {
        p.sh1(STEEL_S, 2.4, rr(x - 9.0, -14.0, 18.0, 14.0, 4.0));
    }
    p.at(0.0, 0.0, 0.0, 2.0 - sq, sq, |p| {
        let body = p.sh1(TEAL, 3.2, rr(-74.0, -142.0, 148.0, 132.0, 18.0));
        p.shade(TEAL_S, &body, &rr(50.0, -150.0, 30.0, 150.0, 0.0));
        p.shade(TEAL_S, &body, &rr(-80.0, -24.0, 160.0, 20.0, 0.0));
        p.line(
            &[(-62.0, -92.0), (-62.0, -122.0), (-50.0, -132.0)],
            4.4,
            TEAL_L,
        );
        // the hob, and a pot on it
        p.sh1(STEEL, 2.8, rr(-82.0, -154.0, 164.0, 16.0, 6.0));
        p.fill(TIRE, &ell(-34.0, -153.0, 27.0, 4.0));
        let lid = trig::sin(t * 9.0).max(0.0) * 2.4;
        p.sh1(COPPER, 2.4, rr(-58.0, -182.0, 48.0, 29.0, 8.0));
        p.sh1(COPPER_L, 2.2, rr(-62.0, -187.0 - lid, 56.0, 8.0, 3.6));
        p.sh1(INK, 0.5, ell(-34.0, -190.0 - lid, 5.0, 3.6));
        puffs(p, -34.0, -198.0, 3, 9.0, 42.0);
        // the eyes, on whoever feeds it
        let look = (0.5, if spent < 1.1 { 0.7 } else { 0.35 });
        let open = if chew.abs() > 0.3 { 0.6 } else { blink(t, 3) };
        for x in [-27.0, 27.0] {
            p.eye(x, -112.0, 16.0, 18.0, look, open);
        }
        for x in [-52.0, 52.0] {
            p.fill(TEAL_L, &ell(x, -88.0, 8.0, 5.0));
        }
        // the mouth, full of fire
        let tall = 58.0 + chew * 16.0;
        let mouth = p.sh1(ROOM_DARK, 3.0, arch(0.0, -18.0, 92.0, tall));
        p.shade(RED, &mouth, &ell(0.0, -14.0, 46.0, 26.0));
        for i in 0..5 {
            let x = -30.0 + i as f32 * 15.0;
            let h = 20.0 + trig::sin(t * 8.0 + i as f32 * 2.1) * 7.0;
            let flame = |k: f32| {
                blob(
                    &[
                        (x, -18.0 - h * k),
                        (x + 8.0 * k, -24.0),
                        (x, -14.0),
                        (x - 8.0 * k, -24.0),
                    ],
                    0.18,
                )
            };
            p.shade(FLAME, &flame(1.0), &mouth);
            p.shade(FLAME_L, &flame(0.5), &mouth);
        }
        if spent < 0.9 {
            p.at(0.0, -20.0, chew * 0.1, 1.0, 1.0, |p| pie(p, 0));
        }
        // two teeth, which are its grate
        for x in [-13.0, 13.0] {
            p.shade(
                GLOVE,
                &rr(x - 11.0, -22.0 - tall, 20.0, 18.0, 4.0),
                &grown(&mouth, -1.0),
            );
        }
        p.sh1(GOLD, 2.4, rr(-52.0, -20.0, 104.0, 8.0, 3.6));
    });
    if (0.9..2.6).contains(&spent) {
        // out it comes, and up to the farmer
        let k = ((spent - 0.9) / 0.5).min(1.0);
        let up = trig::sin(k * PI / 2.0) * 52.0 + 8.0;
        let gone = 1.0 - ease((spent - 2.1) / 0.5);
        if gone > 0.02 {
            p.at(0.0, 6.0 - up, 0.0, 1.5 * gone, 1.5 * gone, |p| {
                puffs(p, 0.0, -30.0, 2, 6.0, 24.0);
                pie(p, 0);
            });
        }
    }
}

const ROOM_DARK: Color = crate::town_art::ROOM;

/// A table under a checked cloth, with the dough on it, or the pie for the whole street.
fn table(p: &mut Pen, w: &World) {
    p.shadow(3.0, 0.0, 84.0, 12.0);
    for x in [-62.0, 62.0] {
        p.path(&[vec2(x, -2.0), vec2(x * 0.96, -40.0)], 12.0, INK);
        p.path(&[vec2(x, -2.0), vec2(x * 0.96, -40.0)], 6.4, WOOD_S);
    }
    let hem = |k: f32| {
        let mut out = vec![vec2(-80.0 - k, -56.0 - k), vec2(80.0 + k, -56.0 - k)];
        for i in 0..=8 {
            let x = 84.0 - i as f32 * 21.0;
            out.push(vec2(x, -30.0 + if i % 2 == 0 { 0.0 } else { 8.0 } + k));
        }
        out
    };
    let cloth = p.sh1(CREAM, 2.6, hem(0.0));
    for i in 0..5 {
        let x = -72.0 + i as f32 * 33.0;
        p.shade(
            RED_L,
            &rr(x, -60.0, 14.0, 44.0, 0.0),
            &rr(-79.0, -55.0, 158.0, 25.0, 0.0),
        );
    }
    p.shade(RED, &cloth, &rr(-90.0, -46.0, 180.0, 7.0, 0.0));
    if w.town.told(Ask::StreetPie).stage == Stage::Done {
        // one slice is gone already
        p.at(0.0, -52.0, 0.0, 2.7, 2.5, |p| pie(p, 1));
        puffs(p, 0.0, -122.0, 3, 8.0, 30.0);
        return;
    }
    p.sh1(STEEL, 2.0, rr(-66.0, -62.0, 86.0, 7.0, 3.0));
    let roll = trig::sin(p.t * 0.9) * 3.0;
    p.sh1(
        CRUST_L,
        2.2,
        ell(-26.0 + roll * 0.4, -66.0, 33.0 + roll, 7.0),
    );
    p.at(-26.0 + roll * 2.0, -76.0, 0.06, 1.0, 1.0, |p| {
        p.path(&[vec2(-36.0, 0.0), vec2(36.0, 0.0)], 9.0, INK);
        p.path(&[vec2(-36.0, 0.0), vec2(36.0, 0.0)], 4.6, WOOD_S);
        p.sh1(WOOD, 2.0, rr(-23.0, -7.0, 46.0, 14.0, 6.0));
    });
    for (x, crop) in [(42.0, Crop::Melon), (62.0, Crop::Berry)] {
        p.at(x, -54.0, 0.0, 0.84, 0.84, |p| picked(p, crop));
    }
}

fn sacks(p: &mut Pen) {
    p.shadow(2.0, 0.0, 38.0, 8.0);
    for (x, y, s) in [(-16.0, 0.0, 1.0), (18.0, 4.0, 0.86)] {
        p.at(x, y, 0.0, s, s, |p| {
            let bag = p.sh1(
                GLOVE,
                2.4,
                blob(
                    &[
                        (-20.0, 0.0),
                        (-24.0, -26.0),
                        (-12.0, -48.0),
                        (-16.0, -58.0),
                        (16.0, -58.0),
                        (12.0, -48.0),
                        (24.0, -26.0),
                        (20.0, 0.0),
                    ],
                    0.14,
                ),
            );
            p.shade(GLOVE_S, &bag, &ell_r(17.0, -20.0, 11.0, 28.0, 0.1));
            p.path(&[vec2(-12.0, -48.0), vec2(12.0, -48.0)], 5.0, RED);
            p.line(&[(0.0, -12.0), (0.0, -34.0)], 2.4, GOLD_S);
            for i in 0..3 {
                let y = -18.0 - i as f32 * 6.0;
                for side in [-1.0, 1.0] {
                    p.line(&[(0.0, y), (side * 6.0, y - 5.0)], 2.4, GOLD_S);
                }
            }
        });
    }
}

/// Burr's bench: a vise, and a cracked pan in it when there is one to mend.
fn bench(p: &mut Pen, ready: bool) {
    p.shadow(4.0, 1.0, 96.0, 13.0);
    for x in [-74.0, 74.0] {
        p.sh1(WOOD_S, 2.8, rr(x - 10.0, -56.0, 20.0, 56.0, 3.0));
    }
    let drawer = p.sh1(TEAL, 2.4, rr(-58.0, -50.0, 62.0, 28.0, 4.0));
    p.shade(TEAL_S, &drawer, &rr(-60.0, -30.0, 70.0, 12.0, 0.0));
    p.sh1(GOLD, 1.8, rr(-36.0, -39.0, 18.0, 6.0, 3.0));
    let top = p.sh1(WOOD, 2.8, rr(-92.0, -68.0, 184.0, 16.0, 4.0));
    p.shade(WOOD_S, &top, &rr(-100.0, -58.0, 200.0, 10.0, 0.0));
    // the vise
    p.sh1(STEEL_S, 2.4, rr(-48.0, -78.0, 40.0, 12.0, 3.0));
    p.sh1(STEEL, 2.4, rr(-50.0, -96.0, 13.0, 26.0, 3.0));
    p.sh1(STEEL, 2.4, rr(-20.0, -96.0, 13.0, 26.0, 3.0));
    if ready {
        p.at(-29.0, -106.0, trig::sin(p.t * 1.7) * 0.03, 1.3, 1.3, |p| {
            pan(p, true)
        });
    }
    // a torch laid by, and mended ones in a stack
    p.at(44.0, -74.0, 0.12, 1.0, 1.0, |p| {
        p.sh1(RED, 2.0, rr(-6.0, -6.0, 34.0, 12.0, 5.0));
        p.sh1(
            GOLD,
            1.8,
            poly(&[(-20.0, -3.0), (-6.0, -5.0), (-6.0, 5.0), (-20.0, 3.0)]),
        );
    });
    for i in 0..3 {
        p.sh1(
            STEEL,
            1.8,
            rr(
                12.0 + i as f32,
                -14.0 - i as f32 * 6.0,
                46.0 - i as f32 * 2.0,
                7.0,
                3.0,
            ),
        );
    }
}

/// The shop's counter from behind its hatch: what is still for sale stands on it.
fn counter(p: &mut Pen, w: &World) {
    p.shadow(4.0, 1.0, 100.0, 13.0);
    // shelves behind
    p.sh1(WOOD_S, 2.6, rr(-82.0, -152.0, 164.0, 100.0, 5.0));
    for y in [-108.0, -62.0] {
        p.sh1(WOOD, 2.0, rr(-86.0, y, 172.0, 8.0, 2.0));
    }
    let goods: [(Good, f32, f32); 5] = [
        (Good::Boots, -54.0, -109.0),
        (Good::Grease, 0.0, -109.0),
        (Good::Rods, 52.0, -109.0),
        (Good::Boards, -40.0, -63.0),
        (Good::Ribbon, 34.0, -63.0),
    ];
    for (good, x, y) in goods {
        if !w.town.owns(good) {
            p.at(x, y, 0.0, 1.3, 1.3, |p| crate::talk::goods(p, good));
        }
    }
    let front = p.sh1(RED, 2.8, rr(-92.0, -46.0, 184.0, 47.0, 5.0));
    p.shade(RED_S, &front, &rr(-100.0, -10.0, 200.0, 14.0, 0.0));
    for x in [-46.0, 0.0, 46.0] {
        p.path(&[vec2(x, -36.0), vec2(x, -4.0)], 2.0, RED_S);
    }
    p.sh1(STEEL, 2.6, rr(-98.0, -56.0, 196.0, 13.0, 4.0));
    for out in letters::outlines(Face::Loud, 0.0, -16.0, 19.0, "FOR SALE") {
        p.fill(GOLD_L, &out);
    }
}

/// Welding rods and planks in a barrel.
fn rack(p: &mut Pen) {
    p.shadow(2.0, 0.0, 30.0, 7.0);
    for (x, lean, h, color) in [
        (-9.0, -0.16, 62.0, WOOD),
        (-2.0, -0.04, 74.0, STEEL),
        (6.0, 0.08, 66.0, COPPER),
        (12.0, 0.2, 56.0, WOOD),
    ] {
        p.at(x, -24.0, lean, 1.0, 1.0, |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -h)], 9.0, INK);
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -h)], 4.6, color);
        });
    }
    prop(p, Prop::Barrel, 0, 0, 0);
    p.fill(TIRE, &ell(0.0, -36.0, 14.0, 4.4));
}

/// The mail's tube: a brass mouth that swallows a basket, and a pipe to the rocket.
fn tube(p: &mut Pen, spent: f32) {
    let t = p.t;
    let gulp = if spent < 1.0 {
        trig::sin(spent * 14.0) * (1.0 - spent)
    } else {
        0.0
    };
    p.shadow(4.0, 1.0, 66.0, 11.0);
    // the glass, and what goes up it
    p.path(&[vec2(24.0, -110.0), vec2(24.0, -232.0)], 34.0, INK);
    p.path(&[vec2(24.0, -110.0), vec2(24.0, -232.0)], 27.0, GLASS);
    for i in 0..4 {
        let u = (spent - 0.15 - i as f32 * 0.13) / 0.55;
        if (0.0..1.0).contains(&u) {
            let y = -112.0 - u * u * 122.0;
            p.at(24.0, y + 12.0, 0.0, 0.62, 0.86, |p| {
                picked(p, if i % 2 == 0 { Crop::Melon } else { Crop::Berry })
            });
        }
    }
    p.path(&[vec2(16.0, -124.0), vec2(16.0, -226.0)], 4.0, GLOVE);
    for y in [-240.0, -182.0, -128.0] {
        p.sh1(GOLD, 2.4, rr(3.0, y, 42.0, 11.0, 4.0));
    }
    // a belly with a face on it
    p.at(0.0, 0.0, 0.0, 1.0 + gulp * 0.07, 1.0 - gulp * 0.05, |p| {
        let belly = p.sh1(
            BLUE,
            3.0,
            blob(
                &[
                    (-52.0, -4.0),
                    (-60.0, -50.0),
                    (-44.0, -98.0),
                    (0.0, -114.0),
                    (44.0, -98.0),
                    (60.0, -50.0),
                    (52.0, -4.0),
                    (0.0, 1.0),
                ],
                0.16,
            ),
        );
        p.shade(BLUE_S, &belly, &ell_r(46.0, -46.0, 20.0, 62.0, 0.06));
        p.line(
            &[(-47.0, -54.0), (-42.0, -78.0), (-28.0, -94.0)],
            4.6,
            BLUE_L,
        );
        for x in [-22.0, 18.0] {
            p.eye(x, -82.0, 11.0, 13.0, (0.5, 0.3), blink(t, 8));
        }
        // a brass horn for a mouth
        p.sh1(GOLD_S, 2.6, ell(-2.0, -40.0, 37.0, 27.0));
        p.sh1(GOLD, 2.2, ell(-2.0, -42.0, 34.0, 24.0));
        let open = 1.0 + gulp * 0.4;
        p.sh1(ROOM_DARK, 2.4, ell(-2.0, -41.0, 22.0, 15.0 * open));
        p.fill(TONGUE, &ell(-2.0, -33.0, 11.0, 4.6 * open));
        p.sh1(STEEL, 2.4, rr(-46.0, -10.0, 92.0, 12.0, 5.0));
    });
}

/// A desk with a scale and a stamp, and a letter always half written.
fn desk(p: &mut Pen) {
    p.shadow(3.0, 0.0, 80.0, 11.0);
    for x in [-52.0, 52.0] {
        let side = p.sh1(WOOD_S, 2.6, rr(x - 20.0, -46.0, 40.0, 46.0, 3.0));
        for y in [-40.0, -22.0] {
            p.sh1(WOOD, 1.8, rr(x - 15.0, y, 30.0, 13.0, 2.0));
            p.fill(GOLD, &ell(x, y + 6.5, 2.8, 2.8));
        }
        p.shade(BROWN, &side, &rr(x - 22.0, -6.0, 44.0, 8.0, 0.0));
    }
    let top = p.sh1(WOOD, 2.8, rr(-80.0, -57.0, 160.0, 13.0, 4.0));
    p.shade(WOOD_S, &top, &rr(-90.0, -49.0, 180.0, 8.0, 0.0));
    // the scale, which cannot make up its mind
    let tip = trig::sin(p.t * 1.3) * 2.2;
    p.sh1(RED, 2.2, rr(-62.0, -78.0, 36.0, 21.0, 6.0));
    p.sh1(GLOVE, 1.6, ell(-44.0, -67.0, 8.0, 7.0));
    p.path(
        &[vec2(-44.0, -66.0), vec2(-44.0 + tip * 2.0, -71.0)],
        2.2,
        INK,
    );
    p.sh1(STEEL, 2.0, rr(-68.0, -86.0 + tip, 48.0, 7.0, 3.0));
    parcel(p, -44.0, -86.0 + tip, 0.82);
    letter(p, 6.0, -65.0, -0.1, 1.1);
    letter(p, 14.0, -70.0, 0.14, 1.1);
    // the stamp
    p.sh1(WOOD_S, 2.0, rr(45.0, -66.0, 24.0, 9.0, 2.0));
    p.sh1(RED, 2.0, rr(53.0, -80.0, 8.0, 14.0, 3.0));
    p.sh1(RED, 2.0, ell(57.0, -84.0, 8.0, 7.0));
}

/// Gasket's switchboard: a dial for every robot, and a lever that oils them all.
fn switchboard(p: &mut Pen, u: &Use) {
    let t = p.t;
    p.shadow(4.0, 1.0, 100.0, 12.0);
    let shake = if u.spent < 0.8 {
        trig::sin(u.spent * 50.0) * 1.6 * (1.0 - u.spent / 0.8)
    } else {
        0.0
    };
    p.at(shake, 0.0, 0.0, 1.0, 1.0, |p| {
        // a wire up through the roof
        p.line(
            &[
                (-60.0, -140.0),
                (-70.0, -190.0),
                (-40.0, -226.0),
                (-46.0, -260.0),
            ],
            5.0,
            INK,
        );
        let case = p.sh1(WOOD_S, 3.0, rr(-92.0, -148.0, 184.0, 148.0, 12.0));
        p.shade(BROWN, &case, &rr(-100.0, -14.0, 200.0, 20.0, 0.0));
        p.sh1(TEAL_S, 2.2, rr(-82.0, -138.0, 164.0, 92.0, 7.0));
        // a bulb that is lit once anybody has a robot
        let lit = !u.w.robots.is_empty();
        p.sh1(
            if lit { GOLD_L } else { STEEL_S },
            2.4,
            ell(0.0, -156.0, 10.0, 11.0),
        );
        p.sh1(STEEL, 2.0, rr(-9.0, -151.0, 18.0, 6.0, 2.0));
        for i in 0..4 {
            let (x, y) = (-59.0 + i as f32 * 39.4, -98.0);
            let color = [TEAL_L, RED_L, GOLD, PLUM][i];
            p.sh1(color, 2.2, ell(x, y, 18.0, 18.0));
            p.sh1(GLOVE, 1.6, ell(x, y, 13.6, 13.6));
            let robot = u.w.robots.get(i);
            // red is where a robot puffs
            let arc: Vec<Vec2> = (0..=5)
                .map(|k| vec2(x, y) + Vec2::from_angle(-0.9 + k as f32 * 0.24) * 10.4)
                .collect();
            p.path(&arc, 3.4, RED);
            let wear = robot.map_or(0.0, |r| r.wear.min(1.0));
            let quiver = if wear > 0.55 {
                trig::sin(t * 21.0 + i as f32) * 0.07
            } else {
                0.0
            };
            let a = -PI * 0.95 + wear * PI * 1.0 + quiver;
            let tip = vec2(x, y) + Vec2::from_angle(a) * 10.5;
            p.path(&[vec2(x, y), tip], 3.0, INK);
            p.fill(INK, &ell(x, y, 2.6, 2.6));
            // a small lamp under it
            let glow = match robot {
                None => STEEL_S,
                Some(r) if r.wear > 0.55 => RED,
                Some(_) => LEAF,
            };
            p.sh1(glow, 1.8, ell(x, y + 32.0, 5.4, 5.4));
        }
        // plugs and cords
        for (i, x) in [-64.0, -36.0, -8.0].into_iter().enumerate() {
            p.line(
                &[
                    (x, -30.0),
                    (x + 14.0, -14.0 + i as f32 * 3.0),
                    (x + 30.0, -28.0),
                ],
                5.0,
                INK,
            );
            p.line(
                &[
                    (x, -30.0),
                    (x + 14.0, -14.0 + i as f32 * 3.0),
                    (x + 30.0, -28.0),
                ],
                2.2,
                [RED, GOLD, TEAL_L][i],
            );
            p.sh1(GOLD, 1.6, ell(x, -32.0, 4.4, 4.4));
        }
        // the lever: down with a yank, and slowly up
        let down = keys(
            u.spent,
            &[(0.0, [0.0]), (0.12, [1.0]), (0.6, [1.0]), (1.4, [0.0])],
        )[0];
        p.sh1(STEEL, 2.4, rr(46.0, -40.0, 32.0, 26.0, 6.0));
        p.at(62.0, -30.0, 0.35 + down * 1.5, 1.0, 1.0, |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -46.0)], 10.0, INK);
            p.path(&[vec2(0.0, 0.0), vec2(0.0, -46.0)], 5.0, STEEL);
            p.sh1(RED, 2.4, ell(0.0, -50.0, 9.0, 9.0));
            p.fill(RED_L, &ell(-3.0, -53.0, 2.8, 2.4));
        });
    });
}

fn chair(p: &mut Pen) {
    let rock = trig::sin(p.t * 1.5) * 0.07;
    p.shadow(0.0, 1.0, 40.0, 8.0);
    p.at(0.0, 0.0, rock, 1.75, 1.75, |p| {
        for w in [6.0, 2.8] {
            let color = if w > 5.0 { INK } else { GOLD_S };
            p.line(&[(-19.0, -3.0), (0.0, 0.6), (19.0, -3.0)], w, color);
            p.path(&[vec2(-9.0, -1.0), vec2(-9.0, -17.0)], w, color);
            p.path(&[vec2(10.0, -1.0), vec2(12.0, -48.0)], w, color);
            p.path(&[vec2(-12.0, -27.0), vec2(9.0, -27.0)], w, color);
        }
        // a cushion, and a blanket over its back
        p.sh1(RED, 1.6, rr(-12.0, -21.0, 24.0, 7.0, 3.0));
        let wrap = p.sh1(PLUM, 1.6, rr(6.0, -50.0, 11.0, 26.0, 3.0));
        for y in [-44.0, -36.0, -28.0] {
            p.shade(GOLD_L, &wrap, &rr(4.0, y, 16.0, 2.6, 0.0));
        }
    });
}

/// A stove with a kettle that is always about to sing.
fn stove(p: &mut Pen) {
    let t = p.t;
    p.shadow(2.0, 0.0, 46.0, 9.0);
    p.path(&[vec2(6.0, -90.0), vec2(6.0, -240.0)], 21.0, INK);
    p.path(&[vec2(6.0, -90.0), vec2(6.0, -240.0)], 14.4, STEEL_S);
    p.sh1(STEEL, 2.4, rr(-8.0, -250.0, 28.0, 11.0, 4.0));
    for x in [-24.0, 24.0] {
        p.path(&[vec2(x, -12.0), vec2(x * 1.3, 0.0)], 9.0, INK);
    }
    let pot = p.sh1(
        TIRE,
        2.8,
        blob(
            &[
                (-28.0, -10.0),
                (-38.0, -44.0),
                (-26.0, -78.0),
                (26.0, -78.0),
                (38.0, -44.0),
                (28.0, -10.0),
            ],
            0.15,
        ),
    );
    p.shade(LUG, &pot, &ell_r(-29.0, -46.0, 4.6, 22.0, 0.0));
    let door = p.sh1(ROOM_DARK, 2.2, rr(-17.0, -52.0, 34.0, 28.0, 7.0));
    for i in 0..3 {
        let x = -9.0 + i as f32 * 9.0;
        let h = 13.0 + trig::sin(t * 7.0 + i as f32 * 2.0) * 5.0;
        p.shade(
            FLAME,
            &blob(
                &[
                    (x, -26.0 - h),
                    (x + 6.0, -30.0),
                    (x, -24.0),
                    (x - 6.0, -30.0),
                ],
                0.18,
            ),
            &door,
        );
    }
    for x in [-7.0, 7.0] {
        p.path(&[vec2(x, -52.0), vec2(x, -24.0)], 3.0, INK);
    }
    p.sh1(STEEL_S, 2.4, rr(-34.0, -84.0, 68.0, 9.0, 4.0));
    let hum = trig::sin(t * 23.0) * 0.6;
    p.at(-14.0 + hum, -84.0, 0.0, 1.0, 1.0, |p| {
        p.line(&[(12.0, -10.0), (22.0, -20.0)], 9.0, INK);
        p.line(&[(12.0, -10.0), (22.0, -20.0)], 4.4, TEAL_L);
        p.line(&[(-12.0, -22.0), (0.0, -34.0), (12.0, -22.0)], 5.4, INK);
        let k = p.sh1(TEAL_L, 2.2, ell(0.0, -12.0, 16.0, 12.0));
        p.shade(TEAL, &k, &ell(5.0, -4.0, 16.0, 6.0));
        puffs(p, 25.0, -24.0, 2, 6.0, 26.0);
    });
}

/// A small bed, with a quilt of everybody's old clothes.
fn bed(p: &mut Pen) {
    p.shadow(4.0, 2.0, 100.0, 13.0);
    p.sh1(WOOD, 2.8, rr(-98.0, -82.0, 18.0, 82.0, 7.0));
    p.sh1(GOLD, 2.2, ell(-89.0, -87.0, 8.0, 8.0));
    p.sh1(WOOD_S, 2.8, rr(-90.0, -30.0, 176.0, 20.0, 3.0));
    p.sh1(
        GLOVE,
        2.6,
        blob(
            &[
                (-78.0, -30.0),
                (-80.0, -52.0),
                (-54.0, -58.0),
                (-32.0, -52.0),
                (-34.0, -30.0),
            ],
            0.16,
        ),
    );
    // it is lumpy: something else sleeps here too
    let quilt = p.sh1(
        TEAL_L,
        2.8,
        blob(
            &[
                (-44.0, -14.0),
                (-46.0, -48.0),
                (-10.0, -58.0),
                (30.0, -50.0),
                (84.0, -46.0),
                (86.0, -14.0),
                (20.0, -9.0),
            ],
            0.12,
        ),
    );
    let colors = [RED_L, GOLD_L, TEAL, CREAM, PLUM, BLUE_L];
    for i in 0..10 {
        let (cx, cy) = ((i % 5) as f32, (i / 5) as f32);
        if (i % 5 + i / 5) % 2 == 0 {
            p.shade(
                colors[(i * 5 % 6) as usize],
                &quilt,
                &rr(-44.0 + cx * 26.0, -60.0 + cy * 24.0, 25.0, 23.0, 0.0),
            );
        }
    }
    p.sh1(WOOD, 2.8, rr(78.0, -58.0, 16.0, 58.0, 7.0));
    p.sh1(GOLD, 2.2, ell(86.0, -62.0, 7.0, 7.0));
    // a toy rocket tucked in
    p.at(-55.0, -44.0, -0.5, 0.2, 0.2, |p| {
        crate::place_art::rocket(p, &crate::place_art::Rocket::STILL)
    });
}

/// The dressing-up trunk, too full to shut.
fn trunk(p: &mut Pen) {
    p.shadow(4.0, 1.0, 74.0, 12.0);
    let lid = p.sh1(
        BROWN,
        2.8,
        blob(
            &[
                (-62.0, -50.0),
                (-64.0, -88.0),
                (-40.0, -100.0),
                (40.0, -100.0),
                (64.0, -88.0),
                (62.0, -50.0),
            ],
            0.1,
        ),
    );
    p.shade(CRUST_L, &lid, &rr(-54.0, -88.0, 108.0, 40.0, 0.0));
    for x in [-30.0, 30.0] {
        p.shade(GOLD_S, &lid, &rr(x - 5.0, -110.0, 10.0, 24.0, 0.0));
    }
    let stir = trig::sin(p.t * 1.2) * 2.0;
    // legs and sleeves of every color hang out of it
    for (x, y, turn, color) in [
        (-40.0, -52.0, -0.5, RED),
        (-16.0, -60.0, -0.14, PLUM),
        (12.0, -58.0, 0.2, GOLD),
        (38.0, -52.0, 0.5, LEAF),
    ] {
        p.at(x, y, turn + stir * 0.01, 1.0, 1.0, |p| {
            let cloth = p.sh1(
                color,
                2.4,
                blob(
                    &[
                        (-15.0, 14.0),
                        (-16.0, -10.0),
                        (-6.0, -17.0),
                        (8.0, -15.0),
                        (16.0, -6.0),
                        (14.0, 14.0),
                    ],
                    0.16,
                ),
            );
            p.shade(mix(color, INK, 0.22), &cloth, &ell(9.0, 4.0, 7.0, 16.0));
        });
    }
    p.at(-2.0, -76.0 + stir * 0.6, 0.12, 0.9, 0.9, |p| {
        // a straw hat on top
        p.sh1(STRAW, 2.2, ell(0.0, 6.0, 26.0, 6.4));
        p.sh1(STRAW, 2.2, rr(-14.0, -12.0, 28.0, 18.0, 8.0));
        p.fill(RED, &rr(-14.0, -1.0, 28.0, 6.0, 1.0));
    });
    let base = p.sh1(BROWN, 3.0, rr(-68.0, -46.0, 136.0, 46.0, 6.0));
    p.shade(BROWN_S, &base, &rr(-80.0, -9.0, 160.0, 12.0, 0.0));
    for x in [-44.0, 44.0] {
        p.shade(GOLD_S, &base, &rr(x - 7.0, -50.0, 14.0, 54.0, 0.0));
    }
    p.sh1(GOLD, 2.2, rr(-10.0, -46.0, 20.0, 19.0, 4.0));
    p.fill(INK, &ell(0.0, -37.0, 2.8, 3.6));
    // one sleeve is out over the edge
    p.line(&[(22.0, -48.0), (30.0, -30.0), (27.0, -16.0)], 15.0, INK);
    p.line(&[(22.0, -48.0), (30.0, -30.0), (27.0, -16.0)], 10.0, BLUE);
    p.sh1(GLOVE, 2.0, ell(27.0, -12.0, 7.0, 6.0));
}

/// The farmer's bed, made as well as it ever is.
fn cot(p: &mut Pen) {
    p.shadow(4.0, 2.0, 80.0, 12.0);
    for x in [-72.0, 66.0] {
        p.path(&[vec2(x, 0.0), vec2(x, -58.0)], 11.0, INK);
        p.path(&[vec2(x, 0.0), vec2(x, -58.0)], 6.0, WOOD);
        p.sh1(GOLD, 2.0, ell(x, -60.0, 6.0, 6.0));
    }
    p.sh1(WOOD, 2.6, rr(-78.0, -50.0, 12.0, 38.0, 4.0));
    let bed = p.sh1(GLOVE, 2.8, rr(-68.0, -38.0, 132.0, 30.0, 11.0));
    p.sh1(CREAM, 2.4, ell(-46.0, -40.0, 21.0, 10.0));
    // a quilt of old overalls
    let quilt = p.sh1(DENIM, 2.8, rr(-24.0, -44.0, 91.0, 38.0, 11.0));
    for (i, color) in [RED_L, GOLD_L, TEAL_L, DENIM_S, GOLD_L, RED_L]
        .into_iter()
        .enumerate()
    {
        let (x, y) = (-16.0 + (i % 3) as f32 * 29.0, -42.0 + (i / 3) as f32 * 18.0);
        p.shade(color, &quilt, &rr(x, y, 17.0, 13.0, 2.0));
    }
    p.shade(GLOVE_S, &bed, &rr(-70.0, -13.0, 140.0, 8.0, 0.0));
}

/// The box of decorations, its lid ajar.
fn chest(p: &mut Pen) {
    p.shadow(3.0, 2.0, 50.0, 10.0);
    let lift = bounce(p.t * 0.4).abs() * 2.0;
    p.at(-42.0, -44.0, -0.2 - lift * 0.02, 1.0, 1.0, |p| {
        let lid = p.sh1(TEAL, 2.8, rr(0.0, -15.0, 86.0, 16.0, 6.0));
        p.shade(TEAL_S, &lid, &rr(0.0, -5.0, 90.0, 8.0, 0.0));
    });
    // a lantern and a flag look out
    p.path(&[vec2(-14.0, -40.0), vec2(-18.0, -70.0)], 5.0, INK);
    p.sh1(
        RED_L,
        2.0,
        poly(&[(-18.0, -70.0), (2.0, -63.0), (-17.0, -56.0)]),
    );
    p.sh1(FLAME_L, 2.0, ell(16.0, -52.0, 9.0, 10.0));
    let tub = p.sh1(TEAL, 2.8, rr(-43.0, -44.0, 86.0, 44.0, 6.0));
    p.shade(TEAL_S, &tub, &rr(-50.0, -10.0, 100.0, 14.0, 0.0));
    for x in [-28.0, 28.0] {
        p.shade(GOLD, &tub, &rr(x - 4.0, -50.0, 8.0, 54.0, 0.0));
    }
    p.sh1(GOLD, 2.0, rr(-8.0, -36.0, 16.0, 14.0, 4.0));
    p.fill(INK, &ell(0.0, -29.0, 2.2, 3.0));
}

/// Blocks on the floor, and the marbles in their jar once they are home.
fn blocks(p: &mut Pen, w: &World) {
    p.shadow(0.0, 0.0, 28.0, 6.0);
    for (x, y, turn, color, word) in [
        (-13.0, 0.0, 0.0, RED, "B"),
        (13.0, 0.0, 0.0, BLUE, "L"),
        (1.0, -21.0, 0.12, GOLD, "P"),
    ] {
        p.at(x, y, turn, 1.0, 1.0, |p| {
            p.sh1(color, 2.0, rr(-10.5, -21.0, 21.0, 21.0, 3.0));
            p.fill(CREAM, &rr(-7.0, -17.5, 14.0, 14.0, 2.0));
            for out in letters::outlines(Face::Loud, 0.0, -5.6, 13.0, word) {
                p.fill(INK, &out);
            }
        });
    }
    if w.town.told(Ask::Marbles).stage == Stage::Done {
        p.at(42.0, 6.0, 0.0, 1.0, 1.0, |p| {
            let glass = p.sh1(GLASS, 2.0, rr(-13.0, -30.0, 26.0, 30.0, 8.0));
            for (i, color) in [RED, BLUE, LEAF, PLUM, GOLD].into_iter().enumerate() {
                let (x, y) = [
                    (-6.0, -6.0),
                    (6.0, -6.0),
                    (0.0, -14.0),
                    (-7.0, -19.0),
                    (7.0, -18.0),
                ][i];
                p.shade(color, &ell(x, y, 5.0, 5.0), &glass);
            }
            p.sh1(RUST, 2.0, rr(-10.0, -36.0, 20.0, 7.0, 3.0));
        });
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let Some(inside) = &w.inside else { return };
    let house = inside.room().house;
    d.clear(mix(INK, house.color(), 0.2));
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let up = if w.scene == crate::Scene::Decorate {
        UP
    } else {
        0.0
    };
    p.at(AT.x, AT.y - up, 0.0, K, K, |p| {
        shell(w, p, house);
        keepsakes(w, p, inside.room());
        stand(w, p, inside);
    });
    if inside.host.is_none()
        && let Some(host) = inside.room().host
    {
        // nobody home: a note says where to look
        let at = on_canvas(vec2(350.0, 300.0));
        let words = match host {
            Who::Crumb => "Out. The oven knows what to do. Help yourself, dear.",
            Who::Burr => "Out. Bench is free. Put things back.",
            Who::Dash => "Out with the mail. Back slowly.",
            Who::Gasket => "Gone for a sit somewhere else. Lever sticks.",
            Who::Blip => "I AM NOT HERE. DO NOT LOOK UNDER THE BED.",
        };
        crate::view::bubble(&mut p, at.x, at.y, words);
    }
    opening(&mut p, on_canvas(inside.pos + vec2(0.0, -46.0)), w.iris);
}

/// A plank on the wall with one of everything the farmer ever gave whoever lives here.
fn keepsakes(w: &World, p: &mut Pen, room: &crate::rooms::Room) {
    let Some(host) = room.host else { return };
    let bond = w.town.life.bond(host);
    let given: Vec<Find> = Find::ALL
        .into_iter()
        .filter(|&find| bond.knows(host, Thing::Find(find)).is_some())
        .collect();
    if given.is_empty() {
        return;
    }
    let (from, to, y) = match room.house {
        House::Pies => (399.0, 580.0, 130.0),
        House::Tools => (66.0, 264.0, 64.0),
        House::Post => (290.0, 494.0, 68.0),
        House::Boiler => (440.0, 590.0, 100.0),
        House::Melon | House::Stop | House::Home => (72.0, 240.0, 164.0),
    };
    p.tag("keepsakes", 0);
    p.sh1(WOOD, 2.0, rr(from, y, to - from, 7.0, 2.6));
    let apart = (to - from) / Find::ALL.len() as f32;
    for (i, find) in given.into_iter().enumerate() {
        let x = from + (i as f32 + 0.5) * apart;
        p.at(x, y - 1.0, 0.0, 0.72, 0.72, |p| {
            crate::life_art::find(p, find)
        });
    }
}

/// Where a fence or a path in the room goes on to the next of its kind.
fn joins(w: &World, i: usize) -> Joins {
    let it = &w.home.placed[i];
    let mut out = Joins::NONE;
    if !it.piece.card().joins {
        return out;
    }
    for other in w.home.placed.iter().filter(|o| o.piece == it.piece) {
        let e = other.at(INDOORS) - it.at(INDOORS);
        let far = crate::planet::T;
        if e.y.abs() < 1.0 && (e.x.abs() - far).abs() < 1.0 {
            *(if e.x > 0.0 {
                &mut out.right
            } else {
                &mut out.left
            }) = far;
        }
        if e.x.abs() < 1.0 && (e.y.abs() - far).abs() < 1.0 {
            *(if e.y > 0.0 {
                &mut out.down
            } else {
                &mut out.up
            }) = far;
        }
    }
    out
}

/// What lies on the farmer's floor.
fn rugs(w: &World, p: &mut Pen) {
    let flat: Vec<usize> = (0..w.home.placed.len())
        .filter(|&i| w.home.placed[i].piece.flat())
        .collect();
    for pass in 0..3 {
        for &i in &flat {
            let it = &w.home.placed[i];
            let (at, joins) = (it.at(INDOORS), joins(w, i));
            p.tag("path", i as u32).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                if pass < 2 {
                    decor_art::flat_under(p, it, &joins, pass);
                } else {
                    decor_art::flat_top(p, it, &joins);
                }
            });
        }
    }
}

/// Everything on the floor, back to front.
fn stand(w: &World, p: &mut Pen, inside: &Inside) {
    enum On {
        Placed(usize),
        Piece(usize),
        Host,
        Farmer,
    }
    let pieces = inside.room().pieces;
    let mut all: Vec<(f32, On)> = pieces
        .iter()
        .enumerate()
        .map(|(i, &(_, at))| (at.y, On::Piece(i)))
        .collect();
    if let Some(host) = &inside.host {
        all.push((host.pos.y, On::Host));
    }
    if w.at_home() {
        rugs(w, p);
        for (i, it) in w.home.placed.iter().enumerate() {
            if !it.piece.flat() {
                all.push((it.at(INDOORS).y, On::Placed(i)));
            }
        }
    }
    all.push((inside.pos.y, On::Farmer));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let use_ = Use {
        w,
        // told 24 times a second, as chores are
        spent: (inside.used * 24.0).floor() / 24.0,
    };
    for (_, on) in all {
        match on {
            On::Placed(i) => {
                let it = &w.home.placed[i];
                let at = it.at(INDOORS);
                let e = inside.pos - at;
                let about = About {
                    joins: joins(w, i),
                    near: ((130.0 - e.length()) / 60.0).clamp(0.0, 1.0),
                    look: (e.normalized().x * 0.9, e.normalized().y * 0.9),
                    seed: i as u32,
                    ..About::default()
                };
                p.tag("decor", i as u32).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                    decor_art::piece(p, it, &about)
                });
            }
            On::Piece(i) => {
                let (what, at) = pieces[i];
                p.tag("piece", i as u32)
                    .at(at.x, at.y, 0.0, 1.0, 1.0, |p| piece(p, what, &use_));
            }
            On::Host => {
                let Some(v) = &inside.host else { continue };
                // how they feel is told of the one in the street
                let (mood, spent) = w
                    .town
                    .find(v.who)
                    .map_or((v.mood, v.spent), |v| (v.mood, v.spent));
                let side = v.moving > 0.3;
                let face = if side || v.who == Who::Dash {
                    v.turn
                } else {
                    1.0
                };
                let e = (inside.pos - v.pos).normalized();
                let pose = Folk {
                    party: w.wears_a_hat(v.who),
                    who: v.who,
                    side,
                    phase: v.phase,
                    moving: v.moving,
                    stride: vec2(crate::STRIDE, 0.0),
                    mood,
                    spent: (spent * 24.0).floor() / 24.0,
                    talks: w.talk.is_some(),
                    act: Act::Own,
                    seat: 0.0,
                    look: (e.x * face.signum() * 0.9, e.y * 0.6),
                };
                p.tag("folk", v.who as u32)
                    .at(v.pos.x, v.pos.y, 0.0, width(face), 1.0, |p| folk(p, &pose));
                if let Some(call) = calls(w, v.who)
                    && w.scene == crate::Scene::Inside
                {
                    let hop = trig::sin(p.t * 5.0).abs() * 5.0;
                    let x = v.pos.x + 8.0 * face.signum();
                    call_bubble(p, x, v.pos.y - v.who.tall() - 8.0 - hop, call);
                }
            }
            On::Farmer => {
                let flip = if w.farmer.facing == Facing::Left {
                    -1.0
                } else {
                    1.0
                };
                p.tag("farmer", 0)
                    .at(inside.pos.x, inside.pos.y, 0.0, flip, 1.0, |p| {
                        farmer(p, &farmer_pose(w))
                    });
            }
        }
    }
}
