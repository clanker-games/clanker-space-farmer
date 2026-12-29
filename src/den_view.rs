//! A visit to the cave as it looks: `cave.rs` draws the cave, and this puts the visit into it,
//! with what flies about, what is written over it, and the round hole it opens and shuts by.

use crate::World;
use crate::cave::{self, Beast, Mate, Rig, Scene, iris};
use crate::cave_art::{self, Ore};
use crate::den::{BOLTS, Den, Job, Way};
use crate::farm::Facing;
use crate::farmer_art::{Act, Farmer};
use crate::fight_art::{self, Bout, Brawl};
use crate::hands::{Doing, Hand as Bot};
use crate::hud;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::pest_art;
use crate::pit_art::Trolley;
use crate::robot_art::{Kind, Pose};
use crate::view::{SMALL, VIEW, farmer_pose, speck};
use engine::prelude::*;

/// Dust in the dark, and in the light of the lamps.
const DUST: [Color; 2] = [Color::hex(0x78819a), Color::hex(0xd2bfa4)];

pub fn draw(w: &World, d: &mut DrawList) {
    let Some(den) = &w.den else { return };
    let t = (w.clock / 5) as f32 / 12.0;
    let hole = if den.outside() {
        crate::view::farm(w, d);
        let at = w.farmer.pos + vec2(0.0, -44.0);
        w.globe().delta(w.cam, at) + VIEW * 0.5
    } else {
        // the ground jumps under a blow or a heavy foot
        let jolt = vec2(
            trig::sin(w.clock as f32 * 2.1),
            trig::sin(w.clock as f32 * 2.9 + 1.0),
        ) * den.shake;
        let cam = den.cam + jolt;
        inside(w, den, d, t, cam);
        den.pos + vec2(0.0, -44.0) - cam + VIEW * 0.5
    };
    let mut p = Pen::new(d, t);
    if den.open() < 1.0 {
        p.tag("iris", 0);
        // a moment longer on who is in it
        let k = den.open();
        iris(
            &mut p,
            hole,
            if k <= 0.0 { 0.0 } else { 30.0 + k * k * 1400.0 },
        );
    }
    if den.way != Way::Down
        && !w.brawls()
        && let Some((news, age)) = w.news
    {
        hud::banner(w, &mut p, news, age);
    }
}

