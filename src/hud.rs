//! What is written over the farm: the cargo, what is in hand, what A would do, and the planet.

use crate::crop_art::picked;
use crate::farm::{Chore, Stuck};
use crate::folk_art::Who;
use crate::letters::{self, Face};
use crate::life::{Part, Weekday, Where};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::robot_art::Kind;
use crate::town_art::House;
use crate::{Ask, Knack, LESSONS, News, World};
use engine::prelude::*;
use std::f32::consts::PI;

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    cargo(w, &mut p);
    asks(w, &mut p);
    tools(w, &mut p);
    // while the rocket comes down there is nothing to do but look
    let down = w.landing == 0;
    if down {
        does(w, &mut p);
    }
    // nobody sees the planet from a room
    if w.inside.is_none() {
        planet_at(w, &mut p, vec2(1190.0, 630.0), 62.0, false);
        hour(w, &mut p, vec2(1190.0, 630.0), 73.0);
    }
    warm(w, &mut p);
    crate::water_art::gauge(w, &mut p);
    crate::lamps_art::gauge(w, &mut p);
    crate::crew_page::chip(w, &mut p);
    if down {
        crate::pups_page::chip(w, &mut p);
        crate::stay::chip(w, &mut p);
    }
    if let Some((news, age)) = w.news.filter(|_| w.landing == 0) {
        banner(w, &mut p, news, age);
    } else if w.inside.is_none() && down {
        // what is asked of a new player is all out on the farm
        lesson(w, &mut p);
    }
}

fn cargo(w: &World, p: &mut Pen) {
    p.tag("cargo", 0)
        .sh1(CREAM, 3.0, rr(18.0, 18.0, 272.0, 126.0, 18.0));
    if w.has_flown() {
        // no more to fill: what there is to load, or to hand over, and what a planet still costs
        let next = w.closed().next().filter(|_| w.has_a_rocket_for_it());
        let lacks = next.and_then(|p| w.planet_price(p));
        let lacks = lacks.map(|n| n.saturating_sub(w.town.cogs));
        let saves = lacks.is_some();
        let words = match lacks {
            None => "In store by the rocket".to_string(),
            Some(0) => "Fly: you can open a planet".to_string(),
            Some(n) => format!("{n} more cogs open a planet"),
        };
        let crops = w.crops().iter().copied();
        let far = w.loadable().into_iter();
        let all = crops.chain(far.filter(|c| !c.grows_on(w.planet)));
        let all: Vec<_> = all.collect();
        // one row stands in the middle of the card, two fill it
        let (wide, step, size) = if all.len() > 6 {
            (4, 62.0, 16.0)
        } else {
            (3, 84.0, 18.0)
        };
        // and three, with a crop of every planet, lie closer
        let (top, high, k) = match all.len().div_ceil(wide) {
            0 | 1 => (76.0, 38.0, 0.72),
            2 => (58.0, 38.0, 0.72),
            _ => (49.0, 31.0, 0.62),
        };
        for (i, crop) in all.into_iter().enumerate() {
            let (x, y) = (
                40.0 + (i % wide) as f32 * step,
                top + (i / wide) as f32 * high,
            );
            p.at(x, y, 0.0, k, k, |p| picked(p, crop));
            let words = w.stored(crop).to_string();
            letters::text(p.d, Face::Loud, x + 15.0, y - 3.0, size, INK, &words);
        }
        letters::text(
            p.d,
            Face::Plain,
            34.0,
            130.0,
            19.0,
            if saves { RED } else { BROWN_S },
            &words,
        );
        return;
    }
    for (i, crop) in w.pair().into_iter().enumerate() {
        let y = 34.0 + i as f32 * 36.0;
        let (n, goal) = (w.cargo[crop], w.goal());
        p.at(40.0, y + 24.0, 0.0, 0.72, 0.72, |p| picked(p, crop));
        p.sh1(GLOVE_S, 2.0, rr(60.0, y, 122.0, 22.0, 9.0));
        let full = 122.0 * (n as f32 / goal as f32).min(1.0);
        if full > 6.0 {
            p.fill(
                if n >= goal { LEAF } else { crop.color() },
                &rr(60.0, y, full, 22.0, 9.0),
            );
        }
        letters::text(
            p.d,
            Face::Loud,
            192.0,
            y + 18.0,
            17.0,
            INK,
            &format!("{}/{goal}", n.min(goal)),
        );
    }
    let words = if w.full() {
        "The rocket is full".to_string()
    } else if w.woken() < 4 {
        let left = w.tuning.wakes[w.woken()].saturating_sub(w.cargo.sum());
        format!(
            "{left} more wake the {}",
            Kind::WOKEN[w.woken()].name().to_lowercase()
        )
    } else if !w.farmer.big_basket && w.farms() >= w.tuning.big_basket_at[0] {
        let left = w.tuning.big_basket_at[1].saturating_sub(w.cargo.sum());
        format!("{left} more earn a big basket")
    } else if !w.farmer.big_can && w.farms() >= w.tuning.big_can_at[0] {
        let left = w.tuning.big_can_at[1].saturating_sub(w.cargo.sum());
        format!("{left} more earn a big can")
    } else if !w.knows_then && w.farms() >= w.tuning.then_at[0] {
        let left = w.tuning.then_at[1].saturating_sub(w.cargo.sum());
        format!("{left} more teach robots a word")
    } else if let Some(next) = w.next_to_open() {
        format!("Full, it opens {}", w.name_of(next))
    } else if w.closed().next().is_some() {
        "Full, it can open a planet".to_string()
    } else {
        "Fill the rocket".to_string()
    };
    letters::text(p.d, Face::Plain, 34.0, 130.0, 19.0, BROWN_S, &words);
}

