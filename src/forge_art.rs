//! The robot bench as it stands on the farm, its page, and a robot's weld close up.

use crate::build_art::{self, COATS, built};
use crate::folk_art::cog;
use crate::forge::{CREW, MILL, SMITH, Told, WELD, WHO};
use crate::letters::{self, Face as Type};
use crate::mender::Knack;
use crate::parts::{Body, Make, Mover, PARTS, Part};
use crate::pen::{pal::*, *};
use crate::robot_art::{Kind, Pose};
use crate::talk::{pill, purse};
use crate::weld::Weld;
use crate::{Crop, World};
use engine::prelude::*;
use std::f32::consts::TAU;

const CARD: Rect = Rect::new(36.0, 24.0, 1208.0, 672.0);
pub const STAGE: Rect = Rect::new(62.0, 104.0, 300.0, 306.0);
const LEFT: f32 = 392.0;

/// Where each thing on the page is: the parts, the weld, the windmill, and the robots built.
pub fn place(i: u32) -> Rect {
    let tile = |row: u32, k: u32| {
        Rect::new(
            LEFT + k as f32 * 166.0,
            120.0 + row as f32 * 132.0,
            156.0,
            102.0,
        )
    };
    match i {
        0..3 => tile(0, i),
        3..7 => tile(1, i - 3),
        // six tools, a little closer together
        7..WELD => Rect::new(LEFT + (i - 7) as f32 * 138.5, 384.0, 132.0, 102.0),
        WELD => Rect::new(LEFT, 540.0, 398.0, 54.0),
        MILL => Rect::new(900.0, 176.0, 316.0, 46.0),
        SMITH => Rect::new(1060.0, 252.0, 156.0, 102.0),
        WHO => Rect::new(LEFT + 410.0, 540.0, 414.0, 54.0),
        _ => crew_place(i - CREW, 12),
    }
}

/// Where a robot stands in the row below: closer together from the thirteenth on.
fn crew_place(i: u32, n: u32) -> Rect {
    let step = (WIDE / n as f32).min(53.0);
    Rect::new(LEFT + i as f32 * step, 612.0, step - 3.0, 70.0)
}

/// How wide the row of robots is, and how many fit.
const WIDE: f32 = 668.0;
const FIT: u32 = 24;

/// How many places the row of robots has: the lights there are, or more if there are more robots.
fn crew_places(w: &World) -> u32 {
    let away = w.all_built() - w.crew().count();
    let n = w.crew().count() as u32;
    w.power().max((n + away as u32).min(FIT)).max(n)
}

impl World {
    /// Where something on the page of the bench is, with as many robots as there are.
    pub fn forge_place(&self, i: u32) -> Rect {
        match i.checked_sub(CREW) {
            Some(i) => crew_place(i, crew_places(self)),
            None => place(i),
        }
    }
}

pub fn done_pill() -> Rect {
    Rect::new(CARD.right() - 176.0, CARD.bottom() - 60.0, 150.0, 46.0)
}

fn chosen(p: &mut Pen, at: Rect, here: bool) {
    if here {
        p.fill(
            INK,
            &rr(at.x - 3.0, at.y - 3.0, at.w + 6.0, at.h + 6.0, 20.0),
        );
        p.fill(GOLD, &rr(at.x, at.y, at.w, at.h, 18.0));
    }
}

/// What it says under the parts: about whatever is chosen, or why something was not done.
fn told(w: &World) -> String {
    let draft = &w.forge.draft;
    if let Some(said) = draft.said {
        return match said {
            Told::NoLight if w.mill_costs().is_some() => {
                "Every light is taken. Put up a windmill, or take a robot apart.".into()
            }
            Told::NoLight => "Every light is taken. Take a robot apart to build another.".into(),
            Told::Short(1) => "You're one cog short.".into(),
            Told::Short(n) => format!("You're {n} cogs short. Favors, odd jobs and the stall pay."),
            Told::MillsUp => "No more windmills fit on that roof.".into(),
            Told::Sure => "Take it apart? You keep the parts. Once more if you're sure.".into(),
            Told::Apart => "All its parts are back in their drawers.".into(),
            Told::Below => {
                "It's off to the cave with the crew. Ring the bell to call it home.".into()
            }
            Told::NobodyWelds => "There's nobody here with a torch.".into(),
            Told::NotShown(knack) => shown(knack).into(),
            Told::LeftIt => format!("{} will weld it.", welder(w)),
            Told::TraysFull => format!("{} has enough to do for now.", welder(w)),
            Told::Metal(_) | Told::Fits | Told::ByItself => String::new(),
        };
    }
    if (w.pick as usize) < PARTS && Part::ALL[w.pick as usize] == Part::Tool(Kind::Mender) {
        return knows(w);
    }
    if (w.pick as usize) < PARTS {
        return Part::ALL[w.pick as usize].does(&w.tuning, draft.tool);
    }
    match w.pick {
        WELD if w.leaves_it() => {
            let waits = match w.forge.trays.len() {
                0 => String::new(),
                1 => " One waits already.".into(),
                n => format!(" {n} wait already."),
            };
            format!("{} welds it as well as your best.{waits}", welder(w))
        }
        WELD => "A clean weld goes longer between oilings.".into(),
        WHO => knows(w),
        SMITH => "Cut pieces of metal and weld them on robots or the tractor.".into(),
        MILL => "Each windmill gives light for one more robot.".into(),
        _ => robot_chosen(w).map_or_else(String::new, |r| {
            let tool = Part::Tool(r.kind).name().to_lowercase();
            let Some(make) = r.made else {
                return String::new();
            };
            format!(
                "{} with {}. The weld is {:.0}% clean.",
                Part::Body(make.body).name(),
                match (make.mover, r.kind) {
                    (Mover::Legs, _) => format!("hose legs and {}", an(r.kind, &tool)),
                    (mover, kind) => format!(
                        "a {} and {}",
                        Part::Mover(mover).name().to_lowercase(),
                        an(kind, &tool)
                    ),
                },
                make.clean * 100.0
            )
        }),
    }
}

