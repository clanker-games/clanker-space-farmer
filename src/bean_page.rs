//! The skybean's page: what the growth under way wants of every farm, what lies in the store for
//! it and what is on its way by pup, and who looks after it.

use crate::bean::GROWTHS;
use crate::bean_art::{Show, plant};
use crate::crop_art::picked;
use crate::folk_art::{Act, Folk, Who, folk};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::planet::*;
use crate::{Crop, Event, Scene, World};
use engine::prelude::*;

const CARD: Rect = Rect::new(110.0, 46.0, 1060.0, 590.0);
const SKY: Rect = Rect::new(CARD.x + 26.0, CARD.y + 74.0, 300.0, 490.0);
/// Where the farms' rows begin, and how high each is.
const LEFT: f32 = SKY.x + SKY.w + 26.0;
const TOP: f32 = CARD.y + 82.0;
const ROW: f32 = 66.0;

/// The news of a growth: what it is, and what whoever looked after it has for the farm.
pub(crate) fn grew(n: u32) -> (&'static str, &'static str) {
    match n {
        1 => (
            "It sprouts!",
            "Dash has one more rocket pup for you, for one more farm.",
        ),
        2 => (
            "Higher than the rocket!",
            "Gasket hung two lanterns on it: light for two more robots.",
        ),
        3 => (
            "It has pods!",
            "Burr straps them to your rocket pups. They carry more at a time.",
        ),
        4 => (
            "Into the clouds!",
            "Blip climbed up with two more lanterns: light for two more robots.",
        ),
        _ => (
            "Up, up, and out!",
            "There's a bud on it, up in space. Look!",
        ),
    }
}

/// What whoever looks after a growth says about it, and what they have for it.
fn keeps(who: Who) -> [&'static str; 2] {
    match who {
        Who::Dash => [
            "\"I carried it here! Now it carries on!\"",
            "For this growth: one more rocket pup",
        ],
        Who::Gasket => [
            "\"Slow and steady. I like it already.\"",
            "For this growth: lights for two more robots",
        ],
        Who::Burr => [
            "\"Good stem. Straight. Mostly.\"",
            "For this growth: room for more in every pup",
        ],
        Who::Blip => [
            "\"I can see my house! And your house!\"",
            "For this growth: lights for two more robots",
        ],
        Who::Crumb => [
            "\"One more good meal, dear, and it blooms.\"",
            "For this growth: the flower, and all it does",
        ],
    }
}

fn give_button() -> Rect {
    Rect::new(LEFT, CARD.bottom() - 74.0, 330.0, 50.0)
}

fn help_button() -> Rect {
    Rect::new(LEFT + 350.0, CARD.bottom() - 74.0, 330.0, 50.0)
}

impl World {
    pub(crate) fn open_bean(&mut self, events: &mut Vec<Event>) {
        self.farmer.moving = 0.0;
        self.pick = 0;
        self.go(Scene::Bean);
        events.push(Event::PanelOpened);
    }

    /// How many crops would go into it at one press.
    fn there_for_it(&self, crop: Crop) -> u32 {
        let basket = if crop.planet() == self.planet as usize {
            self.farmer.basket[crop.index()]
        } else {
            0
        };
        (self.bean_can_have(crop) + basket).min(self.bean_lacks()[crop as usize])
    }