/// The asks under way, below the cargo, and the cogs in hand.
fn asks(w: &World, p: &mut Pen) {
    let open: Vec<Ask> = w.open_asks().collect();
    let job = w.town.board.taken;
    if !open.is_empty() || job.is_some() {
        // the newest few; the notebook has them all
        let shown = open.len().min(if job.is_some() { 3 } else { 4 });
        let lines = shown + usize::from(job.is_some());
        let high = 14.0 + lines as f32 * 30.0;
        p.tag("asks", 0)
            .sh1(CREAM, 3.0, rr(18.0, 156.0, 272.0, high, 16.0));
        for (i, &ask) in open.iter().rev().take(shown).enumerate() {
            let y = 163.0 + i as f32 * 30.0;
            let ready = w.ready(ask);
            p.sh1(ask.card().who.color(), 1.8, ell(38.0, y + 15.0, 7.0, 7.0));
            letters::text(
                p.d,
                Face::Plain,
                54.0,
                y + 21.0,
                18.0,
                if ready { LEAF } else { INK },
                ask.card().short,
            );
            let (n, of) = w.progress(ask);
            if ready {
                crate::talk::tick(p, 268.0, y + 15.0);
            } else if of > 1 {
                let words = format!("{n}/{of}");
                let wide = letters::width(Face::Loud, &words, 15.0);
                letters::text(p.d, Face::Loud, 280.0 - wide, y + 20.0, 15.0, INK, &words);
            }
        }
    }
    if let Some(job) = job {
        // the board's job comes last, with a pin for its dot
        let y = 163.0 + open.len().min(3) as f32 * 30.0;
        let notice = job.notice();
        p.tag("job", 0)
            .path(&[vec2(38.0, y + 15.0), vec2(38.0, y + 24.0)], 3.0, INK);
        p.sh1(GOLD, 1.8, ell(38.0, y + 12.0, 6.0, 6.0));
        letters::text(p.d, Face::Plain, 54.0, y + 21.0, 18.0, INK, notice.short);
        if notice.of > 1 {
            let words = format!("{}/{}", w.town.board.n, notice.of);
            let wide = letters::width(Face::Loud, &words, 15.0);
            letters::text(p.d, Face::Loud, 280.0 - wide, y + 20.0, 15.0, INK, &words);
        }
    }
    let known = w.town.met.iter().any(|&met| met != 0);
    if known || w.town.cogs > 0 {
        let mine = w.town.cogs.to_string();
        let wide = letters::width(Face::Loud, &mine, 21.0) + 48.0;
        let notes = letters::width(Face::Plain, "{notes}", 17.0);
        p.tag("purse", 0)
            .sh1(CREAM, 3.0, rr(18.0, 574.0, wide + notes + 48.0, 42.0, 15.0));
        crate::talk::purse(p, 38.0, 603.0, 21.0, INK, &mine);
        // the notebook, and its button
        let x = 18.0 + wide;
        p.sh1(RED_L, 2.0, rr(x + 4.0, 583.0, 20.0, 24.0, 3.0));
        for k in 0..3 {
            let y = 589.0 + k as f32 * 5.6;
            p.path(&[vec2(x + 9.0, y), vec2(x + 19.0, y)], 1.8, INK);
        }
        letters::text(p.d, Face::Plain, x + 32.0, 601.0, 17.0, INK, "{notes}");
    }
}

/// How much is left of a warm pie, beside the tools.
fn warm(w: &World, p: &mut Pen) {
    let left = w.town.warm / w.tuning.pie_lasts;
    if left <= 0.0 {
        return;
    }
    let x = 18.0 + tools_width(w.farmer.big_basket) + 14.0;
    p.tag("warm", 0)
        .sh1(CREAM, 3.0, rr(x, 640.0, 66.0, 62.0, 16.0));
    p.at(x + 33.0, 682.0, 0.0, 0.62, 0.62, |p| {
        crate::room_art::pie(p, 0)
    });
    p.fill(GLOVE_S, &rr(x + 9.0, 689.0, 48.0, 6.0, 3.0));
    p.fill(GOLD, &rr(x + 9.0, 689.0, (48.0 * left).max(3.0), 6.0, 3.0));
}

/// Two numbers of two digits want more room.
fn tools_width(big_basket: bool) -> f32 {
    if big_basket { 366.0 } else { 330.0 }
}

/// The seed, the can and the basket.
fn tools(w: &World, p: &mut Pen) {
    let f = &w.farmer;
    let wide = tools_width(f.big_basket);
    p.tag("tools", 0)
        .sh1(CREAM, 3.0, rr(18.0, 626.0, wide, 76.0, 18.0));
    p.sh1(GOLD_L, 2.0, rr(28.0, 634.0, 88.0, 60.0, 12.0));
    p.at(60.0, 684.0, 0.0, 0.95, 0.95, |p| {
        crate::lab_art::seed_in_hand(p, f.seed, w.in_hand())
    });
    // in a room the button leads out, and no seed is wanted
    if w.inside.is_none() {
        letters::text(p.d, Face::Plain, 88.0, 670.0, 17.0, INK, "{b}");
    }
    // the can, and how much is in it
    let tin = if f.big_can { GOLD } else { TEAL };
    p.at(146.0, 680.0, 0.0, 1.0, 1.0, |p| {
        p.line(&[(12.0, -8.0), (22.0, -20.0)], 7.0, INK);
        p.line(&[(12.0, -8.0), (22.0, -20.0)], 3.0, tin);
        p.sh1(tin, 2.0, rr(-14.0, -24.0, 28.0, 26.0, 6.0));
        p.line(&[(-12.0, -25.0), (0.0, -34.0), (12.0, -25.0)], 4.0, INK);
    });
    // more drops than two rows of three hold are smaller, in three rows
    let room = w.can_room();
    let (per_row, dx, dy, top, k) = if room > 6 {
        let per_row = room.div_ceil(3);
        (per_row, 39.0 / (per_row - 1) as f32, 18.0, 648.0, 0.75)
    } else {
        (3, 17.0, 24.0, 652.0, 1.0)
    };
    for i in 0..room {
        let (x, y) = (
            184.0 + (i % per_row) as f32 * dx,
            top + (i / per_row) as f32 * dy,
        );
        let drop = blob(
            &[
                (x, y - 11.0 * k),
                (x + 6.0 * k, y + k),
                (x, y + 7.0 * k),
                (x - 6.0 * k, y + k),
            ],
            0.18,
        );
        if i < f.can {
            p.sh1(WATER, 1.8, drop)
        } else {
            p.sh1(GLOVE_S, 1.4, drop)
        };
    }
    p.at(262.0, 682.0, 0.0, 0.95, 0.95, |p| {
        p.sh1(
            if f.big_basket { GOLD } else { WOOD },
            2.0,
            poly(&[(-20.0, -20.0), (20.0, -20.0), (15.0, 0.0), (-15.0, 0.0)]),
        );
        p.line(&[(-20.0, -20.0), (20.0, -20.0)], 5.0, INK);
        p.line(&[(-20.0, -20.0), (20.0, -20.0)], 2.0, GOLD_L);
    });
    let color = if f.carries() >= w.basket_room() {
        RED
    } else {
        INK
    };
    letters::text(
        p.d,
        Face::Loud,
        290.0,
        676.0,
        20.0,
        color,
        &format!("{}/{}", f.carries(), w.basket_room()),
    );
}

