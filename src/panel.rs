//! The orders: each robot's sentence, with its blanks to fill.

use crate::crop_art::Crop;
use crate::letters::{self, Face};
use crate::orders::{Bit, Blank, Order, Trade};
use crate::pen::{pal::*, *};
use crate::robot_art::{Kind, Pose};
use crate::{Event, Scene, World};
use engine::prelude::*;

const CARD: Rect = Rect::new(90.0, 40.0, 1100.0, 640.0);
const ROW_TOP: f32 = 124.0;
const ROW: f32 = 122.0;
const SIZE: f32 = 25.0;
const PAD: f32 = 11.0;

/// Robots to a page.
const ROWS: usize = 4;

/// A bit of a sentence where it stands: its left, its line, its width, and the blank it is.
struct Placed {
    x: f32,
    y: f32,
    w: f32,
    words: &'static str,
    blank: Option<usize>,
}

fn place(order: &Order, trade: impl Into<Trade>, row: usize, crops: [Crop; 2]) -> Vec<Placed> {
    let (left, right) = (CARD.x + 160.0, CARD.right() - 36.0);
    let top = ROW_TOP + ROW * row as f32;
    let mut out = Vec::new();
    let (mut x, mut line, mut blank) = (left, 0, 0);
    let bits = order.sentence(trade, crops);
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
        // "then" begins a line, so its blank stays put while it is turned
        let then = line == 0 && words == "then" && !fills;
        if !tight && x + w + next > right || then {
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
    if line == 0 && order.then.is_none() {
        for bit in &mut out {
            bit.y += 20.0;
        }
    }
    out
}

impl Placed {
    fn pill(&self) -> Rect {
        Rect::new(self.x, self.y - 26.0, self.w, 37.0)
    }
}

impl World {
    pub(crate) fn open_orders(&mut self, robot: Option<usize>, events: &mut Vec<Event>) {
        let row = robot
            .or_else(|| self.robots.iter().position(|r| !r.ordered))
            .unwrap_or(self.choice.0 as usize);
        self.choice = (row.min(self.robots.len().saturating_sub(1)) as u32, 0);
        self.scene = Scene::Orders;
        self.scene_age = 0;
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_orders(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        if self.robots.is_empty() {
            self.scene = Scene::Farm;
            return;
        }
        let (mut row, mut blank) = (self.choice.0 as usize, self.choice.1 as usize);
        let n = self.robots[row]
            .order
            .blanks(self.robots[row].trade())
            .len();
        let mut turn = 0;
        if pressed.up || pressed.down {
            let rows = self.robots.len();
            row = if pressed.down {
                (row + 1) % rows
            } else {
                (row + rows - 1) % rows
            };
            let r = &self.robots[row];
            blank = blank.min(r.order.blanks(r.trade()).len() - 1);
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
                let first = row / ROWS * ROWS;
                let shown = self.robots.iter().enumerate().skip(first).take(ROWS);
                let hit = shown.into_iter().find_map(|(i, r)| {
                    let bit = place(&r.order, r.trade(), i - first, self.crops())
                        .into_iter()
                        .find(|bit| bit.blank.is_some() && bit.pill().contains(at))?;
                    Some((i, bit.blank?))
                });
                if let Some((i, b)) = hit {
                    (row, blank) = (i, b);
                    turn = i32::from(pressed.mouse_left) - i32::from(pressed.mouse_right);
                } else if pressed.mouse_left && self.robots.len() > ROWS && turner().contains(at) {
                    // on to the next four, and round to the first
                    row = if first + ROWS < self.robots.len() {
                        first + ROWS
                    } else {
                        0
                    };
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
            let quirky = self.quirky_seeds();
            let r = &mut self.robots[row];
            let blank = r.order.blanks(r.trade())[blank];
            r.order.turn_among(r.kind, blank, turn, quirky);
            // what it was at is dropped, half done or not
            r.job = None;
            r.mate = None;
            r.work = 0.0;
            r.second = false;
            events.push(Event::Turned);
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
            self.scene = Scene::Farm;
            self.scene_age = 0;
            self.farmer.busy = self.farmer.busy.max(0.2);
            events.push(Event::PanelClosed { ordered: fresh });
        }
    }
}

fn button() -> Rect {
    Rect::new(CARD.right() - 236.0, CARD.bottom() - 62.0, 210.0, 46.0)
}

/// Turns to the next four robots.
fn turner() -> Rect {
    Rect::new(CARD.right() - 216.0, CARD.y + 20.0, 190.0, 46.0)
}

pub fn draw(world: &World, d: &mut DrawList) {
    let t = (world.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("panel", 0);
    p.fill_a(INK, 0.45, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
    p.sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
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
    let first = world.choice.0 as usize / ROWS * ROWS;
    if world.robots.len() > ROWS {
        let at = turner();
        let pages = world.robots.len().div_ceil(ROWS);
        p.tag("panel", 2)
            .sh1(GOLD_L, 2.4, rr(at.x, at.y, at.w, at.h, 15.0));
        let words = format!("Robots {} of {pages}", first / ROWS + 1);
        letters::text(
            p.d,
            Face::Plain,
            at.x + 18.0,
            at.y + 31.0,
            21.0,
            INK,
            &words,
        );
        let (x, y) = (at.right() - 24.0, at.center().y);
        p.fill(
            INK,
            &poly(&[(x - 9.0, y - 5.0), (x + 9.0, y - 5.0), (x, y + 8.0)]),
        );
    }
    let away = world.everybody().count() - world.robots.len();
    for i in first..first + ROWS {
        let top = ROW_TOP + ROW * (i - first) as f32;
        let here = world.robots.get(i);
        let chosen = world.choice.0 as usize == i && here.is_some();
        p.tag("order", i as u32);
        if chosen {
            p.fill(
                GROUND_3,
                &rr(CARD.x + 16.0, top, CARD.w - 32.0, ROW - 8.0, 18.0),
            );
        }
        let (px, py) = (CARD.x + 84.0, top + 57.0);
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
        for bit in place(&r.order, r.trade(), i - first, world.crops()) {
            let Some(blank) = bit.blank else {
                letters::text(p.d, Face::Plain, bit.x, bit.y, SIZE, INK, bit.words);
                continue;
            };
            let at = bit.pill();
            let on = chosen && world.choice.1 as usize == blank;
            let own = matches!(
                r.order.blanks(r.trade())[blank],
                Blank::Own | Blank::Wind | Blank::Then
            );
            let color = if on {
                GOLD
            } else if own {
                TEAL_L
            } else {
                GLOVE
            };
            p.sh1(
                color,
                if on { 3.4 } else { 2.0 },
                rr(at.x, at.y, at.w, at.h, 13.0),
            );
            letters::text(p.d, Face::Plain, bit.x + PAD, bit.y, SIZE, INK, bit.words);
        }
    }
    let at = button();
    let fresh = world.robots.iter().any(|r| !r.ordered);
    p.tag("panel", 1);
    p.sh1(LEAF, 3.0, rr(at.x, at.y, at.w, at.h, 16.0));
    let words = if fresh { "To work! {b}" } else { "Done {b}" };
    letters::centered(
        p.d,
        Face::Plain,
        at.center().x,
        at.y + 31.0,
        25.0,
        GLOVE,
        words,
    );
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 36.0,
        CARD.bottom() - 32.0,
        20.0,
        BROWN,
        "The farm waits while you read. Green blanks are each robot's own choice.",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::orders::Then;

    /// Every sort of robot there can be an order for.
    fn trades() -> Vec<Trade> {
        let built = |flies| {
            Kind::ALL.map(|kind| Trade {
                kind,
                flies,
                built: true,
            })
        };
        let came = Kind::WOKEN.map(Trade::from);
        [&came[..], &built(false), &built(true)].concat()
    }

    /// Every order there is, by turning each blank through all its words.
    fn every_order(kind: Trade) -> Vec<Order> {
        let mut all = vec![Order {
            then: Some(Then::Rest),
            ..Order::first(kind.kind)
        }];
        let mut seen = 0;
        while seen < all.len() {
            let order = all[seen];
            seen += 1;
            for &blank in order.blanks(kind) {
                let mut next = order;
                next.turn_among(kind.kind, blank, 1, [true; 2]);
                if !all.contains(&next) {
                    all.push(next);
                }
            }
        }
        all
    }

    #[test]
    fn a_blank_stays_under_the_pointer_while_it_is_turned() {
        for kind in trades() {
            for order in every_order(kind) {
                let crops = Crop::PAIRS[0];
                for (i, &blank) in order.blanks(kind).iter().enumerate() {
                    let left = |order: &Order| {
                        let bits = place(order, kind, 0, crops);
                        let bit = bits.iter().find(|b| b.blank == Some(i)).unwrap();
                        (bit.x, bit.y)
                    };
                    let mut next = order;
                    next.turn_among(kind.kind, blank, 1, [true; 2]);
                    // one that grows too long for its line may still go to the next
                    if blank == Blank::Then || blank == Blank::Field && kind.kind == Kind::Waterer {
                        assert_eq!(left(&order), left(&next), "{kind:?} {order:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_order_fits_its_card() {
        for kind in trades() {
            for (order, crops) in every_order(kind)
                .into_iter()
                .flat_map(|order| Crop::PAIRS.map(|crops| (order, crops)))
            {
                for bit in place(&order, kind, 0, crops) {
                    let (right, bottom) = (bit.x + bit.w, bit.y + 11.0);
                    assert!(
                        right < CARD.right() - 16.0 && bottom <= ROW_TOP + ROW - 8.0,
                        "{kind:?} {order:?}: {} ends at {right}, {bottom}",
                        bit.words
                    );
                }
            }
        }
    }
}
