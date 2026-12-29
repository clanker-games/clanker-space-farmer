//! The market stall: nobody keeps it but its till. Crops for cogs, one crop for the other, and
//! a small crate to buy when the basket is empty. One of the two crops is wanted at a time and
//! pays better.

use crate::crop_art::picked;
use crate::lab::{Quirk, Quirks};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::nth;
use crate::talk::{done, pill, purse};
use crate::town_art::{self, awning};
use crate::{Event, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deal {
    SellFirst,
    SellSecond,
    SwapFirst,
    SwapSecond,
    Crate,
    /// So many crops with the quirk that is the talk of the market.
    Quirky,
    /// So many of a crop that grows on another planet, out of the store.
    Far,
}

/// Crops of the planet's two, and cogs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    pub crops: [u32; 2],
    pub cogs: u32,
}

impl Deal {
    pub const ALL: [Deal; 7] = [
        Deal::SellFirst,
        Deal::SellSecond,
        Deal::SwapFirst,
        Deal::SwapSecond,
        Deal::Crate,
        Deal::Quirky,
        Deal::Far,
    ];

    fn name(self) -> &'static str {
        match self {
            Deal::SellFirst | Deal::SellSecond | Deal::Quirky | Deal::Far => "Sell",
            Deal::SwapFirst | Deal::SwapSecond => "Swap",
            Deal::Crate => "Buy",
        }
    }
}

fn only(i: usize, n: u32) -> [u32; 2] {
    let mut out = [0; 2];
    out[i] = n;
    out
}

/// Where the first planet's stall is traded at.
pub const STALL: Vec2 = vec2(23.6 * crate::planet::T, 1.5 * crate::planet::T + 34.0);

impl World {
    /// Where the stall is traded at here, if there is one.
    pub fn stall(&self) -> Option<Vec2> {
        let at = self.map().prop(town_art::Prop::Stall)?;
        Some(at + vec2(0.0, 34.0))
    }

    /// The crop everybody wants just now, by its place in the pair, and the seconds until they
    /// want the other.
    pub fn wanted(&self) -> (usize, u32) {
        let lasts = (self.tuning.wish.max(1.0) * 60.0) as u32;
        (
            (self.steps / lasts % 2) as usize,
            (lasts - self.steps % lasts) / 60,
        )
    }

    /// The deals there are: some only with the biology table out of its box, or once the rocket
    /// flies.
    pub fn deals(&self) -> Vec<Deal> {
        let open = |deal: &Deal| match deal {
            Deal::Quirky => self.lab.open,
            Deal::Far => self.flown != 0,
            _ => true,
        };
        Deal::ALL.into_iter().filter(open).collect()
    }

    /// The crop from another planet that they would like to try here just now.
    pub fn longed_for(&self) -> crate::Crop {
        let far = |c: &crate::Crop| c.planet() != nth(self.planet);
        let all: Vec<crate::Crop> = crate::Crop::ALL.into_iter().filter(far).collect();
        let turn = self.steps as usize / ((self.tuning.wish.max(1.0) * 60.0) as usize);
        all[turn % all.len()]
    }

    /// The quirk everybody talks of just now, one of those in the farmer's jars.
    pub fn talked_of(&self) -> Quirk {
        let known: Vec<Quirk> = self.lab.known.iter().collect();
        let turn = self.steps as usize / ((self.tuning.wish.max(1.0) * 60.0) as usize);
        known
            .get(turn % known.len().max(1))
            .copied()
            .unwrap_or(Quirk::Big)
    }

    /// What a deal takes, and what it gives. Of quirky crops it takes any of the kind it wants,
    /// so they are not told here.
    pub fn terms(&self, deal: Deal) -> (Load, Load) {
        let k = &self.tuning;
        let sell = |i: usize| {
            let cogs = k.stall_pays[usize::from(self.wanted().0 == i)];
            (
                Load {
                    crops: only(i, k.stall_sells),
                    cogs: 0,
                },
                Load {
                    crops: [0; 2],
                    cogs,
                },
            )
        };
        let swap = |i: usize| {
            let load = |i, n| Load {
                crops: only(i, n),
                cogs: 0,
            };
            (load(i, k.stall_swaps[0]), load(1 - i, k.stall_swaps[1]))
        };
        match deal {
            Deal::SellFirst => sell(0),
            Deal::SellSecond => sell(1),
            Deal::SwapFirst => swap(0),
            Deal::SwapSecond => swap(1),
            Deal::Quirky => (
                Load::default(),
                Load {
                    crops: [0; 2],
                    cogs: k.stall_quirky[1],
                },
            ),
            Deal::Far => (
                Load::default(),
                Load {
                    crops: [0; 2],
                    cogs: k.stall_far[1],
                },
            ),
            Deal::Crate => (
                Load {
                    crops: [0; 2],
                    cogs: k.stall_crate,
                },
                Load {
                    crops: [2, 2],
                    cogs: 0,
                },
            ),
        }
    }