/// When a box the rocket opens does open.
fn opens(w: &World, [farm, crops]: [u32; 2]) -> String {
    let nth = ["first", "second", "third", "fourth", "fifth"];
    if w.farms() >= farm {
        format!("at {crops} crops in the rocket")
    } else {
        let nth = nth.get(farm as usize - 1).unwrap_or(&"next");
        format!("on the {nth} planet you farm")
    }
}

/// What the buttons do, here and now.
fn does(w: &World, p: &mut Pen) {
    let crate_name = |c: u32| if c == 0 { "red" } else { "blue" };
    let words = if w.farmer.driving {
        crate::fields_art::drives(w)
    } else if w.sits() {
        "{a} Get up".to_string()
    } else {
        match w.chore() {
            Ok(Chore::Pick(_)) => "{a} Pick".into(),
            Ok(Chore::Plant(_)) => format!("{{a}} Plant {}", w.in_hand().name(w.farmer.seed)),
            Ok(Chore::Lab) => "{a} Use the biology table".into(),
            Err(Some(Stuck::Shut(at))) => {
                format!("Something in there blinks. It opens {}", opens(w, at))
            }
            Ok(Chore::Forge) => "{a} Build a robot".into(),
            Ok(Chore::Sew) => "{a} Lay the patches as you like".into(),
            Ok(Chore::Ring) => {
                if w.crew.out.is_some() {
                    "{a} See how your crew is doing".into()
                } else {
                    "{a} Send robots into the cave".into()
                }
            }
            Err(Some(Stuck::NoCrew)) => {
                "A bell to call a cave crew with. Build a robot first".into()
            }
            Err(Some(Stuck::Nailed(at))) => {
                format!("Something in there clanks. It opens {}", opens(w, at))
            }
            Ok(Chore::Water(_)) => "{a} Water".into(),
            Ok(Chore::Fill(_)) => "{a} Fill your can".into(),
            Ok(Chore::Hose(from)) => {
                if from == crate::water::TOWER {
                    "{a} Take the hose".into()
                } else {
                    "{a} Lead a hose on from this tap".into()
                }
            }
            Ok(Chore::Lay(_)) => "{a} Hook up this row".into(),
            Ok(Chore::Coil) => "Walk it to a tap    {a} Put it back".into(),
            Ok(Chore::Wheel(n)) => format!("{{a}} A larger wheel for the pump: {n} cogs"),
            Err(Some(Stuck::Hosing)) => "Walk the hose to a tap    {b} Let go of it".into(),
            Err(Some(Stuck::TowerDry)) => "The tower is dry. The well never is".into(),
            Ok(Chore::Unhook) => "{a} Take a lamp".into(),
            Ok(Chore::Lift(_)) => "{a} Pick up this lamp".into(),
            Ok(Chore::Stand) => "{a} Stand it here    {b} Send it strolling".into(),
            Ok(Chore::Hang) => "{a} Hang it back on the rack".into(),
            Ok(Chore::MoreLamp(n)) => format!("{{a}} One more lamp: {n} cogs"),
            Ok(Chore::Lens(n)) => format!("{{a}} A larger lens for the lighthouse: {n} cogs"),
            Err(Some(Stuck::NoStand)) => "No room for a lamp here. Try beside a row".into(),
            Err(Some(Stuck::AllLamps)) => "Every lamp there is, and all of them out".into(),
            Ok(Chore::PlantBean) => "{a} Plant the bean".into(),
            Ok(Chore::Bean) => {
                let (n, of) = w.bean_had();
                format!("{{a}} Feed the skybean: {n} of {of}")
            }
            Ok(Chore::Hoop) => "{a} Weld its next hoop on".into(),
            Ok(Chore::Flower) => "{a} Look at the flower".into(),
            Err(Some(Stuck::BarePlot)) => {
                "A plot for something big. They say it comes to whoever has seen every planet"
                    .into()
            }
            Err(Some(Stuck::BestLens)) => "The largest lens there is. It sees everything".into(),
            Err(Some(Stuck::Asleep)) => "It's asleep. It wants light to grow by".into(),
            Err(Some(Stuck::BestWheel)) => "The largest wheel there is, and going round".into(),
            Ok(Chore::Tip) => "{a} Tip it into the rocket".into(),
            Ok(Chore::Drop(c)) => format!("{{a}} Put it in the {} crate", crate_name(c)),
            Ok(Chore::Take(c)) => format!("{{a}} Take from the {} crate", crate_name(c)),
            Ok(Chore::Weld) => "{a} Weld the crack".into(),
            Ok(Chore::Drive) => "{a} Climb on".into(),
            Ok(Chore::Oil(_)) => "{a} Oil this worn robot".into(),
            Ok(Chore::Launch) => "{a} Climb in and launch".into(),
            Ok(Chore::Fly) => "{a} Fly to another planet".into(),
            Ok(Chore::Routes) => "{a} Tell your rocket pups where to fly".into(),
            Ok(Chore::Talk(who)) => {
                let brings = w.letter_for(who)
                    || w.open_ask(who).is_some_and(|ask| {
                        w.ready(ask)
                            || matches!(ask.card().need, crate::asks::Need::Crops(_))
                                && w.has_some(ask)
                            || matches!(ask.card().need, crate::asks::Need::Quirky(_))
                                && w.farmer.odds.all() > 0
                    });
                if w.letter_for(who) {
                    format!("{{a}} Give {} the letter", who.name())
                } else if brings {
                    format!("{{a}} Show {}", who.name())
                } else {
                    format!("{{a}} Talk to {}", who.name())
                }
            }
            Ok(Chore::Touch(i)) => format!(
                "{{a}} {}",
                crate::decorate::touches(&w.laid_out()[i as usize])
            ),
            Ok(Chore::Shop) => {
                if w.planet == 0 {
                    "{a} Look at Burr's shelf".into()
                } else {
                    "{a} Look in Burr's book".into()
                }
            }
            Ok(Chore::GoIn(house)) => format!("{{a}} Go in {}", house.whose()),
            Ok(Chore::Use(house)) => format!("{{a}} {}", uses(w, house)),
            Ok(Chore::Stall) => "{a} Trade at the stall".into(),
            Ok(Chore::Board) => "{a} Read the notice board".into(),
            Ok(Chore::Mail) => match w.town.life.post.waiting.len() {
                0 => "{a} Read your old letters".into(),
                1 => "{a} Open your letter".into(),
                n => format!("{{a}} Open your {n} letters"),
            },
            Ok(Chore::Join) => joins(w).into(),
            Err(Some(Stuck::NoFilling)) => {
                let [one, two] = w.pair().map(crate::Crop::plural);
                let n = w.tuning.pie_crops;
                format!("A pie takes {n} {one} and {n} {two}")
            }
            Err(Some(Stuck::NoBox)) => "Your box of decorations hasn't come yet".into(),
            Err(Some(Stuck::NoPan)) => "Every pan is mended for now".into(),
            Err(Some(Stuck::NothingToSend)) => "Nothing picked to mail".into(),
            Err(Some(Stuck::NoRobots)) => "Four dials, and no robots here".into(),
            Err(Some(Stuck::NoneWorn)) => "Every robot runs sweetly".into(),
            Err(Some(Stuck::Cogs(n))) => format!(
                "It costs {n} {}, and you have {}",
                if n == 1 { "cog" } else { "cogs" },
                w.town.cogs
            ),
            Err(None) if w.at_home() => "{b} Go out    {decorate} Decorate".into(),
            Err(None) if w.inside.is_some() => "{b} Go out".into(),
            Ok(Chore::Enter) => {
                if w.mine.cleared {
                    "{a} Go down to your extractors".into()
                } else {
                    "{a} Go into the cave".into()
                }
            }
            Err(Some(Stuck::NoWrench)) => {
                "It growls! Weld the tractor first, and bring the wrench".into()
            }
            Err(Some(Stuck::CanEmpty)) => "Your can is empty".into(),
            Err(Some(Stuck::BasketFull)) => "Your basket is full".into(),
            Err(Some(Stuck::CrateFull)) => "This crate is full".into(),
            Err(Some(Stuck::Growing)) => "Growing".into(),
            Err(None) => match (w.robots.is_empty(), w.can_decorate()) {
                (true, false) => return,
                (true, true) => "{decorate} Decorate".into(),
                (false, false) => "{start} Orders".into(),
                (false, true) => "{start} Orders    {decorate} Decorate".into(),
            },
        }
    };
    // under the middle of the room, or of the farm
    pill(p, if w.inside.is_some() { 787.0 } else { 640.0 }, &words);
    crate::fields_art::count(w, p);
}

