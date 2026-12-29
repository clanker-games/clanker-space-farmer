//! A cave of the mines: its shape, what stands in it and how it is lit. It is seen as the farm
//! is, from above and in front, at the same size. Its shape is a plan of letters, a tile each,
//! so another plan is another cave. `den.rs` is what happens in it, and `sheet:cave` and those
//! after it show it.

use crate::boss_art;
use crate::bosses::Boss;
use crate::cave_art::{self as art, Ore};
use crate::farmer_art::{Farmer, farmer};
use crate::later_art::{Brutal, Extractor, Told, extractor, walking};
use crate::moth_art;
use crate::pen::{pal::*, *};
use crate::pest_art::{Antic, Critter, critter};
use crate::pit_art::{self, Trolley};
use crate::planet::{DARK, DRY, MAIN, T};
use crate::robot_art::{Kind, Pose};
use crate::view::{VIEW, hash};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// How high the walls stand.
const WALL: f32 = 80.0;

/// What a letter of a plan is, but for `#`, rock, and `.`, bare floor.
///
/// `m` mushrooms, `s` a stone tooth, `1` `2` `3` the three kinds of ore, `l` where a lamp
/// goes, `B` where the brute waits, `e` somebody's hole in the wall
/// over this tile, `t` a stone tooth that hangs over it, `w` somebody on a thread. The way in
/// and out is the floor of the last row.
pub const DEN: [&str; 19] = [
    "##########..####################",
    "##########..####################",
    "##########..####################",
    "####################....########",
    "########..e.#######......e.#####",
    "######...t.wt.###.1.......1.####",
    "#####.m........t.....B.......###",
    "####...................m......##",
    "###.....l......s............t.##",
    "###............##...l.s....l.###",
    "####..........####.......3..####",
    "#####.........e..............###",
    "###.s.......2.........l.......##",
    "####......l...m...............##",
    "#####............s..2......m####",
    "########.....#######......######",
    "##########..####################",
    "##########..####################",
    "##########..####################",
];

/// The smaller cave of the second planet.
pub const HALL: [&str; 13] = [
    "####################",
    "####################",
    "####################",
    "####..e.####.t..####",
    "###.1.....e..2.l.###",
    "##...m.........s..##",
    "##..l...###..B....##",
    "##......###..3..m.##",
    "###.s...e.......####",
    "####....l.....######",
    "######......########",
    "########..##########",
    "########..##########",
];

/// Under the cave: a cellar full of mushrooms. `x`, `y` and `z` are where a lot of the small ones
/// lives, in that order, and `h` the hole down to the next floor. Where the brute slept is one
/// too.
pub const CELLAR: [&str; 22] = [
    "##################################",
    "##################################",
    "##################################",
    "######...e..#########...e..#######",
    "####e.t.....e#######e......1.e####",
    "####.1...y....###....w...z....####",
    "###....m...........l.........h.###",
    "###..l.....s.............s.....###",
    "####......................m...####",
    "#####...m....####....l.......#####",
    "####e........####......2....e#####",
    "####...........e.........m...#####",
    "###e..l..............s.......e.###",
    "####....3...x...m..........l...###",
    "#####..............3.........#####",
    "#######......l..........m..#######",
    "###########.........##############",
    "#############....#################",
    "##############..##################",
    "##############..##################",
    "##############..##################",
    "##############..##################",
];

/// And under that his bedroom: `b` is his bed.
pub const BEDROOM: [&str; 21] = [
    "##############################",
    "##############################",
    "##############################",
    "######..e.....########e..#####",
    "####e1....b.....####e.....e###",
    "###......................3.###",
    "###...m....B......w.....l...##",
    "###.l..........s............##",
    "##e......................m.###",
    "###..s.y....l.....2...x...####",
    "####.....................#####",
    "###.m.2.............s....#####",
    "###........l..............####",
    "####.................l..m.####",
    "#####.....1............#######",
    "########.........#############",
    "############...###############",
    "#############..###############",
    "#############..###############",
    "#############..###############",
    "#############..###############",
];

/// The old mine under Roundabout. Its rails (`cart.rs`) go round the rock in the middle, and lost
/// luggage stands about: `k` a heap of it, `p` a frame of timber against the wall over this
/// tile. As in a cellar the small ones have lairs, `x`, `y` and `z`.
pub const LOOP: [&str; 26] = [
    "####################################",
    "####################################",
    "####################################",
    "######.......###########.......#####",
    "####..e.......p#######p..e...e..####",
    "####......1................2....####",
    "###..k...........B...........k...###",
    "###......................z.......###",
    "##e..............................###",
    "###.....l.................l......###",
    "###..........############........###",
    "####........##############......####",
    "###.........##############......e.##",
    "##e...y.....##############......####",
    "###......3...############..2....####",
    "####.........e.......e............##",
    "###..............................###",
    "###.........l...........l....x...###",
    "####....s.............3.....k...####",
    "#####.........................######",
    "#######......................#######",
    "###########............#############",
    "################..##################",
    "################..##################",
    "################..##################",
    "################..##################",
];

/// The wet cave under Biscuit: `g` a spout (`spouts.rs`), `o` a pool to splash through and `f`
/// ferns. The toad sits on the spring itself.
pub const SPRING: [&str; 25] = [
    "################################",
    "################################",
    "################################",
    "#######.......e...#####...######",
    "#####.t..................e..####",
    "####..2...........o.......1.####",
    "###.....f...o..B.........f..####",
    "###..............o..........####",
    "####..l.....g.......g..l.....###",
    "#####........................###",
    "####.........z.....s........####",
    "###.....####..........###...e###",
    "###....######...g....#####...###",
    "##e....######........#####...###",
    "###.....####....o....###....####",
    "###..y...e...........e....g.####",
    "####..g..l.......f.....l.#######",
    "#####.....................x...##",
    "######..3....g.......o...2...###",
    "########....................####",
    "###########.........############",
    "##############..################",
    "##############..################",
    "##############..################",
    "##############..################",
];

/// The old lamp works under Nightcap: `l` its clockwork lamps, which stand there from the first,
/// `4` metal, `u` the cold furnace against the wall over this tile, `a` an anvil and `n` a heap
/// of what was never put together. She sleeps in the warmest place there was.
pub const WORKS: [&str; 28] = [
    "######################################",
    "######################################",
    "######################################",
    "#######.........#####..........#######",
    "####...e...........u........e...######",
    "####..........4..........4......######",
    "###..4.....l..............l.....e#####",
    "###.................B.......a......###",
    "##e.................................##",
    "###......m.....###........z........###",
    "####..........#####...l...###.......##",
    "###.......l...#####......#####...e.###",
    "##e..a........##e##......#####......##",
    "###.......................#e#...l..###",
    "####.............1...............m.###",
    "###...y................s.....2.....###",
    "##...........###..................####",
    "###.4.......#####....l...........#####",
    "####........##e##..............4..####",
    "####..l..................###.......###",
    "#####......3............#####...x..###",
    "######..........m.......##e##.....####",
    "########.....................#########",
    "###########..........#################",
    "#################..###################",
    "#################..###################",
    "#################..###################",
    "#################..###################",
];

/// How many floors there are at most under a planet, the cave itself the first of them.
pub const FLOORS: u32 = 3;

/// How many a planet has: the old mine and the wet cave are one large floor each.
pub fn floors(planet: u32) -> u32 {
    match planet {
        MAIN | DRY | DARK => 1,
        _ => FLOORS,
    }
}

/// How a cave looks, by whose ground it is under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rock {
    Night,
    /// Timbered, with rails.
    Mine,
    /// Wet, in the colors of baked clay.
    Wet,
    /// Plated with iron, where lamps were made.
    Works,
}