/// What a robot with a torch can do, and how well.
fn knows(w: &World) -> String {
    let each = Knack::ALL.map(|knack| {
        if w.is_shown(knack) {
            format!("{} {:.0}%", knack.of(), w.best(knack) * 100.0)
        } else {
            format!("{} not yet", knack.of())
        }
    });
    format!("It welds as well as your own best: {}.", each.join(", "))
}

/// Who does the welding from here on: the farmer, or whoever has a torch.
pub(crate) fn who_welds(w: &World, p: &mut Pen, at: Rect, here: bool) {
    p.tag("who_welds", 0);
    chosen(p, at, here);
    let half = (at.w - 10.0) * 0.5;
    let name = welder(w);
    for (i, words) in ["You", name].into_iter().enumerate() {
        let on = (i == 1) == w.leaves_it();
        let x = at.x + 5.0 + i as f32 * half;
        p.sh1(
            if on { GOLD_L } else { GLOVE_S },
            if on { 2.6 } else { 1.6 },
            rr(x + 2.0, at.y + 6.0, half - 4.0, at.h - 12.0, 13.0),
        );
        let foot = vec2(x + 30.0, at.bottom() - 11.0);
        if i == 0 {
            p.glove(
                foot.x - 2.0,
                foot.y - 14.0,
                -0.4,
                0.95,
                false,
                Hand::Hold,
                GLOVE,
            );
        } else if let Some(r) = w.mender() {
            let pose = Pose {
                seed: r.id,
                ..Pose::STILL
            };
            crate::view::small_figure(p, r, foot, 31.0, &pose);
        }
        let ink = if on { INK } else { BROWN_S };
        let words = match i {
            // where there is little room the name has to do
            _ if at.w < 400.0 => words.to_string(),
            0 => "You weld".into(),
            _ => format!("{words} welds"),
        };
        letters::text(p.d, Type::Plain, x + 56.0, at.y + 35.0, 21.0, ink, &words);
    }
}

/// Whoever has a torch, by name.
pub(crate) fn welder(w: &World) -> &'static str {
    let make = w.mender().and_then(|r| r.made);
    make.map_or("Nobody", |make| make.name())
}

/// Why it cannot do a kind of weld yet.
pub(crate) fn shown(knack: Knack) -> &'static str {
    match knack {
        Knack::Crack => "It hasn't seen you close a crack well yet.",
        Knack::Joint => "It hasn't seen you weld a robot well yet. Do one yourself first.",
        Knack::Metal => "It hasn't seen you do metal well yet. Do a piece yourself first.",
    }
}

fn an(kind: Kind, tool: &str) -> String {
    match kind {
        Kind::Picker | Kind::Hauler => tool.to_string(),
        Kind::Oiler => format!("an {tool}"),
        _ => format!("a {tool}"),
    }
}