/// What the place kept for the farmer is for.
fn joins(w: &World) -> &'static str {
    match w.weekday() {
        Weekday::Bunday => "{a} Sit down for the story",
        Weekday::Tunesday => "{a} Join the dance",
        Weekday::Weldsday => "{a} Hold the lamp for a bit",
        Weekday::Thirstday if w.birthday().is_some() => "{a} Have some cake",
        Weekday::Thirstday if w.planet == DRY => "{a} Sit down to the picnic",
        Weekday::Thirstday => "{a} Dip your feet in",
        Weekday::Fryday => "{a} Sit down to supper",
        Weekday::Snoozeday => "{a} Sit down with everybody",
        Weekday::Starday => "{a} Look up with everybody",
    }
}

/// The line at the foot of the picture, about `x`.
pub fn pill(p: &mut Pen, x: f32, words: &str) {
    let width = letters::width(Face::Plain, words, 26.0) + 44.0;
    p.tag("does", 0)
        .sh1(CREAM, 3.0, rr(x - width / 2.0, 652.0, width, 48.0, 16.0));
    letters::centered(p.d, Face::Plain, x, 685.0, 26.0, INK, words);
}

/// What the thing in a house would do, and what it costs.
fn uses(w: &World, house: House) -> String {
    let k = &w.tuning;
    match house {
        House::Pies => match w.filling() {
            Some(quirk) => format!("Bake a {} pie, and see what it does", quirk.name()),
            None => format!(
                "Bake a pie: chores go quicker for {:.0} seconds",
                k.pie_lasts
            ),
        },
        House::Tools => format!("Mend a pan, for up to {} cogs", k.pan_pay),
        House::Post => {
            let n = w.farmer.carries() + w.crates.iter().map(crate::Crops::sum).sum::<u32>();
            format!("Mail all {n} crops to the rocket: {} cog", k.postage)
        }
        House::Boiler => format!("Oil every robot: {} cogs", k.oil_all),
        House::Home => "Decorate your room".into(),
        House::Melon | House::Stop => "Look in the dressing-up trunk".into(),
    }
}

fn lesson(w: &World, p: &mut Pen) {
    if let Some(now) = w.lessons.now(LESSONS) {
        asked(p, &now);
    }
}

/// A lesson's line, over the picture.
pub fn asked(p: &mut Pen, now: &engine::lessons::Now<World>) {
    let words = now.step.text;
    let width = letters::width(Face::Plain, words, 26.0) + 52.0;
    // it drops in from above
    let y = 24.0 - 80.0 * (1.0 - (now.age as f32 / 14.0).min(1.0));
    let x = (292.0 + (1262.0 - 292.0) / 2.0) - width / 2.0;
    p.tag("lesson", 0)
        .sh1(GOLD_L, 3.0, rr(x, y, width, 52.0, 18.0));
    letters::text(p.d, Face::Plain, x + 26.0, y + 35.0, 26.0, INK, words);
}

/// What the robots who stayed have to tell.
pub fn while_away(planet: u32, came: crate::Crops, cogs: u32, robots: u32) -> String {
    let [one, two] = crate::Crop::pair(planet).map(crate::Crop::plural);
    let who = if robots == 1 {
        "The robot who stayed"
    } else {
        "The robots who stayed"
    };
    // cogs are for pans, and only a robot with a torch mends those
    let also = |rest: &str| match cogs {
        0 => format!("{rest}."),
        1 => format!("{rest}, and a cog for a pan."),
        n => format!("{rest}, and {n} cogs for pans."),
    };
    // ten kinds are too many to tell one by one
    if planet == YOURS && !came.is_none() {
        return also(&format!("{who} brought in {} crops", came.sum()));
    }
    match came.of(planet) {
        [0, 0] if cogs > 0 => format!("{who} earned {cogs} cogs with pans."),
        [0, 0] => format!("{who} brought in nothing yet."),
        [n, 0] => also(&format!("{who} brought in {n} {one}")),
        [0, n] => also(&format!("{who} brought in {n} {two}")),
        [n, m] => also(&format!("{who} brought in {n} {one} and {m} {two}")),
    }
}

