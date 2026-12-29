//! The orders: each robot's sentence, with its blanks to fill.

use crate::crop_art::Crop;
use crate::letters::{self, Face};
use crate::orders::{Bit, Blank, Here, When};
use crate::pen::{pal::*, *};
use crate::robot_art::{Kind, Pose};
use crate::{Chip, Event, Robot, Scene, World};
use engine::prelude::*;

pub(crate) const CARD: Rect = Rect::new(90.0, 40.0, 1100.0, 640.0);
const ROW_TOP: f32 = 124.0;
const ROW: f32 = 122.0;
pub(crate) const SIZE: f32 = 25.0;
pub(crate) const PAD: f32 = 11.0;

/// Robots to a page, as long as none has a chip.
const ROWS: usize = 4;
/// How much higher an order is that has a rule, and what a second one saves by coming close.
const RULE: f32 = 42.0;
const CLOSE: f32 = 12.0;
/// From the last line of the first order to the top of the second.
const UNDER: f32 = 32.0;

/// A bit of a sentence where it stands: its left, its line, its width, and the blank it is.
pub(crate) struct Placed {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub words: &'static str,
    pub blank: Option<usize>,
}

/// One robot on the page: its place among them, and where its part of the page begins and ends.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    robot: usize,
    top: f32,
    high: f32,
}

/// How high the orders of a robot stand. Only its chips count and never its words, so that nothing
/// moves about while a blank is turned.
fn heights(r: &Robot) -> [f32; 2] {
    let one = if r.has_chip(Chip::Maybe) {
        ROW + RULE
    } else {
        ROW
    };
    [one, if r.also.is_some() { one - CLOSE } else { 0.0 }]
}

/// The robots by pages, each page as full as it gets.
fn pages(robots: &[Robot]) -> Vec<Vec<Row>> {
    let mut out = vec![Vec::new()];
    let mut top = ROW_TOP;
    for (robot, r) in robots.iter().enumerate() {
        let high = heights(r).iter().sum();
        if top + high > ROW_TOP + ROW * ROWS as f32 {
            out.push(Vec::new());
            top = ROW_TOP;
        }
        let page = out.last_mut().expect("there is always one");
        page.push(Row { robot, top, high });
        top += high;
    }
    out
}

/// The words of a bit that is no blank.
fn words_of<B>(bit: &Bit<B>) -> Option<&'static str> {
    match bit {
        Bit::Say(words) => Some(words),
        Bit::Fill(..) => None,
    }
}

/// Where the bits of a sentence stand, below `top`. Its first blank is the `blank`th.
pub(crate) fn place<B>(bits: &[Bit<B>], top: f32, mut blank: usize, alone: bool) -> Vec<Placed> {
    let (left, right) = (CARD.x + 160.0, CARD.right() - 36.0);
    let mut out = Vec::new();
    let (mut x, mut line) = (left, 0);
    for (i, bit) in bits.iter().enumerate() {
        let (words, fills) = match bit {
            Bit::Say(words) => (*words, false),
            Bit::Fill(_, words) => (*words, true),
        };
        let w = letters::width(Face::Plain, words, SIZE) + if fills { PAD * 2.0 } else { 0.0 };
        let tight = words.starts_with([',', '.']);
        // a comma goes with the blank before it
        let next = match bits.get(i + 1) {
            Some(Bit::Say(words)) if words.len() == 1 => 8.0,
            _ => 0.0,
        };
        // "and" goes with what it says next
        let next = match bits.get(i + 1) {
            Some(Bit::Fill(_, words)) if words_of(bit) == Some("and") => {
                letters::width(Face::Plain, words, SIZE) + PAD * 2.0 + 8.0
            }
            _ => next,
        };
        // "then" and "only when" begin a line, so their blanks stay put while they are turned
        let begins = !fills && (line == 0 && words == "then" || words == "only when");
        if !tight && x + w + next > right || begins {
            x = left;
            line += 1;
        }
        if tight {
            x -= 5.0;
        }
        out.push(Placed {
            x,
            y: top + 34.0 + line as f32 * 42.0,
            w,
            words,
            blank: fills.then_some(blank),
        });
        if fills {
            blank += 1;
        }
        x += w + 8.0;
    }
    if line == 0 && alone {
        for bit in &mut out {
            bit.y += 20.0;
        }
    }
    out
}