fn robot_chosen(w: &World) -> Option<&crate::Robot> {
    let id = w.chosen_robot()?;
    w.robots.iter().find(|r| r.id == id)
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let draft = &w.forge.draft;
    p.tag("bench", 0)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    letters::text(
        p.d,
        Type::Loud,
        CARD.x + 30.0,
        CARD.y + 54.0,
        34.0,
        INK,
        "The robot bench",
    );
    letters::text(
        p.d,
        Type::Plain,
        LEFT + 78.0,
        CARD.y + 52.0,
        21.0,
        BROWN_S,
        "Pick a body, a way to move and a tool. Then weld them.",
    );
    purse(
        &mut p,
        CARD.right() - 106.0,
        CARD.y + 54.0,
        24.0,
        INK,
        &w.town.cogs.to_string(),
    );
    let (make, kind, name) = match robot_chosen(w) {
        Some(r) => match r.made {
            Some(make) => (make, r.kind, make.name()),
            None => (draft.make(), draft.tool, "A new robot"),
        },
        None => (draft.make(), draft.tool, "A new robot"),
    };
    stage(w, &mut p, &make, kind);
    letters::centered(
        p.d,
        Type::Loud,
        STAGE.center().x,
        STAGE.bottom() + 32.0,
        24.0,
        INK,
        name,
    );
    gauges(w, &mut p, &make, kind);
    for (row, words) in ["Body", "Way to move", "Tool"].into_iter().enumerate() {
        let y = 112.0 + row as f32 * 132.0;
        letters::text(p.d, Type::Plain, LEFT + 4.0, y, 20.0, BROWN_S, words);
    }
    for part in Part::ALL {
        drawer(w, &mut p, part);
    }
    power(w, &mut p);
    if w.knows_metal() {
        crate::irons_art::way_in(w, &mut p, place(SMITH), w.pick == SMITH);
    }
    p.tag("told", 0);
    letters::text(p.d, Type::Plain, LEFT + 4.0, 520.0, 22.0, INK, &told(w));
    // the weld, and what it costs
    p.tag("weld_it", 0);
    let at = place(WELD);
    chosen(&mut p, at, w.pick == WELD);
    let costs = w.draft_costs();
    let can = costs <= w.town.cogs && w.lights_taken() < w.power() as usize;
    p.sh1(
        if can { LEAF } else { GLOVE_S },
        2.6,
        rr(at.x + 5.0, at.y + 5.0, at.w - 10.0, at.h - 10.0, 14.0),
    );
    let ink = if can { GLOVE } else { BROWN_S };
    letters::text(
        p.d,
        Type::Plain,
        at.x + 24.0,
        at.y + 36.0,
        25.0,
        ink,
        if w.leaves_it() {
            "Leave it to be welded"
        } else {
            "Weld it together"
        },
    );
    if costs > 0 {
        purse(
            &mut p,
            at.right() - 86.0,
            at.y + 36.0,
            22.0,
            ink,
            &costs.to_string(),
        );
    } else {
        letters::text(
            p.d,
            Type::Plain,
            at.right() - 74.0,
            at.y + 35.0,
            22.0,
            ink,
            "Free",
        );
    }
    let color = "{paint} Another color";
    if w.mender().is_some() {
        who_welds(w, &mut p, place(WHO), w.pick == WHO);
        let (x, y) = (STAGE.x + 14.0, STAGE.y + 28.0);
        letters::text(p.d, Type::Plain, x, y, 18.0, BROWN_S, color);
    } else {
        let (x, y) = (LEFT + 420.0, at.y + 35.0);
        letters::text(p.d, Type::Plain, x, y, 21.0, BROWN_S, color);
    }
    crew(w, &mut p);
    pill(&mut p, done_pill(), LEAF, "Done {b}");
}

/// The robot as it would be, going, and then at its work.
fn stage(w: &World, p: &mut Pen, make: &Make, kind: Kind) {
    p.tag("stage", 0);
    let sky = p.sh1(
        Color::hex(0xcfe3d6),
        2.8,
        rr(STAGE.x, STAGE.y, STAGE.w, STAGE.h, 20.0),
    );
    let y = STAGE.bottom() - 58.0;
    p.shade(
        GROUND,
        &sky,
        &rr(STAGE.x - 10.0, y - 14.0, STAGE.w + 20.0, 100.0, 0.0),
    );
    let clock = w.clock % 300;
    let works = clock >= 200;
    let secs = clock as f32 / 60.0;
    let speed = w.speed_on(make, false) / crate::view::SMALL;
    let k = (232.0 / build_art::tall(make)).min(3.3);
    let k = if kind == Kind::Picker && make.mover != Mover::Balloon {
        k * 0.88
    } else {
        k
    };
    let (rate, load) = (
        crate::robots::beat(*make, speed * crate::view::SMALL, 1.0),
        6,
    );
    let u = (clock.saturating_sub(200)) as f32 / 90.0;
    let crop = w.crops()[0];
    let carries = match kind {
        Kind::Picker => !works || u > 0.5,
        Kind::Hauler => !works,
        _ => false,
    };
    let c = STAGE.center().x - if works { 26.0 } else { 0.0 };
    // the ground goes by at its pace
    let gone = if works { 200.0 / 60.0 } else { secs } * speed * k;
    for i in 0..4 {
        let x = (i as f32 * 83.0 - gone).rem_euclid(332.0) - 16.0;
        let x = STAGE.x + x;
        if x > STAGE.x + 10.0 && x < STAGE.right() - 10.0 {
            p.fill(PATH, &ell(x, y + 16.0 + (i % 2) as f32 * 18.0, 9.0, 3.4));
        }
    }
    let pose = Pose {
        phase: secs * rate,
        moving: if works { 0.0 } else { 1.0 },
        stride: vec2(speed / rate, 0.0),
        work: if works && u < 1.0 { u.max(0.001) } else { 0.0 },
        away_job: kind == Kind::Hauler,
        load: carries.then_some((crop, load)),
        ..Pose::STILL
    };
    let pop = 1.0 + wobble(w.forge.draft.age as f32 / 30.0, 1.5) * 0.12;
    p.at(c, y + 6.0, 0.0, k * pop, k / pop, |p| {
        if works && kind == Kind::Oiler {
            // somebody to oil
            p.at(
                build_art::reach(make, kind) / crate::view::SMALL,
                0.0,
                0.0,
                -0.9,
                0.9,
                |p| {
                    crate::robot_art::robot(
                        p,
                        Kind::Waterer,
                        &Pose {
                            seed: 3,
                            ..Pose::STILL
                        },
                    )
                },
            );
        }
        built(p, make, kind, &pose);
    });
}