fn inside(w: &World, den: &Den, d: &mut DrawList, t: f32, cam: Vec2) {
    let plan = crate::cave::floor(w.planet, den.floor);
    let cleared = w.mine.clear(den.floor);
    let lamps: Vec<f32> = if cleared {
        (0..cave::spots(plan, "l").len())
            .map(|i| den.lamp(i))
            .collect()
    } else {
        Vec::new()
    };
    let works: Vec<Rig> = w
        .mine
        .rigs(den.floor)
        .iter()
        .enumerate()
        .map(|(i, k)| Rig {
            bolts: k.bolts,
            runs: k.runs(),
            full: k.glass / k.dig.room(&w.tuning) as f32,
            since: k.since,
            digs: k.holds,
            told: w.looks_told(den.floor, i),
        })
        .collect();
    let f = &w.farmer;
    let way = match f.facing {
        Facing::Left => vec2(-1.0, 0.0),
        Facing::Right => vec2(1.0, 0.0),
        Facing::Up => vec2(0.0, -1.0),
        Facing::Down => vec2(0.0, 1.0),
    };
    let pests: Vec<_> = den
        .pests
        .iter()
        .filter_map(|p| Some((p.pos, p.looks()?, p.stung)))
        .collect();
    let blinks = (w.clock / 5).is_multiple_of(2);
    let crew: Vec<Mate> = den.crew.iter().map(|h| mate(w, h, blinks)).collect();
    let hole = cave::hole(plan, den.floor)
        // he sleeps on the one in the cave
        .filter(|_| den.floor > 0 || cleared)
        .map(|at| (at, den.light()));
    let scene = Scene {
        plan,
        pests: &pests,
        crew: &crew,
        hole,
        lamps: &lamps,
        works: &works,
        brute: den.foe.as_ref().map(|b| Beast {
            at: b.pos,
            act: b.act,
            u: b.u(),
            side: b.side,
            stride: b.stride,
            stung: b.stung,
            who: b.who,
            reach: b.aim - b.pos,
            lash: b.lash,
            high: b.high,
        }),
        farmer: Some((
            den.pos,
            way,
            Farmer {
                lamp: true,
                // it waits outside
                basket: crate::Crops::NONE,
                ..farmer_pose(w)
            },
        )),
        // for a while after a blow nothing more can happen, and it shows
        sore: den.safe > 0.0 && f.act != Act::Down && (w.clock / 5).is_multiple_of(2),
        cam,
        cleared: den.light(),
        cart: w.cart().map(|(at, way, pace)| {
            let cart = &w.mine.cart;
            Trolley {
                at,
                way,
                s: cart.s,
                pace,
                wild: !cleared,
                load: cart.load,
                since: cart.since,
            }
        }),
        tide: den.tide,
        wicks: &den.wicks,
        wick: vec2(w.tuning.wick_light[0], w.tuning.wick_light[1]),
    };
    cave::draw(d, t, &scene);
    let mut p = Pen::new(d, t);
    let from = VIEW * 0.5 - cam;
    if let Some(load) = w.mine.balloon.up.filter(|l| l.floor == den.floor) {
        // up from the glass, and out through some crack in the rock
        let at = crate::ores(plan)[load.rig as usize].1 + from;
        let at = at + vec2(0.0, -70.0 - 26.0 * load.spent * (1.0 + load.spent * 0.4));
        if at.y > -20.0 {
            let ore = load.ore.colors()[0];
            p.tag("balloon", 0);
            crate::later_art::flown_sack(&mut p, at, ore, load.spent > 0.4);
        }
    }
    let dust = mix(DUST[0], DUST[1], den.light());
    p.tag("mote", 0);
    for fx in den.fx.iter().filter(|fx| fx.age >= 0.0) {
        let u = (fx.age / fx.life()).clamp(0.0, 1.0);
        speck(&mut p, fx.at + from, fx.mote, u, dust);
    }
    if den.way != Way::Here {
        return;
    }
    if !cleared {
        // how each of them does, over its head
        for h in den.crew.iter().filter(|h| h.hearts < h.most) {
            let at = h.pos + from - vec2(0.0, fight_art::over(&h.make) * SMALL + h.high);
            let wide = h.most as f32 * 13.0;
            p.tag("hand", h.robot);
            for k in 0..h.most {
                let x = at.x + (k as f32 + 0.5) * 13.0 - wide * 0.5;
                heart(&mut p, x, at.y, k < h.hearts, 0.4);
            }
        }
    }
    if let Some(foe) = &den.foe
        && foe.awake()
        && foe.fights()
        && !foe.hidden()
    {
        let of = w.brute_hits(den.floor);
        let at = foe.pos + from + vec2(0.0, -186.0);
        let full = 104.0 * foe.left as f32 / of as f32;
        p.tag("hits", 0)
            .sh1(CREAM, 2.6, rr(at.x - 56.0, at.y, 112.0, 15.0, 7.0));
        if full > 6.0 {
            let color = if foe.stung < 0.12 { GLOVE } else { RED };
            p.fill(color, &rr(at.x - 52.0, at.y + 3.6, full, 8.0, 4.0));
        }
    }
    written(w, den, &mut p);
}

/// A robot of the crew as it stands there.
pub fn mate(w: &World, h: &Bot, blinks: bool) -> Mate {
    let bout = match h.act {
        Doing::Strike => Bout::Strike,
        Doing::Hurt => Bout::Hurt,
        Doing::Down => Bout::Down,
        _ => Bout::None,
    };
    let e = (h.aim - h.pos) / SMALL;
    let holds = h.room(&w.tuning).max(1) as f32;
    let k = if h.turn.abs() < 0.12 {
        0.12 * h.face
    } else {
        h.turn
    };
    let turn = |u: f32| match h.act {
        Doing::Patch | Doing::Bolt | Doing::Load => u.clamp(0.02, 0.98),
        _ => 0.0,
    };
    let pose = Pose {
        phase: h.phase,
        moving: h.run,
        stride: vec2(h.stride.x * h.face, h.stride.y) / SMALL,
        work: turn(h.u()),
        // neither water nor oil does an extractor any good, so they bow to it
        away_job: h.kind == Kind::Waterer,
        seed: h.robot,
        wear: h.wear,
        glad: if h.act == Doing::Cheer { h.u() } else { 1.0 },
        full: 1.0,
        brawl: Brawl {
            bout,
            u: h.u(),
            aim: vec2(e.x.abs(), e.y),
            high: h.high / SMALL,
            dizzy: !h.up(),
            sack: h.loaded() as f32 / holds,
        },
        ..Pose::STILL
    };
    Mate {
        at: h.pos,
        make: h.make,
        kind: h.kind,
        pose,
        side: k,
        stung: h.stung,
        sore: h.safe > 0.0 && h.act != Doing::Down && h.act != Doing::Strike && blinks && h.up(),
    }
}

