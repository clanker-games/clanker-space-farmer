//! What there is to see of the farmer's own fields: the stakes about the ground they may plow,
//! the flag at the head of each field, and where the plow would bite.

use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::plots::{Bar, OWN};
use crate::{Places, World};
use engine::prelude::*;
use std::sync::OnceLock;

/// How far apart the stakes stand.
const APART: f32 = 3.0 * T;

/// The colors of the flags, in the order of the fields' names.
pub const COLORS: [Color; crate::FLAGS] = [
    RED,
    BLUE,
    GOLD,
    LEAF,
    PLUM,
    GLOVE,
    Color::hex(0xf08a3c),
    Color::hex(0xf29ab5),
    TEAL,
    BROWN,
    Color::hex(0xb7d84b),
    Color::hex(0x4a4450),
];

pub fn color_of(field: u8) -> Color {
    COLORS[usize::from(field - OWN) % COLORS.len()]
}

/// A stake, and the next one along if a string goes to it.
type Stake = (Vec2, Option<Vec2>);

/// The stakes about a planet's farm: worked out once, since nothing of them ever moves.
fn stakes(planet: u32) -> &'static [Stake] {
    static ALL: [OnceLock<Vec<Stake>>; PLANETS] = [const { OnceLock::new() }; PLANETS];
    ALL[nth(planet)].get_or_init(|| set(map(planet)))
}

fn set(map: &'static Places) -> Vec<Stake> {
    let Some((a, b)) = map.yard else {
        return Vec::new();
    };
    let corners = [a, vec2(b.x, a.y), b, vec2(a.x, b.y)];
    let mut line = Vec::new();
    for k in 0..4 {
        let (from, to) = (corners[k], corners[(k + 1) % 4]);
        let n = (from.distance(to) / APART).round().max(1.0);
        line.extend((0..n as u32).map(|i| from + (to - from) * (i as f32 / n)));
    }
    let wrap = map.globe(Wrap::Hexagon);
    let grounds = crate::ground::grounds(map.planet);
    // none where wheels and feet go through, or something stands
    let free = |at: Vec2| {
        !grounds.near_road(wrap, at, 14.0)
            && !map.built(wrap, at, 14.0)
            && !crate::ground::in_field(map, at, 26.0)
    };
    let mut out = Vec::new();
    for (i, &at) in line.iter().enumerate() {
        let next = line[(i + 1) % line.len()];
        let open = [0.25, 0.5, 0.75, 1.0].map(|k| at + (next - at) * k);
        if free(at) {
            out.push((at, open.into_iter().all(free).then_some(next)));
        }
    }
    out
}

/// The stakes that show, each where it stands in the picture.
pub fn yard(w: &World, p: &mut Pen, cam: Vec2, view: Vec2) {
    if !w.has_yard() {
        return;
    }
    let wrap = w.globe();
    p.tag("stakes", 0);
    for &(at, next) in stakes(w.planet) {
        let q = wrap.delta(cam, at) + view * 0.5;
        let far = q.x < -APART || q.x > view.x + APART || q.y < -APART || q.y > view.y + APART;
        if far {
            continue;
        }
        if let Some(next) = next {
            let e = next - at;
            let (a, b) = (q + vec2(0.0, -13.0), q + e + vec2(0.0, -13.0));
            let sag = (a + b) * 0.5 + vec2(0.0, 6.0);
            p.path(&spline(&[a, sag, b]), 2.0, GLOVE_S);
        }
        p.path(&[q, q + vec2(0.5, -18.0)], 8.0, INK);
        p.path(&[q, q + vec2(0.5, -18.0)], 4.2, WOOD);
        p.path(&[q + vec2(0.3, -13.0), q + vec2(0.5, -18.0)], 4.2, GLOVE);
    }
}

/// The flag of a field, from the foot of its pole. No two have the same cut either.
pub fn flag(p: &mut Pen, field: u8, wind: f32) {
    let color = color_of(field);
    let k = p.t * (2.6 + wind * 3.0) + f32::from(field) * 1.7;
    let up = -46.0;
    p.path(&[vec2(0.0, 0.0), vec2(0.0, up)], 7.0, INK);
    p.path(&[vec2(0.0, 0.0), vec2(0.0, up)], 3.4, WOOD);
    // it hangs a little without wind
    let wave = |x: f32| {
        let u = x / 30.0;
        vec2(
            x,
            up + 2.0 + trig::sin(k - u * 3.2) * 2.6 * u + (1.0 - wind) * 5.0 * u * u,
        )
    };
    let (long, high) = (30.0, 19.0);
    let low = |x: f32| wave(x) + vec2(0.0, high);
    let mid = |x: f32| wave(x) + vec2(0.0, high * 0.5);
    let cut: Vec<Vec2> = match (field - OWN) % 6 {
        // a point
        0 => vec![wave(0.0), wave(15.0), mid(long + 4.0), low(15.0), low(0.0)],
        // two tails
        1 => vec![
            wave(0.0),
            wave(15.0),
            wave(long),
            mid(long - 10.0),
            low(long),
            low(15.0),
            low(0.0),
        ],
        // square
        2 | 5 => vec![
            wave(0.0),
            wave(15.0),
            wave(long),
            low(long),
            low(15.0),
            low(0.0),
        ],
        // slanted
        3 => vec![
            wave(0.0),
            wave(15.0),
            wave(long),
            low(long - 14.0),
            low(0.0),
        ],
        // round
        _ => vec![
            wave(0.0),
            wave(16.0),
            wave(long - 5.0) + vec2(0.0, 3.0),
            mid(long),
            low(long - 5.0) - vec2(0.0, 3.0),
            low(16.0),
            low(0.0),
        ],
    };
    let cloth = p.sh1(color, 2.4, cut);
    let shade = [
        low(0.0),
        low(long),
        mid(long) + vec2(0.0, 4.0),
        mid(0.0) + vec2(0.0, 5.0),
    ];
    p.shade(mix(color, INK, 0.18), &cloth, &shade);
    p.sh1(GOLD, 1.8, ell(0.0, up - 2.0, 4.0, 4.0));
}