/// How much it holds, how fast it goes and how quick it works, against the most there is.
fn gauges(w: &World, p: &mut Pen, make: &Make, kind: Kind) {
    let k = &w.tuning;
    let room = k.holds(make, kind) as f32;
    // with a belly of metal the longest bar is longer
    let most = (k.body_room(Body::Barrel, kind).max(1) as f32).max(room);
    let fast = |make: &Make, beds| w.speed_on(make, beds) / (k.built_speed * 2.0);
    let rows = [
        ("Holds", room / most, room / most),
        ("Pace", fast(make, false), fast(make, true)),
        (
            "Work",
            w.hands_on(make) / (k.spring_chore * k.body_hands[0]).max(1.0),
            w.hands_on(make) / (k.spring_chore * k.body_hands[0]).max(1.0),
        ),
    ];
    p.tag("gauge", 0);
    for (i, (words, full, beds)) in rows.into_iter().enumerate() {
        let y = STAGE.bottom() + 50.0 + i as f32 * 32.0;
        letters::text(p.d, Type::Plain, STAGE.x + 8.0, y + 18.0, 20.0, INK, words);
        let (x, wide) = (STAGE.x + 86.0, 204.0);
        p.sh1(GLOVE_S, 1.8, rr(x, y, wide, 20.0, 8.0));
        let bar = |p: &mut Pen, full: f32, color| {
            p.fill(
                color,
                &rr(x, y, (wide * full.clamp(0.06, 1.0)).max(16.0), 20.0, 8.0),
            )
        };
        bar(p, full.max(beds), if full > beds { GOLD_L } else { LEAF });
        bar(p, beds.min(full), LEAF);
        if full > beds {
            letters::text(p.d, Type::Plain, x + 8.0, y + 16.0, 15.0, GLOVE, "in beds");
        }
    }
    let secs = w.lasts_for(make, kind);
    let words = match secs {
        None => "Never needs oil itself".to_string(),
        Some(secs) => {
            let minutes = (secs / 60.0).max(1.0);
            if w.chosen_robot().is_some() {
                format!("{minutes:.0} minutes between oilings")
            } else {
                format!("Up to {minutes:.0} minutes between oilings")
            }
        }
    };
    letters::text(
        p.d,
        Type::Plain,
        STAGE.x + 8.0,
        STAGE.bottom() + 166.0,
        20.0,
        BROWN_S,
        &words,
    );
}

fn drawer(w: &World, p: &mut Pen, part: Part) {
    let i = part.index() as u32;
    let (at, on) = (
        place(i),
        w.forge.draft.has(part) && w.chosen_robot().is_none(),
    );
    let here = w.pick == i;
    p.tag("part", i);
    chosen(p, at, here);
    p.sh1(
        if on { GOLD_L } else { GROUND_3 },
        2.0,
        rr(at.x + 5.0, at.y + 5.0, at.w - 10.0, at.h - 10.0, 14.0),
    );
    let hop = if here { bounce(p.t).abs() * 4.0 } else { 0.0 };
    let k = match part {
        Part::Body(_) => 1.36,
        Part::Mover(Mover::Balloon) => 0.94,
        Part::Mover(_) => 1.7,
        Part::Tool(_) => 1.24,
    };
    p.at(at.x + 50.0, at.y + 66.0 - hop, 0.0, k, k, |p| {
        build_art::part(p, part, w.forge.draft.coat)
    });
    letters::text(
        p.d,
        Type::Plain,
        at.x + 14.0,
        at.bottom() - 13.0,
        18.0,
        INK,
        part.name(),
    );
    let n = w.forge.drawers[i as usize];
    if n > 0 {
        let words = format!("x{n}");
        let wide = letters::width(Type::Loud, &words, 17.0);
        letters::text(
            p.d,
            Type::Loud,
            at.right() - 18.0 - wide,
            at.y + 30.0,
            17.0,
            LEAF,
            &words,
        );
    } else {
        let words = w.tuning.price_of(part).to_string();
        let wide = letters::width(Type::Loud, &words, 17.0);
        letters::text(
            p.d,
            Type::Loud,
            at.right() - 18.0 - wide,
            at.y + 30.0,
            17.0,
            BROWN,
            &words,
        );
        cog(p, at.right() - 32.0 - wide, at.y + 24.0, 0.2, 0.68);
    }
}

