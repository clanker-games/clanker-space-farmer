//! The pieces that decorate a farm, each drawn about the middle of its foot.

use crate::decor::{Body, Piece, Placed};
use crate::decor_sets as sets;
use crate::pen::{pal::*, *};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

/// How far to each side a fence or a path goes on to the next one: 0 for not at all.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joins {
    pub left: f32,
    pub right: f32,
    pub up: f32,
    pub down: f32,
    /// A pad's: there is one to the right and down as well, so no edge shows where four meet.
    pub corner: bool,
}

impl Joins {
    pub const NONE: Joins = Joins {
        left: 0.0,
        right: 0.0,
        up: 0.0,
        down: 0.0,
        corner: false,
    };
}

/// What goes on about a piece.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct About {
    pub joins: Joins,
    /// How far a tall piece leans out of somebody's way.
    pub lean: f32,
    /// How near the farmer is, 0 to 1, and which way.
    pub near: f32,
    pub look: (f32, f32),
    pub seed: u32,
    /// On a card, so a light casts none about it.
    pub on_card: bool,
}

const PAINT: [(Color, Color); 5] = [
    (RED, RED_S),
    (TEAL, TEAL_S),
    (GOLD, GOLD_S),
    (PLUM, Color::hex(0x6d4c84)),
    (GLOVE, GLOVE_S),
];

/// A piece's color in a paint, and its shaded side.
pub fn coat(piece: Piece, paint: u8) -> (Color, Color) {
    if paint > 0 && piece.card().paints {
        // white between white stripes would show none
        if paint as usize == PAINT.len() {
            match piece {
                Piece::Checkers => return (Color::hex(0x4b4856), INK),
                Piece::CandyFence
                | Piece::FlagPole
                | Piece::Parasol
                | Piece::Popcorn
                | Piece::Carousel => return (GLOVE_S, ROCK_S),
                _ => {}
            }
        }
        return PAINT[(paint as usize - 1) % PAINT.len()];
    }
    match piece {
        Piece::Picket | Piece::Gate => (CREAM, GLOVE_S),
        Piece::FlowerBox | Piece::Gramophone => (RED, RED_S),
        Piece::Popcorn | Piece::Striker | Piece::CandyFence => (RED, RED_S),
        Piece::Bench | Piece::Barrow => (WOOD, WOOD_S),
        Piece::Lantern => (TEAL_S, Color::hex(0x1f5450)),
        Piece::StrawFriend => (DENIM, DENIM_S),
        Piece::StarFence | Piece::MoonLamp | Piece::StarBowl => (NIGHT_2, NIGHT),
        Piece::MoonSeat => (GOLD_L, GOLD),
        Piece::Telescope | Piece::Orrery => (NIGHT_2, NIGHT),
        Piece::Fountain => (ROCK, ROCK_S),
        Piece::PipeFence | Piece::TinLamp => (Color::hex(0xc4703f), Color::hex(0x9a5230)),
        Piece::Spinner | Piece::Stool | Piece::Balloons => (RED_L, RED),
        Piece::Stove => (TEAL, TEAL_S),
        Piece::GardenBot => (GOLD, GOLD_S),
        Piece::Checkers | Piece::FlagPole | Piece::Parasol => (TEAL, TEAL_S),
        Piece::Carousel => (RED, RED_S),
        _ => (CREAM, GLOVE_S),
    }
}

/// A piece as it stands. The caller has tagged and placed the pen.
pub fn piece(p: &mut Pen, it: &Placed, about: &About) {
    // it lands with a squash, and shivers at a touch
    let land = wobble(it.since / 0.55, 1.6) * 0.34;
    let glad = wobble(it.touched / 0.6, 2.0) * 0.1;
    let k = land + glad;
    let still = Placed { ..*it };
    if it.piece.card().body == Body::Flat {
        for pass in 0..2 {
            flat_under(p, it, &about.joins, pass);
        }
        flat_top(p, it, &about.joins);
        return;
    }
    if k.abs() < 0.002 && about.lean.abs() < 0.002 {
        stand(p, &still, about);
    } else {
        p.at(0.0, 0.0, about.lean, 1.0 + k, 1.0 - k, |p| {
            stand(p, &still, about)
        });
    }
}