    /// Whether the farmer has what a deal takes, and room for what it gives.
    pub fn can_trade(&self, deal: Deal) -> bool {
        if deal == Deal::Quirky {
            let has = self.farmer.odds.count(Some(self.talked_of()), None);
            return has >= self.tuning.stall_quirky[0];
        }
        if deal == Deal::Far {
            return self.stored(self.longed_for()) >= self.tuning.stall_far[0];
        }
        let (give, get) = self.terms(deal);
        let has = (self.farmer.basket.of(self.planet).iter())
            .zip(give.crops)
            .all(|(&n, takes)| n >= takes);
        let after = self.farmer.carries() + get.crops[0] + get.crops[1];
        has && self.town.cogs >= give.cogs
            && after <= self.basket_room() + give.crops[0] + give.crops[1]
    }

    pub(crate) fn trade(&mut self, deal: Deal, events: &mut Vec<Event>) {
        if !self.can_trade(deal) {
            events.push(Event::Refused);
            return;
        }
        let (mut give, get) = self.terms(deal);
        if deal == Deal::Quirky {
            let quirk = Some(self.talked_of());
            give.crops = self
                .farmer
                .odds
                .take(quirk, None, self.tuning.stall_quirky[0])
                .of(self.planet);
        }
        if deal == Deal::Far {
            self.store[self.longed_for() as usize] -= self.tuning.stall_far[0];
        }
        for (i, crop) in self.pair().into_iter().enumerate() {
            // the plain ones go over the counter first
            if deal != Deal::Quirky {
                let had = self.farmer.basket[crop];
                self.farmer.odds.shift(crop as usize, give.crops[i], had);
            }
            self.farmer.basket[crop] = self.farmer.basket[crop] - give.crops[i] + get.crops[i];
        }
        self.town.cogs = self.town.cogs - give.cogs + get.cogs;
        self.town.rang = 0.0;
        events.push(Event::Traded { deal });
    }

    pub(crate) fn open_stall(&mut self, events: &mut Vec<Event>) {
        self.pick = 0;
        self.farmer.moving = 0.0;
        self.go(Scene::Stall);
        events.push(Event::PanelOpened);
    }

    pub(crate) fn step_stall(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let n = self.deals().len() as u32;
        let (acts, leaves) = self.choose(input, n, CARD, row, false, events);
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if acts {
            self.trade(self.deals()[self.pick as usize], events);
        }
    }

    /// Moves the choice on a card of `n` places with the arrows or the mouse, across it or down
    /// it: whether the place chosen is pressed, and whether the card is left.
    pub(crate) fn choose(
        &mut self,
        input: &Input,
        n: u32,
        card: Rect,
        place: fn(u32) -> Rect,
        across: bool,
        events: &mut Vec<Event>,
    ) -> (bool, bool) {
        let pressed = input.newly_pressed(&self.prev);
        let was = self.pick;
        let (on, before) = if across {
            (pressed.right, pressed.left)
        } else {
            (pressed.down, pressed.up)
        };
        if on {
            self.pick = (self.pick + 1) % n;
        } else if before {
            self.pick = (self.pick + n - 1) % n;
        }
        let mut acts = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let at = vec2(x as f32, y as f32);
            if let Some(i) = (0..n).find(|&i| place(i).contains(at)) {
                self.pick = i;
                acts |= pressed.mouse_left;
            } else if pressed.mouse_left && (!card.contains(at) || done(card).contains(at)) {
                leaves = true;
            }
        }
        if self.pick != was {
            events.push(Event::Chose);
        }
        if self.scene_age < 8 {
            return (false, false);
        }
        (acts && !leaves, leaves)
    }
}

const CARD: Rect = Rect::new(176.0, 96.0, 760.0, 588.0);

fn row(i: u32) -> Rect {
    Rect::new(
        CARD.x + 22.0,
        CARD.y + 84.0 + i as f32 * 63.5,
        CARD.w - 44.0,
        60.0,
    )
}

