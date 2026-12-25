//! A player made of code, who plays the whole game through the buttons and the pointer.
#![allow(dead_code)]

use engine::prelude::*;
use space_farmer::*;

/// What it wants each robot told, in the order they wake.
pub struct Bot {
    pub orders: [Order; 4],
    /// Whether it uses the robots at all, and the tractor.
    pub robots: bool,
    pub tractor: bool,
    /// It rests this many steps of every hundred, as hands do.
    pub idle: u64,
    /// It stops farming once all four robots have their orders and the furrow is round.
    pub rests: bool,
    /// It flies on to the next planet.
    pub flies_on: bool,
    beat: u64,
    was: Vec2,
    round_it: u32,
}

pub fn order(what: What, field: u8, pond: u8, crate_: u8, own: bool, wind: bool) -> Order {
    Order {
        what,
        field,
        pond,
        crate_,
        own,
        wind,
        then: None,
    }
}

impl Bot {
    pub fn new() -> Bot {
        Bot {
            orders: [
                order(What::Either, 0, 0, 0, false, false),
                order(What::Either, 0, 0, 0, false, false),
                order(What::Melons, 3, 0, 0, true, false),
                order(What::Either, 0, 0, 0, false, false),
            ],
            robots: true,
            tractor: true,
            idle: 0,
            rests: false,
            flies_on: false,
            beat: 0,
            was: Vec2::ZERO,
            round_it: 0,
        }
    }

    fn toward(w: &World, to: Vec2, near: f32) -> Option<Input> {
        let from = if w.farmer.driving {
            w.tractor.pos
        } else {
            w.farmer.pos
        };
        let e = w.tuning.wrap.delta(from, to);
        if e.length() <= near {
            return None;
        }
        let (x, y) = (
            e.x.abs() > 4.0 && e.x.abs() > e.y.abs() * 0.4,
            e.y.abs() > 4.0 && e.y.abs() > e.x.abs() * 0.4,
        );
        Some(Input {
            right: x && e.x > 0.0,
            left: x && e.x < 0.0,
            down: y && e.y > 0.0,
            up: y && e.y < 0.0,
            ..Input::NONE
        })
    }

    pub fn input(&mut self, w: &World) -> Input {
        self.beat += 1;
        let tap = self.beat.is_multiple_of(4);
        if self.beat % 100 < self.idle && w.scene == Scene::Farm && !w.farmer.driving {
            return Input::NONE;
        }
        match w.scene {
            Scene::Title | Scene::Launch | Scene::End | Scene::Sheet => Input {
                a: tap && (w.scene == Scene::Title || w.scene == Scene::End && self.flies_on),
                ..Input::NONE
            },
            Scene::Orders => self.fill_in(w, tap),
            Scene::Weld => weld(w),
            Scene::Farm => {
                let input = self.farm(w, tap);
                // up against something: a few steps down and it goes round
                if self.beat.is_multiple_of(40) {
                    let walks = input.axis_x() != 0.0 || input.axis_y() != 0.0;
                    if walks && self.was.distance(w.farmer.pos) < 12.0 {
                        self.round_it = 45;
                    }
                    self.was = w.farmer.pos;
                }
                if self.round_it > 0 {
                    self.round_it -= 1;
                    return Input {
                        down: true,
                        ..Input::NONE
                    };
                }
                input
            }
        }
    }

    fn fill_in(&self, w: &World, tap: bool) -> Input {
        if !tap {
            return Input::NONE;
        }
        for (i, r) in w.robots.iter().enumerate() {
            for (b, &blank) in r.order.blanks(r.kind).iter().enumerate() {
                let (now, want) = (r.order, self.orders[i]);
                let same = match blank {
                    Blank::What => now.what == want.what,
                    Blank::Field => now.field == want.field,
                    Blank::Pond => now.pond == want.pond,
                    Blank::Crate => now.crate_ == want.crate_,
                    Blank::Own => now.own == want.own,
                    Blank::Wind => now.wind == want.wind,
                    // it takes the word as it comes, unless it was told where
                    Blank::Then => want.then.is_none() || now.then == want.then,
                };
                if same {
                    continue;
                }
                if w.choice.0 as usize != i {
                    return Input {
                        down: true,
                        ..Input::NONE
                    };
                }
                return if w.choice.1 as usize != b {
                    Input {
                        right: true,
                        ..Input::NONE
                    }
                } else {
                    Input {
                        a: true,
                        ..Input::NONE
                    }
                };
            }
        }
        Input {
            b: true,
            ..Input::NONE
        }
    }