/// The lights: one for each robot there can be, lit for each there is, and the next windmill.
fn power(w: &World, p: &mut Pen) {
    let (all, used) = (w.power(), w.lights_taken() as u32);
    p.tag("power", 0);
    letters::text(p.d, Type::Plain, 904.0, 112.0, 20.0, BROWN_S, "Power");
    for i in 0..all {
        if all <= 8 {
            bulb(p, 918.0 + i as f32 * 36.0, 146.0, i < used);
            continue;
        }
        // smaller, in two rows, and closer together with the skybean's
        let row = if all <= 20 { 10 } else { 12 };
        let (x, y) = (
            914.0 + (i % row) as f32 * (300.0 / row as f32),
            136.0 + (i / row) as f32 * 25.0,
        );
        p.at(x, y, 0.0, 0.72, 0.72, |p| bulb(p, 0.0, 0.0, i < used));
    }
    let at = place(MILL);
    chosen(p, at, w.pick == MILL);
    let costs = w.mill_costs();
    p.sh1(
        if costs.is_some() { GROUND_3 } else { GLOVE_S },
        2.0,
        rr(at.x + 4.0, at.y + 4.0, at.w - 8.0, at.h - 8.0, 12.0),
    );
    p.at(at.x + 28.0, at.bottom() - 7.0, 0.0, 0.92, 0.92, |p| {
        build_art::mill(p, 0.4, 20.0)
    });
    letters::text(
        p.d,
        Type::Plain,
        at.x + 54.0,
        at.y + 31.0,
        20.0,
        if costs.is_some() { INK } else { BROWN_S },
        if costs.is_some() {
            "Add a windmill"
        } else {
            "The roof is full"
        },
    );
    if let Some(costs) = costs {
        purse(
            p,
            at.right() - 62.0,
            at.y + 31.0,
            20.0,
            if costs <= w.town.cogs { INK } else { BROWN },
            &costs.to_string(),
        );
    }
}

fn bulb(p: &mut Pen, x: f32, y: f32, lit: bool) {
    if lit {
        p.fill_a(FLAME, 0.3, &ell(x, y - 3.0, 16.0, 16.0));
    }
    p.sh1(STEEL, 1.6, rr(x - 5.0, y + 5.0, 10.0, 8.0, 2.4));
    p.sh1(
        if lit { FLAME_L } else { GLOVE_S },
        2.0,
        ell(x, y - 3.0, 9.6, 10.0),
    );
}

/// The robots built so far, for a look at them, another color, or to take one apart.
fn crew(w: &World, p: &mut Pen) {
    p.tag("crew", 0);
    let n = w.crew().count() as u32;
    letters::text(
        p.d,
        Type::Plain,
        STAGE.x + 8.0,
        656.0,
        20.0,
        BROWN_S,
        if n > 0 {
            "Robots you built"
        } else {
            "Yours will stand here"
        },
    );
    // those who stayed on other farms stand after the ones here, each before its own planet
    let away = w.away.iter().flat_map(|l| {
        let built = l.robots.iter().filter(|r| r.made.is_some());
        built.map(|r| (r, l.planet))
    });
    let away: Vec<_> = away.collect();
    for i in 0..crew_places(w) {
        let at = w.forge_place(CREW + i);
        let gone = i.checked_sub(n).and_then(|k| away.get(k as usize));
        let robot = w.crew().nth(i as usize).or(gone.map(|g| g.0));
        p.tag("crew", 1 + i);
        chosen(p, at, w.pick == CREW + i);
        p.sh1(
            if let Some(&(_, planet)) = gone {
                crate::view::land_of(planet).ground
            } else if robot.is_some() {
                Color::hex(0xcfe3d6)
            } else {
                GLOVE_S
            },
            1.8,
            rr(
                at.x + 4.0,
                at.y + 4.0,
                at.w - 8.0,
                at.h - 8.0,
                (at.w * 0.5 - 6.0).min(12.0),
            ),
        );
        let Some((r, make)) = robot.and_then(|r| Some((r, r.made?))) else {
            continue;
        };
        let k = (50.0 / build_art::tall(&make)).min(0.86) * (at.w / 40.0).min(1.0);
        let pose = Pose {
            seed: r.id,
            wear: r.wear,
            asks: !r.ordered,
            ..Pose::STILL
        };
        p.at(at.center().x, at.bottom() - 11.0, 0.0, k, k, |p| {
            built(p, &make, r.kind, &pose)
        });
    }
}