    pub(crate) fn step_bean_page(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        self.bean_gulp = (self.bean_gulp - DT * 2.6).max(0.0);
        let pressed = input.newly_pressed(&self.prev);
        if self.scene_age < 8 {
            return;
        }
        let was = self.pick;
        if pressed.left || pressed.right || pressed.up || pressed.down {
            self.pick = 1 - self.pick.min(1);
        }
        let mut goes = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let q = vec2(x as f32, y as f32);
            for (i, at) in [give_button(), help_button()].into_iter().enumerate() {
                if at.contains(q) {
                    self.pick = i as u32;
                    goes |= pressed.mouse_left;
                }
            }
            leaves |= pressed.mouse_left && !CARD.contains(q);
        }
        if self.pick != was {
            events.push(Event::Chose);
        }
        if goes && self.pick == 1 {
            self.bean.helped = !self.bean.helped;
            events.push(Event::Turned);
        } else if goes && self.feed_all(events) == 0 {
            events.push(Event::Refused);
        }
        if leaves || self.wants_a_hoop() {
            self.go(Scene::Farm);
            self.farmer.busy = self.farmer.busy.max(0.3);
            events.push(Event::PanelClosed { ordered: false });
        }
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let t = (w.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let p = &mut p;
    p.tag("bean", 1)
        .sh1(CREAM, 4.0, rr(CARD.x, CARD.y, CARD.w, CARD.h, 24.0));
    let x = CARD.x + 30.0;
    letters::text(p.d, Face::Loud, x, CARD.y + 50.0, 36.0, INK, "The skybean");
    let (had, of) = w.bean_had();
    let words = format!(
        "Growth {} of {GROWTHS}: {had} of {of} crops",
        w.bean.grown + 1
    );
    letters::text(p.d, Face::Plain, LEFT, CARD.y + 47.0, 25.0, BROWN_S, &words);
    picture(w, p);
    for planet in 0..PLANETS as u32 {
        row(w, p, planet);
    }
    if let Some(who) = w.keeper() {
        let y = TOP + ROW * PLANETS as f32 + 26.0;
        for (i, words) in keeps(who).into_iter().enumerate() {
            let color = if i == 0 { BROWN } else { INK };
            let y = y + i as f32 * 28.0;
            letters::text(p.d, Face::Plain, LEFT, y, 23.0, color, words);
        }
    }
    let give: u32 = Crop::ALL.into_iter().map(|c| w.there_for_it(c)).sum();
    let words = if give > 0 {
        format!("{{a}} Give it {give}")
    } else {
        "Nothing here for it".to_string()
    };
    let helps = if w.bean.helped {
        "Idle robots carry: yes"
    } else {
        "Idle robots carry: no"
    };
    for (i, (at, words, color, ink)) in [
        (
            give_button(),
            words.as_str(),
            if give > 0 { LEAF } else { GLOVE_S },
            if give > 0 { GLOVE } else { BROWN_S },
        ),
        (
            help_button(),
            helps,
            if w.bean.helped { TEAL_L } else { GLOVE_S },
            INK,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        p.tag("button", i as u32);
        if w.pick as usize == i {
            p.sh1(
                GOLD,
                2.6,
                rr(at.x - 5.0, at.y - 5.0, at.w + 10.0, at.h + 10.0, 18.0),
            );
        }
        p.sh1(color, 2.6, rr(at.x, at.y, at.w, at.h, 14.0));
        letters::centered(
            p.d,
            Face::Plain,
            at.center().x,
            at.center().y + 9.0,
            25.0,
            ink,
            words,
        );
    }
    crate::hud::pill(
        p,
        640.0,
        "Arrows choose    {a} Do it    {b} Back to the farm",
    );
}

/// The bean as it stands, all of it, and whoever looks after it.
fn picture(w: &World, p: &mut Pen) {
    p.tag("bean", 2);
    let sky = rr(SKY.x, SKY.y, SKY.w, SKY.h, 18.0);
    p.sh1(NIGHT, 3.0, sky.clone());
    for i in 0..14u32 {
        let (x, y) = (
            SKY.x + 20.0 + crate::view::hash(i, 61) * (SKY.w - 40.0),
            SKY.y + 14.0 + crate::view::hash(i, 62) * 330.0,
        );
        p.fill(CREAM, &ell(x, y, 1.6, 1.6));
    }
    let ground = ell_n(
        SKY.x + SKY.w / 2.0,
        SKY.bottom() + 40.0,
        260.0,
        112.0,
        0.0,
        60,
    );
    p.fill(crate::view::land_of(MAIN).ground, &clipped(&ground, &sky));
    let show = Show {
        look: (0.6, 0.2),
        ..Show::of(w)
    };
    // the higher it is the farther off, so that all of it is in the picture
    let k = [1.35, 1.2, 1.0, 0.86, 0.72, 0.72][w.bean.grown.min(5) as usize];
    let foot = vec2(SKY.x + 132.0, SKY.bottom() - 34.0);
    p.at(foot.x, foot.y, 0.0, k, k, |p| plant(p, &show));
    if let Some(who) = w.keeper() {
        p.tag("folk", 9).at(
            SKY.right() - 52.0,
            SKY.bottom() - 16.0,
            0.0,
            0.9,
            0.9,
            |p| {
                folk(
                    p,
                    &Folk {
                        act: Act::Look,
                        look: (-0.8, -0.3),
                        ..Folk::still(who)
                    },
                )
            },
        );
    }
}

/// One farm's two crops: how much of each it has had, and what is there or on its way.
fn row(w: &World, p: &mut Pen, planet: u32) {
    let y = TOP + ROW * planet as f32;
    p.tag("row", planet);
    if planet.is_multiple_of(2) {
        p.fill(
            GROUND_3,
            &rr(LEFT - 10.0, y, CARD.right() - LEFT - 14.0, ROW - 4.0, 14.0),
        );
    }
    letters::text(
        p.d,
        Face::Plain,
        LEFT + 2.0,
        y + 38.0,
        23.0,
        INK,
        planet_name(planet),
    );
    let (wants, lacks) = (w.bean_wants(), w.bean_lacks());
    for (i, crop) in Crop::PAIRS[nth(planet)].into_iter().enumerate() {
        let x = LEFT + 146.0 + i as f32 * 274.0;
        let c = crop as usize;
        let (of, n) = (wants[c], wants[c] - lacks[c]);
        p.at(x + 14.0, y + 42.0, 0.0, 0.92, 0.92, |p| picked(p, crop));
        let bar = Rect::new(x + 40.0, y + 12.0, 122.0, 18.0);
        p.sh1(GLOVE_S, 2.0, rr(bar.x, bar.y, bar.w, bar.h, 8.0));
        let full = bar.w * n as f32 / of.max(1) as f32;
        if full > 6.0 {
            let color = if lacks[c] == 0 { LEAF } else { crop.color() };
            p.fill(color, &rr(bar.x, bar.y, full, bar.h, 8.0));
        }
        letters::text(
            p.d,
            Face::Loud,
            bar.right() + 10.0,
            y + 27.0,
            18.0,
            INK,
            &format!("{n}/{of}"),
        );
        if lacks[c] == 0 {
            crate::talk::tick(p, bar.x + 12.0, y + 46.0);
            continue;
        }
        let there = w.there_for_it(crop);
        let coming = if planet == w.planet {
            0
        } else {
            w.coming(w.planet, crop, None)
        };
        let words = match (there, coming) {
            (0, 0) => "none here".to_string(),
            (n, 0) => format!("{n} here"),
            (0, m) => format!("{m} on the way"),
            (n, m) => format!("{n} here, {m} coming"),
        };
        let color = if there > 0 { LEAF } else { BROWN };
        letters::text(p.d, Face::Plain, bar.x + 2.0, y + 52.0, 19.0, color, &words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_its_words_fit_the_page() {
        for who in Who::ALL {
            for words in keeps(who) {
                let right = LEFT + letters::width(Face::Plain, words, 23.0);
                assert!(right < CARD.right() - 12.0, "{words} ends at {right}");
            }
        }
        for planet in 0..PLANETS as u32 {
            let wide = letters::width(Face::Plain, planet_name(planet), 23.0);
            assert!(wide < 134.0, "{} is {wide} wide", planet_name(planet));
        }
        let wide = letters::width(Face::Plain, "60 here, 60 coming", 19.0);
        assert!(wide < 226.0, "{wide}");
        let wide = letters::width(Face::Loud, "100/100", 18.0);
        assert!(wide < 100.0, "{wide}");
    }
}