fn stand(p: &mut Pen, it: &Placed, about: &About) {
    let c = coat(it.piece, it.paint);
    match it.piece {
        Piece::Picket => picket(p, c, about),
        Piece::Gate => gate(p, c, it, about),
        Piece::FlowerBox => flower_box(p, c, about),
        Piece::Bench => bench(p, c, it.turn),
        Piece::Lantern => lantern(p, c, it, about),
        Piece::Barrow => barrow(p, c, it, about),
        Piece::StrawFriend => straw_friend(p, c, it, about),
        Piece::StarFence => sets::star_fence(p, c, about),
        Piece::MoonLamp => sets::moon_lamp(p, c, it, about),
        Piece::MoonSeat => sets::moon_seat(p, c, it, about),
        Piece::Telescope => sets::telescope(p, c, it, about),
        Piece::Fountain => sets::fountain(p, c, it, about),
        Piece::Orrery => sets::orrery(p, c, it, about),
        Piece::StarBowl => sets::star_bowl(p, c, about),
        Piece::PipeFence => sets::pipe_fence(p, c, about),
        Piece::TinLamp => sets::tin_lamp(p, c, it, about),
        Piece::Spinner => sets::spinner(p, c, it, about),
        Piece::Stove => sets::stove(p, c, it, about),
        Piece::Gramophone => sets::gramophone(p, c, it, about),
        Piece::Stool => sets::stool(p, c, it, about),
        Piece::GardenBot => sets::garden_bot(p, c, it, about),
        Piece::ToothFence => sets::tooth_fence(p, about),
        Piece::ShardLamp => sets::shard_lamp(p, it, about),
        Piece::Brazier => sets::brazier(p, it, about),
        Piece::GlowCaps => sets::glow_caps(p, it, about),
        Piece::CurlSpring => sets::curl_spring(p, it, about),
        Piece::GeodeSeat => sets::geode_seat(p, it, about),
        Piece::Gong => sets::gong(p, it, about),
        Piece::CandyFence => sets::candy_fence(p, c, about),
        Piece::FlagPole => sets::flag_pole(p, c, about),
        Piece::Parasol => sets::parasol(p, c, it, about),
        Piece::Balloons => sets::balloons(p, c, it, about),
        Piece::Popcorn => sets::popcorn(p, c, it, about),
        Piece::Striker => sets::striker(p, c, it, about),
        Piece::Carousel => sets::carousel(p, c, it, about),
        Piece::GoldPlow => sets::gold_plow(p, it, about),
        Piece::PieStand => sets::pie_stand(p, it, about),
        Piece::StoneGrump => sets::stone_grump(p, it, about),
        Piece::Weathervane => sets::weathervane(p, it, about),
        Piece::Kite => sets::kite(p, it, about),
        Piece::LittleRocket => sets::little_rocket(p, it, about),
        // these lie on the ground
        Piece::Pavers | Piece::StarPath | Piece::CogPath | Piece::GlowPath | Piece::Checkers => {}
    }
}

// ---- What lies on the ground -------------------------------------------------------------

/// The ground of a path, which runs into the next one's: its edge, and then what is inside it.
pub fn flat_under(p: &mut Pen, it: &Placed, joins: &Joins, pass: u32) {
    let (edge, base) = match it.piece {
        Piece::StarPath => (NIGHT, NIGHT_2),
        Piece::CogPath => (STEEL_S, STEEL),
        Piece::GlowPath => (sets::STONE_S, sets::STONE),
        Piece::Checkers => (BROWN_S, CREAM),
        _ => (Color::hex(0xb3925f), Color::hex(0xc7a873)),
    };
    let (color, r) = if pass == 0 {
        (edge, 24.5)
    } else {
        (base, 21.5)
    };
    p.fill(color, &rr(-r, -r, r * 2.0, r * 2.0, 13.0));
    if joins.right > 0.0 {
        p.fill(color, &rr(0.0, -r, 48.0, r * 2.0, 0.0));
    }
    if joins.down > 0.0 {
        p.fill(color, &rr(-r, 0.0, r * 2.0, 48.0, 0.0));
    }
    if joins.corner && pass == 1 {
        p.fill(color, &rr(20.0, 20.0, 8.0, 8.0, 0.0));
    }
}

