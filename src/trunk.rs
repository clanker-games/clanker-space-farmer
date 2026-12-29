//! The dressing-up trunk in Blip's melon: overalls in six colors, a few cogs for each the first
//! time. They do nothing but look fine, on foot and on the tractor.

use crate::farmer_art::{Farmer, farmer};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::talk::{done, pill, purse};
use crate::{Event, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overalls {
    #[default]
    Denim,
    Barn,
    Leaf,
    Plum,
    Sunny,
    Night,
}

impl Overalls {
    pub const ALL: [Overalls; 6] = [
        Overalls::Denim,
        Overalls::Barn,
        Overalls::Leaf,
        Overalls::Plum,
        Overalls::Sunny,
        Overalls::Night,
    ];

    fn name(self) -> &'static str {
        match self {
            Overalls::Denim => "Denim",
            Overalls::Barn => "Barn red",
            Overalls::Leaf => "Leaf",
            Overalls::Plum => "Plum",
            Overalls::Sunny => "Sunny",
            Overalls::Night => "Night",
        }
    }

    /// The cloth, and its shaded side.
    pub fn cloth(self) -> (Color, Color) {
        match self {
            Overalls::Denim => (DENIM, DENIM_S),
            Overalls::Barn => (RED, RED_S),
            Overalls::Leaf => (LEAF, Color::hex(0x4f7d27)),
            Overalls::Plum => (PLUM, Color::hex(0x6d4c84)),
            Overalls::Sunny => (GOLD, GOLD_S),
            Overalls::Night => (NIGHT_2, NIGHT),
        }
    }
}

const CARD: Rect = Rect::new(110.0, 118.0, 1060.0, 484.0);

fn place(i: u32) -> Rect {
    Rect::new(
        CARD.x + 26.0 + i as f32 * 169.0,
        CARD.y + 92.0,
        163.0,
        308.0,
    )
}

impl World {
    pub(crate) fn open_trunk(&mut self, events: &mut Vec<Event>) {
        self.pick = self.town.wears as u32;
        self.farmer.moving = 0.0;
        self.go(Scene::Trunk);
        events.push(Event::PanelOpened);
    }

    pub fn has_overalls(&self, kind: Overalls) -> bool {
        kind == Overalls::Denim || self.town.trunk.contains(&kind)
    }

    pub(crate) fn step_trunk(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        let n = Overalls::ALL.len() as u32;
        let (acts, leaves) = self.choose(input, n, CARD, place, true, events);
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if acts {
            let kind = Overalls::ALL[self.pick as usize];
            if !self.has_overalls(kind) {
                if self.town.cogs < self.tuning.overalls {
                    events.push(Event::Refused);
                    return;
                }
                self.town.cogs -= self.tuning.overalls;
                self.town.trunk.push(kind);
            }
            self.town.wears = kind;
            events.push(Event::Dressed { kind });
        }
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    p.tag("trunk", 0);
    p.fill_a(INK, 0.45, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
    p.sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 26.0));
    letters::text(
        p.d,
        Face::Loud,
        CARD.x + 36.0,
        CARD.y + 64.0,
        36.0,
        INK,
        "Dressing up",
    );
    let mine = w.town.cogs.to_string();
    let wide = letters::width(Face::Loud, &mine, 30.0);
    purse(
        &mut p,
        CARD.right() - 54.0 - wide,
        CARD.y + 62.0,
        30.0,
        INK,
        &mine,
    );
    for (i, kind) in Overalls::ALL.into_iter().enumerate() {
        let at = place(i as u32);
        let here = w.pick == i as u32;
        p.tag("overalls", i as u32);
        p.fill(
            if here { GOLD_L } else { GROUND_3 },
            &rr(at.x, at.y, at.w, at.h, 20.0),
        );
        let c = at.center().x;
        let hop = if here { bounce(t).abs() * 5.0 } else { 0.0 };
        p.at(c, at.y + 226.0 - hop, 0.0, 1.72, 1.72, |p| {
            farmer(
                p,
                &Farmer {
                    overalls: kind.cloth(),
                    ribbon: w.town.owns(crate::Good::Ribbon),
                    ..Farmer::STILL
                },
            )
        });
        letters::centered(p.d, Face::Loud, c, at.y + 262.0, 18.0, INK, kind.name());
        let y = at.y + 292.0;
        if w.town.wears == kind {
            letters::centered(p.d, Face::Plain, c, y, 21.0, LEAF, "On you");
        } else if w.has_overalls(kind) {
            letters::centered(p.d, Face::Plain, c, y, 21.0, BROWN, "Yours");
        } else {
            let price = w.tuning.overalls;
            let color = if w.town.cogs >= price { INK } else { RED };
            purse(&mut p, c - 20.0, y, 22.0, color, &price.to_string());
        }
    }
    p.tag("trunk", 1);
    letters::text(
        p.d,
        Face::Plain,
        CARD.x + 38.0,
        CARD.bottom() - 28.0,
        22.0,
        BROWN_S,
        "{a} Put it on    Blip wants cogs only the first time.",
    );
    pill(&mut p, done(CARD), LEAF, "Done {b}");
}