/// All the bits of a robot's orders where they stand.
fn placed(r: &Robot, row: Row, crops: &[Crop]) -> Vec<Placed> {
    let trade = r.trade();
    let alone = r.order.then.is_none() && r.order.rule.is_none();
    let mut out = place(&r.order.sentence(trade, crops), row.top, 0, alone);
    if let Some(also) = &r.also {
        // right below the first, however long that is
        let last = out.last().map_or(row.top, |bit| bit.y);
        let top = last + UNDER;
        let first = r.order.blanks(trade).len();
        out.extend(place(
            &also.second_sentence(trade, crops),
            top,
            first,
            false,
        ));
    }
    out
}

impl Placed {
    pub(crate) fn pill(&self) -> Rect {
        Rect::new(self.x, self.y - 26.0, self.w, 37.0)
    }
}

/// What can be chosen of a robot, from left to right: the blanks of its order, those of its
/// second one, and the sockets that are still empty.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    /// Of the second order, or of the first.
    Blank(bool, Blank),
    Socket(Chip),
}

fn spots(r: &Robot, chips: bool) -> Vec<Spot> {
    let of = |second: bool| {
        let order = if second { r.also } else { Some(r.order) };
        let blanks = order.map(|order| order.blanks(r.trade()));
        blanks
            .into_iter()
            .flatten()
            .map(move |b| Spot::Blank(second, b))
    };
    let empty = Chip::ALL.into_iter().filter(|&c| chips && !r.has_chip(c));
    of(false)
        .chain(of(true))
        .chain(empty.map(Spot::Socket))
        .collect()
}

/// Where a chip goes, between a robot's picture and its order.
fn socket(row: Row, chip: Chip) -> Rect {
    let y = row.top + 20.0 + chip as u32 as f32 * 40.0;
    Rect::new(CARD.x + 123.0, y, 32.0, 32.0)
}