pub fn flat_top(p: &mut Pen, it: &Placed, _joins: &Joins) {
    // no two pads side by side look alike, and each always looks the same
    let seed = u32::from(it.cell.0 / 2 + it.cell.1 / 2 * 3);
    match it.piece {
        Piece::Pavers => {
            // three stones, turned so that no two pads look alike
            let stones: [(f32, f32, f32, f32, Color); 3] = [
                (-8.0, -9.0, 12.5, 9.6, Color::hex(0xe9dcc0)),
                (10.5, 1.5, 9.4, 12.0, Color::hex(0xd8c8a6)),
                (-7.0, 11.0, 11.6, 8.0, Color::hex(0xdfd0b0)),
            ];
            let (fx, fy) = (
                if seed & 1 == 0 { 1.0 } else { -1.0 },
                if seed & 2 == 0 { 1.0 } else { -1.0 },
            );
            for (x, y, rx, ry, color) in stones {
                let (x, y) = (x * fx, y * fy);
                let out = blob(
                    &[
                        (x - rx, y - ry * 0.3),
                        (x - rx * 0.4, y - ry),
                        (x + rx * 0.7, y - ry * 0.8),
                        (x + rx, y + ry * 0.4),
                        (x + rx * 0.2, y + ry),
                        (x - rx * 0.8, y + ry * 0.7),
                    ],
                    0.15,
                );
                p.fill(Color::hex(0x8f7146), &grown(&out, 1.4));
                p.fill(color, &out);
            }
        }
        Piece::StarPath => sets::night_pad(p, seed),
        Piece::CogPath => sets::cog_pad(p, seed),
        Piece::GlowPath => sets::glow_pad(p, seed),
        Piece::Checkers => sets::checker_pad(p, coat(it.piece, it.paint).0),
        _ => {}
    }
}

// ---- The farmyard ------------------------------------------------------------------------

/// A slat of a fence with a round head.
pub fn slat(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, color: Color) {
    let out = blob(
        &[
            (x - w, y),
            (x - w, y - h * 0.8),
            (x, y - h),
            (x + w, y - h * 0.8),
            (x + w, y),
        ],
        0.07,
    );
    p.sh1(color, 2.0, out);
}

/// The eyes of a thing that wakes as the farmer comes by.
pub fn wakes(p: &mut Pen, x: f32, y: f32, r: f32, about: &About) {
    if about.near <= 0.05 {
        return;
    }
    let open = ease(about.near * 1.6) * blink(p.t, about.seed);
    for s in [-1.0, 1.0] {
        p.eye_ink(x + s * r * 1.02, y, r, r * 1.35, about.look, open, 1.4);
    }
}

fn picket(p: &mut Pen, (color, dim): (Color, Color), about: &About) {
    let j = about.joins;
    let alone = j == Joins::NONE;
    p.shadow(j.right * 0.5 - j.left * 0.0, 1.0, 12.0 + j.right * 0.5, 4.0);
    let (from, to) = if alone { (-19.0, 19.0) } else { (0.0, j.right) };
    let from = if j.left > 0.0 && j.left < 48.0 {
        -j.left
    } else {
        from
    };
    if to > from {
        for y in [-11.0, -22.0] {
            p.path(&[vec2(from, y), vec2(to, y)], 7.4, INK);
        }
        for y in [-11.0, -22.0] {
            p.path(&[vec2(from, y), vec2(to, y)], 3.8, dim);
        }
        let mut x = if alone {
            -12.0
        } else if from < 0.0 {
            -13.0
        } else {
            12.0
        };
        while x < to - 5.0 {
            if x.abs() > 3.0 {
                let bow = trig::sin((x + about.seed as f32 * 7.0) * 0.9) * 1.6;
                slat(p, x, 0.0, 3.7, 29.0 + bow, color);
            }
            x += if alone { 24.0 } else { 12.0 };
        }
    }
    slat(p, 0.0, 1.0, 6.0, 37.0, color);
    p.fill(dim, &rr(1.6, -26.0, 3.4, 26.0, 1.6));
    if j.down > 0.0 {
        // toward you the slats stand one before the other
        let mut y = 12.0;
        while y < j.down - 5.0 {
            slat(p, 0.0, y, 3.0, 29.0, color);
            y += 12.0;
        }
    }
    wakes(p, 0.0, -25.0, 2.9, about);
}