/// The bench on the farm. `state` is 0 while it is in its box, or 1 and its windmills.
pub fn bench(p: &mut Pen, state: u32) {
    if state == 0 {
        return boxed(p);
    }
    let mills = state - 1;
    p.shadow(0.0, 0.0, 74.0, 11.0);
    // two posts, and a roof of stripes
    for x in [-58.0, 58.0] {
        p.path(&[vec2(x, -2.0), vec2(x, -86.0)], 9.0, INK);
        p.path(&[vec2(x, -2.0), vec2(x, -86.0)], 4.6, WOOD_S);
    }
    p.sh1(WOOD_S, 2.2, rr(-56.0, -72.0, 112.0, 36.0, 2.0));
    // tools on the back wall
    p.at(-34.0, -46.0, 0.0, 0.72, 0.72, |p| {
        build_art::part(p, Part::Tool(Kind::Hauler), 0)
    });
    p.at(-6.0, -46.0, 0.0, 0.62, 0.62, |p| {
        build_art::part(p, Part::Tool(Kind::Planter), 0)
    });
    for i in 0..mills {
        let x = (i as f32 - (mills as f32 - 1.0) * 0.5) * 25.0;
        p.at(x, -92.0, 0.0, 1.0, 1.0, |p| {
            build_art::mill(p, i as f32, 20.0 + (i % 2) as f32 * 6.0)
        });
    }
    let roof = p.sh1(
        CREAM,
        2.8,
        poly(&[(-56.0, -98.0), (56.0, -98.0), (72.0, -76.0), (-72.0, -76.0)]),
    );
    for i in [0, 2, 4] {
        let (a, b) = (-56.0 + i as f32 * 22.4, -72.0 + i as f32 * 28.8);
        p.shade(
            RED,
            &roof,
            &poly(&[(a, -99.0), (a + 22.4, -99.0), (b + 28.8, -75.0), (b, -75.0)]),
        );
    }
    // the bench, and what lies on it
    for x in [-48.0, 48.0] {
        p.sh1(WOOD_S, 2.2, rr(x - 6.0, -32.0, 12.0, 32.0, 2.0));
    }
    p.at(40.0, 0.0, 0.0, 0.8, 0.8, |p| {
        p.sh1(TIRE, 2.0, ell(-22.0, -11.0, 11.0, 11.0));
        p.sh1(GOLD, 1.6, ell(-22.0, -11.0, 4.0, 4.0));
    });
    let top = p.sh1(WOOD, 2.6, rr(-68.0, -40.0, 136.0, 11.0, 4.0));
    p.shade(WOOD_S, &top, &rr(-70.0, -33.0, 140.0, 8.0, 0.0));
    let nod = trig::sin(p.t * 1.3) * 0.03;
    p.at(30.0, -40.0, nod, 0.84, 0.84, |p| {
        build_art::part(p, Part::Body(Body::Tin), 0)
    });
    p.at(-20.0, -40.0, 0.0, 0.8, 0.8, |p| {
        build_art::part(p, Part::Body(Body::Thimble), 1)
    });
    // a vise at the end
    p.sh1(STEEL, 2.0, rr(-62.0, -52.0, 20.0, 12.0, 3.0));
    p.sh1(STEEL_S, 1.8, rr(-56.0, -57.0, 7.0, 7.0, 2.0));
}

/// Still nailed shut, with somebody in it who would like to be put together.
fn boxed(p: &mut Pen) {
    p.shadow(0.0, 0.0, 56.0, 9.0);
    let knock = {
        let u = (p.t * 0.45).fract();
        if u < 0.25 {
            trig::sin(u * TAU * 12.0) * 0.02
        } else {
            0.0
        }
    };
    p.at(0.0, 0.0, knock, 1.0, 1.0, |p| {
        // a hand out of the top
        let wave = trig::sin(p.t * 3.2) * 4.0;
        p.hose((22.0, -58.0), (30.0 + wave, -88.0), 36.0, 1.0, 5.4, None);
        p.glove(
            30.0 + wave,
            -88.0,
            -1.4 + wave * 0.05,
            0.82,
            false,
            Hand::Open,
            GLOVE,
        );
        let case = p.sh1(WOOD, 2.8, rr(-48.0, -62.0, 96.0, 62.0, 4.0));
        p.shade(WOOD_S, &case, &rr(26.0, -70.0, 40.0, 90.0, 0.0));
        for y in [-42.0, -21.0] {
            p.path(&[vec2(-47.0, y), vec2(47.0, y)], 2.0, INK);
        }
        // eyes between two boards
        p.fill(INK, &rr(-22.0, -41.0, 40.0, 17.0, 5.0));
        let open = blink(p.t, 5);
        let look = (trig::sin(p.t * 0.8) * 0.8, 0.1);
        p.eye(-9.0, -32.5, 5.4, 6.6, look, open);
        p.eye(5.0, -32.5, 5.4, 6.6, look, open);
        for x in [-42.0, 42.0] {
            p.sh1(WOOD, 2.2, rr(x - 6.0, -64.0, 12.0, 65.0, 2.0));
            for y in [-56.0, -8.0] {
                p.fill(INK, &ell(x, y, 1.8, 1.8));
            }
        }
        p.sh1(CREAM, 1.8, rr(-30.0, -16.0, 44.0, 12.0, 2.0));
        cog(p, -20.0, -10.0, p.t * 0.0, 0.46);
        p.path(&[vec2(-10.0, -10.0), vec2(8.0, -10.0)], 2.0, INK);
    });
}