/// The rock a plan is cut into.
fn rock_of(plan: &[&str]) -> Rock {
    match plans().iter().position(|p| p == plan) {
        Some(6) => Rock::Mine,
        Some(7) => Rock::Wet,
        Some(8) => Rock::Works,
        _ => Rock::Night,
    }
}

/// The plans, each planet's floors from the top. The second planet's lower ones are the first's
/// the other way round.
fn plans() -> &'static [Vec<&'static str>] {
    static PLANS: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    PLANS.get_or_init(|| {
        let turned = |plan: &[&'static str]| -> Vec<&'static str> {
            let row = |row: &&str| &*row.chars().rev().collect::<String>().leak();
            plan.iter().map(row).collect()
        };
        vec![
            DEN.to_vec(),
            CELLAR.to_vec(),
            BEDROOM.to_vec(),
            HALL.to_vec(),
            turned(&CELLAR),
            turned(&BEDROOM),
            LOOP.to_vec(),
            SPRING.to_vec(),
            WORKS.to_vec(),
        ]
    })
}

/// The plan of a floor under a planet, 0 for its cave.
pub fn floor(planet: u32, floor: u32) -> &'static [&'static str] {
    let i = match planet {
        MAIN => 6,
        DRY => 7,
        DARK => 8,
        _ => planet % 2 * FLOORS + floor.min(FLOORS - 1),
    };
    &plans()[i as usize]
}

/// The way down from a floor, if there is one: where the brute slept, or a hole of its own.
pub fn hole(plan: &[&str], floor: u32) -> Option<Vec2> {
    if rock_of(plan) != Rock::Night {
        return None;
    }
    let letters = if floor == 0 { "B" } else { "h" };
    spots(plan, letters).first().map(|s| s.1)
}

/// Where the lots of small ones live, in the order they come. In the cave itself they come to
/// whoever is there.
pub fn lairs(plan: &[&str]) -> Vec<Vec2> {
    let mut out = spots(plan, "xyz");
    out.sort_by_key(|s| s.0);
    out.into_iter().map(|s| s.1).collect()
}

/// One light on the floor and the walls.
#[derive(Clone, Copy)]
pub struct Light {
    pub at: Vec2,
    pub reach: Vec2,
    /// Lamps are warm, and what grows down here is cold.
    pub warm: bool,
}

/// What stands in the cave this moment.
pub struct Scene<'a> {
    pub plan: &'a [&'a str],
    /// How far each lamp is on, in the plan's order; none before it is cleared.
    pub lamps: &'a [f32],
    /// The extractors, in the order of the ore; none before it is cleared.
    pub works: &'a [Rig],
    pub brute: Option<Beast>,
    /// The small ones: where each stands, how it looks, and seconds since it was hit.
    pub pests: &'a [(Vec2, Critter, f32)],
    /// The robots of the crew.
    pub crew: &'a [Mate],
    /// The way down to the next floor, and how far it is open, 0 to 1.
    pub hole: Option<(Vec2, f32)>,
    /// The farmer, where they stand and which way they face.
    pub farmer: Option<(Vec2, Vec2, Farmer)>,
    /// The farmer was hurt a moment ago, and shows pale.
    pub sore: bool,
    /// The middle of the view.
    pub cam: Vec2,
    /// How light it is with every lamp out: 0 in the dark, 1 once it is cleared.
    pub cleared: f32,
    /// The cart on its rails, in the old mine.
    pub cart: Option<Trolley>,
    /// Seconds the spouts of the wet cave have gone on for.
    pub tide: f32,
    /// The clockwork lamps of the lamp works, in the plan's order.
    pub wicks: &'a [crate::Wick],
    /// And how far one of them lights the floor.
    pub wick: Vec2,
}

/// A robot of the crew, as it is drawn.
#[derive(Clone, Copy)]
pub struct Mate {
    pub at: Vec2,
    pub make: crate::Make,
    pub kind: Kind,
    pub pose: Pose,
    /// How wide it is and which way: 1 to the right, -1 to the left.
    pub side: f32,
    /// Seconds since it was hit.
    pub stung: f32,
    /// It was hit a moment ago, and shows pale.
    pub sore: bool,
}

/// An extractor on its ore.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    /// Turns of the wrench it has had: 0 and there is only the ore, fewer than it wants and it
    /// stands there asleep.
    pub bolts: u8,
    pub runs: bool,
    /// How full its glass is, 0 to 1.
    pub full: f32,
    /// Seconds since a wrench was last at it.
    pub since: f32,
    /// What it digs up, where that is not what it stands on.
    pub digs: Option<Ore>,
    pub told: Told,
}

impl Rig {
    pub fn at_work(full: f32) -> Rig {
        Rig {
            bolts: 3,
            runs: true,
            full,
            since: 9.0,
            digs: None,
            told: Told::default(),
        }
    }
}

/// The brute, and what he is at.
#[derive(Clone, Copy, Debug)]
pub struct Beast {
    pub at: Vec2,
    pub act: Brutal,
    pub u: f32,
    /// -1 mirrors him, so that he strikes with the other arm.
    pub side: f32,
    /// How far he goes in one turn of his walk.
    pub stride: Vec2,
    /// Seconds since he was hit.
    pub stung: f32,
    pub who: Boss,
    /// Where the toad's tongue ends, from her, whether it is out, and how high she is.
    pub reach: Vec2,
    pub lash: bool,
    pub high: f32,
}

impl Beast {
    pub fn new(at: Vec2, act: Brutal, u: f32) -> Beast {
        Beast {
            at,
            act,
            u,
            side: 1.0,
            stride: Vec2::ZERO,
            stung: 9.0,
            who: Boss::Brute,
            reach: Vec2::ZERO,
            lash: false,
            high: 0.0,
        }
    }
}

/// How wide and high a plan is.
pub fn size(plan: &[&str]) -> (f32, f32) {
    (plan[0].len() as f32 * T, plan.len() as f32 * T)
}

/// The middle of the way out, where the floor leaves the plan.
pub fn door(plan: &[&str]) -> Vec2 {
    let row = plan[plan.len() - 1];
    let open: Vec<usize> = row
        .char_indices()
        .filter(|(_, c)| *c != '#')
        .map(|(i, _)| i)
        .collect();
    let (Some(a), Some(b)) = (open.first(), open.last()) else {
        return Vec2::ZERO;
    };
    vec2((a + b + 1) as f32 * 0.5 * T, (plan.len() as f32 - 0.6) * T)
}

/// The edges of a plan's floor, worked out once.
fn outline(plan: &[&str]) -> &'static [Vec<Vec2>] {
    static LINES: [OnceLock<Vec<Vec<Vec2>>>; 9] = [const { OnceLock::new() }; 9];
    let i = plans().iter().position(|p| p == plan);
    LINES[i.unwrap_or(0)].get_or_init(|| edges(plan))
}

/// The floor is seen at a slant: a pixel up or down it is more than one along it. Distances to
/// its edge are measured with that undone.
const FLAT: f32 = 1.5;

fn upright(at: Vec2) -> Vec2 {
    vec2(at.x, at.y * FLAT)
}

/// The nearest place on the edge of the floor, how far it is, and whether `at` is on the
/// floor, all of it upright.
fn nearest(plan: &[&str], at: Vec2) -> (Vec2, f32, bool) {
    let mut best = (at, f32::MAX);
    let mut inside = false;
    for line in outline(plan) {
        for (i, &a) in line.iter().enumerate() {
            let (a, b) = (upright(a), upright(line[(i + 1) % line.len()]));
            if (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x)
            {
                inside = !inside;
            }
            let way = b - a;
            let k = ((at - a).dot(way) / way.dot(way).max(0.001)).clamp(0.0, 1.0);
            let q = a + way * k;
            let far = (at - q).length();
            if far < best.1 {
                best = (q, far);
            }
        }
    }
    (best.0, best.1, inside)
}