pub fn heart(p: &mut Pen, x: f32, y: f32, full: bool, size: f32) {
    p.at(x, y, 0.0, size, size, |p| {
        let color = if full { RED } else { GLOVE_S };
        let out = p.sh1(
            color,
            2.2,
            blob(
                &[
                    (0.0, -7.0),
                    (7.0, -13.0),
                    (15.0, -8.0),
                    (13.0, 3.0),
                    (0.0, 14.0),
                    (-13.0, 3.0),
                    (-15.0, -8.0),
                    (-7.0, -13.0),
                ],
                0.13,
            ),
        );
        if full {
            p.shade(RED_S, &out, &ell(10.0, 8.0, 12.0, 9.0));
            p.fill(RED_L, &ell_r(-8.0, -6.0, 2.4, 3.8, 0.5));
        }
    });
}

/// The hearts or the ore, what A would do, and what a new player is told.
fn written(w: &World, den: &Den, p: &mut Pen) {
    let plan = crate::cave::floor(w.planet, den.floor);
    if w.mine.clear(den.floor) {
        ore(w, p);
    } else {
        let n = w.tuning.hearts;
        p.tag("hearts", 0).sh1(
            CREAM,
            3.0,
            rr(18.0, 18.0, n as f32 * 38.0 + 20.0, 52.0, 17.0),
        );
        for i in 0..n {
            // the last one left beats
            let beat = if den.hearts == 1 && i == 0 {
                1.0 + trig::sin(w.clock as f32 * 0.22).max(0.0) * 0.16
            } else {
                1.0
            };
            heart(p, 47.0 + i as f32 * 38.0, 44.0, i < den.hearts, beat);
        }
        if !w.quiet() || den.rouse > 0.0 {
            // who is still about
            let tally = w.tally(den);
            p.tag("tally", 0).sh1(
                CREAM,
                3.0,
                rr(18.0, 82.0, tally.len() as f32 * 34.0 + 16.0, 42.0, 15.0),
            );
            for (i, (kind, gone)) in tally.into_iter().enumerate() {
                p.at(43.0 + i as f32 * 34.0, 104.0, 0.0, 1.0, 1.0, |p| {
                    pest_art::face(p, kind, gone)
                });
            }
        }
    }
    crate::crew_page::chip(w, p);
    let words = match w.job() {
        Job::Swing if w.wick_at_hand(den, den.pos).is_some() => {
            Some("{a} Wind up this lamp".to_string())
        }
        Job::Swing => Some("{a} Swing the wrench".to_string()),
        Job::Bolt(i) => {
            let left = BOLTS - w.mine.rigs(den.floor)[i as usize].bolts;
            Some(match left {
                BOLTS => "{a} Set up an extractor".into(),
                1 => "{a} One more turn".into(),
                _ => format!("{{a}} Bolt it down, {left} more turns"),
            })
        }
        Job::Empty(i) => {
            let (own, _) = crate::ores(plan)[i as usize];
            let work = &w.mine.rigs(den.floor)[i as usize];
            let n = work.glass.floor() as u32;
            let ore = work.kind(own);
            Some(format!("{{a}} Take {}    {{b}} Its order", ore.count(n)))
        }
        Job::Wait(_) => Some("It's working    {b} Its order".into()),
        Job::Climb => Some(
            if den.floor == 0 {
                "{a} Climb down to the cellar"
            } else {
                "{a} Climb down to the bedroom"
            }
            .into(),
        ),
        Job::Nothing => None,
    };
    if let Some(words) = words {
        hud::pill(p, 640.0, &words);
    }
    if (w.news.is_none() || w.brawls())
        && let Some(now) = w.lessons.now(crate::lessons::CAVE)
    {
        hud::asked(p, &now);
    }
}