/// A robot's weld, close up: its body above the crack, and what it stands on below.
pub fn close_up(p: &mut Pen, k: &Weld, make: &Make) {
    let [color, shade, shine] = COATS[make.coat as usize % COATS.len()];
    let round = match make.body {
        Body::Thimble => 0.8,
        Body::Tin => 0.9,
        Body::Barrel => 1.06,
    };
    p.d.clear(WOOD);
    for (i, y) in [88.0, 262.0, 446.0, 624.0].into_iter().enumerate() {
        let x = i as f32 * 90.0;
        p.path(&[vec2(-20.0, y), vec2(1300.0, y + 6.0)], 6.0, WOOD_S);
        p.line(
            &[
                (x + 60.0, y + 60.0),
                (x + 160.0, y + 48.0),
                (x + 270.0, y + 62.0),
            ],
            5.0,
            WOOD_S,
        );
    }
    let joy = wobble(k.done as f32 / 70.0, 3.0) * if k.done > 0 { 1.0 } else { 0.0 };
    // what it stands on, under a collar of steel
    match make.mover {
        Mover::Legs => {
            for x in [-120.0, 120.0] {
                let leg = [
                    vec2(640.0 + x, 470.0),
                    vec2(640.0 + x * 1.25, 600.0),
                    vec2(640.0 + x, 760.0),
                ];
                let leg = spline(&spline(&leg));
                p.path(&leg, 64.0, INK);
                p.path(&leg, 14.0, HOSE_L);
            }
        }
        Mover::Wheel => {
            for x in [-150.0, 150.0] {
                p.path(
                    &[vec2(640.0 + x, 460.0), vec2(640.0 + x * 0.4, 740.0)],
                    42.0,
                    INK,
                );
            }
            p.sh1(TIRE, 8.0, ell_n(640.0, 760.0, 190.0, 190.0, 0.0, 60));
            p.sh1(GOLD, 7.0, ell_n(640.0, 760.0, 70.0, 70.0, 0.0, 40));
        }
        Mover::Spring => {
            let coil: Vec<Vec2> = (0..=5)
                .map(|i| {
                    let x = if i % 2 == 1 { 120.0 } else { -120.0 };
                    vec2(640.0 + x, 470.0 + i as f32 * 58.0)
                })
                .collect();
            p.path(&coil, 46.0, INK);
            p.path(&coil, 28.0, STEEL);
        }
        Mover::Balloon => {
            for x in [-120.0, 120.0] {
                let leg = spline(&spline(&[
                    vec2(640.0 + x, 470.0),
                    vec2(640.0 + x * 1.5, 540.0),
                    vec2(640.0 + x * 1.2, 640.0),
                ]));
                p.path(&leg, 44.0, INK);
                p.path(&leg, 10.0, HOSE_L);
                p.sh1(
                    BROWN,
                    8.0,
                    ell_n(640.0 + x * 1.2 + 16.0, 676.0, 74.0, 44.0, 0.0, 40),
                );
            }
        }
    }
    let collar = p.sh1(STEEL, 7.0, rr(388.0, 396.0, 504.0, 110.0, 34.0));
    p.shade(STEEL_S, &collar, &rr(380.0, 466.0, 520.0, 60.0, 0.0));
    for x in [440.0, 840.0] {
        p.sh1(GLOVE_S, 4.0, ell(x, 476.0, 11.0, 11.0));
    }
    // the body, right up out of the picture, down to the crack
    let w = 330.0 * round;
    let side = |f: f32| {
        let turns = [
            (w, -60.0),
            (w * 1.04, 110.0),
            (w * 1.0, 240.0),
            (w * 0.86, 330.0),
            (236.0, 384.0),
            (216.0, 404.0),
        ];
        // twice round, so a curve this large shows no corner
        spline(&spline(&turns.map(|(x, y)| vec2(640.0 + f * x, y))))
    };
    let mut out = side(1.0);
    out.extend(k.points.iter().rev().copied());
    out.extend(side(-1.0).into_iter().rev());
    let body = p.sh1(color, 8.0, out);
    p.shade(
        shade,
        &body,
        &rr(640.0 + w * 0.68, -80.0, 400.0, 600.0, 0.0),
    );
    let slip = trig::sin(p.t * 1.2) * 6.0 - joy * 10.0;
    p.line(
        &[
            (640.0 - w * 0.8 + slip, 60.0),
            (640.0 - w * 0.83 + slip, 150.0),
            (640.0 - w * 0.78 + slip, 240.0),
        ],
        20.0,
        shine,
    );
    // it holds its breath until it is whole
    if k.done > 0 {
        p.at(640.0, 236.0 - joy * 20.0, 0.0, 9.0, 9.0, |p| {
            p.grin(0.0, -1.0, 7.0, 1.8);
        });
    } else if k.on {
        let mouth = [vec2(600.0, 245.0), vec2(640.0, 231.0), vec2(680.0, 245.0)];
        p.path(&spline(&spline(&mouth)), 20.0, INK);
    } else {
        p.sh1(MOUTH, 13.0, ell_n(640.0, 245.0, 22.0, 13.0, 0.0, 40));
    }
}