/// Whether a place is on the floor.
pub fn inside(plan: &[&str], at: Vec2) -> bool {
    nearest(plan, upright(at)).2
}

/// Where somebody `r` wide ends up who goes from `from` to `to`: along the wall if it is in the
/// way, at most of their pace, unless they walk straight at it.
pub fn keep_in(plan: &[&str], from: Vec2, to: Vec2, r: f32) -> Vec2 {
    let back = |at: Vec2| vec2(at.x, at.y / FLAT);
    let from = upright(from);
    let step = upright(to) - from;
    // out of the wall, and which way that is
    let out = |to: Vec2| {
        let mut to = to;
        let mut off = Vec2::ZERO;
        for _ in 0..4 {
            let (q, far, inside) = nearest(plan, to);
            if inside && far >= r - 0.05 {
                return (to, off);
            }
            let e = if inside { to - q } else { q - to };
            off = if e.length() < 0.01 { from - q } else { e }.normalized();
            to = q + off * r;
        }
        // a corner too narrow for that
        let (_, far, inside) = nearest(plan, to);
        (if inside && far >= r * 0.7 { to } else { from }, off)
    };
    let (to, off) = out(from + step);
    if off == Vec2::ZERO {
        return back(to);
    }
    let along = vec2(-off.y, off.x);
    let lean = along.dot(step);
    let far = step.length();
    if lean.abs() < far * 0.2 || (to - from).length() >= far * 0.8 {
        return back(to);
    }
    back(out(from + along * (lean.signum() * far * 0.8)).0)
}

/// Where to walk to next on the way from one place to another: straight there if nothing but
/// floor lies between, or else along the shortest way over the tiles.
pub fn toward(plan: &[&str], from: Vec2, to: Vec2) -> Vec2 {
    if is_open(plan, from, to) {
        return to;
    }
    let (w, h) = (plan[0].len() as i32, plan.len() as i32);
    let tile = |at: Vec2| {
        (
            ((at.x / T) as i32).clamp(0, w - 1),
            ((at.y / T) as i32).clamp(0, h - 1),
        )
    };
    // how many tiles every place is from the goal
    let (start, goal) = (tile(from), tile(to));
    let mut far = vec![u16::MAX; (w * h) as usize];
    let at = |(i, j): (i32, i32)| (j * w + i) as usize;
    let mut edge = std::collections::VecDeque::from([goal]);
    far[at(goal)] = 0;
    while let Some(q) = edge.pop_front() {
        if q == start {
            break;
        }
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (q.0 + di, q.1 + dj);
            let free = (0..w).contains(&next.0)
                && (0..h).contains(&next.1)
                && (is_floor(plan, next.0, next.1) || next == start);
            if free && far[at(next)] == u16::MAX {
                far[at(next)] = far[at(q)] + 1;
                edge.push_back(next);
            }
        }
    }
    // down that slope, as far ahead as can be walked to straight
    let mut here = start;
    let mut best = to;
    for k in 0..40 {
        let next = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(di, dj)| (here.0 + di, here.1 + dj))
            .filter(|n| (0..w).contains(&n.0) && (0..h).contains(&n.1))
            .min_by_key(|&n| far[at(n)]);
        let Some(next) = next.filter(|&n| far[at(n)] < u16::MAX) else {
            break;
        };
        let middle = vec2((next.0 as f32 + 0.5) * T, (next.1 as f32 + 0.5) * T);
        if k > 0 && !is_open(plan, from, middle) {
            break;
        }
        best = middle;
        here = next;
        if here == goal {
            break;
        }
    }
    best
}

/// Nothing but floor lies between two places, for somebody a little wide.
fn is_open(plan: &[&str], from: Vec2, to: Vec2) -> bool {
    let e = to - from;
    let n = (e.length() / 18.0).ceil().max(1.0);
    (0..=n as i32).all(|k| {
        let q = from + e * (k as f32 / n);
        [(-13.0, 0.0), (13.0, 0.0), (0.0, -10.0), (0.0, 8.0)]
            .into_iter()
            .all(|(x, y)| {
                is_floor(
                    plan,
                    ((q.x + x) / T).floor() as i32,
                    ((q.y + y) / T).floor() as i32,
                )
            })
    })
}

/// Every place of a plan that holds one of these letters.
pub fn spots(plan: &[&str], letters: &str) -> Vec<(char, Vec2)> {
    let mut out = Vec::new();
    for (j, row) in plan.iter().enumerate() {
        for (i, c) in row.chars().enumerate() {
            if letters.contains(c) {
                out.push((c, vec2((i as f32 + 0.5) * T, (j as f32 + 0.5) * T)));
            }
        }
    }
    out
}

/// The foot of the first wall above a place.
fn foot_of(plan: &[&str], at: Vec2) -> f32 {
    let mut j = (at.y / T) as usize;
    while j > 0 && plan[j].as_bytes()[(at.x / T) as usize] != b'#' {
        j -= 1;
    }
    (j as f32 + 1.0) * T
}

/// The foot of the wall under every hole that somebody lives in.
pub fn holes(plan: &[&str]) -> Vec<Vec2> {
    spots(plan, "e")
        .into_iter()
        .map(|(_, at)| vec2(at.x, foot_of(plan, at)))
        .collect()
}

/// Whether a tile is floor. Past its edge a plan goes on as it ends.
fn is_floor(plan: &[&str], i: i32, j: i32) -> bool {
    let row = plan[j.clamp(0, plan.len() as i32 - 1) as usize].as_bytes();
    row[i.clamp(0, row.len() as i32 - 1) as usize] != b'#'
}

/// A closed line in short pieces, each from where the last one ends.
fn parts(line: &[Vec2]) -> Vec<Vec<Vec2>> {
    let n = line.len();
    (0..n)
        .step_by(12)
        .map(|a| (a..=(a + 13).min(n + 1)).map(|i| line[i % n]).collect())
        .collect()
}

/// Color on the part of a wall's strips that lies in `patch`.
fn on_strips(p: &mut Pen, color: Color, strips: &[Vec<Vec2>], patch: &[Vec2]) {
    let ends = |line: &[Vec2]| {
        line.iter().fold(
            (vec2(f32::MAX, f32::MAX), vec2(f32::MIN, f32::MIN)),
            |(a, b), q| {
                (
                    vec2(a.x.min(q.x), a.y.min(q.y)),
                    vec2(b.x.max(q.x), b.y.max(q.y)),
                )
            },
        )
    };
    let (a, b) = ends(patch);
    for strip in strips {
        let (c, d) = ends(strip);
        if c.x < b.x && a.x < d.x && c.y < b.y && a.y < d.y {
            p.shade(color, strip, patch);
        }
    }
}

