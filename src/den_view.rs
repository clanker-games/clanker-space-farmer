//! A visit to the cave as it looks: `cave.rs` draws the cave, and this puts the visit into it,
//! with what flies about, what is written over it, and the round hole it opens and shuts by.

use crate::World;
use crate::cave::{self, Beast, Rig, Scene, iris};
use crate::cave_art::{self, Ore};
use crate::den::{BOLTS, Den, Job, Way, plan};
use crate::farm::Facing;
use crate::farmer_art::{Act, Farmer};
use crate::hud;
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::pest_art;
use crate::view::{VIEW, farmer_pose, speck};
use engine::prelude::*;

/// Dust in the dark, and in the light of the lamps.
const DUST: [Color; 2] = [Color::hex(0x78819a), Color::hex(0xd2bfa4)];

pub fn draw(w: &World, d: &mut DrawList) {
    let Some(den) = &w.den else { return };
    let t = (w.clock / 5) as f32 / 12.0;
    let hole = if den.outside() {
        crate::view::farm(w, d);
        let at = w.farmer.pos + vec2(0.0, -44.0);
        w.tuning.wrap.delta(w.cam, at) + VIEW * 0.5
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
    let plan = plan(w.planet);
    let lamps: Vec<f32> = if w.mine.cleared {
        (0..cave::spots(plan, "l").len())
            .map(|i| den.lamp(i))
            .collect()
    } else {
        Vec::new()
    };
    let works: Vec<Rig> = w
        .mine
        .works
        .iter()
        .map(|k| Rig {
            bolts: k.bolts,
            runs: k.runs(),
            full: k.glass / w.tuning.glass as f32,
            since: k.since,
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
    let scene = Scene {
        plan,
        pests: &pests,
        lamps: &lamps,
        works: &works,
        brute: den.foe.as_ref().map(|b| Beast {
            at: b.pos,
            act: b.act,
            u: b.u(),
            side: b.side,
            stride: b.stride,
            stung: b.stung,
        }),
        farmer: Some((
            den.pos,
            way,
            Farmer {
                lamp: true,
                // it waits outside
                basket: [0, 0],
                ..farmer_pose(w)
            },
        )),
        // for a while after a blow nothing more can happen, and it shows
        sore: den.safe > 0.0 && f.act != Act::Down && (w.clock / 5).is_multiple_of(2),
        cam,
        cleared: den.light(),
    };
    cave::draw(d, t, &scene);
    let mut p = Pen::new(d, t);
    let from = VIEW * 0.5 - cam;
    let dust = mix(DUST[0], DUST[1], den.light());
    p.tag("mote", 0);
    for fx in den.fx.iter().filter(|fx| fx.age >= 0.0) {
        let u = (fx.age / fx.life()).clamp(0.0, 1.0);
        speck(&mut p, fx.at + from, fx.mote, u, dust);
    }
    if den.way != Way::Here {
        return;
    }
    if let Some(foe) = &den.foe
        && foe.awake()
        && foe.fights()
    {
        let of = w.tuning.brute_hits[w.planet as usize % 2];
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

fn heart(p: &mut Pen, x: f32, y: f32, full: bool, size: f32) {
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
    if w.mine.cleared {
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
    let words = match w.job() {
        Job::Swing => Some("{a} Swing the wrench".to_string()),
        Job::Bolt(i) => {
            let left = BOLTS - w.mine.works[i as usize].bolts;
            Some(match left {
                BOLTS => "{a} Set up an extractor".into(),
                1 => "{a} One more turn".into(),
                _ => format!("{{a}} Bolt it down, {left} more turns"),
            })
        }
        Job::Empty(i) => {
            let (ore, _) = crate::ores(plan(w.planet))[i as usize];
            let n = w.mine.works[i as usize].glass.floor() as u32;
            Some(format!("{{a}} Take {}", ore.count(n)))
        }
        Job::Wait => Some("It's working".into()),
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
    p.tag("ore", 900)
        .sh1(CREAM, 3.0, rr(18.0, 18.0, 262.0, 150.0, 18.0));
    for (i, kind) in Ore::ALL.into_iter().enumerate() {
        let y = 28.0 + i as f32 * 46.0;
        let (n, want) = (w.mine.ore[i], w.tuning.boons[i]);
        let has = w.boon(kind);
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
            if has { LEAF } else { INK },
            kind.does(),
        );
        if has {
            crate::talk::tick(p, 262.0, y + 27.0);
            let words = kind.count(n);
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
}