/// Every mix there is of a body, a way to move and a tool: at work or going.
pub fn sheet(d: &mut DrawList, clock: u32, works: bool) {
    let mut p = Pen::new(d, (clock / 5) as f32 / 12.0);
    let k = &crate::Tuning::default();
    for (row, (body, mover)) in Body::ALL
        .into_iter()
        .flat_map(|body| Mover::ALL.map(|mover| (body, mover)))
        .enumerate()
    {
        for (col, kind) in Kind::ALL.into_iter().enumerate() {
            let make = Make {
                body,
                mover,
                coat: ((row + col) % COATS.len()) as u8,
                name: 0,
                clean: if col == 2 { 0.5 } else { 1.0 },
                irons: [0.0; 3],
            };
            let speed = k.built_speed * k.body_pace[body as usize] / crate::view::SMALL;
            let rate = crate::robots::beat(make, speed * crate::view::SMALL, 1.0);
            let u = (clock % 80) as f32 / 80.0;
            let half = row / 6;
            let x = 56.0 + col as f32 * 105.0 + half as f32 * 640.0;
            let y = 112.0 + (row % 6) as f32 * 118.0;
            let load = match kind {
                Kind::Picker => !works || u > 0.5,
                Kind::Hauler => !works,
                _ => false,
            };
            let pose = Pose {
                phase: clock as f32 / 60.0 * rate,
                moving: if works { 0.0 } else { 1.0 },
                stride: vec2(speed / rate, 0.0),
                work: if works { u.max(0.001) } else { 0.0 },
                away_job: kind == Kind::Hauler,
                load: load.then_some((Crop::Melon, 6)),
                seed: (row * 6 + col) as u32,
                ..Pose::STILL
            };
            p.tag("robot", (row * 6 + col) as u32)
                .at(x, y, 0.0, 0.94, 0.94, |p| built(p, &make, kind, &pose));
            if works {
                // where its work is
                let far = build_art::reach(&make, kind) / crate::view::SMALL * 0.94;
                p.fill(RED, &ell(x + far, y + 3.0, 2.6, 2.6));
            }
        }
    }
}

/// One mix, frame by frame, with a pebble that has to go by at the pace of the foot that stands.
pub fn frames(d: &mut DrawList, seed: u32) {
    let kind = |row: usize| Kind::ALL[(row + seed as usize) % 5];
    in_frames(d, seed, &kind, false);
}

/// One with a torch on every way to move, frame by frame: its walk, or a weld from end to end
/// with a dot where the seam is.
pub fn torches(d: &mut DrawList, welds: bool) {
    in_frames(d, 1, &|_| Kind::Mender, welds);
}

fn in_frames(d: &mut DrawList, seed: u32, tool: &dyn Fn(usize) -> Kind, welds: bool) {
    let k = &crate::Tuning::default();
    let bodies = Body::ALL;
    for row in 0..6 {
        let make = Make {
            body: bodies[row % 3],
            mover: if row < 3 {
                Mover::Legs
            } else {
                Mover::ALL[row - 2]
            },
            coat: row as u8,
            name: 0,
            clean: 1.0,
            irons: [0.0; 3],
        };
        let speed = k.built_speed * k.body_pace[make.body as usize] / crate::view::SMALL;
        let rate = crate::robots::beat(make, speed * crate::view::SMALL, 1.0);
        let lasts = if make.mover == Mover::Spring {
            1.0
        } else {
            TAU
        } / rate;
        for col in 0..12 {
            let secs = col as f32 / 12.0 * lasts;
            let mut p = Pen::new(d, secs + 0.02);
            let (x, y) = (70.0 + col as f32 * 104.0, 112.0 + row as f32 * 118.0);
            let pose = Pose {
                phase: secs * rate,
                moving: if welds { 0.0 } else { 1.0 },
                stride: vec2(speed / rate, 0.0),
                work: if welds { 0.02 + col as f32 / 12.5 } else { 0.0 },
                full: [0.3, 1.0][row % 2],
                seed,
                ..Pose::STILL
            };
            let kind = tool(row);
            p.at(x, y, 0.0, 0.94, 0.94, |p| {
                let gone = (secs * speed).rem_euclid(80.0);
                if !welds {
                    p.fill(RED, &ell(40.0 - gone, 4.0, 2.4, 1.8));
                }
                built(p, &make, kind, &pose);
                if welds {
                    let far = build_art::reach(&make, kind) / crate::view::SMALL;
                    let high = 4.0 + 40.0 * pose.full;
                    p.fill(RED, &ell(far, 3.0, 2.4, 1.8));
                    p.fill(RED, &ell(far, -high, 1.6, 1.6));
                }
            });
        }
    }
}