/// What there is to say of a planet in one line.
pub(crate) fn planet_says(planet: u32) -> &'static str {
    match planet {
        0 => "The old street, and the first field you ever plowed.",
        1 => "Soft moss, bells on poles, and nobody in a hurry.",
        DRY => "Baked hard and red. One well, one pump, and a lot of hose.",
        DARK => "Always bedtime. Crops grow by lamplight, and the rest sleep.",
        YOURS => "All of it yours. No beds, no stakes. Plow wherever you like.",
        _ => "The big one. Town is down the road, past the windmill.",
    }
}

pub fn banner(w: &World, p: &mut Pen, news: News, age: u32) {
    let k = (age as f32 / 12.0)
        .min(1.0)
        .min((crate::NEWS - age.min(crate::NEWS)) as f32 / 12.0);
    let y = 150.0 - 190.0 * (1.0 - k);
    let back = match news {
        News::Back {
            planet,
            came,
            cogs,
            robots,
        } => while_away(planet, came, cogs, robots),
        _ => String::new(),
    };
    let (big, small) = match news {
        News::Back { planet, .. } => (format!("Home on {}", w.name_of(planet)), back.as_str()),
        News::FullAfar(planet) => (
            format!("{}'s rocket is full!", w.name_of(planet)),
            "The robots there filled it by themselves. Go and fly it.",
        ),
        News::At(planet) => (w.name_of(planet).to_string(), planet_says(planet)),
        News::Pup(n) => (
            if n == 1 {
                "Your rocket has a pup!".into()
            } else {
                "Another rocket pup!".into()
            },
            "It carries crops from planet to planet by itself.",
        ),
        News::NewGround(planet) => (
            format!("{}'s ground, on {}!", w.name_of(planet), w.name_of(YOURS)),
            "Yours to lay on any patch now, at the sewing machine.",
        ),
        News::QuiltWhole => (
            "Not a bare patch left!".into(),
            "Everything on the whole planet is as you made it.",
        ),
        News::BeanCame => (
            "A parcel for the farm!".into(),
            "One bean, as big as a melon. There's a plot for it past the lens table.",
        ),
        News::BeanPlanted => (
            "In it goes!".into(),
            "It's hungry already, and it wants some of every crop there is.",
        ),
        News::BeanFull => (
            "The skybean is full!".into(),
            match w.mender() {
                Some(r) if r.trip.is_none() && w.is_shown(Knack::Crack) => {
                    "It needs a hoop to grow in. Weld it on, or leave it to the torch."
                }
                _ => "It needs a hoop to grow in. Go and weld it on.",
            },
        ),
        News::BeanGrew(n) => {
            let (big, small) = crate::bean_page::grew(n);
            (big.to_string(), small)
        }
        News::Day(day) => {
            let day = Weekday::of(day);
            (day.name().to_string(), w.plan_of(day))
        }
        News::Evening(day) => {
            let (big, small) = match day.call() {
                _ if let Some(who) = w.birthday() => (
                    match who {
                        Who::Crumb => "Happy birthday, Auntie Crumb!",
                        Who::Burr => "Happy birthday, Burr!",
                        Who::Dash => "Happy birthday, Dash!",
                        Who::Gasket => "Happy birthday, Gasket!",
                        Who::Blip => "Happy birthday, Blip!",
                    },
                    "There is cake by the water, and a plate for you.",
                ),
                _ if day == Weekday::Snoozeday => (
                    "Knock, knock!",
                    "Everybody is over at yours, sitting on things.",
                ),
                Some(_) if day == Weekday::Thirstday && w.planet == DRY => (
                    "Picnic!",
                    if w.lake() < 1.0 {
                        "Everybody is off to the lake. It is quite empty."
                    } else {
                        "Everybody is off to the lake. It is quite full!"
                    },
                ),
                Some(_) if day == Weekday::Weldsday && w.is_unveiled() => {
                    ("Rub, rub, rub!", "Burr is out with the polish.")
                }
                call => call.unwrap_or(("Evening", "")),
            };
            (big.to_string(), small)
        }
        News::Joined(day) => {
            let (big, small) = match day {
                Weekday::Bunday => (
                    "What a story!",
                    "The bun was warm, too. Your gloves feel it.",
                ),
                Weekday::Tunesday => ("What a dance!", "Nobody counted the steps. Nobody could."),
                Weekday::Weldsday if w.is_unveiled() => {
                    ("What a shine!", "You can see your face in your face.")
                }
                Weekday::Weldsday => ("Steady hands!", "Nobody says what it is. Yet."),
                Weekday::Thirstday if w.birthday().is_some() => {
                    ("Hip, hip!", "You got the piece with the star on it.")
                }
                Weekday::Thirstday if w.planet == DRY => (
                    "Lovely and dry!",
                    "Everybody shared their water. Your can is full.",
                ),
                Weekday::Thirstday => ("Lovely and cool!", "And your can is full again."),
                Weekday::Fryday => (
                    "What a supper!",
                    "Warm pie for afters. Your gloves go quicker.",
                ),
                Weekday::Starday => ("There goes one!", "Whatever falls is yours to keep."),
                Weekday::Snoozeday => (
                    "What a nice place!",
                    "And they brought you something for it.",
                ),
            };
            (big.to_string(), small)
        }
        News::Kept(find) => (find.name().to_string(), find.says()),
        News::Post(n) => (
            "You've got mail!".into(),
            if n == 1 {
                "One letter, in the box by the rocket."
            } else {
                "In the box by the rocket."
            },
        ),
        News::LentAHand(who) => (
            format!("Thank you, {}!", who.name()),
            match who {
                Who::Crumb => "A warm pie, just for passing by.",
                Who::Burr => "The tractor is good and tight.",
                Who::Dash => "Your crates are on their way to the rocket.",
                Who::Gasket => "Every robot is oiled.",
                Who::Blip => "The Boss of Water has been round your fields.",
            },
        ),
        News::Closer(who) => {
            let level = w.town.life.bond(who).level;
            (
                format!(
                    "{} is {}!",
                    who.name(),
                    [
                        "a neighbor now",
                        "a neighbor now",
                        "a friend now",
                        "a good friend",
                        "an old friend",
                    ][level.min(4) as usize]
                ),
                match level {
                    1 => "They will drop by the farm, now and then.",
                    2 => "There is something for you in your pocket.",
                    3 => "They will lend a hand when they drop by.",
                    _ => "For good, and for always.",
                },
            )
        }
        News::Unveiled => (
            "The sheet is off!".into(),
            "Burr's secret is a secret no more.",
        ),
        News::Woke(kind) => (
            format!("The {} woke up!", kind.name().to_lowercase()),
            match kind {
                Kind::Waterer => "It waters what it is told to.",
                Kind::Picker => "It picks into a crate.",
                Kind::Planter => "It plants every empty tile.",
                Kind::Hauler => "It flies crates to the rocket.",
                Kind::Oiler => "It oils the others.",
                Kind::Mender => "It welds, as well as you do.",
            },
        ),
        News::FirstBox => (
            "Make it yours!".into(),
            "A box of things for your farm. Press {decorate} to decorate.",
        ),
        News::GotPiece { piece, n } => (
            if n > 1 {
                format!("{} x{n}!", piece.card().name)
            } else {
                format!("{}!", piece.card().name)
            },
            if w.scene == crate::Scene::Decorate {
                "It's in your box."
            } else {
                "It's in your box. Press {decorate} to place it."
            },
        ),
        News::BigCan => (
            "A bigger watering can!".into(),
            "It waters twice as much before it runs dry.",
        ),
        News::AllPiped => (
            "Every row has water!".into(),
            "Put the can down. The pump does the rest.",
        ),
        News::Wheeled(n) => (
            if n > 2 {
                "The largest wheel there is!".into()
            } else {
                "A larger wheel!".into()
            },
            "The pump lifts more, and more rows can drink.",
        ),
        News::Lensed(n) => (
            if n as usize + 1 < crate::LENSES {
                "A larger lens!".into()
            } else {
                "The largest lens there is!".into()
            },
            "The lighthouse sees further, and more crops wake as it does.",
        ),
        News::AllAwake => (
            "Everything is awake!".into(),
            "There's a light on every crop you have here.",
        ),
        News::BigBasket => (
            "A bigger basket!".into(),
            "It holds twice as much on the way to the rocket.",
        ),
        News::Learned => (
            "The robots learned a word!".into(),
            "\"Then\": where to go on once the first job is done.",
        ),
        News::ChipsCame => (
            "Smarter orders!".into(),
            "Three chips for your robots: some for \"only when\", one for a second order.",
        ),
        News::NewField(field) => {
            let name = &crate::orders::field_name(field)["the ".len()..];
            (
                format!("The {name}!"),
                "As large as you plow it. Robots know it by its flag.",
            )
        }
        News::Round => (
            "All the way round!".into(),
            "The furrow meets itself, and all of it is yours to plant.",
        ),
        News::Cracked => (
            "The weld cracked".into(),
            match w.mender() {
                Some(r) if r.trip.is_none() && w.is_shown(Knack::Crack) => {
                    "Weld it again where it stands, or leave it to the torch."
                }
                // whoever has a bench may not have looked at its last drawer yet
                None if w.forge.open && w.everybody().all(|r| r.kind != Kind::Mender) => {
                    "Weld it again where it stands. A robot with a torch could, too."
                }
                _ => "Weld it again where it stands.",
            },
        ),
        News::TractorMended => (
            "The tractor is mended!".into(),
            "Your repair robot closed the crack, as well as you do it.",
        ),
        News::Shown(knack) => (
            "It was watching!".into(),
            match knack {
                Knack::Crack => "Your repair robot closes cracks like that one from now on.",
                Knack::Joint => "Your repair robot welds robots like that one from now on.",
                Knack::Metal => "Your repair robot welds metal like that from now on.",
            },
        ),
        News::Wrench => (
            "You kept the wrench!".into(),
            "It's good for more than tractors.",
        ),
        News::Cleared => {
            let crewed = w.raid().is_some();
            match crate::boss(w.planet) {
                crate::Boss::Brute => (
                    "The cave is yours!".into(),
                    if crewed {
                        "Your crew sets up the extractors."
                    } else {
                        "Now set up an extractor on every ore."
                    },
                ),
                crate::Boss::Mole => (
                    "The old mine is yours!".into(),
                    if crewed {
                        "Your crew sets up the extractors, and the cart carries the ore."
                    } else {
                        "Set up the extractors. The cart brings the ore out by itself."
                    },
                ),
                crate::Boss::Toad => (
                    "The spring runs free!".into(),
                    "Your tower fills faster now, and so does the lake up there.",
                ),
                crate::Boss::Moth => (
                    "The lamps are lit!".into(),
                    "Three young moths move up to your farm, and bring their own light.",
                ),
            }
        }
        News::Hauled { n } => (
            if n == 1 {
                "1 bit of ore came up!".into()
            } else {
                format!("{n} bits of ore came up!")
            },
            "The cart kept at it while you were away.",
        ),
        News::FirstMetal => (
            "Metal!".into(),
            "Your robot bench can cut it and weld it on.",
        ),
        News::LakeFull => (
            "The lake is back!".into(),
            "And the boat floats. You can fill your can there, too.",
        ),
        News::FloorCleared { floor, cogs } => (
            format!("+{cogs} cogs!"),
            if floor == 1 {
                "The cellar is yours, and so is the jar behind the mushrooms."
            } else {
                "The bedroom is yours, and so is what was under the mattress."
            },
        ),
        News::CrewHome(report) => (
            if report.ore > 0 {
                format!("+{} ore!", report.ore)
            } else if report.cleared {
                "Your crew did it!".into()
            } else {
                "Your crew is back".into()
            },
            if report.cleared {
                "Every extractor is set up, and everybody is home."
            } else if report.ore > 0 {
                "Your crew is home from the extractors."
            } else if report.vain {
                "They could get no further. Another tool might."
            } else if report.downs > 0 {
                "It was too much for them. Some oil, and they can go again."
            } else {
                "Nobody the worse for it."
            },
        ),
        News::ThrownOut => (
            "Out you go!".into(),
            "Nothing is lost, but he gets his breath back too.",
        ),
        News::Boon(ore) => {
            let step = w.boon_step(ore);
            (
                format!("{} for the robots!", ore.does_to(step)),
                if step > 1 {
                    ore.does_more()
                } else {
                    ore.does()
                },
            )
        }
        News::Full => ("The rocket is full!".into(), "Climb in at the door."),
        News::MailOut => (
            "The mail is here!".into(),
            "Somebody slow waits by the rocket.",
        ),
        News::Found { n, of } => (
            if n == of {
                "That's all of them!".into()
            } else {
                format!("Found {n} of {of}!")
            },
            if n == of { "Bring them back." } else { "" },
        ),
        News::AskTaken(ask) => (ask.card().title.into(), ask.card().todo),
        News::AskDone(Ask::StreetPie) => (
            "The flags are up!".into(),
            "There's pie for the whole street.",
        ),
        News::Baked => match w.town.flavor {
            Some(quirk) => (format!("{} pie!", quirk.label()), quirk.in_a_pie()),
            None => ("Warm pie!".into(), "Your gloves go quicker while it lasts."),
        },
        News::LabOpened => (
            "The odd box is open!".into(),
            "A biology table, behind the rocket. It gives crops quirks.",
        ),
        News::ForgeOpened => (
            "The robot bench is open!".into(),
            "Parts for three robots, out past the tractor. Weld your own.",
        ),
        News::Built(name) => (
            format!("{} is awake!", crate::parts::called(name)),
            "Press {start} and tell it what to do.",
        ),
        News::Sent { n } => (format!("{n} by air mail!"), "Straight into the rocket."),
        News::OiledAll => ("Good as new!".into(), "Every robot is oiled."),
        News::JobTaken(job) => (job.notice().title.into(), job.notice().short),
        News::JobDone(job) => (format!("+{} cogs", job.notice().pay), job.notice().title),
        News::AskDone(ask) => (format!("+{} cogs", ask.card().pay), ask.card().title),
    };
    p.tag("news", 0);
    let (size, under): (f32, f32) = if news.is_small() {
        (36.0, 24.0)
    } else {
        (52.0, 28.0)
    };
    // a long one is smaller, so that it stays clear of the cargo
    let size = size.min(size * 900.0 / letters::width(Face::Loud, &big, size));
    letters::inked(
        p.d,
        Face::Loud,
        777.0,
        y,
        size,
        GOLD,
        5.0 + size / 52.0,
        &big,
    );
    let y = y + size * 0.4 + 21.0;
    let under = under.min(under * 940.0 / letters::width(Face::Plain, small, under));
    letters::inked(p.d, Face::Plain, 777.0, y, under, CREAM, 4.0, small);
}