fn gate(p: &mut Pen, (color, dim): (Color, Color), it: &Placed, about: &About) {
    let open = ease(about.near * 1.5);
    let post = |p: &mut Pen, x: f32, y: f32| {
        slat(p, x, y, 5.4, 38.0, color);
        p.fill(dim, &rr(x + 1.4, y - 27.0, 3.0, 27.0, 1.5));
        p.sh1(GOLD, 1.8, ell(x, y - 40.0, 4.4, 4.4));
    };
    if it.turn == 1 {
        // seen from its edge: the leaf swings out to the side
        p.shadow(0.0, 0.0, 9.0, 24.0);
        post(p, 0.0, -20.0);
        let (x, y) = (open * 34.0, 14.0 - open * 30.0);
        for lift in [-9.0, -21.0] {
            let bar = [vec2(0.0, -20.0 + lift), vec2(x, y + lift)];
            p.path(&bar, 7.6, INK);
            p.path(&bar, 3.8, color);
        }
        post(p, 0.0, 22.0);
        return;
    }
    p.shadow(0.0, 1.0, 27.0, 4.0);
    // the leaf hangs on the left post
    let k = 1.0 - open * 0.72;
    p.at(-19.0, open * 7.0, 0.0, k, 1.0, |p| {
        let brace = [vec2(2.0, -8.0), vec2(36.0, -22.0)];
        p.path(&brace, 6.6, INK);
        p.path(&brace, 3.0, dim);
        for y in [-8.0, -23.0] {
            p.path(&[vec2(0.0, y), vec2(37.0, y)], 7.4, INK);
            p.path(&[vec2(0.0, y), vec2(37.0, y)], 3.8, color);
        }
        for i in 0..3 {
            let x = 7.0 + i as f32 * 11.5;
            slat(p, x, -1.0, 3.4, 27.0 - (i as f32 - 1.0).abs() * 3.0, color);
        }
        // a heart for a latch
        p.sh1(
            RED,
            1.5,
            blob(
                &[
                    (18.5, -18.0),
                    (14.6, -20.6),
                    (15.4, -15.8),
                    (18.5, -11.4),
                    (21.6, -15.8),
                    (22.4, -20.6),
                ],
                0.12,
            ),
        );
    });
    post(p, -21.0, 1.0);
    post(p, 21.0, 1.0);
}

/// A daisy on its stalk, with a face or without.
pub fn daisy(
    p: &mut Pen,
    (x, y): (f32, f32),
    tall: f32,
    r: f32,
    color: Color,
    face: Option<&About>,
    seed: u32,
) {
    let sway = trig::sin(p.t * 1.7 + seed as f32 * 1.9) * 2.4;
    let top = (x + sway, y - tall);
    let stalk = [(x, y), (x - sway * 0.4, y - tall * 0.5), top];
    p.line(&stalk, 5.2, INK);
    p.line(&stalk, 2.4, LEAF);
    p.at(top.0, top.1, sway * 0.05, 1.0, 1.0, |p| {
        let petals: Vec<(f32, f32)> = (0..12)
            .map(|i| {
                let (s, c) = trig::sin_cos(i as f32 * TAU / 12.0);
                let q = if i % 2 == 0 { r } else { r * 0.66 };
                (c * q, s * q)
            })
            .collect();
        p.sh1(color, 1.9, blob(&petals, 0.2));
        p.fill(GOLD, &ell(0.0, 0.0, r * 0.5, r * 0.5));
        if let Some(about) = face {
            let open = blink(p.t, seed);
            for s in [-1.0, 1.0] {
                p.eye_ink(
                    s * r * 0.22,
                    -r * 0.08,
                    r * 0.17,
                    r * 0.26,
                    about.look,
                    open,
                    1.0,
                );
            }
        }
    });
}