/// So many of a thing side by side from `x`, and where they end.
fn pile(p: &mut Pen, x: f32, y: f32, load: &Load, crops: [crate::Crop; 2], color: Color) -> f32 {
    let mut x = x;
    for (i, crop) in crops.into_iter().enumerate() {
        let n = load.crops[i];
        if n == 0 {
            continue;
        }
        for k in 0..n {
            p.at(x + 18.0 + k as f32 * 27.0, y + 18.0, 0.0, 1.05, 1.05, |p| {
                picked(p, crop)
            });
        }
        x += n as f32 * 27.0 + 24.0;
    }
    if load.cogs > 0 {
        purse(p, x + 18.0, y + 11.0, 32.0, color, &load.cogs.to_string());
        x += 78.0;
    }
    x
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let crops = w.pair();
    p.tag("stall", 0);
    for x in [CARD.x + 16.0, 1090.0] {
        p.path(&[vec2(x, 760.0), vec2(x, 60.0)], 34.0, INK);
        p.path(&[vec2(x, 760.0), vec2(x, 60.0)], 25.0, WOOD_S);
    }
    // the counter it all stands on
    let front = p.sh1(WOOD, 4.0, rr(120.0, 640.0, 1040.0, 120.0, 10.0));
    p.shade(WOOD_S, &front, &rr(100.0, 700.0, 1100.0, 80.0, 0.0));
    p.sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 24.0));
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 34.0,
        CARD.y + 66.0,
        34.0,
        INK,
        "Fair swaps",
    );
    // who wants what, and for how long
    let (wish, left) = w.wanted();
    let words = format!("Wanted: {}", crops[wish].plural());
    let wide = letters::width(Face::Plain, &words, 23.0) + 96.0;
    let x = CARD.right() - 28.0 - wide;
    p.sh1(GOLD_L, 2.4, rr(x, CARD.y + 34.0, wide, 42.0, 15.0));
    p.at(x + 24.0, CARD.y + 69.0, bounce(t) * 0.06, 0.86, 0.86, |p| {
        picked(p, crops[wish])
    });
    letters::text(p.d, Face::Plain, x + 44.0, CARD.y + 63.0, 23.0, INK, &words);
    // a small clock that empties
    let all = w.tuning.wish.max(1.0);
    let k = (left as f32 / all).clamp(0.0, 1.0);
    let c = vec2(x + wide - 24.0, CARD.y + 55.0);
    p.sh1(GLOVE, 2.0, ell(c.x, c.y, 12.0, 12.0));
    let mut slice = vec![c];
    let n = (k * 16.0).ceil().max(1.0) as i32;
    for i in 0..=n {
        let a = -std::f32::consts::FRAC_PI_2 - std::f32::consts::TAU * k * i as f32 / n as f32;
        slice.push(c + Vec2::from_angle(a) * 10.0);
    }
    p.fill(RED_L, &slice);
    for (i, deal) in w.deals().into_iter().enumerate() {
        let at = row(i as u32);
        let here = w.pick == i as u32;
        let can = w.can_trade(deal);
        let (give, get) = w.terms(deal);
        p.tag("deal", i as u32);
        if here {
            p.fill(GROUND_3, &rr(at.x, at.y, at.w, at.h, 18.0));
        }
        letters::text(
            p.d,
            Face::Loud,
            at.x + 22.0,
            at.y + 43.0,
            25.0,
            if can { INK } else { BROWN },
            deal.name(),
        );
        let color = if w.town.cogs < give.cogs { RED } else { INK };
        let y = at.y + at.h / 2.0;
        if deal == Deal::Quirky {
            // any crop will do, so long as it has the quirk
            let quirk = w.talked_of();
            for k in 0..w.tuning.stall_quirky[0] {
                p.at(
                    at.x + 148.0 + k as f32 * 38.0,
                    y + 18.0,
                    0.0,
                    0.92,
                    0.92,
                    |p| crate::lab_art::picked(p, crops[k as usize % 2], Quirks::of(&[quirk])),
                );
            }
            let x = at.x + 142.0 + w.tuning.stall_quirky[0] as f32 * 38.0;
            letters::text(p.d, Face::Plain, x, y + 7.0, 22.0, BROWN_S, quirk.name());
        }
        if deal == Deal::Far {
            let crop = w.longed_for();
            for k in 0..w.tuning.stall_far[0] {
                p.at(
                    at.x + 148.0 + k as f32 * 27.0,
                    y + 18.0,
                    0.0,
                    1.0,
                    1.0,
                    |p| picked(p, crop),
                );
            }
            let x = at.x + 142.0 + w.tuning.stall_far[0] as f32 * 27.0;
            letters::text(p.d, Face::Plain, x, y + 6.0, 17.0, BROWN_S, "in store");
        }
        pile(&mut p, at.x + 130.0, y, &give, crops, color);
        // an arrow from one to the other
        let nudge = if here { bounce(t) * 3.0 } else { 0.0 };
        p.at(at.x + 350.0 + nudge, y, 0.0, 1.0, 1.0, |p| {
            p.sh1(
                if can { LEAF } else { GLOVE_S },
                2.4,
                poly(&[
                    (-26.0, -7.0),
                    (4.0, -7.0),
                    (4.0, -17.0),
                    (27.0, 0.0),
                    (4.0, 17.0),
                    (4.0, 7.0),
                    (-26.0, 7.0),
                ]),
            );
        });
        pile(&mut p, at.x + 410.0, y, &get, crops, INK);
        if !can {
            // what is missing, in a word
            let words = if w.town.cogs < give.cogs {
                "Too few cogs"
            } else if deal == Deal::Far {
                "Not flown in"
            } else if deal == Deal::Quirky
                || (w.farmer.basket.of(w.planet).iter())
                    .zip(give.crops)
                    .any(|(&n, takes)| n < takes)
            {
                "Too few"
            } else {
                "No room"
            };
            let wide = letters::width(Face::Plain, words, 20.0);
            letters::text(
                p.d,
                Face::Plain,
                at.right() - 18.0 - wide,
                at.y + 41.0,
                20.0,
                BROWN,
                words,
            );
        }
    }
    p.tag("stall", 1);
    // what the farmer has
    let y = CARD.bottom() - 46.0;
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 36.0,
        CARD.bottom() - 28.0,
        22.0,
        BROWN_S,
        "{a} Trade    You have",
    );
    let mut x = CARD.x + 58.0 + letters::width(Face::Plain, "{a} Trade    You have", 22.0);
    for (i, crop) in crops.into_iter().enumerate() {
        p.at(x + 6.0, y + 20.0, 0.0, 0.72, 0.72, |p| picked(p, crop));
        x = letters::text(
            p.d,
            Face::Loud,
            x + 22.0,
            y + 18.0,
            20.0,
            INK,
            &w.farmer.basket[crops[i]].to_string(),
        ) + 16.0;
    }
    purse(
        &mut p,
        x + 8.0,
        y + 18.0,
        22.0,
        INK,
        &w.town.cogs.to_string(),
    );
    pill(&mut p, done(CARD), LEAF, "Done {b}");
    p.at(628.0, 6.0, 0.0, 2.6, 2.6, |p| {
        awning(p, 0.0, 0.0, 390.0, 22.0, GOLD, CREAM)
    });
    p.tag("till", 0);
    let glad = w.town.rang;
    p.at(1034.0, 660.0, 0.0, 3.1, 3.1, |p| {
        town_art::till(p, glad, (-0.7, 0.1 + w.pick as f32 * 0.12))
    });
    if glad < 0.8 {
        // the trade flies up out of it
        let u = glad / 0.8;
        for i in 0..6 {
            let a = -std::f32::consts::PI * (0.14 + 0.144 * i as f32);
            let at = vec2(1034.0, 490.0) + Vec2::from_angle(a) * (60.0 + 90.0 * u);
            let r = 11.0 * (1.0 - u);
            crate::folk_art::cog(&mut p, at.x, at.y, u * 4.0 + i as f32, r / 9.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tuning;

    #[test]
    fn no_round_of_trades_makes_something_from_nothing() {
        let mut w = World::new(1, Tuning::default());
        for steps in [0, (w.tuning.wish * 60.0) as u32] {
            w.steps = steps;
            // what a crop of each kind sells for
            let (one, two) = (w.terms(Deal::SellFirst), w.terms(Deal::SellSecond));
            let worth = [
                one.1.cogs as f32 / one.0.crops[0] as f32,
                two.1.cogs as f32 / two.0.crops[1] as f32,
            ];
            let value = |l: &Load| {
                l.crops[0] as f32 * worth[0] + l.crops[1] as f32 * worth[1] + l.cogs as f32
            };
            // a quirky crop is grown, and no deal gives one, so what it pays leads nowhere
            for deal in Deal::ALL
                .into_iter()
                .filter(|&d| d != Deal::Quirky && d != Deal::Far)
            {
                let (give, get) = w.terms(deal);
                assert!(value(&get) <= value(&give) + 0.01, "{deal:?}");
            }
        }
    }
}