pub fn cursor(d: &mut DrawList, x: f32, y: f32) {
    let mut p = Pen::new(d, 0.0);
    p.tag("cursor", 0).at(x, y, -2.2, 0.95, 0.95, |p| {
        p.at(-26.0, 3.5, 0.0, 1.0, 1.0, |p| {
            p.sh(
                GLOVE,
                2.2,
                &[
                    ell(0.0, 0.0, 9.0, 8.0),
                    rr(4.0, -7.0, 21.0, 7.0, 3.5),
                    ell(5.0, 4.0, 5.0, 4.4),
                    ell_r(-1.0, -8.0, 3.4, 5.0, 0.5),
                ],
            );
            p.sh1(RED, 1.8, ell(-9.0, 0.0, 3.4, 7.4));
        });
    });
}

/// What day it is, over the little planet, and what of it is over: the sun goes across its rim
/// from left to right, and then the moon does.
fn hour(w: &World, p: &mut Pen, c: Vec2, r: f32) {
    let life = &w.town.life;
    let share = life.share(w.tuning.day);
    let dusk = Part::Night.begins();
    let night = share >= dusk;
    let u = if night {
        (share - dusk) / (1.0 - dusk)
    } else {
        share / dusk
    };
    let (s, co) = trig::sin_cos(PI + PI * u);
    p.tag("hour", 0);
    // on the dark planet it is the moon all day
    let sky = night || w.is_dark();
    crate::life_art::sky(p, c.x + co * r, c.y + s * r, 11.0, sky);
    if !w.town_is_known() {
        return;
    }
    let name = life.weekday().name();
    let wide = letters::width(Face::Loud, name, 19.0) + 28.0;
    p.tag("day", 0).sh1(
        CREAM,
        2.6,
        rr(c.x - wide / 2.0, c.y - r - 56.0, wide, 32.0, 12.0),
    );
    letters::centered(p.d, Face::Loud, c.x, c.y - r - 33.0, 19.0, INK, name);
}