fn flower_box(p: &mut Pen, (color, dim): (Color, Color), about: &About) {
    p.shadow(2.0, 1.0, 27.0, 5.0);
    for (i, (x, tall, petals)) in [
        (-13.0, 15.0, GLOVE),
        (13.0, 17.0, RED_L),
        (0.0, 23.0, GOLD_L),
    ]
    .into_iter()
    .enumerate()
    {
        let face = (i == 2).then_some(about);
        daisy(
            p,
            (x, -17.0),
            tall,
            8.6,
            petals,
            face,
            about.seed + i as u32 * 5,
        );
    }
    for (x, turn) in [(-7.0, -0.7), (7.0, 0.7), (-20.0, -0.5), (20.0, 0.5)] {
        p.sh1(LEAF, 1.6, ell_r(x, -20.0, 3.0, 6.0, turn));
    }
    let tub = p.sh1(
        color,
        2.3,
        blob(
            &[(-24.0, -20.0), (24.0, -20.0), (21.0, 0.0), (-21.0, 0.0)],
            0.05,
        ),
    );
    p.shade(dim, &tub, &rr(-30.0, -6.0, 60.0, 10.0, 0.0));
    p.sh1(color, 2.0, rr(-26.0, -22.0, 52.0, 6.6, 3.0));
    // a painted wave along it
    p.line(
        &[
            (-17.0, -9.0),
            (-11.0, -12.0),
            (-5.0, -8.0),
            (1.0, -12.0),
            (7.0, -8.0),
            (13.0, -12.0),
            (17.0, -9.0),
        ],
        2.2,
        if color == GLOVE { RED_L } else { CREAM },
    );
}

fn bench(p: &mut Pen, (color, dim): (Color, Color), turn: u8) {
    let slab = |p: &mut Pen, x: f32, y: f32, w: f32, h: f32| {
        let out = p.sh1(color, 2.1, rr(x, y, w, h, 3.0));
        p.shade(dim, &out, &rr(x - 1.0, y + h * 0.62, w + 2.0, h, 0.0));
    };
    if turn % 2 == 1 {
        // from its end: 1 looks left, 3 right
        let f = if turn == 1 { 1.0 } else { -1.0 };
        p.shadow(0.0, 0.0, 16.0, 26.0);
        p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
            for (x, y) in [(9.0, -20.0), (-9.0, -20.0)] {
                p.path(&[vec2(x, y), vec2(x, y - 16.0)], 7.0, INK);
                p.path(&[vec2(x, y), vec2(x, y - 16.0)], 3.0, STEEL);
            }
            // the back goes away from you, tall behind the seat
            let back = p.sh1(color, 2.1, rr(7.0, -63.0, 7.0, 64.0, 3.0));
            p.shade(dim, &back, &rr(10.6, -64.0, 5.0, 66.0, 0.0));
            for x in [-13.0, -3.6] {
                let slat = p.sh1(color, 2.0, rr(x, -40.0, 8.6, 46.0, 2.6));
                p.shade(dim, &slat, &rr(x - 1.0, 1.6, 12.0, 5.0, 0.0));
            }
            for x in [-9.0, 9.0] {
                p.path(&[vec2(x, 7.0), vec2(x, 22.0)], 7.0, INK);
                p.path(&[vec2(x, 7.0), vec2(x, 22.0)], 3.0, STEEL);
            }
            let arm = [
                (10.0, 0.0),
                (9.0, -13.0),
                (-8.0, -13.0),
                (-12.0, -8.0),
                (-8.0, -5.0),
            ];
            p.line(&arm, 5.6, INK);
            p.line(&arm, 2.2, STEEL);
        });
        return;
    }
    p.shadow(2.0, 1.0, 37.0, 6.0);
    let legs = |p: &mut Pen| {
        for x in [-25.0, 25.0] {
            p.line(&[(x, 0.0), (x, -18.0)], 7.4, INK);
            p.line(&[(x, 0.0), (x, -18.0)], 3.0, STEEL);
        }
    };
    if turn == 2 {
        slab(p, -34.0, -20.0, 68.0, 8.0);
        legs(p);
        for x in [-25.0, 25.0] {
            p.line(&[(x, -10.0), (x * 1.03, -40.0)], 7.4, INK);
            p.line(&[(x, -10.0), (x * 1.03, -40.0)], 3.0, STEEL);
        }
        for y in [-42.0, -32.0] {
            slab(p, -34.0, y, 68.0, 8.0);
        }
        return;
    }
    for x in [-25.0, 25.0] {
        p.line(&[(x, -10.0), (x * 1.03, -40.0)], 7.4, INK);
        p.line(&[(x, -10.0), (x * 1.03, -40.0)], 3.0, STEEL);
    }
    for y in [-42.0, -32.0] {
        slab(p, -34.0, y, 68.0, 8.0);
    }
    legs(p);
    slab(p, -36.0, -20.0, 72.0, 9.0);
    curl(p, -34.0, -18.0, 1.0);
    curl(p, 34.0, -18.0, -1.0);
}