/// The edges of the floor, each a closed line with the floor on the same side: first the
/// outer one, then a line round every pillar.
fn edges(plan: &[&str]) -> Vec<Vec<Vec2>> {
    let (w, h) = (plan[0].len() as i32, plan.len() as i32);
    // every side between floor and rock, from corner to corner, the floor on its right
    let mut sides: Vec<((i32, i32), (i32, i32))> = Vec::new();
    const OUT: i32 = 3;
    for j in -OUT..h + OUT {
        for i in -OUT..w + OUT {
            let inside = |i: i32, j: i32| {
                (-OUT..w + OUT).contains(&i) && (-OUT..h + OUT).contains(&j) && is_floor(plan, i, j)
            };
            if !inside(i, j) {
                continue;
            }
            if !inside(i, j - 1) {
                sides.push(((i, j), (i + 1, j)));
            }
            if !inside(i + 1, j) {
                sides.push(((i + 1, j), (i + 1, j + 1)));
            }
            if !inside(i, j + 1) {
                sides.push(((i + 1, j + 1), (i, j + 1)));
            }
            if !inside(i - 1, j) {
                sides.push(((i, j + 1), (i, j)));
            }
        }
    }
    let mut out = Vec::new();
    while let Some(first) = sides.pop() {
        let mut line = vec![first];
        while let Some(k) = sides.iter().position(|s| s.0 == line[line.len() - 1].1) {
            line.push(sides.swap_remove(k));
        }
        // through the middle of each side, a little off it, so that no corner is square
        let points: Vec<(f32, f32)> = line
            .iter()
            .map(|&((ax, ay), (bx, by))| {
                let k = (ax + bx + 90) as u32 * 131 + (ay + by + 90) as u32;
                (
                    ((ax + bx) as f32 * 0.5 + (hash(k, 7) - 0.5) * 0.34) * T,
                    ((ay + by) as f32 * 0.5 + (hash(k, 8) - 0.5) * 0.3) * T,
                )
            })
            .collect();
        out.push(blob(&points, 0.17));
    }
    out.sort_by_key(|line| std::cmp::Reverse(line.len()));
    out
}

/// An edge with every part of it that faces up the screen moved up by `h`: the floor and the
/// wall behind it as one shape. For a pillar, its top and its front.
fn raised(line: &[Vec2], h: f32, pillar: bool) -> Vec<Vec2> {
    let n = line.len();
    (0..n)
        .map(|i| {
            let e = (line[(i + 1) % n] - line[(i + n - 1) % n]).normalized();
            // the floor is on the right of the way round
            let up = if pillar { -e.x } else { e.x };
            line[i] - vec2(0.0, h * ease(up * 2.4 + 0.2))
        })
        .collect()
}

/// Greys and browns of stone, dark and lit.
struct Stone {
    /// The rock seen from above, and the rim of it.
    mass: Color,
    rim: Color,
    wall: Color,
    foot: Color,
    floor: Color,
    speck: Color,
}

impl Stone {
    fn at(rock: Rock, cleared: f32) -> Stone {
        let m = |a: u32, b: u32| mix(Color::hex(a), Color::hex(b), cleared);
        match rock {
            Rock::Night => Stone {
                mass: m(0x141a2b, 0x2a2738),
                rim: m(0x26304a, 0x4a4256),
                wall: m(0x3b4566, 0x75637a),
                foot: m(0x2b3452, 0x594b64),
                floor: m(0x374766, 0xb09b88),
                speck: m(0x2d3a57, 0x857274),
            },
            // soot and brick
            Rock::Mine => Stone {
                mass: m(0x1d1620, 0x33242c),
                rim: m(0x382a38, 0x5a414a),
                wall: m(0x5b4456, 0x94685f),
                foot: m(0x443344, 0x744d4b),
                floor: m(0x4d4254, 0xc0a07c),
                speck: m(0x3e3446, 0x957658),
            },
            // clay, and what grows on it where it is wet
            Rock::Wet => Stone {
                mass: m(0x2a1712, 0x4c261b),
                rim: m(0x462419, 0x74402c),
                wall: m(0x7a4132, 0xc0714b),
                foot: m(0x5c3028, 0x96533b),
                floor: m(0x2c5654, 0x86b39a),
                speck: m(0x23484a, 0x5c8f7e),
            },
            // iron plate, blue in the dark and warm by lamplight
            Rock::Works => Stone {
                mass: m(0x0f1424, 0x211f33),
                rim: m(0x232c4a, 0x474264),
                wall: m(0x36426a, 0x6d6a94),
                foot: m(0x28325a, 0x524f78),
                floor: m(0x2c3558, 0xa39aa8),
                speck: m(0x222a48, 0x7f7890),
            },
        }
    }
}

/// One of the three rings of a light: its color on the floor and on the wall, and its size.
fn ring(
    light: &Light,
    k: usize,
    cleared: f32,
    floor: Color,
    wall: Color,
) -> Option<(Color, Color, f32)> {
    let (color, size) = if light.warm {
        (0xe6cf9c, [1.0, 0.76, 0.5][k])
    } else {
        ([0x78a5ae, 0x78a5ae, 0xa9d3cd][k], [1.0, 0.74, 0.46][k])
    };
    // where it is light already, a light shows less
    let day = 1.0 - cleared * [1.0, 0.45, 0.35][k];
    let color = Color::hex(color);
    (day > 0.02).then(|| {
        (
            mix(floor, color, [0.36, 0.7, 1.0][k] * day),
            mix(wall, color, [0.22, 0.42, 0.62][k] * day),
            size,
        )
    })
}

/// How light it is somewhere, 0 to 1.
fn level(lights: &[Light], at: Vec2) -> f32 {
    lights.iter().fold(0.0, |most: f32, l| {
        let e = at - l.at;
        let d = vec2(e.x / l.reach.x, e.y / l.reach.y).length();
        most.max(1.0 - ease(d * 1.25 - 0.4))
    })
}

enum Thing {
    Pillar(usize),
    Ore(Ore, u32),
    Works(Ore, u32, Rig),
    Mushrooms(u32),
    Tooth(u32),
    Lamp(u32, f32),
    Luggage(u32),
    Fern(u32),
    Spout(usize),
    Spring,
    Cart(Trolley),
    Wick(u32, crate::Wick),
    Furnace,
    Anvil(u32),
    Scraps(u32),
    Brute(Beast),
    Pest(usize),
    Mate(usize),
    Bed,
    Farmer,
}

/// The kind of ore a letter of a plan is.
pub fn ore_of(c: char) -> Ore {
    Ore::ALL[(c as usize - '1' as usize).min(Ore::ALL.len() - 1)]
}

/// The lights of a scene.
fn lights(s: &Scene, t: f32) -> Vec<Light> {
    let mut out = vec![Light {
        // daylight up the way in
        at: door(s.plan) + vec2(0.0, 6.0),
        reach: vec2(120.0, 92.0),
        warm: true,
    }];
    for (c, at) in spots(s.plan, "m1234") {
        // what glows by itself: the ore a good deal, the mushrooms a little
        let breath = 1.0 + trig::sin(t * 1.3 + at.x) * 0.03;
        let r = if c == 'm' {
            vec2(78.0, 50.0)
        } else if c == '4' {
            // it only glints
            vec2(74.0, 47.0)
        } else {
            vec2(125.0, 80.0)
        };
        out.push(Light {
            at,
            reach: r * breath,
            warm: c == '2',
        });
    }
    for ((_, at), &on) in spots(s.plan, "l").into_iter().zip(s.lamps) {
        if on > 0.5 {
            let on = (on - 0.5) * 2.0;
            out.push(Light {
                at: at + vec2(14.0, 4.0),
                reach: vec2(340.0, 226.0) * on,
                warm: true,
            });
        }
    }
    for w in s.wicks.iter().filter(|w| w.lit()) {
        // it springs up, and flickers before it goes out
        let on = pop((w.since / 0.3).min(1.0));
        let low = 1.0 - (1.0 - w.left / 1.6).max(0.0) * (0.25 + 0.2 * trig::sin(t * 31.0));
        out.push(Light {
            at: w.at + vec2(6.0, 4.0),
            reach: s.wick * on * low,
            warm: true,
        });
    }
    if s.cleared < 1.0 {
        for m in s.crew {
            out.push(Light {
                at: m.at + vec2(m.side.signum() * 26.0, 0.0),
                reach: vec2(104.0, 68.0) * (1.0 - s.cleared),
                warm: true,
            });
        }
    }
    if let Some((at, way, f)) = &s.farmer
        && f.lamp
        && s.cleared < 1.0
    {
        // nobody needs it once it is light
        let dark = 1.0 - s.cleared;
        out.push(Light {
            at: *at,
            reach: vec2(92.0, 60.0) * dark,
            warm: true,
        });
        out.push(Light {
            at: *at + vec2(way.x * 128.0, way.y * 92.0),
            reach: vec2(140.0, 92.0) * dark,
            warm: true,
        });
    }
    out
}