/// The planet as a ball, turned so the farmer is in its middle: the map, and in the launch the
/// view. Half the way round fits on the side that shows.
pub fn planet_at(w: &World, p: &mut Pen, c: Vec2, r: f32, title: bool) {
    let wrap = w.globe();
    let land = crate::view::land(w);
    let reach = wrap.w * 0.5;
    let big = r > 100.0;
    let from = if title { HOME } else { w.farmer.pos };
    // where a place shows on the ball, unless it is on the far side
    let on = |at: Vec2| {
        let e = wrap.delta(from, at);
        let d = e.length() / reach;
        if d > 0.99 {
            return None;
        }
        let k = if d < 0.001 {
            r / reach * PI / 2.0
        } else {
            trig::sin(d * PI / 2.0) / d * r / reach
        };
        Some(c + e * k)
    };
    p.tag("planet", 0);
    if !big {
        p.sh1(NIGHT, 3.0, ell(c.x, c.y, r + 11.0, r + 11.0));
        for i in 0..9 {
            let (s, co) = trig::sin_cos(i as f32 * 2.1);
            p.fill(
                CREAM,
                &ell(c.x + co * (r + 6.0), c.y + s * (r + 6.0), 1.1, 1.1),
            );
        }
    }
    let ink = if big { 5.0 } else { 1.8 };
    let ball = p.sh1(
        land.ground,
        ink,
        ell_n(c.x, c.y, r, r, 0.0, if big { 96 } else { 40 }),
    );
    let dim = clipped(
        &ball,
        &ell_n(c.x + r * 0.55, c.y + r * 0.6, r * 1.0, r * 1.0, 0.0, 40),
    );
    if w.on_own() {
        // every patch in its own color, those over the edge drawn up to it
        for (out, color) in crate::quilt_art::on_the_map(w, from) {
            let out: Vec<Vec2> = (out.into_iter())
                .map(|e| {
                    let d = (e.length() / reach).clamp(0.001, 1.0);
                    c + e.normalized() * (trig::sin(d * PI / 2.0) * r)
                })
                .collect();
            p.fill(color, &out);
        }
        p.fill_a(INK, 0.13, &dim);
    } else {
        p.fill(land.dim, &dim);
    }
    // craters on the big one
    if big {
        for i in 0..9 {
            let a = i as f32 * 2.4 + 0.6;
            let k = 0.25 + 0.08 * i as f32;
            let (s, co) = trig::sin_cos(a);
            let q = c + vec2(co, s) * (r * k);
            p.fill(land.path, &ell(q.x, q.y, r * 0.07, r * 0.05));
        }
    }
    if title {
        return;
    }
    let k = r / reach * PI / 2.0;
    for &(at, size) in w.map().ponds {
        if let Some(q) = on(at) {
            p.fill(NIGHT_2, &ell(q.x, q.y, size.x * k, size.y * k));
        }
    }
    if let Some(well) = w.map().well {
        // the bed of the lake, dry as it is, until it is not
        if let Some(q) = on(well.lake.0) {
            p.fill(
                mix(land.lip, NIGHT_2, w.lake()),
                &ell(q.x, q.y, well.lake.1.x * k, well.lake.1.y * k),
            );
        }
    }
    if w.is_dark() {
        // where light falls that crops grow by
        for pool in w.pools() {
            if let Some(q) = on(pool.at) {
                let r = pool.reach * (k * 1.25);
                p.fill(crate::lamps_art::WARM[0], &ell(q.x, q.y, r.x, r.y));
            }
        }
    }
    for &field in w.map().beds() {
        let middle = field + vec2(2.5 * T, ROW_PITCH);
        if let Some(q) = on(middle) {
            let (hw, hh) = (3.1 * T * k, 2.0 * T * k);
            p.fill(
                SOIL,
                &rr(q.x - hw, q.y - hh, hw * 2.0, hh * 2.0, 3.0 * r / 62.0),
            );
        }
    }
    for s in w.stretches() {
        // it bends with the ball, so it is drawn a few tiles at a time
        const PIECE: f32 = 4.0;
        let n = (s.n as f32 / PIECE).ceil();
        let long = s.n as f32 / n * T;
        for i in 0..n as u32 {
            let aside = (i as f32 + 0.5 - n * 0.5) * long;
            if let Some(q) = on(wrap.norm(s.middle + vec2(aside, 0.0))) {
                let (hw, hh) = (long * k * 0.5 + 0.8, r * 0.034);
                p.fill(SOIL, &rr(q.x - hw, q.y - hh, hw * 2.0, hh * 2.0, hh));
            }
        }
    }
    for tile in 0..w.tiles.len() {
        if let Some(crop) = w.tiles[tile].ripe()
            && let Some(q) = on(w.tile_at(tile))
        {
            p.fill(crop.color(), &ell(q.x, q.y, r * 0.022, r * 0.022));
        }
    }
    let mut dot = |at: Vec2, color: Color, size: f32| {
        if let Some(q) = on(at) {
            let s = size * if big { r / 90.0 } else { 1.0 };
            p.sh1(color, 1.2, ell(q.x, q.y, s, s));
        }
    };
    dot(w.map().crates[0], Color::hex(0xd8694f), 2.4);
    dot(w.map().crates[1], BLUE, 2.4);
    if big {
        return;
    }
    for &(house, at) in w.map().houses {
        dot(at, house.color(), 3.0);
    }
    dot(HOME, CREAM, 4.0);
    dot(w.tractor.pos, RED, 3.0);
    for robot in w.robots.iter().filter(|r| r.here()) {
        let color = [TEAL_L, RED_L, GOLD, PLUM, STEEL, FLAME][robot.kind as usize];
        dot(robot.pos, color, 2.2);
    }
    dot(w.forge_at(), WOOD, 2.8);
    if let Some(well) = w.map().well {
        dot(well.pump, RED_L, 2.8);
        dot(well.tower, WATER, 2.8);
        for pipe in &w.water.works.laid {
            dot(w.source(pipe.tap), WATER, 1.3);
        }
    }
    for lamp in &w.night.works.lamps {
        dot(w.lamp_at(lamp).0, FLAME_L, 2.2);
    }
    for moth in &w.night.works.moths {
        dot(moth.at, FLAME_L, 1.8);
    }
    if let (Some(rack), Some(tower)) = (w.rack(), w.lighthouse()) {
        dot(rack, TEAL_L, 2.6);
        dot(tower, CREAM, 3.4);
    }
    if let Some(at) = w.map().cave {
        dot(at, ROCK, 3.6);
        if w.brims() {
            dot(at, GOLD, 2.6 + trig::sin(w.clock as f32 * 0.12) * 0.6);
        }
    }
    // whoever has something for you, or wants to hear of something
    let beat = 3.0 + trig::sin(w.clock as f32 * 0.12) * 0.7;
    for v in &w.town.folk {
        if v.place == Where::Away {
            continue;
        }
        if crate::view::calls(w, v.who).is_some() {
            dot(v.pos, GOLD, beat);
        } else if v.place == Where::Out && w.town.met.iter().any(|m| m & (1 << v.who as u32) != 0) {
            dot(v.pos, v.who.color(), 2.4);
        }
    }
    if let Some(at) = w.kept_seat()
        && !w.has_joined()
    {
        dot(at, GOLD, beat);
    }
    if !w.town.life.post.waiting.is_empty() {
        dot(crate::MAILBOX, RED_L, beat);
    }
    if let Some((ask, places)) = w.finds() {
        for (i, &at) in places.iter().enumerate() {
            if w.town.told(ask).got & (1 << i) == 0 {
                dot(at, GLOVE, 1.8);
            }
        }
    }
    dot(w.farmer.pos, GLOVE, 3.4);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_basket_fits_its_card() {
        for (big, words) in [(false, "8/8"), (true, "16/16")] {
            let right = 290.0 + letters::width(Face::Loud, words, 20.0);
            assert!(
                right < 18.0 + tools_width(big) - 8.0,
                "{words} ends at {right}"
            );
        }
    }
}