    fn farm(&self, w: &World, tap: bool) -> Input {
        let press = Input {
            a: tap,
            ..Input::NONE
        };
        let hold = Input {
            a: true,
            ..Input::NONE
        };
        let wrap = w.tuning.wrap;
        if w.farmer.driving {
            if w.round > 0 {
                return press;
            }
            let row = vec2(w.tractor.pos.x, RING_Y + 14.0);
            return if (wrap.delta(w.tractor.pos, row).y).abs() > 14.0 {
                Bot::toward(w, row, 1.0).unwrap_or(Input::NONE)
            } else {
                Input {
                    right: true,
                    ..Input::NONE
                }
            };
        }
        if self.robots && w.waiting().is_some() {
            return Input {
                start: tap,
                ..Input::NONE
            };
        }
        if w.full() {
            return Bot::toward(w, DOOR + vec2(0.0, 20.0), 14.0).unwrap_or(press);
        }
        if self.rests && w.robots.len() == 4 && w.round > 0 && w.farmer.carries() == 0 {
            return Input::NONE;
        }
        let carries = w.farmer.carries();
        if carries >= w.basket_room() {
            return Bot::toward(w, HOPPER + vec2(20.0, 24.0), 20.0).unwrap_or(hold);
        }
        if self.tractor && w.robots.len() >= 2 && w.round == 0 {
            return Bot::toward(w, w.tractor.pos + vec2(0.0, -20.0), 16.0).unwrap_or(press);
        }
        // the nearest tile with something to do
        let lacks = |crop: Crop| w.cargo[crop.index()] < w.goal();
        let [one, two] = w.crops();
        let dry = w.tuning.wet * 0.3;
        let mut best: Option<(f32, usize)> = None;
        for (i, tile) in w.tiles.iter().enumerate() {
            if !tile.tilled {
                continue;
            }
            // what a robot sees to is left to it, but for what it has let dry out
            let cared = |kind: Kind| {
                self.robots
                    && w.robots
                        .iter()
                        .any(|r| r.kind == kind && r.ordered && r.order.in_field(field_of(i)))
            };
            let cost = if tile.ripe().is_some() {
                if cared(Kind::Picker) { 400.0 } else { 0.0 }
            } else if tile.crop.is_none() {
                if cared(Kind::Planter) { 400.0 } else { 30.0 }
            } else if tile.thirsty() && tile.wet < dry && w.farmer.can > 0 {
                if cared(Kind::Waterer) { 300.0 } else { 20.0 }
            } else {
                continue;
            };
            let cost = cost + wrap.distance(w.farmer.pos, w.map().tile_at(i));
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, i));
            }
        }
        let thirst = w.tiles.iter().any(|t| t.thirsty() && t.wet < dry);
        if w.farmer.can == 0 && thirst && best.is_none_or(|b| b.0 > 120.0) {
            let pond = |i: usize| bank_of(w, i);
            let to = if wrap.distance(w.farmer.pos, pond(0)) < wrap.distance(w.farmer.pos, pond(1))
            {
                pond(0)
            } else {
                pond(1)
            };
            return Bot::toward(w, to, 14.0).unwrap_or(hold);
        }
        // when a hauler is not there yet, empty the crates by hand
        let hauled = w.robots.iter().any(|r| r.kind == Kind::Hauler);
        if carries == 0 && !hauled && w.crates[0].iter().sum::<u32>() >= 8 {
            return Bot::toward(w, w.map().crates[0] + vec2(0.0, 22.0), 12.0).unwrap_or(press);
        }
        let Some((_, i)) = best else {
            if carries > 0 {
                return Bot::toward(w, HOPPER + vec2(20.0, 24.0), 20.0).unwrap_or(hold);
            }
            return Input::NONE;
        };
        // the seed the rocket lacks most
        let want = if field_of(i) == 1 && lacks(two) || !lacks(one) {
            two
        } else {
            one
        };
        if w.tiles[i].crop.is_none() && w.farmer.seed != want {
            return Input {
                b: tap,
                ..Input::NONE
            };
        }
        Bot::toward(w, w.map().tile_at(i) + vec2(0.0, 6.0), 16.0)
            .map_or(hold, |way| Input { a: true, ..way })
    }
}

fn bank_of(w: &World, i: usize) -> Vec2 {
    let (at, r) = w.map().ponds[i];
    let e = w.tuning.wrap.delta(at, w.farmer.pos);
    let q = vec2(e.x / r.x, e.y / r.y).normalized();
    at + vec2(q.x * (r.x + 24.0), q.y * (r.y + 24.0))
}

/// Follows the crack with the pointer at a steady pace.
pub fn weld(w: &World) -> Input {
    let Some(k) = &w.weld else { return Input::NONE };
    let at = |i: usize| Some((k.points[i].x as i32, k.points[i].y as i32));
    let begin = 40;
    if k.steps < begin {
        return Input {
            pointer: at(0),
            mouse_left: k.steps == 2,
            ..Input::NONE
        };
    }
    // on to the next spot once this one has enough metal
    let spot = (0..=SEAM).find(|&i| k.metal[i] < 1.0).unwrap_or(SEAM);
    Input {
        pointer: at(spot),
        mouse_left: true,
        ..Input::NONE
    }
}