/// An arm of steel that ends in a curl.
fn curl(p: &mut Pen, x: f32, y: f32, f: f32) {
    let points = [
        (x, y),
        (x - f * 1.0, y - 10.0),
        (x + f * 4.0, y - 14.0),
        (x + f * 7.0, y - 10.0),
        (x + f * 4.0, y - 7.6),
    ];
    p.line(&points, 5.4, INK);
    p.line(&points, 2.0, STEEL);
}

/// Rays about a light: short and long in turns, on the beat.
pub fn rays(p: &mut Pen, x: f32, y: f32, r: f32, color: Color) {
    let beat = ((p.t * 3.0) as i32 % 2) as f32;
    for i in 0..8 {
        let way = Vec2::from_angle(i as f32 * TAU / 8.0 + 0.2);
        let long = if (i % 2) as f32 == beat { 7.0 } else { 4.0 };
        let a = vec2(x, y) + way * r;
        p.path(&[a, a + way * long], 2.6, color);
    }
}

fn lantern(p: &mut Pen, (color, _): (Color, Color), it: &Placed, about: &About) {
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    if it.on && !about.on_card {
        p.fill_a(GOLD_L, 0.34, &ell(f * 17.0, 2.0, 50.0, 17.0));
    }
    p.shadow(1.0, 0.0, 14.0, 4.4);
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        let post = [
            (0.0, 0.0),
            (-1.0, -46.0),
            (1.0, -76.0),
            (12.0, -88.0),
            (21.0, -80.0),
            (15.0, -73.0),
        ];
        p.line(&post, 10.4, INK);
        p.line(&post, 5.4, color);
        p.sh1(
            color,
            2.0,
            blob(
                &[(-10.0, 2.0), (-5.0, -9.0), (5.0, -9.0), (10.0, 2.0)],
                0.12,
            ),
        );
        let swing =
            trig::sin(p.t * 1.6 + about.seed as f32) * 0.07 + wobble(it.touched / 1.2, 3.0) * 0.5;
        p.at(17.0, -73.0, swing, 1.0, 1.0, |p| {
            p.path(&[vec2(0.0, 0.0), vec2(0.0, 6.0)], 3.0, INK);
            let glass = p.sh1(
                if it.on { GOLD_L } else { GLASS },
                2.2,
                blob(
                    &[
                        (-8.0, 10.0),
                        (8.0, 10.0),
                        (11.0, 21.0),
                        (7.0, 31.0),
                        (-7.0, 31.0),
                        (-11.0, 21.0),
                    ],
                    0.13,
                ),
            );
            if it.on {
                p.shade(FLAME, &glass, &ell(0.0, 27.0, 9.0, 7.0));
            }
            // whoever lives in it sleeps when it is out
            let open = if it.on { blink(p.t, about.seed) } else { 0.0 };
            for s in [-1.0, 1.0] {
                p.eye_ink(
                    s * 3.7,
                    19.0,
                    3.1,
                    4.4,
                    (about.look.0 * p_sign(f), about.look.1),
                    open,
                    1.4,
                );
            }
            p.sh1(color, 2.0, rr(-10.0, 5.0, 20.0, 6.0, 3.0));
            p.sh1(color, 2.0, rr(-7.0, 29.0, 14.0, 5.0, 2.4));
            if it.on {
                rays(p, 0.0, 20.0, 17.0, GOLD);
            }
        });
    });
}

fn p_sign(f: f32) -> f32 {
    f.signum()
}