pub fn draw(d: &mut DrawList, t: f32, s: &Scene) {
    let stone = Stone::at(rock_of(s.plan), s.cleared);
    let mut p = Pen::new(d, t);
    let from = VIEW * 0.5 - vec2(s.cam.x.round(), s.cam.y.round());
    p.d.clear(stone.mass);
    let lights = lights(s, t);
    let lines = outline(s.plan);
    let seen = |at: Vec2, margin: f32| {
        let q = at + from;
        q.x > -margin && q.y > -margin && q.x < VIEW.x + margin && q.y < VIEW.y + margin
    };
    p.at(from.x, from.y, 0.0, 1.0, 1.0, |p| {
        rock(p, s, &stone, &lights, lines, &seen);
        flat(p, s, &stone, &lights, &seen);
        let mut things: Vec<(f32, Vec2, Thing)> = Vec::new();
        for (i, line) in lines.iter().enumerate().skip(1) {
            let low = line.iter().fold(f32::MIN, |y, q| y.max(q.y));
            things.push((low, line[0], Thing::Pillar(i)));
        }
        let mut ores = 0;
        let mut lamps = 0;
        let mut spouts = 0;
        for (i, (c, at)) in spots(s.plan, "1234mslkfgBuan").into_iter().enumerate() {
            let seed = i as u32 * 5 + 1;
            let thing = match c {
                'k' => Thing::Luggage(i as u32),
                'f' => Thing::Fern(i as u32),
                'g' => {
                    spouts += 1;
                    Thing::Spout(spouts - 1)
                }
                'B' if rock_of(s.plan) == Rock::Wet && s.cleared > 0.0 => Thing::Spring,
                'u' => Thing::Furnace,
                'a' => Thing::Anvil(i as u32),
                'n' => Thing::Scraps(i as u32),
                'B' => continue,
                'm' => Thing::Mushrooms(at.x as u32 / 48),
                's' => Thing::Tooth(seed),
                'l' => {
                    lamps += 1;
                    if let Some(&wick) = s.wicks.get(lamps - 1) {
                        // it is lit for good once nobody minds
                        let on = s.lamps.get(lamps - 1).copied().unwrap_or(0.0);
                        let wick = crate::Wick {
                            left: wick.left.max(if on > 0.5 { 9.0 } else { 0.0 }),
                            ..wick
                        };
                        things.push((at.y, at, Thing::Wick(seed, wick)));
                        continue;
                    }
                    let Some(&on) = s.lamps.get(lamps - 1) else {
                        continue;
                    };
                    if on <= 0.0 {
                        continue;
                    }
                    Thing::Lamp(seed, on)
                }
                _ => {
                    ores += 1;
                    match s.works.get(ores - 1) {
                        Some(&rig) if rig.bolts > 0 => Thing::Works(ore_of(c), seed, rig),
                        _ => Thing::Ore(ore_of(c), seed),
                    }
                }
            };
            things.push((at.y, at, thing));
        }
        if let Some(cart) = s.cart {
            things.push((cart.at.y, cart.at, Thing::Cart(cart)));
        }
        if let Some(beast) = s.brute {
            // up in the air she is over whatever she leaps
            let y = beast.at.y + beast.high * 4.0;
            things.push((y, beast.at, Thing::Brute(beast)));
        }
        for (i, (at, _, _)) in s.pests.iter().enumerate() {
            things.push((at.y, *at, Thing::Pest(i)));
        }
        for (i, m) in s.crew.iter().enumerate() {
            things.push((m.at.y, m.at, Thing::Mate(i)));
        }
        if let Some(&(_, at)) = spots(s.plan, "b").first() {
            things.push((at.y, at, Thing::Bed));
        }
        if let Some((at, _, _)) = s.farmer {
            things.push((at.y, at, Thing::Farmer));
        }
        if let Some((at, open)) = s.hole
            && seen(at, 90.0)
        {
            p.tag("hole", 0).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                crate::deep_art::hole(p, open)
            });
        }
        things.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, at, thing) in &things {
            if !seen(
                *at,
                match thing {
                    Thing::Pillar(_) => 900.0,
                    // her tongue is long
                    Thing::Brute(b) if b.lash => 400.0,
                    _ => 150.0,
                },
            ) {
                continue;
            }
            stand(p, s, &stone, &lights, lines, *at, thing);
        }
        if let Some((at, way, f)) = &s.farmer
            && f.lamp
            && way.y <= 0.5
            && s.cleared <= 0.0
        {
            // the beam out of the lamp on the hat, as far as the pool of light it makes
            p.tag("beam", 0);
            let lamp = *at + vec2(way.x * 15.0, -93.0);
            if way.x != 0.0 {
                let end = *at + vec2(way.x * 128.0, way.y * 92.0);
                let mut beam = vec![lamp];
                beam.extend((0..=16).map(|i| {
                    let (s, c) = trig::sin_cos((i as f32 / 16.0 - 0.5) * PI * 1.1);
                    end + vec2(c * way.x * 106.0, s * 70.0)
                }));
                // it does not light the rock overhead
                p.shade(Color::hex(0xfff0b8).with_alpha(51), &lines[0], &beam);
            }
        }
    });
}