impl World {
    pub(crate) fn open_orders(&mut self, robot: Option<usize>, events: &mut Vec<Event>) {
        let row = robot
            .or_else(|| self.robots.iter().position(|r| !r.ordered))
            .unwrap_or(self.choice.0 as usize);
        if self.robots.is_empty() {
            // nobody but the machines in the cave
            self.open_digs(None, events);
            return;
        }
        self.rig_choice = None;
        self.choice = (row.min(self.robots.len().saturating_sub(1)) as u32, 0);
        self.scene = Scene::Orders;
        self.scene_age = 0;
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_orders(&mut self, input: &Input, events: &mut Vec<Event>) {
        if self.turns_tab(input, events) {
            return;
        }
        if self.rig_choice.is_some() {
            self.step_digs(input, events);
            return;
        }
        let pressed = input.newly_pressed(&self.prev);
        if self.robots.is_empty() {
            self.scene = Scene::Farm;
            return;
        }
        let (mut row, mut blank) = (self.choice.0 as usize, self.choice.1 as usize);
        let chips = self.forge.chips.open;
        let of = |world: &World, row: usize| spots(&world.robots[row], chips);
        let n = of(self, row).len();
        // the first blank of its second order, if it has one
        let second = |world: &World, row: usize| {
            let r = &world.robots[row];
            r.also.map(|_| r.order.blanks(r.trade()).len())
        };
        let mut turn = 0;
        if pressed.up || pressed.down {
            let rows = self.robots.len();
            let half = second(self, row);
            let aside = blank - half.filter(|&half| blank >= half).unwrap_or(0);
            let lower = half.is_some_and(|half| blank >= half);
            // from its first order to its second, and then to the next robot
            let lower = if pressed.down {
                if half.is_some() && !lower {
                    true
                } else {
                    row = (row + 1) % rows;
                    false
                }
            } else if lower {
                false
            } else {
                row = (row + rows - 1) % rows;
                second(self, row).is_some()
            };
            let r = &self.robots[row];
            let (from, order) = match (r.also, second(self, row)) {
                (Some(also), Some(half)) if lower => (half, also),
                _ => (0, r.order),
            };
            blank = from + aside.min(order.blanks(r.trade()).len() - 1);
        } else if pressed.right {
            blank = (blank + 1) % n;
        } else if pressed.left {
            blank = (blank + n - 1) % n;
        } else if pressed.a {
            turn = 1;
        }
        let mut close = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer {
            let at = vec2(x as f32, y as f32);
            let moved = input.pointer != self.prev.pointer;
            if moved || pressed.mouse_left || pressed.mouse_right {
                let pages = pages(&self.robots);
                let page = page_of(&pages, row);
                let hit = pages[page].iter().find_map(|&here| {
                    let r = &self.robots[here.robot];
                    let bits = placed(r, here, self.crops());
                    let bit = bits
                        .iter()
                        .find(|bit| bit.blank.is_some() && bit.pill().contains(at))
                        .and_then(|bit| bit.blank);
                    let spot = bit.or_else(|| {
                        spots(r, chips).iter().position(|spot| {
                            matches!(spot, Spot::Socket(chip) if socket(here, *chip).contains(at))
                        })
                    })?;
                    Some((here.robot, spot))
                });
                if let Some((i, b)) = hit {
                    (row, blank) = (i, b);
                    turn = i32::from(pressed.mouse_left) - i32::from(pressed.mouse_right);
                } else if pressed.mouse_left && pages.len() > 1 && turner().contains(at) {
                    // on to the next page, and round to the first
                    row = pages[(page + 1) % pages.len()][0].robot;
                    blank = 0;
                } else if pressed.mouse_left && (!CARD.contains(at) || button().contains(at)) {
                    close = true;
                }
            }
        }
        if (row as u32, blank as u32) != self.choice {
            self.choice = (row as u32, blank as u32);
            events.push(Event::Chose);
        }
        if turn != 0 {
            match of(self, row)[blank] {
                Spot::Blank(second, blank) => {
                    let (quirky, crops, own) =
                        (self.quirky_seeds(), self.crops(), self.own_fields());
                    let r = &mut self.robots[row];
                    let order = match &mut r.also {
                        Some(also) if second => also,
                        _ => &mut r.order,
                    };
                    order.turn_among(
                        r.kind,
                        blank,
                        turn,
                        &Here {
                            crops,
                            quirky,
                            own: &own,
                        },
                    );
                    r.start_over();
                    events.push(Event::Turned);
                }
                Spot::Socket(chip) => {
                    self.fit_chip(row, chip, events);
                    if self.robots[row].has_chip(chip) {
                        // on to what is new in its order
                        let new = |spot: &Spot| match chip {
                            Chip::Maybe => *spot == Spot::Blank(false, Blank::When),
                            Chip::Also => matches!(spot, Spot::Blank(true, _)),
                        };
                        let at = of(self, row).iter().position(new);
                        self.choice.1 = at.unwrap_or(0) as u32;
                    }
                }
            }
        }
        if close && self.scene_age > 8 {
            let fresh = self.robots.iter().any(|r| !r.ordered);
            for r in &mut self.robots {
                if !r.ordered {
                    r.glad = 0.0;
                }
                r.ordered = true;
            }
            // what asked for an order has it
            if matches!(self.news, Some((crate::News::Built(_), _))) {
                self.news = None;
            }
            self.leave_orders(events, fresh);
        }
    }
}

/// The page a robot is on.
fn page_of(pages: &[Vec<Row>], robot: usize) -> usize {
    let on = |page: &Vec<Row>| page.iter().any(|row| row.robot == robot);
    pages.iter().position(on).unwrap_or(0)
}

/// What the page says of what is chosen, if that wants a word.
fn help(world: &World) -> Option<String> {
    let r = world.robots.get(world.choice.0 as usize)?;
    let spots = spots(r, world.forge.chips.open);
    let blank = match *spots.get(world.choice.1 as usize)? {
        Spot::Socket(chip) => {
            let (costs, has) = (world.chip_costs(chip), world.town.cogs);
            let price = match costs {
                0 => "One is in the box: {a} fits it.".to_string(),
                _ if costs > has => format!("It costs {costs} cogs, and you have {has}."),
                _ => format!("{{a}} fits one for {costs} cogs."),
            };
            return Some(format!("{} {price}", chip.does()));
        }
        Spot::Blank(second, blank) => (r.also.filter(|_| second).unwrap_or(r.order), blank),
    };
    let (order, blank) = blank;
    if !matches!(blank, Blank::When | Blank::So) {
        return None;
    }
    let says = match order.rule?.when {
        When::Needed => {
            "It works whenever there is something to do. {a} gives it a reason to wait."
        }
        When::RedCrate | When::BlueCrate => "It looks into that crate before it begins.",
        When::Rocket => "Short of a crop: no more of it in the store than of the other one.",
        When::Sky => "Dark is the night, when the lamps are lit, about a fifth of the day.",
        When::You => "Away is on another planet, while it stays here.",
        When::Tower => "It looks up at the water tower before it begins.",
        When::Own => match r.kind {
            Kind::Waterer => "It leaves what is only drying, and saves water.",
            Kind::Oiler => "It leaves whoever only squeaks a little.",
            _ => "Once there are ten it sees to all of them.",
        },
    };
    Some(says.to_string())
}

/// A chip with its legs, a mark for what it does, and a socket for it where there is none.
fn chip(p: &mut Pen, at: Rect, chip: Chip, there: bool, on: bool) {
    let (c, color) = match chip {
        Chip::Maybe => ("?", lilac()),
        Chip::Also => ("+", LEAF),
    };
    let color = match (on, there) {
        (true, _) => GOLD,
        (_, true) => color,
        _ => GROUND_2,
    };
    if there {
        for k in 0..3 {
            let y = at.y + 8.0 + k as f32 * 8.0;
            p.path(&[vec2(at.x + 1.0, y), vec2(at.right() - 1.0, y)], 3.0, INK);
        }
    }
    let inner = rr(at.x + 4.0, at.y + 2.0, at.w - 8.0, at.h - 4.0, 6.0);
    p.sh1(color, if on { 3.2 } else { 2.0 }, inner);
    let ink = if there || on { INK } else { BROWN };
    letters::centered(p.d, Face::Loud, at.center().x, at.y + 24.0, 21.0, ink, c);
}

/// The color of all that has to do with "only when".
fn lilac() -> Color {
    mix(PLUM, GLOVE, 0.5)
}

pub(crate) fn button() -> Rect {
    Rect::new(CARD.right() - 236.0, CARD.bottom() - 62.0, 210.0, 46.0)
}

/// Turns to the next page.
pub(crate) fn turner() -> Rect {
    Rect::new(CARD.right() - 216.0, CARD.y + 20.0, 190.0, 46.0)
}

/// The button that turns the page, with what this one is.
pub(crate) fn draw_turner(p: &mut Pen, words: &str) {
    let at = turner();
    p.tag("panel", 2)
        .sh1(GOLD_L, 2.4, rr(at.x, at.y, at.w, at.h, 15.0));
    letters::text(p.d, Face::Plain, at.x + 18.0, at.y + 31.0, 21.0, INK, words);
    let (x, y) = (at.right() - 24.0, at.center().y);
    p.fill(
        INK,
        &poly(&[(x - 9.0, y - 5.0), (x + 9.0, y - 5.0), (x, y + 8.0)]),
    );
}

fn draw_done(p: &mut Pen, words: &str) {
    let at = button();
    p.tag("panel", 1);
    p.sh1(LEAF, 3.0, rr(at.x, at.y, at.w, at.h, 16.0));
    letters::centered(
        p.d,
        Face::Plain,
        at.center().x,
        at.y + 31.0,
        25.0,
        GLOVE,
        words,
    );
}

pub fn draw(world: &World, d: &mut DrawList) {
    let t = (world.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("panel", 0);
    p.fill_a(INK, 0.45, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
    crate::rig_page::tabs(world, &mut p);
    p.tag("panel", 0)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 36.0,
        CARD.y + 58.0,
        40.0,
        INK,
        "Orders",
    );
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 250.0,
        CARD.y + 54.0,
        21.0,
        BROWN_S,
        "Arrows choose a blank, {a} changes it. Or click it.",
    );
    if world.rig_choice.is_some() {
        crate::rig_page::draw(world, &mut p);
        draw_done(&mut p, "Done {b}");
        return;
    }
    let pages = pages(&world.robots);
    let page = page_of(&pages, world.choice.0 as usize);
    if pages.len() > 1 {
        let words = format!("Robots {} of {}", page + 1, pages.len());
        draw_turner(&mut p, &words);
    }
    let away = world.everybody().count() - world.robots.len();
    let mut rows = pages[page].clone();
    if page + 1 == pages.len() {
        // the lines that are left are for whoever is still to come
        let ends = |rows: &[Row]| rows.last().map_or(ROW_TOP, |row| row.top + row.high);
        while ends(&rows) + ROW <= ROW_TOP + ROW * ROWS as f32 {
            rows.push(Row {
                robot: rows.last().map_or(0, |row| row.robot + 1),
                top: ends(&rows),
                high: ROW,
            });
        }
    }
    let chips = world.forge.chips.open;
    for row in rows {
        let (i, top) = (row.robot, row.top);
        let here = world.robots.get(i);
        let chosen = world.choice.0 as usize == i && here.is_some();
        p.tag("order", i as u32);
        if chosen {
            // as far down as its words go, or its picture
            let bits = here.map(|r| placed(r, row, world.crops()));
            let last = bits.iter().flatten().last().map_or(top, |bit| bit.y);
            let high = (last + 30.0 - top).clamp(ROW - 8.0, row.high - 8.0);
            p.fill(GROUND_3, &rr(CARD.x + 16.0, top, CARD.w - 32.0, high, 18.0));
        }
        // the sockets stand between the picture and the words
        let (px, py) = (CARD.x + if chips { 72.0 } else { 84.0 }, top + 57.0);
        p.sh1(
            if here.is_some() { WATER } else { GROUND_2 },
            2.6,
            ell(px, py, 47.0, 47.0),
        );
        let Some(r) = here else {
            // nobody yet: the first four wake by themselves, and the rest are built
            let more = world.woken() + i - world.robots.len();
            let Some(kind) = Kind::WOKEN.get(more) else {
                letters::centered(p.d, Face::Loud, px, py + 16.0, 44.0, BROWN, "+");
                letters::text(
                    p.d,
                    Face::Plain,
                    CARD.x + 160.0,
                    top + 66.0,
                    SIZE,
                    BROWN,
                    // the first empty line says where the others are
                    &if away > 0 && i == world.robots.len() {
                        format!("{away} more work on your other farms. Fly there to tell them.")
                    } else {
                        "Room for one you build at the robot bench.".to_string()
                    },
                );
                continue;
            };
            p.d.polygon(&ell(px, py, 30.0, 30.0), GROUND)
                .tag("order", i as u32);
            letters::centered(p.d, Face::Loud, px, py + 16.0, 44.0, BROWN, "?");
            let words = format!(
                "The {} wakes when {} crops are in the rocket.",
                kind.name().to_lowercase(),
                world.tuning.wakes[more]
            );
            letters::text(
                p.d,
                Face::Plain,
                CARD.x + 160.0,
                top + 66.0,
                SIZE,
                BROWN,
                &words,
            );
            continue;
        };
        let pose = Pose {
            seed: i as u32,
            asks: !r.ordered,
            wear: r.wear,
            ..Pose::STILL
        };
        let (scale, foot) = match (&r.made, r.kind) {
            (Some(make), _) => ((66.0 / crate::build_art::tall(make)).min(1.06), 24.0),
            (None, Kind::Waterer) => (0.86, 33.0),
            (None, Kind::Picker) => (0.92, 34.0),
            (None, Kind::Hauler) => (0.72, 52.0),
            (None, _) => (0.98, 34.0),
        };
        p.at(px, py + foot, 0.0, scale, scale, |p| {
            crate::view::figure(p, r, &pose)
        });
        if let Some(make) = &r.made {
            let wide = letters::width(Face::Plain, make.name(), 17.0) + 18.0;
            p.sh1(CREAM, 1.8, rr(px - wide / 2.0, py + 28.0, wide, 23.0, 8.0));
            letters::centered(p.d, Face::Plain, px, py + 45.0, 17.0, INK, make.name());
        }
        let spots = spots(r, chips);
        let at = |spot: usize| chosen && world.choice.1 as usize == spot;
        if chips {
            for each in Chip::ALL {
                let spot = spots.iter().position(|&s| s == Spot::Socket(each));
                let on = spot.is_some_and(at);
                chip(&mut p, socket(row, each), each, spot.is_none(), on);
            }
        }
        for bit in placed(r, row, world.crops()) {
            let Some(blank) = bit.blank else {
                letters::text(p.d, Face::Plain, bit.x, bit.y, SIZE, INK, bit.words);
                continue;
            };
            let on = at(blank);
            let at = bit.pill();
            let color = match spots[blank] {
                _ if on => GOLD,
                Spot::Blank(_, Blank::Own | Blank::Wind | Blank::Then) => TEAL_L,
                Spot::Blank(_, Blank::When | Blank::So) => lilac(),
                _ => GLOVE,
            };
            p.sh1(
                color,
                if on { 3.4 } else { 2.0 },
                rr(at.x, at.y, at.w, at.h, 13.0),
            );
            letters::text(p.d, Face::Plain, bit.x + PAD, bit.y, SIZE, INK, bit.words);
        }
    }
    let fresh = world.robots.iter().any(|r| !r.ordered);
    draw_done(&mut p, if fresh { "To work! {b}" } else { "Done {b}" });
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 36.0,
        CARD.bottom() - 32.0,
        20.0,
        BROWN,
        help(world)
            .as_deref()
            .unwrap_or("The farm waits while you read. Green blanks are each robot's own choice."),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::orders::{Order, Rule, Then};
    use crate::parts::{Body, Make, Mover};

    /// Every sort of robot there can be an order for, with all the chips there are.
    fn everyone() -> Vec<Robot> {
        let built = |mover: Mover| {
            Kind::ALL.map(|kind| {
                let make = Make {
                    body: Body::Tin,
                    mover,
                    coat: 0,
                    name: 0,
                    clean: 1.0,
                    irons: [0.0; 3],
                };
                Robot::built(1, kind, make, Vec2::ZERO)
            })
        };
        let came = Kind::WOKEN.map(|kind| Robot::new(1, kind));
        [&came[..], &built(Mover::Legs), &built(Mover::Balloon)].concat()
    }

    /// A farm with quirky seed of both crops and as many fields as there are flags.
    fn all_there_is(crops: &'static [Crop]) -> Here<'static> {
        const FIELDS: [u8; crate::FLAGS] =
            [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        Here {
            crops,
            quirky: [true; crate::CROPS],
            own: &FIELDS,
        }
    }

    /// Every order there is on a planet, by turning each blank through all its words. What the
    /// rule says stands on a line of its own, so it is turned for one order only.
    fn every_order(r: &Robot, crops: &'static [Crop]) -> Vec<Order> {
        let first = Order {
            then: Some(Then::Rest),
            rule: Some(Rule::default()),
            ..Order::first(r.kind)
        };
        let mut all = vec![first];
        let mut seen = 0;
        while seen < all.len() {
            let order = all[seen];
            seen += 1;
            for blank in order.blanks(r.trade()) {
                let ruled = order.rule != first.rule;
                let rules = matches!(blank, Blank::When | Blank::So);
                let plain = Order {
                    rule: first.rule,
                    ..order
                };
                if ruled && !rules || rules && plain != first {
                    continue;
                }
                let mut next = order;
                next.turn_among(r.kind, blank, 1, &all_there_is(crops));
                if !all.contains(&next) {
                    all.push(next);
                }
            }
        }
        all
    }

    fn row(r: &Robot) -> Row {
        pages(std::slice::from_ref(r))[0][0]
    }

    #[test]
    fn a_blank_stays_under_the_pointer_while_it_is_turned() {
        let crops = Crop::of(3);
        for mut r in everyone() {
            for order in every_order(&r, crops) {
                for (i, blank) in order.blanks(r.trade()).into_iter().enumerate() {
                    let kind = r.kind;
                    // one that grows too long for its line may still go to the next
                    let stays = matches!(blank, Blank::Then | Blank::When)
                        || blank == Blank::Field && kind == Kind::Waterer;
                    if !stays {
                        continue;
                    }
                    let mut next = order;
                    next.turn_among(kind, blank, 1, &all_there_is(crops));
                    let mut left = |order: Order| {
                        r.order = order;
                        let bits = placed(&r, row(&r), crops);
                        let bit = bits.iter().find(|b| b.blank == Some(i)).unwrap();
                        (bit.x, bit.y)
                    };
                    assert_eq!(left(order), left(next), "{kind:?} {order:?}");
                }
            }
        }
    }

    #[test]
    fn every_order_fits_its_card() {
        for mut r in everyone() {
            for crops in (0..crate::PLANETS as u32).map(Crop::of) {
                for mut order in every_order(&r, crops) {
                    // with its chips and without, as its first order and as its second
                    for chips in [[false; 2], [true, false], [false, true], [true; 2]] {
                        if !chips[0] {
                            order.rule = None;
                        }
                        r.order = order;
                        r.also = chips[1].then_some(order);
                        let row = row(&r);
                        for bit in placed(&r, row, crops) {
                            let (right, bottom) = (bit.x + bit.w, bit.y + 11.0);
                            assert!(
                                right < CARD.right() - 16.0 && bottom <= row.top + row.high - 8.0,
                                "{:?} {order:?}: {} ends at {right}, {bottom}",
                                r.kind,
                                bit.words
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn what_the_page_says_of_a_choice_fits_beside_its_button() {
        let tuning = crate::Tuning {
            start: "chips".into(),
            ..crate::Tuning::default()
        };
        let mut world = <World as Game>::new(1, tuning);
        let room = button().x - CARD.x - 36.0 - 12.0;
        for (spare, cogs) in [([1, 1], 0), ([0, 0], 2), ([0, 0], 50)] {
            world.forge.chips.spare = spare;
            world.town.cogs = cogs;
            for maybe in [false, true] {
                let whens = if maybe { 0..9 } else { 0..1 };
                for (robot, n) in (0..4).flat_map(|r| whens.clone().map(move |n| (r, n))) {
                    let r = &mut world.robots[robot];
                    r.order.rule = maybe.then(Rule::default);
                    for _ in 0..n {
                        r.order.turn(r.kind, Blank::When, 1);
                    }
                    for spot in 0..spots(r, true).len() {
                        world.choice = (robot as u32, spot as u32);
                        let Some(words) = help(&world) else { continue };
                        let wide = letters::width(Face::Plain, &words, 20.0);
                        assert!(wide < room, "{words} is {wide} wide, for {room}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_page_holds_whoever_has_all_the_chips() {
        let mut robots = everyone();
        for r in &mut robots {
            r.learn_when();
            r.also = Some(r.order.otherwise(r.kind));
        }
        robots[3].also = None;
        let pages = pages(&robots);
        let shown: usize = pages.iter().map(Vec::len).sum();
        assert_eq!(shown, robots.len());
        for (i, page) in pages.iter().enumerate() {
            assert!(!page.is_empty(), "page {i}");
            let end = page.last().map_or(0.0, |row| row.top + row.high);
            assert!(end <= ROW_TOP + ROW * ROWS as f32, "page {i} ends at {end}");
        }
    }
}