fn barrow(p: &mut Pen, (color, dim): (Color, Color), it: &Placed, about: &About) {
    let f = if it.turn == 1 { -1.0 } else { 1.0 };
    p.shadow(0.0, 1.0, 38.0, 5.6);
    p.at(0.0, 0.0, 0.0, f, 1.0, |p| {
        // the handle and its leg behind the tub
        let handle = [(-10.0, -13.0), (-26.0, -18.0), (-39.0, -24.0)];
        p.line(&handle, 7.6, INK);
        p.line(&handle, 3.6, WOOD_S);
        p.sh1(RED, 1.6, ell_r(-40.0, -24.4, 5.0, 3.6, 0.35));
        p.line(&[(-17.0, -13.0), (-20.0, 0.0)], 6.6, INK);
        p.line(&[(-17.0, -13.0), (-20.0, 0.0)], 2.8, WOOD_S);
        for (i, (x, tall, r, petals)) in [
            (-15.0, 9.0, 8.0, GLOVE),
            (19.0, 9.0, 8.0, GOLD_L),
            (-4.0, 15.0, 9.0, RED_L),
            (9.0, 17.0, 9.0, Color::hex(0xc9a8e0)),
        ]
        .into_iter()
        .enumerate()
        {
            let face = (i == 3).then_some(About {
                look: (about.look.0 * f, about.look.1),
                ..*about
            });
            daisy(
                p,
                (x, -27.0),
                tall,
                r,
                petals,
                face.as_ref(),
                about.seed + i as u32 * 3,
            );
        }
        for (x, y, turn) in [(-20.0, -30.0, -0.9), (3.0, -31.0, 0.3), (24.0, -30.0, 0.9)] {
            p.sh1(LEAF, 1.6, ell_r(x, y, 3.4, 7.0, turn));
        }
        // the wheel in front
        p.sh1(TIRE, 2.0, ell(23.0, -9.0, 9.6, 9.6));
        p.sh1(GOLD, 1.6, ell(23.0, -9.0, 4.0, 4.0));
        let tub = p.sh1(
            color,
            2.4,
            blob(
                &[(-26.0, -29.0), (30.0, -30.0), (17.0, -10.0), (-15.0, -10.0)],
                0.06,
            ),
        );
        p.shade(dim, &tub, &rr(-30.0, -17.0, 64.0, 12.0, 0.0));
        p.line(&[(-27.0, -29.5), (31.0, -30.5)], 7.0, INK);
        p.line(&[(-27.0, -29.5), (31.0, -30.5)], 3.2, color);
    });
}