/// The corners round the tile the plow would bite, or a cross on one it cannot.
pub fn bite(w: &World, p: &mut Pen, cam: Vec2, view: Vec2) {
    if !w.farmer.driving || !w.has_yard() || w.on_long_row() {
        return;
    }
    let Some(cell) = w.under_plow() else { return };
    let own = w.plowed_at(cell);
    let color = match w.may_plow(cell) {
        Ok(()) => GLOVE,
        Err(Bar::Plowed) if own.is_some() => GOLD_L,
        Err(Bar::Outside | Bar::Plowed) => return,
        Err(_) => RED_L,
    };
    let q = w.globe().delta(cam, w.map().cell_at(cell)) + view * 0.5;
    let grow = trig::sin(w.clock as f32 * 0.12) * 1.5;
    p.tag("bite", 0);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let c = q + vec2(sx * (24.0 + grow), 1.0 + sy * (21.0 + grow));
        let points = [c + vec2(-sx * 11.0, 0.0), c, c + vec2(0.0, -sy * 10.0)];
        p.path(&points, 6.4, INK);
        p.path(&points, 3.2, color);
    }
    if color == RED_L {
        for s in [-1.0, 1.0] {
            let line = [q + vec2(-8.0 * s, -7.0), q + vec2(8.0 * s, 9.0)];
            p.path(&line, 6.4, INK);
            p.path(&line, 3.2, color);
        }
    }
}

/// What the buttons do on the tractor.
pub fn drives(w: &World) -> String {
    if !w.in_yard() {
        return "Arrows drive    {a} climb off".into();
    }
    if w.on_long_row() {
        return "Arrows drive    {b} climb off".into();
    }
    let cell = w.under_plow();
    let empty = |tile: usize| w.tiles[tile].crop.is_none();
    match cell.map_or(Err(Bar::Outside), |cell| w.may_plow(cell)) {
        Ok(()) => "Hold {a} to plow    {b} climb off".into(),
        Err(Bar::Plowed) => match cell.and_then(|cell| w.plowed_at(cell)) {
            Some(tile) if empty(tile) => "Hold {turn} to rake it to grass    {b} climb off".into(),
            Some(_) => "Something grows here    {b} climb off".into(),
            None => "Arrows drive    {b} climb off".into(),
        },
        Err(Bar::Outside) => "Plow between the stakes    {b} climb off".into(),
        Err(Bar::Taken) => "Something is in the way here    {b} climb off".into(),
        Err(Bar::Enough) => "That's all one farm can hold    {b} climb off".into(),
        Err(Bar::Flags) => "No flag left. Plow beside a field you have".into(),
    }
}

/// How much is plowed, and how much can be, beside the line of what the buttons do.
pub fn count(w: &World, p: &mut Pen) {
    if !w.farmer.driving || !w.in_yard() || w.on_long_row() {
        return;
    }
    let (n, most) = w.own_tiles();
    let words = format!("{n} of {most}");
    let wide = letters::width(Face::Loud, &words, 20.0) + 62.0;
    let (x, y) = (640.0 - wide / 2.0, 606.0);
    p.tag("count", 0)
        .sh1(CREAM, 3.0, rr(x, y, wide, 38.0, 14.0));
    p.sh1(SOIL, 2.0, rr(x + 12.0, y + 10.0, 28.0, 18.0, 5.0));
    p.path(
        &[vec2(x + 18.0, y + 17.0), vec2(x + 33.0, y + 16.0)],
        2.2,
        SOIL_HI,
    );
    p.path(
        &[vec2(x + 19.0, y + 23.0), vec2(x + 34.0, y + 22.0)],
        2.2,
        SOIL_HI,
    );
    letters::text(p.d, Face::Loud, x + 50.0, y + 27.0, 20.0, INK, &words);
}