/// The rock, its walls and the floor, with the light on them.
fn rock(
    p: &mut Pen,
    s: &Scene,
    stone: &Stone,
    lights: &[Light],
    lines: &[Vec<Vec2>],
    seen: &impl Fn(Vec2, f32) -> bool,
) {
    let Some(edge) = lines.first() else { return };
    p.tag("rock", 0);
    // swirls in the rock overhead
    let (w, h) = (s.plan[0].len() as f32 * T, s.plan.len() as f32 * T);
    for i in 0..26u32 {
        let at = vec2(hash(i, 31) * w, hash(i, 32) * h);
        let r = 12.0 + hash(i, 33) * 12.0;
        if !seen(at, 40.0) {
            continue;
        }
        let curl: Vec<Vec2> = (0..11)
            .map(|k| {
                at + Vec2::from_angle(k as f32 * 0.62 + i as f32) * (r * (1.0 - k as f32 / 13.0))
            })
            .collect();
        p.path(&curl, 3.0, stone.rim);
    }
    // Only strips along the edge are drawn: to fill the whole cave once for each layer of the
    // wall and cover most of it again takes twice as long.
    let wall = raised(edge, WALL, false);
    for (w, color) in [(24.0, stone.rim), (6.0, INK)] {
        for part in parts(&wall) {
            if part.iter().any(|&q| seen(q, 30.0)) {
                p.path(&part, w, color);
            }
        }
    }
    p.tag("wall", 0);
    let strips = |h: f32| -> Vec<Vec<Vec2>> {
        let top = raised(edge, h, false);
        parts(&top)
            .into_iter()
            .zip(parts(edge))
            .filter(|(top, foot)| {
                foot.iter().any(|&q| seen(q, WALL + 10.0))
                    && top.iter().zip(foot).any(|(a, b)| b.y - a.y > 1.0)
            })
            .map(|(mut top, foot)| {
                top.extend(foot.iter().rev().map(|&q| q + vec2(0.0, 3.0)));
                top
            })
            .collect()
    };
    let wall = strips(WALL);
    for part in &wall {
        p.fill(stone.wall, part);
    }
    let patch = |l: &Light, size: f32, lift: f32| {
        ell(
            l.at.x,
            l.at.y - lift,
            l.reach.x * size,
            l.reach.y * size + lift * 0.6,
        )
    };
    let near: Vec<&Light> = lights
        .iter()
        .filter(|l| seen(l.at, l.reach.x + 60.0))
        .collect();
    for k in 0..3 {
        for l in &near {
            if let Some((_, color, size)) = ring(l, k, s.cleared, stone.floor, stone.wall) {
                on_strips(p, color, &wall, &patch(l, size, 34.0));
            }
        }
    }
    if rock_of(s.plan) == Rock::Wet {
        // the clay lies in bands
        for (h, w, color) in [(64.0, 9.0, 0xe9b27c), (47.0, 6.0, 0x6a3345)] {
            let color = mix(Color::hex(color), stone.wall, 0.45);
            for (top, foot) in parts(&raised(edge, h, false)).iter().zip(parts(edge)) {
                if !foot.iter().any(|&q| seen(q, WALL + 10.0)) {
                    continue;
                }
                let mut run: Vec<Vec2> = Vec::new();
                for (i, (&a, b)) in top.iter().zip(foot).enumerate() {
                    let up = b.y - a.y > h * 0.98;
                    if up {
                        run.push(a + vec2(0.0, trig::sin(a.x * 0.045) * 3.0));
                    }
                    if (!up || i + 1 == top.len()) && run.len() > 1 {
                        let lit = level(lights, run[run.len() / 2] + vec2(0.0, h));
                        p.gloom = (stone.wall, 0.55 * (1.0 - lit) * (1.0 - s.cleared));
                        p.path(&run, w, color);
                    }
                    if !up {
                        run.clear();
                    }
                }
            }
        }
        p.gloom.1 = 0.0;
    }
    if rock_of(s.plan) == Rock::Works {
        // plates of iron, each with a seam and two rivets
        let mut run = 0.0;
        for pair in edge.windows(2) {
            let way = pair[1] - pair[0];
            run += way.length();
            if run < 96.0 || way.normalized().x < 0.55 {
                continue;
            }
            run = 0.0;
            let at = pair[0];
            if !seen(at - vec2(0.0, 40.0), 60.0) {
                continue;
            }
            let lit = level(lights, at);
            let ink = mix(stone.foot, INK, 0.3);
            p.path(&[at - vec2(0.0, 30.0), at - vec2(0.0, 76.0)], 2.6, ink);
            let shine = mix(stone.wall, Color::hex(0xcfd6ee), 0.25 + 0.45 * lit);
            for (x, y) in [(-9.0, -68.0), (9.0, -68.0), (-9.0, -38.0), (9.0, -38.0)] {
                p.fill(ink, &ell(at.x + x, at.y + y + 1.2, 3.4, 3.4));
                p.fill(shine, &ell(at.x + x, at.y + y, 2.6, 2.6));
            }
        }
    }
    // cracks in it
    let mut run = 0.0;
    for (i, pair) in edge.windows(2).enumerate() {
        let way = pair[1] - pair[0];
        run += way.length();
        if run < 58.0 || way.normalized().x < 0.4 {
            continue;
        }
        run = 0.0;
        let k = i as u32;
        let at = pair[0] - vec2(0.0, 36.0 + hash(k, 51) * 24.0);
        if seen(at, 30.0) {
            let l = 6.0 + hash(k, 52) * 8.0;
            let f = if hash(k, 53) < 0.5 { 1.0 } else { -1.0 };
            p.path(
                &[
                    at,
                    at + vec2(f * 3.0, l * 0.6),
                    at + vec2(-f * 2.0, l),
                    at + vec2(f * 2.0, l * 1.7),
                ],
                2.4,
                INK.with_alpha(76),
            );
        }
    }
    let foot = strips(26.0);
    for part in &foot {
        p.fill(stone.foot, part);
    }
    for k in 0..2 {
        for l in &near {
            if let Some((_, color, size)) = ring(l, k, s.cleared, stone.floor, stone.foot) {
                let color = mix(color, stone.foot, 0.35);
                on_strips(p, color, &foot, &patch(l, size, 20.0));
            }
        }
    }
    p.tag("floor", 0);
    for part in parts(edge) {
        if part.iter().any(|&q| seen(q, 30.0)) {
            p.path(&part, 3.2, INK);
        }
    }
    p.fill(stone.floor, edge);
    for k in 0..3 {
        for l in &near {
            let Some((color, _, size)) = ring(l, k, s.cleared, stone.floor, stone.wall) else {
                continue;
            };
            let patch = patch(l, size, 0.0);
            // most of them touch no wall, and need no cutting
            let clear = patch.iter().all(|&q| {
                [(-0.6, -0.6), (0.6, -0.6), (0.6, 0.6), (-0.6, 0.6)]
                    .iter()
                    .all(|&(x, y)| {
                        is_floor(
                            s.plan,
                            (q.x / T + x).floor() as i32,
                            (q.y / T + y).floor() as i32,
                        )
                    })
            });
            if clear {
                p.fill(color, &patch);
            } else {
                p.shade(color, edge, &patch);
            }
        }
    }
    // pebbles and cracks
    for i in 0..90u32 {
        let at = vec2(hash(i, 41) * w, hash(i, 42) * h);
        let row = s.plan[(at.y / T) as usize].as_bytes();
        if !seen(at, 12.0) || row[(at.x / T) as usize] == b'#' {
            continue;
        }
        let color = mix(stone.speck, Color::hex(0xb5966a), level(lights, at) * 0.8);
        if i % 3 == 0 {
            p.path(
                &[at, at + vec2(9.0, 3.0), at + vec2(15.0, -1.0)],
                2.4,
                color,
            );
        } else {
            let r = 2.4 + hash(i, 43) * 3.4;
            p.fill(color, &ell(at.x, at.y, r * 1.3, r * 0.8));
        }
    }
    // who lives in the walls, and what hangs from them
    for (i, (c, at)) in spots(s.plan, "etwp").into_iter().enumerate() {
        if !seen(at, 120.0) {
            continue;
        }
        let foot = foot_of(s.plan, at);
        let seed = i as u32 + 1;
        p.gloom = (
            stone.mass,
            0.45 * (1.0 - level(lights, vec2(at.x, foot))) * (1.0 - s.cleared),
        );
        if s.cleared > 0.0 {
            p.gloom = (stone.wall, 0.6 * s.cleared);
        }
        if c == 'e' {
            p.gloom.1 = 0.0;
            peeps(p, s, seed, vec2(at.x, foot));
        } else if c == 'p' {
            p.gloom.0 = stone.mass;
            p.gloom.1 *= 0.6;
            p.tag("frame", seed)
                .at(at.x, foot, 0.0, 1.0, 1.0, |p| pit_art::frame(p, WALL, seed));
        } else if c == 'w' {
            p.gloom.1 *= 0.4;
            p.tag("spider", seed)
                .at(at.x, foot - WALL + 4.0, 0.0, 1.0, 1.0, |p| {
                    art::spider(p, seed)
                });
        } else {
            for (x, long) in [(-15.0, 26.0), (13.0, 40.0)] {
                let k = seed * 2 + u32::from(x > 0.0);
                p.tag("tooth", k)
                    .at(at.x + x, foot - WALL, 0.0, 1.0, 1.0, |p| {
                        art::stalactite(p, k, long, WALL + 20.0)
                    });
            }
        }
    }
    p.gloom.1 = 0.0;
}

/// Who lives in the wall over this place, and looks at whoever goes by.
fn peeps(p: &mut Pen, s: &Scene, seed: u32, foot: Vec2) {
    let at = foot - vec2(0.0, 45.0);
    let e = s.farmer.as_ref().map_or(vec2(0.0, 1.0), |f| f.0 - at);
    let look = e.normalized();
    p.tag("eyes", seed).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
        art::peepers(p, seed, (look.x, look.y), e.length() < 110.0)
    });
}