fn straw_friend(p: &mut Pen, (color, dim): (Color, Color), it: &Placed, about: &About) {
    p.shadow(1.0, 0.0, 17.0, 5.0);
    let t = p.t;
    let sway = trig::sin(t * 1.3 + about.seed as f32) * 0.03;
    p.path(&[vec2(0.0, 0.0), vec2(0.0, -34.0)], 9.4, INK);
    p.path(&[vec2(0.0, 0.0), vec2(0.0, -34.0)], 4.8, WOOD_S);
    let shake = if it.touched < 1.4 {
        trig::sin(it.touched * 17.0) * (1.4 - it.touched)
    } else {
        0.0
    };
    p.at(0.0, -18.0, sway, 1.0, 1.0, |p| {
        // straw sticks out at every hem
        let tuft = |p: &mut Pen, x: f32, y: f32, way: f32| {
            for k in [-0.5, 0.0, 0.5] {
                let e = Vec2::from_angle(way + k) * 9.0;
                p.path(&[vec2(x, y), vec2(x, y) + e], 4.0, INK);
            }
            for k in [-0.5, 0.0, 0.5] {
                let e = Vec2::from_angle(way + k) * 8.0;
                p.path(&[vec2(x, y), vec2(x, y) + e], 1.8, STRAW);
            }
        };
        tuft(p, -7.0, -3.0, PI * 0.55);
        tuft(p, 7.0, -3.0, PI * 0.45);
        // the arm that waits for a hand, and the one that rests on the pole
        let (hx, hy) = (30.0, -26.0 + shake * 9.0);
        p.line(&[(-8.0, -32.0), (-20.0, -33.0), (-30.0, -30.0)], 12.0, INK);
        p.line(&[(-8.0, -32.0), (-20.0, -33.0), (-30.0, -30.0)], 7.6, RED_L);
        p.line(
            &[(8.0, -32.0), (20.0, -33.0 + shake * 4.0), (hx, hy)],
            12.0,
            INK,
        );
        p.line(
            &[(8.0, -32.0), (20.0, -33.0 + shake * 4.0), (hx, hy)],
            7.6,
            RED_L,
        );
        tuft(p, -31.0, -30.0, PI * 0.9);
        p.glove(hx, hy, 0.25, 0.9, false, Hand::Open, STRAW);
        let body = p.sh1(
            RED_L,
            2.3,
            blob(
                &[
                    (-11.0, -39.0),
                    (11.0, -39.0),
                    (14.0, -14.0),
                    (12.0, 0.0),
                    (-12.0, 0.0),
                    (-14.0, -14.0),
                ],
                0.12,
            ),
        );
        p.shade(color, &body, &rr(-20.0, -25.0, 40.0, 40.0, 0.0));
        p.shade(dim, &body, &rr(-20.0, -6.0, 40.0, 14.0, 0.0));
        for s in [-1.0, 1.0] {
            p.path(&[vec2(s * 7.0, -25.0), vec2(s * 7.0, -38.0)], 3.4, color);
            p.fill(GOLD, &ell(s * 7.0, -24.0, 2.0, 2.0));
        }
        // a patch, sewn on
        p.at(4.0, -13.0, 0.2, 1.0, 1.0, |p| {
            p.fill(GOLD_L, &rr(-5.0, -4.6, 10.0, 9.4, 1.0));
            for x in [-3.0, 0.0, 3.0] {
                p.path(&[vec2(x, -6.0), vec2(x, -3.4)], 1.2, INK);
                p.path(&[vec2(x, 3.6), vec2(x, 6.2)], 1.2, INK);
            }
        });
        let nod = trig::sin(t * 2.1 + about.seed as f32) * 0.05 + shake * 0.06;
        p.at(0.0, -40.0, nod, 1.0, 1.0, |p| {
            tuft(p, -9.0, -2.0, PI * 0.85);
            tuft(p, 9.0, -2.0, PI * 0.15);
            let sack = p.sh1(
                STRAW,
                2.3,
                blob(
                    &[
                        (-8.0, 1.0),
                        (-14.0, -13.0),
                        (-9.0, -26.0),
                        (9.0, -26.0),
                        (14.0, -13.0),
                        (8.0, 1.0),
                    ],
                    0.14,
                ),
            );
            p.shade(STRAW_S, &sack, &ell(0.0, 3.0, 11.0, 5.0));
            // button eyes, and a sewn smile
            let glad = it.touched < 1.4;
            for s in [-1.0, 1.0] {
                p.fill(INK, &ell(s * 5.0, -15.0, 3.0, if glad { 3.6 } else { 3.0 }));
                p.fill(GLOVE, &ell(s * 5.0 - 0.9, -16.0, 0.9, 0.9));
            }
            p.smile(0.0, -8.6, 7.0, if glad { 5.0 } else { 3.4 });
            for x in [-4.4f32, 0.0, 4.4] {
                let y = -5.6 - x.abs() * 0.4 + if glad { 1.0 } else { 0.0 };
                p.path(&[vec2(x, y - 2.0), vec2(x, y + 2.0)], 1.4, INK);
            }
            p.fill(RED, &ell(0.0, -11.6, 2.2, 1.7));
            // an old hat, with a daisy in it
            p.sh1(BROWN, 2.2, ell(0.0, -23.0, 20.0, 4.6));
            let crown = p.sh1(
                BROWN,
                2.2,
                blob(
                    &[
                        (-11.0, -24.0),
                        (-9.0, -37.0),
                        (3.0, -40.0),
                        (10.0, -35.0),
                        (11.0, -24.0),
                    ],
                    0.1,
                ),
            );
            p.shade(color, &crown, &rr(-14.0, -30.0, 28.0, 5.0, 0.0));
            daisy(p, (9.0, -28.0), 6.0, 5.6, GLOVE, None, about.seed);
        });
    });
}
