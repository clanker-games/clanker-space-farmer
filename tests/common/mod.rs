//! A player made of code, who plays the whole game through the buttons and the pointer.
#![allow(dead_code)]

use engine::prelude::*;
use space_farmer::*;

pub mod whole;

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
    /// It flies on once the rocket is full, and where to.
    pub flies_on: bool,
    pub goes_to: u32,
    /// It does what the townsfolk ask, and spends its cogs.
    pub neighbor: bool,
    /// It has a word with everybody every day, gives them things, reads its letters, picks up
    /// what lies about and is there of an evening.
    pub friendly: bool,
    /// It clears the cave once it has the wrench, and comes back for full glasses.
    pub caves: bool,
    /// In the cave it stands and swings, whatever he does.
    pub brave: bool,
    /// It walks out once there is nothing left to do down there.
    pub leaves: bool,
    /// Not before it has something of every ore, though.
    pub waits: bool,
    /// It goes on down the holes, as deep as there is.
    pub deep: bool,
    /// It keeps its cogs together, and buys nothing at the shop.
    pub saves: bool,
    /// It has seen enough of the cave, and goes up and out.
    pub homeward: bool,
    /// The robots it builds, one after another, and what each is told.
    pub builds: Vec<(RobotBody, Mover, Kind, Order)>,
    beat: u64,
    was: Vec2,
    round_it: u32,
    sidle: u32,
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
        crew: None,
        rule: None,
        mend: Mend::Whatever,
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
            goes_to: 1,
            neighbor: false,
            friendly: false,
            caves: false,
            brave: false,
            leaves: false,
            waits: false,
            deep: false,
            saves: false,
            homeward: false,
            builds: Vec::new(),
            beat: 0,
            was: Vec2::ZERO,
            round_it: 0,
            sidle: 0,
        }
    }

    pub fn toward(w: &World, to: Vec2, near: f32) -> Option<Input> {
        let from = if w.farmer.driving {
            w.tractor.pos
        } else {
            w.farmer.pos
        };
        let mut e = w.globe().delta(from, to);
        if e.length() <= near {
            return None;
        }
        // round a house in the way, where there is room to come at it from any side
        if w.planet >= 2 {
            for &(middle, r) in w.map().blocks() {
                let c = w.globe().delta(from, middle);
                let r = r + vec2(16.0, 14.0);
                let (a, way) = (vec2(c.x / r.x, c.y / r.y), vec2(e.x / r.x, e.y / r.y));
                let k = (a.dot(way) / way.dot(way)).clamp(0.0, 1.0);
                let there = (a - way).length() < 1.1;
                if (a - way * k).length() < 1.0 && !there {
                    e = w.globe().delta(from, corner(w, from, to));
                    break;
                }
            }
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
            // it came by the door with a job on its mind, and has a rocket to fill here
            Scene::Stars if !w.has_flown() && w.stars.as_ref().is_some_and(|s| !s.up) => Input {
                b: tap,
                ..Input::NONE
            },
            Scene::Stars => {
                let to = favors_on(w).filter(|_| self.neighbor);
                let to = opens_now(w).or(to).unwrap_or(self.goes_to);
                let there = w.stars.as_ref().is_some_and(|s| s.to == to);
                // what costs too much yet is farmed for first
                let shut = !w.is_open(to) && w.may_open(to).is_err();
                Input {
                    right: tap && !there && !shut,
                    a: tap && there && !shut,
                    b: tap && shut,
                    ..Input::NONE
                }
            }
            // everybody comes along, unless they were told otherwise
            Scene::Stay => Input {
                a: tap,
                ..Input::NONE
            },
            Scene::Orders => self.fill_in(w, tap),
            Scene::Talk if self.friendly => gives(w, tap),
            // yes to everything
            Scene::Talk => Input {
                a: tap,
                ..Input::NONE
            },
            Scene::Shop => shop(w, tap),
            // all there is for the skybean, and a look at its flower
            Scene::Bean => {
                let has = Crop::ALL.into_iter().any(|c| w.bean_can_have(c) > 0);
                Input {
                    a: tap && has,
                    b: tap && !has,
                    ..Input::NONE
                }
            }
            Scene::Flower => Input {
                a: tap,
                ..Input::NONE
            },
            // it has no business inside, and lays down whatever it picked up
            Scene::Notes
            | Scene::Letter
            | Scene::Inside
            | Scene::Stall
            | Scene::Board
            | Scene::Trunk
            | Scene::Crew
            | Scene::Smith
            | Scene::Routes
            | Scene::Sew
            | Scene::Seeds
            | Scene::Decorate => Input {
                b: tap,
                ..Input::NONE
            },
            Scene::Weld => weld(w),
            Scene::Lab => splice(w, tap),
            Scene::Lens => chase(w, tap),
            Scene::Forge => self.build(w, tap),
            Scene::Cave => self.cave(w, tap),
            Scene::Farm => {
                let input = self.farm(w, tap);
                self.round_things(w, input)
            }
        }
    }

    /// The same way, but round whatever holds it up.
    fn round_things(&mut self, w: &World, input: Input) -> Input {
        // up against something: a few steps down and it goes round
        if self.beat.is_multiple_of(40) {
            let walks = input.axis_x() != 0.0 || input.axis_y() != 0.0;
            if walks && self.was.distance(w.farmer.pos) < 12.0 {
                self.round_it = 45;
                // the way back up to here is no standing still
                self.was = vec2(-1000.0, 0.0);
            } else {
                self.was = w.farmer.pos;
            }
        }
        // a door holds whoever walks up to it: a step to the side leads round the house
        if matches!(w.chore(), Ok(Chore::GoIn(_))) && input.up && !input.a {
            self.sidle = if w.planet == 2 { 48 } else { 30 };
        }
        if self.sidle > 0 {
            self.sidle -= 1;
            return Input {
                right: true,
                ..Input::NONE
            };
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

    fn fill_in(&self, w: &World, tap: bool) -> Input {
        if !tap {
            return Input::NONE;
        }
        for (i, r) in w.robots.iter().enumerate() {
            let want = self.orders.get(i).copied();
            let Some(want) = want.or_else(|| self.builds.get(i - 4).map(|b| b.3)) else {
                continue;
            };
            for (b, blank) in r.order.blanks(r.trade()).into_iter().enumerate() {
                let (now, mut want) = (r.order, want);
                if self.neighbor && i == 0 && w.town.told(Ask::EveryField).stage != Stage::Waiting {
                    want.field = 3;
                }
                let same = match blank {
                    Blank::What => now.what == want.what,
                    Blank::Field => now.field == want.field,
                    Blank::Pond => now.pond == want.pond,
                    Blank::Crate => now.crate_ == want.crate_,
                    Blank::Own => now.own == want.own,
                    Blank::Wind => now.wind == want.wind,
                    Blank::Crew => now.crew == want.crew,
                    Blank::Mend => now.mend == want.mend,
                    Blank::When | Blank::So => want.rule.is_none() || now.rule == want.rule,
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

    /// The next robot on its list, once the bench is open and has a light and the cogs for it.
    fn next_build(&self, w: &World) -> Option<(RobotBody, Mover, Kind, Order)> {
        let next = *self.builds.get(w.crew().count())?;
        let parts = [
            RobotPart::Body(next.0),
            RobotPart::Mover(next.1),
            RobotPart::Tool(next.2),
        ];
        let costs = |part: RobotPart| match w.forge.drawers[part.index()] {
            0 => w.tuning.price_of(part),
            _ => 0,
        };
        let costs: u32 = parts.map(costs).iter().sum();
        let light = (w.crew().count() as u32) < w.power();
        (w.forge.open && light && costs <= w.town.cogs).then_some(next)
    }

    /// At the bench: every part of the next one, then the weld, by the pointer.
    fn build(&self, w: &World, tap: bool) -> Input {
        let Some((body, mover, tool, _)) = self.next_build(w) else {
            return Input {
                b: tap,
                ..Input::NONE
            };
        };
        let draft = &w.forge.draft;
        let place = if draft.body != body {
            RobotPart::Body(body).index() as u32
        } else if draft.mover != mover {
            RobotPart::Mover(mover).index() as u32
        } else if draft.tool != tool {
            RobotPart::Tool(tool).index() as u32
        } else {
            WELD_IT
        };
        let at = forge_place(place).center();
        Input {
            pointer: Some((at.x as i32, at.y as i32)),
            mouse_left: tap,
            ..Input::NONE
        }
    }

    /// What the town wants next: a word with somebody, crops for them, something lost, a robot
    /// told or oiled, or a thing to buy.
    fn errand(&self, w: &World, tap: bool) -> Option<Input> {
        let wrap = w.globe();
        let press = Input {
            a: tap,
            ..Input::NONE
        };
        let far = |at: Vec2| wrap.distance(w.farmer.pos, at);
        let to = |at: Vec2, near: f32| Some(Bot::toward(w, at, near).unwrap_or(press));
        // a hose in hand goes where it was going
        if w.water.hose.is_some() {
            return to(w.next_tap()? + vec2(0.0, 10.0), 20.0);
        }
        // a lamp in hand goes to a row, and the last of them for a walk
        if w.night.held {
            let n = w.night.works.lamps.len();
            let field = w.map().fields[0];
            let at = [
                field + vec2(1.5 * T, 114.0),
                field + vec2(4.5 * T, 114.0),
                field + vec2(1.5 * T, 186.0),
                vec2(12.0 * T, RING_Y + 40.0),
            ][n % 4];
            let hang = Input {
                b: tap,
                ..Input::NONE
            };
            return Some(Bot::toward(w, at, 8.0).unwrap_or(if n == 3 { hang } else { press }));
        }
        // whoever has something new, is owed news, or gets what is in the basket
        let calls = w.town.folk.iter().filter(|v| v.place == Where::Out);
        let calls = calls.filter(|v| {
            let who = v.who;
            let brings = w.open_ask(who).is_some_and(|ask| {
                if ask.card().pair != w.planet && ask.wants().is_some() {
                    return wanted(w, ask) > 0;
                }
                let lacks = w.progress(ask).1 - w.progress(ask).0;
                w.ready(ask) || wanted(w, ask) >= lacks.clamp(1, 6)
            });
            w.letter_for(who) || brings || w.open_ask(who).is_none() && w.next_ask(who).is_some()
        });
        if let Some(v) = calls.min_by(|a, b| far(a.pos).total_cmp(&far(b.pos))) {
            // up to its side, looking at it
            let side = if wrap.delta(v.pos, w.farmer.pos).x < 0.0 {
                -1.0
            } else {
                1.0
            };
            return to(v.pos + vec2(side * 26.0, 6.0), 14.0);
        }
        if let Some((ask, places)) = w.finds() {
            let left = (0..places.len()).filter(|i| w.town.told(ask).got & (1 << i) == 0);
            if let Some(i) = left.min_by(|&a, &b| far(places[a]).total_cmp(&far(places[b]))) {
                return Bot::toward(w, places[i], 6.0);
            }
        }
        if let Some(hatch) = w.map().hatch.filter(|_| !self.saves)
            && Good::ALL
                .iter()
                .any(|&good| !w.town.owns(good) && w.town.cogs >= w.price(good))
        {
            return to(hatch + vec2(0.0, 8.0), 12.0);
        }
        for ask in w.open_asks() {
            if ask == Ask::Weird && w.quirky_seeds() == [false; CROPS] {
                return to(w.table()? + vec2(0.0, 30.0), 14.0);
            }
            if ask == Ask::Hose
                && w.water.works.laid.is_empty()
                && let Some(well) = w.map().well
            {
                return to(well.tower + REEL + vec2(0.0, 14.0), 14.0);
            }
            if matches!(ask, Ask::Lamp | Ask::Stroll) && w.racked() > 0 {
                return to(w.rack()? + vec2(0.0, 18.0), 14.0);
            }
            if ask == Ask::EveryField {
                return Some(Input {
                    start: tap,
                    ..Input::NONE
                });
            }
            if ask == Ask::Oil
                && let Some(r) = w.robots.iter().find(|r| r.wear > 0.5)
            {
                return to(r.pos + vec2(0.0, 12.0), 18.0);
            }
        }
        None
    }

    /// Who has not been talked to today, and what the day brings besides.
    fn call_round(&self, w: &World, tap: bool) -> Option<Input> {
        let wrap = w.globe();
        let press = Input {
            a: tap,
            ..Input::NONE
        };
        let far = |at: Vec2| wrap.distance(w.farmer.pos, at);
        let today = w.town.life.day + 1;
        if let Some(at) = w.kept_seat()
            && !w.has_joined()
        {
            return Some(Bot::toward(w, at, 14.0).unwrap_or(press));
        }
        if !w.town.life.post.waiting.is_empty() {
            let at = MAILBOX + vec2(0.0, 26.0);
            return Some(Bot::toward(w, at, 12.0).unwrap_or(press));
        }
        let lying = w.lying().iter().map(|l| l.1);
        if let Some(at) = lying.min_by(|&a, &b| far(a).total_cmp(&far(b)))
            && far(at) < 700.0
        {
            return Bot::toward(w, at, 6.0);
        }
        let folk = w
            .about()
            .filter(|v| w.town.life.bond(v.who).talked != today && far(v.pos) < 1200.0);
        let v = folk.min_by(|a, b| far(a.pos).total_cmp(&far(b.pos)))?;
        let side = if wrap.delta(v.pos, w.farmer.pos).x < 0.0 {
            -1.0
        } else {
            1.0
        };
        Some(Bot::toward(w, v.pos + vec2(side * 26.0, 6.0), 14.0).unwrap_or(press))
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
        let wrap = w.globe();
        if w.farmer.driving {
            if w.round > 0 {
                // where the plow has A, only B climbs off
                return Input {
                    b: press.a,
                    ..Input::NONE
                };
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
        // who still has favors to do waits with the launch
        if w.full() && !(self.friendly && w.planet > 0) && !(self.neighbor && busy_here(w)) {
            return Bot::toward(w, DOOR + vec2(0.0, 20.0), 14.0).unwrap_or(press);
        }
        // cogs enough for the planet that a filled rocket has earned
        if self.flies_on && w.farmer.carries() == 0 && opens_now(w).is_some() {
            return Bot::toward(w, DOOR + vec2(0.0, 20.0), 14.0).unwrap_or(press);
        }
        if self.rests && w.robots.len() >= 4 && w.round > 0 && w.farmer.carries() == 0 {
            return Input::NONE;
        }
        if self.friendly
            && w.robots.iter().all(|r| r.ordered)
            && let Some(input) = self.call_round(w, tap)
        {
            return input;
        }
        if self.neighbor
            && w.robots.iter().all(|r| r.ordered)
            && let Some(input) = self.errand(w, tap)
        {
            return input;
        }
        // on to where the next favor waits, with what it takes
        if self.neighbor && w.has_flown() && w.scene == Scene::Farm && !busy_here(w) {
            let next = favors_on(w);
            if next.is_some_and(|to| packed(w, to)) {
                if w.farmer.carries() > 0 {
                    return Bot::toward(w, HOPPER + vec2(20.0, 24.0), 20.0).unwrap_or(hold);
                }
                return Bot::toward(w, DOOR + vec2(0.0, 20.0), 14.0).unwrap_or(press);
            }
        }
        if self.caves
            && w.wrench()
            && w.robots.iter().all(|r| r.ordered)
            && (!w.mine.cleared || w.brims() && (0..3).any(|i| w.mine.ore[i] < w.tuning.boons[i]))
            && let Some(mouth) = w.mouth()
        {
            return Bot::toward(w, mouth + vec2(0.0, 14.0), 26.0).unwrap_or(press);
        }
        if self.next_build(w).is_some() && w.robots.iter().all(|r| r.ordered) {
            return Bot::toward(w, w.forge_at() + vec2(-4.0, 34.0), 14.0).unwrap_or(press);
        }
        let carries = w.farmer.carries();
        if carries >= w.basket_room() {
            return Bot::toward(w, HOPPER + vec2(20.0, 24.0), 20.0).unwrap_or(hold);
        }
        if self.tractor && w.robots.len() >= 2 && w.round == 0 {
            return Bot::toward(w, w.tractor.pos + vec2(0.0, -20.0), 16.0).unwrap_or(press);
        }
        // the nearest tile with something to do
        let lacks = |crop: Crop| w.cargo[crop] < w.goal();
        let [one, two] = w.pair();
        let dry = w.tuning.wet * 0.3;
        // what a favor waits for is planted by hand, whatever the robots plant
        let asked = (0..2).find(|&k| {
            self.neighbor
                && w.farmer.basket.of(w.planet)[k] < 2
                && w.open_asks().any(|ask| {
                    let given = w.town.told(ask).given[k];
                    let quirky = ask == Ask::Weird && w.quirky_seeds()[w.pair()[k] as usize];
                    quirky
                        || ask.card().pair == w.planet && ask.wants().is_some_and(|n| n[k] > given)
                })
        });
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
            // a neighbor waits for something odd, and a robot would take it to the rocket
            let odd = self.neighbor
                && !tile.quirks.is_none()
                && w.town.told(Ask::Weird).stage == Stage::Taken
                && w.farmer.odds.all() == 0;
            let cost = if tile.ripe().is_some() {
                if cared(Kind::Picker) && !odd {
                    400.0
                } else {
                    0.0
                }
            } else if tile.crop.is_none() {
                if asked.is_none() && cared(Kind::Planter) {
                    400.0
                } else {
                    30.0
                }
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
        if carries == 0 && !hauled && w.crates[0].sum() >= 8 {
            return Bot::toward(w, w.map().crates[0] + vec2(0.0, 22.0), 12.0).unwrap_or(press);
        }
        let Some((_, i)) = best else {
            if carries > 0 {
                return Bot::toward(w, HOPPER + vec2(20.0, 24.0), 20.0).unwrap_or(hold);
            }
            return Input::NONE;
        };
        // the seed the rocket lacks most
        let want = if let Some(k) = asked {
            w.pair()[k]
        } else if field_of(i) == 1 && lacks(two) || !lacks(one) {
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
    let (at, r) = w.map().water(i);
    let e = w.globe().delta(at, w.farmer.pos);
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
    let last = k.metal.len() - 1;
    let spot = (0..=last).find(|&i| k.metal[i] < 1.0).unwrap_or(last);
    Input {
        pointer: at(spot),
        mouse_left: true,
        ..Input::NONE
    }
}

/// At the biology table it catches the first quirk there is for the crop on it, and goes.
pub fn splice(w: &World, tap: bool) -> Input {
    let mixed = !w.lab.mix(w.on_bench()).is_none();
    Input {
        a: tap && !mixed,
        b: tap && mixed,
        ..Input::NONE
    }
}

/// Under the lens it goes after the nearest germ that is wanted, with the arrows.
pub fn chase(w: &World, tap: bool) -> Input {
    let Some(lens) = &w.lens else {
        return Input::NONE;
    };
    if lens.done > 0 {
        return Input {
            a: tap,
            ..Input::NONE
        };
    }
    let wanted = lens.germs.iter().filter(|g| g.quirky);
    let to = wanted
        .map(|g| g.pos - lens.tip)
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .unwrap_or(Vec2::ZERO);
    Input {
        right: to.x > 6.0,
        left: to.x < -6.0,
        down: to.y > 6.0,
        up: to.y < -6.0,
        a: to.length() < 40.0,
        ..Input::NONE
    }
}

/// How many crops in the basket an ask would take.
fn wanted(w: &World, ask: Ask) -> u32 {
    if ask == Ask::Weird {
        return w.farmer.odds.all().min(1);
    }
    let Some(want) = ask.wants() else { return 0 };
    let given = w.town.told(ask).given;
    let pair = ask.card().pair;
    if pair != w.planet {
        // from elsewhere: out of the store by the rocket
        let crops = Crop::PAIRS[pair as usize];
        return (0..2)
            .map(|i| (want[i] - given[i]).min(w.stored(crops[i])))
            .sum();
    }
    (0..2)
        .map(|i| (want[i] - given[i]).min(w.farmer.basket.of(w.planet)[i]))
        .sum()
}

/// The corner to make for, looked up anew now and then: that takes a while.
fn corner(w: &World, from: Vec2, to: Vec2) -> Vec2 {
    thread_local! {
        static LAST: std::cell::Cell<(Vec2, Vec2, u32)> = const { std::cell::Cell::new((Vec2::ZERO, Vec2::ZERO, 0)) };
    }
    let (was, at, left) = LAST.get();
    let near = w.globe().distance(from, at) < 14.0;
    let (at, left) = if was.distance(to) > 40.0 || left == 0 || near {
        (w.corner(from, to), 40)
    } else {
        (at, left - 1)
    };
    LAST.set((if left == 40 { to } else { was }, at, left));
    at
}

/// Whether there is a favor to do or to be asked for here that nothing from elsewhere is
/// needed for.
fn busy_here(w: &World) -> bool {
    Ask::ALL.into_iter().any(|ask| {
        let card = ask.card();
        card.planet == w.planet
            && match w.town.told(ask).stage {
                Stage::Taken => card.pair == w.planet || ask.wants().is_none(),
                Stage::Waiting => {
                    w.open_ask(card.who).is_none() && w.next_ask(card.who) == Some(ask)
                }
                Stage::Done => false,
            }
    })
}

/// The closed planet a bot would open now: the next one, once a rocket and the cogs are there.
fn opens_now(w: &World) -> Option<u32> {
    w.closed().next().filter(|&p| w.may_open(p).is_ok())
}

/// The next planet round with favors left on it.
fn favors_on(w: &World) -> Option<u32> {
    let left = |p: u32| {
        let mut asks = Ask::ALL.into_iter().filter(|a| a.card().planet == p);
        // what grows on a planet that is closed yet is not asked for
        let due = |a: &Ask| a.card().pair == p || w.is_open(a.card().pair);
        w.is_open(p) && asks.any(|a| w.town.told(a).stage != Stage::Done && due(&a))
    };
    let n = PLANETS as u32;
    // the main planet comes before the mossy one
    let round = || (1..n).map(|i| (w.planet + n - i) % n);
    // but first to whoever wants what there is here
    let brings = |p: u32| {
        let want = w.wanted_on(p);
        let open = |a: &Ask| a.card().planet == p && w.town.told(*a).stage == Stage::Taken;
        Ask::ALL.iter().any(open)
            && (Crop::ALL.into_iter()).any(|c| want[c as usize] > 0 && w.stored(c) > 0)
    };
    let to = round().find(|&p| left(p) && brings(p));
    // and last of all to fetch what is still wanted here
    let fetch = || {
        let asked = |a: &Ask| w.town.told(*a).stage == Stage::Taken && a.wants().is_some();
        let mut pairs = Ask::ALL.into_iter().filter(asked).map(|a| a.card().pair);
        pairs.find(|&p| p != w.planet)
    };
    to.or_else(|| round().find(|&p| left(p))).or_else(fetch)
}

/// Whether the store here holds what is asked for there, as much of it as grows here.
fn packed(w: &World, to: u32) -> bool {
    let load = w.usual_load(to);
    let want = w.wanted_on(to);
    w.crops()
        .iter()
        .all(|&c| load[c as usize] >= want[c as usize].min(w.hold() / 2))
}

/// Talks on, and hands over what is liked best of what there is.
fn gives(w: &World, tap: bool) -> Input {
    let Some(talk) = &w.talk else {
        return Input::NONE;
    };
    if !tap {
        return Input::NONE;
    }
    if let Some(now) = talk.giving {
        let bond = w.town.life.bond(talk.who);
        // what was never tried goes first, and after it what is loved
        let worth = |thing: &Thing| match bond.knows(talk.who, *thing) {
            None => 2,
            Some(Taste::Loves) => 3,
            Some(Taste::Likes) => 1,
            Some(Taste::Fine) => 0,
        };
        let things = w.presents();
        let best = (0..things.len()).max_by_key(|&i| worth(&things[i]));
        return if best == Some(now as usize) {
            Input {
                a: true,
                ..Input::NONE
            }
        } else {
            Input {
                right: true,
                ..Input::NONE
            }
        };
    }
    Input {
        a: !w.could_give(),
        b: w.could_give(),
        ..Input::NONE
    }
}

/// Buys what it can, from the top of the shelf.
fn shop(w: &World, tap: bool) -> Input {
    let can = Good::ALL
        .iter()
        .position(|&good| !w.town.owns(good) && w.town.cogs >= w.price(good));
    match can {
        _ if !tap => Input::NONE,
        None => Input {
            b: true,
            ..Input::NONE
        },
        Some(i) if i as u32 != w.pick => Input {
            down: true,
            ..Input::NONE
        },
        Some(_) => Input {
            a: true,
            ..Input::NONE
        },
    }
}

impl Bot {
    /// In the cave: it keeps out of reach of a lifted arm, hits while his claws stick, and then
    /// sets up every extractor and empties the glasses.
    pub fn cave(&self, w: &World, tap: bool) -> Input {
        let Some(den) = &w.den else {
            return Input::NONE;
        };
        if den.way != Way::Here {
            return Input::NONE;
        }
        let plan = floor_plan(w.planet, den.floor);
        let go = |e: Vec2| {
            let (x, y) = (
                e.x.abs() > 4.0 && e.x.abs() > e.y.abs() * 0.4,
                e.y.abs() > 4.0 && e.y.abs() > e.x.abs() * 0.4,
            );
            Input {
                right: x && e.x > 0.0,
                left: x && e.x < 0.0,
                down: y && e.y > 0.0,
                up: y && e.y < 0.0,
                ..Input::NONE
            }
        };
        let press = Input {
            a: tap,
            ..Input::NONE
        };
        // the cart, a spout, or a blow of the mole's or the toad's
        if floors(w.planet) == 1
            && !self.brave
            && let Some(way) = w.hazard(den.pos)
        {
            let to = [way, way * -1.0]
                .into_iter()
                .find(|&way| w.stands_free(den.pos + way * 50.0));
            return go(to.unwrap_or(way) * 60.0);
        }
        if let Some(way) = self.lamp(w, den, &go) {
            return match w.job() {
                Job::Swing if w.wick_at_hand(den, den.pos).is_some() => press,
                _ => way,
            };
        }
        if !w.quiet_on(den.floor) || den.rouse > 0.0 {
            // the next lot is asleep in a lair of its own
            if let Some(lair) = w.lair(den.floor)
                && !den.out
            {
                return go(toward(plan, den.pos, lair) - den.pos);
            }
            return self.pests(w, den, press, go);
        }
        if let Some(foe) = &den.foe
            && foe.fights()
        {
            let e = foe.pos - den.pos;
            let near = vec2(e.x / 92.0, e.y / 46.0).length() < 1.0;
            return match foe.act {
                Brutal::Swipe
                    if foe.who == Boss::Brute
                        && !self.brave
                        && !foe.landed
                        && e.length() < 190.0 =>
                {
                    // whichever way gets the farmer farthest from him
                    let ways = [
                        vec2(1.0, 0.0),
                        vec2(-1.0, 0.0),
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(-1.0, 1.0),
                        vec2(1.0, -1.0),
                        vec2(-1.0, -1.0),
                        vec2(0.0, -1.0),
                    ];
                    let after = |way: Vec2| {
                        let mut next = w.clone();
                        for _ in 0..24 {
                            next.step(&go(way * 40.0), &mut Vec::new());
                        }
                        next.den.as_ref().map_or(0.0, |d| {
                            let e = d.pos - foe.pos;
                            vec2(e.x, e.y * 1.6).length()
                        })
                    };
                    let best = ways
                        .into_iter()
                        .max_by(|&a, &b| after(a).total_cmp(&after(b)));
                    go(best.unwrap_or(ways[0]) * 40.0)
                }
                // under the ground or in the air: let them come
                _ if foe.hidden() => Input::NONE,
                _ if near => press,
                _ => go(toward(plan, den.pos, foe.pos) - den.pos),
            };
        }
        if !w.mine.clear(den.floor) || den.foe.is_some() {
            return Input::NONE;
        }
        if self.homeward {
            return self.out(w);
        }
        // the nearest ore with something to do
        let spots = ores(plan);
        let far = |i: usize| spots[i].1.distance(den.pos);
        let rigs = w.mine.rigs(den.floor);
        let next = (0..spots.len())
            .filter(|&i| !rigs[i].runs() || rigs[i].glass >= 4.0)
            .min_by(|&a, &b| far(a).total_cmp(&far(b)));
        if next.is_none()
            && self.deep
            && let Some(hole) = hole(plan, den.floor)
        {
            return match w.job() {
                Job::Climb => press,
                _ => go(toward(plan, den.pos, hole) - den.pos),
            };
        }
        let Some(i) = next else {
            return if self.leaves && !(self.waits && w.mine.ore[..3].contains(&0)) {
                self.out(w)
            } else {
                Input::NONE
            };
        };
        match w.job() {
            Job::Bolt(k) if k as usize == i => press,
            Job::Empty(k) if k as usize == i => press,
            _ if far(i) < 70.0 => go(spots[i].1 + vec2(0.0, 26.0) - den.pos),
            _ => go(toward(plan, den.pos, spots[i].1 + vec2(0.0, 26.0)) - den.pos),
        }
    }

    /// To a lamp to wind up, where there are any, while somebody is about who minds the light and
    /// none burns near.
    fn lamp(&self, w: &World, den: &Den, go: &impl Fn(Vec2) -> Input) -> Option<Input> {
        if self.brave || den.wicks.is_empty() || w.mine.clear(den.floor) {
            return None;
        }
        let minds = |p: &Pest| matches!(p.kind, Vermin::Moth | Vermin::Fluff);
        let foe = den.foe.as_ref().filter(|f| f.awake() && f.fights());
        if den.pests.iter().any(|p| {
            matches!(p.act, Antic::Crouch | Antic::Dash) && p.pos.distance(den.pos) < 200.0
        }) || !den.pests.iter().any(minds) && foe.is_none_or(|f| f.open())
        {
            return None;
        }
        let off = |k: &Wick| k.at.distance(den.pos);
        if den.wicks.iter().any(|k| k.lit() && off(k) < 420.0) {
            return None;
        }
        let near = den.wicks.iter().filter(|k| k.ready() && off(k) < 620.0);
        let k = near.min_by(|a, b| off(a).total_cmp(&off(b)))?;
        let plan = floor_plan(w.planet, den.floor);
        Some(go(toward(plan, den.pos, k.at + vec2(0.0, 40.0)) - den.pos))
    }

    /// Among the small ones: aside when one hunches down or runs, and after whoever is on its
    /// back, or else at the nearest.
    fn pests(&self, w: &World, den: &Den, press: Input, go: impl Fn(Vec2) -> Input) -> Input {
        let coming = den.pests.iter().find(|p| {
            matches!(p.act, Antic::Crouch | Antic::Dash) && p.pos.distance(den.pos) < 300.0
        });
        if let Some(p) = coming
            && !self.brave
        {
            // across its way, to the side the farmer is on already, and off the wall
            let e = den.pos - p.pos;
            if p.kind == Vermin::Digger {
                return go(if e.length() < 80.0 {
                    let e = if e.length() < 1.0 { vec2(1.0, 0.0) } else { e };
                    let to = e.normalized() * 60.0;
                    if w.stands_free(den.pos + to) {
                        to
                    } else {
                        to * -1.0
                    }
                } else {
                    Vec2::ZERO
                });
            }
            let side = vec2(-p.way.y, p.way.x);
            let mut to = side * if e.dot(side) < 0.0 { -1.0 } else { 1.0 };
            if !w.stands_free(den.pos + to * 60.0) {
                to *= -1.0;
            }
            return go(to * 60.0);
        }
        let near = |p: &&Pest| {
            let far = p.pos.distance(den.pos);
            if p.act == Antic::Flat {
                far - 400.0
            } else {
                far
            }
        };
        let next = den
            .pests
            .iter()
            // a wrench is no use on a shell that is shut
            .filter(|p| p.open() && !p.shut())
            .min_by(|a, b| near(a).total_cmp(&near(b)));
        let Some(p) = next else {
            return Input::NONE;
        };
        let e = p.pos - den.pos;
        if vec2(e.x / 78.0, e.y / 42.0).length() < 1.0 {
            press
        } else {
            go(e)
        }
    }

    fn out(&self, w: &World) -> Input {
        let Some(den) = &w.den else {
            return Input::NONE;
        };
        let plan = floor_plan(w.planet, den.floor);
        let high = plan.len() as f32 * T;
        // the passage is under the middle of the last row's floor
        let row = plan[plan.len() - 1];
        let first = row.find('.').unwrap_or(0) as f32;
        let x = (first + 1.0) * T;
        if (den.pos.x - x).abs() > 8.0 {
            return Input {
                right: den.pos.x < x,
                left: den.pos.x > x,
                down: den.pos.y < high - 260.0,
                ..Input::NONE
            };
        }
        Input {
            down: true,
            ..Input::NONE
        }
    }
}

/// The buttons of a run as `sim`'s inline script.
pub fn script(inputs: &[Input]) -> String {
    let token = |i: &Input| {
        let held = [
            (i.left, "left"),
            (i.right, "right"),
            (i.up, "up"),
            (i.down, "down"),
            (i.a, "a"),
            (i.b, "b"),
            (i.start, "start"),
            (i.mouse_left, "mouse_left"),
        ];
        let mut out: String = held
            .iter()
            .filter(|h| h.0)
            .map(|h| h.1)
            .collect::<Vec<_>>()
            .join("+");
        if let Some((x, y)) = i.pointer {
            out = format!("{}@{x},{y}", if out.is_empty() { "wait" } else { &out });
        }
        if out.is_empty() {
            "wait".to_string()
        } else {
            out
        }
    };
    let mut out: Vec<(String, u32)> = Vec::new();
    for input in inputs {
        let token = token(input);
        match out.last_mut() {
            Some(last) if last.0 == token => last.1 += 1,
            _ => out.push((token, 1)),
        }
    }
    out.iter()
        .map(|(token, n)| format!("{token}:{n}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Fills the rocket if it never was, flies to a planet with buttons alone, and waits until the
/// farmer stands there.
pub fn fly(w: &mut World, to: u32) {
    let mut events = Vec::new();
    w.farmer.pos = DOOR + vec2(0.0, 20.0);
    w.farmer.busy = 0.0;
    w.farmer.driving = false;
    if !w.has_flown() {
        w.cargo = Crops::pair(w.planet, [w.goal(); 2]);
        w.by_hand = w.goal() * 2 - w.by_robots;
        w.scene = Scene::Farm;
    }
    // what these tests are about is the flight, not what opens the planet
    if to != YOURS && to != 0 {
        w.opened |= 1 << to;
    }
    for i in 0..60 * 60 {
        let there = w.stars.as_ref().is_some_and(|s| s.to == to);
        let tap = i % 20 == 0;
        let input = Input {
            a: tap && (w.scene != Scene::Stars || there),
            right: tap && w.scene == Scene::Stars && !there,
            ..Input::NONE
        };
        w.step(&input, &mut events);
        w.check_invariants().unwrap();
        if w.planet == to && w.landing == 0 {
            // the button is let go
            w.step(&Input::NONE, &mut events);
            return;
        }
    }
    panic!("never got to {to}: {:?} on {}", w.scene, w.planet);
}