/// What lies flat on the floor: rails, pools and the basin of the spring.
fn flat(
    p: &mut Pen,
    s: &Scene,
    stone: &Stone,
    lights: &[Light],
    seen: &impl Fn(Vec2, f32) -> bool,
) {
    let dim = |at: Vec2| 0.6 * (1.0 - level(lights, at)) * (1.0 - s.cleared * 0.85);
    p.gloom = (stone.floor, 0.0);
    match rock_of(s.plan) {
        Rock::Night => {}
        Rock::Works => {
            for (i, (_, at)) in spots(s.plan, "l").into_iter().enumerate() {
                if seen(at, 90.0) {
                    // the plate it stands on
                    p.gloom.1 = dim(at) * 0.7;
                    p.tag("plate", i as u32)
                        .at(at.x, at.y, 0.0, 1.0, 1.0, moth_art::plate);
                }
            }
        }
        Rock::Mine => {
            if let Some(rails) = crate::cart::rails(crate::planet::MAIN) {
                p.tag("rails", 0);
                pit_art::rails(p, rails, seen, &dim);
            }
        }
        Rock::Wet => {
            for (i, (c, at)) in spots(s.plan, "oB").into_iter().enumerate() {
                if !seen(at, 130.0) {
                    continue;
                }
                p.gloom.1 = dim(at) * 0.8;
                p.tag("pool", i as u32).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                    if c == 'B' {
                        pit_art::basin(p);
                    } else {
                        pit_art::pool(p, i as u32);
                    }
                });
            }
        }
    }
    p.gloom.1 = 0.0;
}

/// Whether a closed line goes round a place.
fn round(line: &[Vec2], at: Vec2) -> bool {
    let mut inside = false;
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        if (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

fn stand(
    p: &mut Pen,
    s: &Scene,
    stone: &Stone,
    lights: &[Light],
    lines: &[Vec<Vec2>],
    at: Vec2,
    thing: &Thing,
) {
    let light = level(lights, at);
    // out of the light everything goes toward the color of the dark
    p.gloom = (stone.mass, 0.6 * (1.0 - light) * (1.0 - s.cleared * 0.75));
    match *thing {
        Thing::Pillar(i) => {
            p.gloom.1 = 0.0;
            p.tag("pillar", i as u32);
            let line = &lines[i];
            let front = raised(line, WALL, true);
            p.fill(INK, &grown(&front, 3.0));
            p.fill(stone.wall, &front);
            for k in 0..3 {
                for l in lights {
                    let low = line.iter().fold(f32::MIN, |y, q| y.max(q.y));
                    // only what is in front of it lights its front
                    if l.at.y > low - 30.0 {
                        let Some((_, color, size)) = ring(l, k, s.cleared, stone.floor, stone.wall)
                        else {
                            continue;
                        };
                        p.shade(
                            color,
                            &front,
                            &ell(l.at.x, l.at.y, l.reach.x * size, l.reach.y * size),
                        );
                    }
                }
            }
            let top: Vec<Vec2> = line.iter().map(|&q| q - vec2(0.0, WALL)).collect();
            p.fill(INK, &grown(&top, 2.4));
            p.fill(mix(stone.wall, STEEL, 0.22), &top);
            // solid, and not a pot: a swirl on it like the rock's, and cracks down its front
            let mid = top.iter().fold(Vec2::ZERO, |a, &q| a + q) / top.len() as f32;
            let (a, b) = line.iter().fold((mid, mid), |(a, b), q| {
                (
                    vec2(a.x.min(q.x), a.y.min(q.y - WALL)),
                    vec2(b.x.max(q.x), b.y.max(q.y - WALL)),
                )
            });
            let large = b.x - a.x > 260.0;
            let curls: Vec<(f32, f32, f32)> = if large {
                // room for many of them
                (0..26)
                    .map(|k| {
                        let at = a + vec2((b.x - a.x) * hash(k, 34), (b.y - a.y) * hash(k, 35));
                        (at.x - mid.x, at.y - mid.y, 12.0 + hash(k, 36) * 9.0)
                    })
                    .filter(|&(x, y, r)| {
                        [(-1.6, 0.0), (1.6, 0.0), (0.0, -1.4), (0.0, 1.4)]
                            .iter()
                            .all(|&(i, j)| round(&top, mid + vec2(x + i * r, y + j * r)))
                    })
                    .collect()
            } else {
                vec![(-26.0, -4.0, 19.0), (30.0, 8.0, 13.0)]
            };
            for (x, y, r) in curls {
                let curl: Vec<Vec2> = (0..11)
                    .map(|k| {
                        mid + vec2(x, y)
                            + Vec2::from_angle(k as f32 * 0.62 + x) * (r * (1.0 - k as f32 / 13.0))
                    })
                    .collect();
                p.path(&curl, 3.4, stone.foot);
            }
            let cracks: Vec<Vec2> = if large {
                let mut run = 0.0;
                let mut out = Vec::new();
                for (k, pair) in line.windows(2).enumerate() {
                    let way = pair[1] - pair[0];
                    run += way.length();
                    if run > 74.0 && way.normalized().x > 0.6 {
                        run = 0.0;
                        out.push(pair[0] - vec2(0.0, 40.0 + hash(k as u32, 51) * 22.0));
                    }
                }
                out
            } else {
                [(-52.0, 62.0), (8.0, 78.0), (54.0, 66.0)]
                    .map(|(x, y)| mid + vec2(x, y))
                    .to_vec()
            };
            for at in cracks {
                p.path(
                    &[
                        at,
                        at + vec2(4.0, 9.0),
                        at + vec2(-1.0, 15.0),
                        at + vec2(3.0, 24.0),
                    ],
                    2.6,
                    INK.with_alpha(76),
                );
            }
            if large {
                // and who lives in its front
                for (k, (_, at)) in spots(s.plan, "e").into_iter().enumerate() {
                    let foot = vec2(at.x, foot_of(s.plan, at));
                    if round(line, foot - vec2(0.0, 30.0)) {
                        peeps(p, s, k as u32 + 1, foot);
                    }
                }
            }
        }
        Thing::Ore(kind, seed) => {
            p.gloom.1 = 0.0;
            p.tag("ore", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| art::ore(p, kind, seed));
        }
        Thing::Works(kind, seed, rig) => {
            p.gloom.1 = 0.0;
            p.tag("ore", seed)
                .at(at.x, at.y - 4.0, 0.0, 1.0, 0.62, |p| {
                    art::ore(p, kind, seed)
                });
            p.gloom.1 = 0.3 * (1.0 - light);
            // each turn of the wrench drives it down, and it springs back up
            let tall = 1.0 - wobble(rig.since / 0.5, 1.5) * 0.24;
            p.tag("extractor", seed).at(
                at.x,
                at.y + 5.0,
                0.0,
                0.86 * (2.0 - tall),
                0.86 * tall,
                |p| {
                    // each on its own beat
                    let was = p.t;
                    p.t += seed as f32 * 0.11;
                    extractor(
                        p,
                        &Extractor {
                            on: rig.runs,
                            full: rig.full,
                            ore: rig.digs.unwrap_or(kind).colors()[0],
                        },
                        rig.told,
                    );
                    p.t = was;
                },
            );
        }
        Thing::Mushrooms(seed) => {
            p.gloom.1 *= 0.3;
            p.tag("mushrooms", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| art::mushrooms(p, seed));
        }
        Thing::Tooth(seed) => {
            if s.cleared > 0.0 {
                p.gloom = (stone.wall, 0.6 * s.cleared);
            }
            p.tag("tooth", 100 + seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                    art::stalagmite(p, seed, 40.0 + hash(seed, 3) * 26.0)
                });
        }
        Thing::Luggage(seed) => {
            p.gloom.1 *= 0.7;
            p.tag("luggage", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| pit_art::luggage(p, seed));
        }
        Thing::Fern(seed) => {
            p.gloom.1 *= 0.7;
            p.tag("fern", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| pit_art::fern(p, seed));
        }
        Thing::Spout(i) => {
            p.gloom.1 *= 0.5;
            p.tag("spout", i as u32).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                pit_art::spout(p, crate::spouts::spout(i, s.tide), s.cleared > 0.0)
            });
        }
        Thing::Spring => {
            p.gloom.1 = 0.0;
            p.tag("spring", 0)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| pit_art::spring(p, s.cleared));
        }
        Thing::Wick(seed, wick) => {
            p.gloom.1 *= if wick.lit() { 0.0 } else { 0.55 };
            p.tag("wick", seed).at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                moth_art::wick(p, &wick, seed)
            });
        }
        Thing::Furnace => {
            p.gloom.1 *= 0.5;
            let foot = vec2(at.x, foot_of(s.plan, at));
            p.tag("furnace", 0)
                .at(foot.x, foot.y + 8.0, 0.0, 1.0, 1.0, |p| {
                    moth_art::furnace(p, s.cleared)
                });
        }
        Thing::Anvil(seed) => {
            p.gloom.1 *= 0.7;
            p.tag("anvil", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| moth_art::anvil(p, seed));
        }
        Thing::Scraps(seed) => {
            p.gloom.1 *= 0.7;
            p.tag("scraps", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| moth_art::scraps(p, seed));
        }
        Thing::Cart(cart) => {
            // it has a lantern of its own
            p.gloom.1 *= 0.25;
            p.tag("cart", 0)
                .at(at.x, at.y, 0.0, CART, CART, |p| pit_art::cart(p, &cart));
        }
        Thing::Lamp(seed, on) => {
            p.gloom.1 = 0.0;
            p.tag("lamp", seed)
                .at(at.x, at.y, 0.0, 1.0, 1.0, |p| art::lamp(p, on, seed));
        }
        Thing::Brute(b) => {
            // dark as he is, he has a rim of cold light, and is never quite out of sight
            p.gloom.1 *= 0.3;
            let hit = b.stung < 0.12;
            // a blow flattens him for a moment
            let tall = 1.0 - wobble(b.stung / 0.4, 1.5) * 0.12;
            // only the brute is drawn from one side, and turned
            let (size, side) = match b.who {
                Boss::Brute => (BRUTE, b.side),
                Boss::Mole => (1.24, 1.0),
                Boss::Toad => (1.14, 1.0),
                Boss::Moth => (1.12, 1.0),
            };
            let (wide, high) = (size * (2.0 - tall) * side, size * tall);
            let stride = vec2(b.stride.x * side, b.stride.y) / size;
            let walking = |p: &mut Pen, act, u, stride| match b.who {
                Boss::Brute => walking(p, act, u, stride),
                Boss::Mole => boss_art::mole(p, act, u, stride),
                Boss::Moth => moth_art::aunt(
                    p,
                    &moth_art::Aunt {
                        act,
                        u,
                        gusts: b.lash,
                        high: b.high / size,
                        way: -b.side,
                        drift: stride.x,
                    },
                ),
                Boss::Toad => boss_art::toad(
                    p,
                    &boss_art::Toad {
                        act,
                        u,
                        lash: b.lash,
                        reach: b.reach / size,
                        high: b.high / size,
                        way: -b.side,
                    },
                ),
            };
            p.tag("brute", 0).at(at.x, at.y, 0.0, wide, high, |p| {
                if s.cleared < 0.5 || hit {
                    p.rim = Some(if hit {
                        (GLOVE, 4.0)
                    } else {
                        (Color::hex(0x9fe3e0), 2.4)
                    });
                    walking(p, b.act, b.u, stride);
                    p.rim = None;
                }
                walking(p, b.act, b.u, stride);
            });
        }
        Thing::Pest(i) => {
            let (_, o, stung) = &s.pests[i];
            p.gloom.1 *= 0.2;
            let hit = *stung < 0.1;
            let tall = 1.0 - wobble(stung / 0.35, 1.5) * 0.2;
            // it squeezes out of its hole
            let k = PEST
                * if o.act == Antic::Out {
                    0.55 + 0.45 * ease(o.u * 1.6)
                } else {
                    1.0
                };
            let o = Critter {
                high: o.high / k,
                stride: o.stride / k,
                ..*o
            };
            p.tag("pest", i as u32)
                .at(at.x, at.y, 0.0, k * (2.0 - tall), k * tall, |p| {
                    if s.cleared < 0.5 || hit {
                        p.rim = Some(if hit {
                            (GLOVE, 3.6)
                        } else {
                            (Color::hex(0x9fe3e0), 2.0)
                        });
                        critter(p, &o);
                        p.rim = None;
                    }
                    critter(p, &o);
                });
        }
        Thing::Bed => {
            p.gloom.1 *= 0.8;
            p.tag("bed", 0)
                .at(at.x, at.y, 0.0, 1.0, 1.0, crate::deep_art::bed);
        }
        Thing::Mate(i) => {
            let m = &s.crew[i];
            p.gloom.1 *= 0.3;
            let hit = m.stung < 0.1;
            if m.sore {
                p.gloom = (GLOVE, 0.5);
            }
            let k = crate::view::SMALL;
            p.tag("mate", i as u32)
                .at(at.x, at.y, 0.0, k * m.side, k, |p| {
                    if hit {
                        p.rim = Some((GLOVE, 3.6));
                        crate::build_art::built(p, &m.make, m.kind, &m.pose);
                        p.rim = None;
                    }
                    crate::build_art::built(p, &m.make, m.kind, &m.pose);
                });
        }
        Thing::Farmer => {
            let Some((_, way, f)) = &s.farmer else { return };
            p.gloom.1 = if f.lamp { 0.0 } else { p.gloom.1 };
            if s.sore {
                p.gloom = (GLOVE, 0.5);
            }
            let flip = if way.x < 0.0 { -1.0 } else { 1.0 };
            p.tag("farmer", 0)
                .at(at.x, at.y, 0.0, flip, 1.0, |p| farmer(p, f));
        }
    }
    p.gloom.1 = 0.0;
}