/// What has been carried out of each ore, and what enough of it does.
fn ore(w: &World, p: &mut Pen) {
    let metal = w.knows_metal();
    p.tag("ore", 900).sh1(
        CREAM,
        3.0,
        rr(18.0, 18.0, 282.0, if metal { 196.0 } else { 150.0 }, 18.0),
    );
    for (i, kind) in Ore::BOONS.into_iter().enumerate() {
        let y = 28.0 + i as f32 * 46.0;
        let n = w.mine.ore[i];
        let step = w.boon_step(kind);
        let want = [w.tuning.boons, w.tuning.deep_boons][usize::from(step > 0)][i];
        let has = step > 1;
        p.tag("ore", 900).at(48.0, y + 31.0, 0.0, 0.52, 0.52, |p| {
            cave_art::ore(p, kind, i as u32 + 40)
        });
        p.tag("ore", 900);
        letters::text(
            p.d,
            Face::Plain,
            82.0,
            y + 15.0,
            17.0,
            if step > 0 { LEAF } else { INK },
            if step > 0 {
                kind.does_more()
            } else {
                kind.does()
            },
        );
        if has {
            crate::talk::tick(p, 280.0, y + 27.0);
            let words = format!("{}, a cog for every {}", kind.count(n), w.tuning.ore_a_cog);
            letters::text(p.d, Face::Plain, 82.0, y + 35.0, 17.0, BROWN_S, &words);
            continue;
        }
        p.sh1(GLOVE_S, 1.8, rr(82.0, y + 21.0, 126.0, 14.0, 6.0));
        let full = 126.0 * n as f32 / want as f32;
        if full > 6.0 {
            p.fill(kind.colors()[0], &rr(82.0, y + 21.0, full, 14.0, 6.0));
        }
        let words = format!("{n}/{want}");
        letters::text(p.d, Face::Loud, 218.0, y + 34.0, 14.0, INK, &words);
    }
    if metal {
        p.at(48.0, 197.0, 0.0, 0.52, 0.52, |p| {
            cave_art::ore(p, Ore::Metal, 43)
        });
        p.tag("ore", 900);
        let words = Ore::Metal.count(w.metal_left());
        letters::text(p.d, Face::Plain, 82.0, 181.0, 17.0, INK, &words);
        let what = "Spent at your robot bench";
        letters::text(p.d, Face::Plain, 82.0, 201.0, 17.0, BROWN_S, what);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tuning;
    use crate::parts::Mover;
    use crate::robot_art::SCURRY;

    /// Down there as on the farm, a foot that stands stays where it is, and one that is lifted
    /// goes the way the robot goes.
    #[test]
    fn a_lifted_foot_goes_ahead() {
        let mut w = World::new(
            1,
            Tuning {
                start: "raid".into(),
                ..Tuning::default()
            },
        );
        for r in &mut w.robots {
            if let Some(make) = &mut r.made {
                make.mover = Mover::Legs;
            }
        }
        w.crew.plan.until = crate::Until::Done;
        let hands = |w: &World| w.den.as_ref().map(|d| d.crew.clone()).unwrap_or_default();
        let feet = |w: &World, h: &Bot| {
            let m = mate(w, h, false);
            [0.0, std::f32::consts::PI].map(|off| {
                let foot = step(m.pose.phase + off, SCURRY);
                let e = m.pose.stride * foot.ahead * SMALL;
                (h.pos + vec2(e.x * h.face, e.y), foot.lift)
            })
        };
        let (mut stood, mut lifted, mut backward) = (0, 0, 0);
        for _ in 0..3000 {
            let was = hands(&w);
            w.step(&Input::NONE, &mut Vec::new());
            for h in hands(&w) {
                let Some(old) = was.iter().find(|o| o.robot == h.robot) else {
                    continue;
                };
                let went = h.pos - old.pos;
                let even = (h.stride - old.stride).length() < 0.2;
                if h.make.mover != Mover::Legs || h.run < 1.0 || went.length() < 0.8 || !even {
                    continue;
                }
                for (a, b) in feet(&w, old).into_iter().zip(feet(&w, &h)) {
                    let moved = (b.0 - a.0).dot(went.normalized());
                    if a.1 <= 0.0 && b.1 <= 0.0 {
                        stood += 1;
                        assert!(moved.abs() < went.length() * 0.5, "a foot slid {moved}");
                    } else if a.1 > 0.15 && b.1 > 0.15 {
                        lifted += 1;
                        backward += u32::from(moved < 0.0);
                    }
                }
            }
        }
        assert!(stood > 200 && lifted > 200, "{stood} {lifted}");
        assert_eq!(backward, 0, "of {lifted} lifted ones");
    }
}