/// They are as big as the farmer's boots and trousers.
const PEST: f32 = 1.12;

/// The cart, beside the farmer.
const CART: f32 = 1.12;

/// He is half as big again as he was drawn.
pub const BRUTE: f32 = 1.3;

/// Black but for a round hole at `at`, `r` wide: how a picture opens and shuts.
pub fn iris(p: &mut Pen, at: Vec2, r: f32) {
    let n = 80;
    let mut out = vec![
        vec2(-9.0, -9.0),
        vec2(-9.0, VIEW.y + 9.0),
        vec2(VIEW.x + 9.0, VIEW.y + 9.0),
        vec2(VIEW.x + 9.0, -9.0),
        vec2(-9.0, -9.0),
    ];
    out.extend(
        (0..=n).map(|i| at + Vec2::from_angle(-2.4 + i as f32 / n as f32 * TAU) * r.max(0.0)),
    );
    p.fill(INK, &out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_plan_is_square_cornered_and_its_lamps_and_ore_stand_on_floor() {
        for plan in plans() {
            assert!(plan.iter().all(|row| row.len() == plan[0].len()));
            for (letter, at) in spots(plan, "1234smlxyzhBbkgofuan") {
                assert!(inside(plan, at), "{letter} at {at:?} is in the rock");
            }
            // whoever lives in a wall has one over the hole
            for at in holes(plan) {
                assert!(inside(plan, at + vec2(0.0, 46.0)), "a hole at {at:?}");
            }
            assert!(!spots(plan, "1234").is_empty());
            // the longest edge is the outer one, and it closes
            let lines = edges(plan);
            assert!(lines.iter().all(|l| lines[0].len() >= l.len()));
        }
    }
}
