//! The robot bench: three rows of parts, one of each welded into a robot of the farmer's own.
//! Every such robot needs a light of power, and a windmill on the bench's roof gives one more.
//! Nothing here draws from `World::rng` but the weld's sparks, and a farm that never opens the
//! bench goes on as it did.

use crate::irons::Smith;
use crate::lab::toward;
use crate::parts::{Body, COATS, Make, Mover, NAMED, PARTS, Part};
use crate::planet::*;
use crate::robot_art::Kind;
use crate::robots::Robot;
use crate::weld::Weld;
use crate::{Event, PAINT, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The most robots of parts there can be, whatever the tuning says.
pub const MOST: usize = 12;

/// What the box has in it as it opens: a body of each kind, three ways to move and three tools.
const FIRST: [Part; 9] = [
    Part::Body(Body::Thimble),
    Part::Body(Body::Tin),
    Part::Body(Body::Barrel),
    Part::Mover(Mover::Legs),
    Part::Mover(Mover::Wheel),
    Part::Mover(Mover::Spring),
    Part::Tool(Kind::Waterer),
    Part::Tool(Kind::Picker),
    Part::Tool(Kind::Oiler),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Forge {
    /// The bench is out of its box.
    pub open: bool,
    /// Parts in the drawers, by `Part::index`.
    pub drawers: [u32; PARTS],
    pub mills: u32,
    /// Robots ever built.
    pub built: u32,
    pub draft: Draft,
    /// How well the tractor's metal wheels and seed hopper fit, 0 for one it has not got.
    pub tractor: [f32; 2],
    /// The metal in all that was made of it.
    pub metal: u32,
    pub smith: Smith,
    /// The tile the plow is over, and what a poor hopper has saved up toward the next seed.
    pub over: u32,
    pub spilt: f32,
    #[serde(default)]
    pub chips: crate::Chips,
}

/// What lies on the bench, and what its page last said.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    pub body: Body,
    pub mover: Mover,
    pub tool: Kind,
    pub coat: u8,
    pub said: Option<Told>,
    /// Steps since something on the bench changed.
    pub age: u32,
    /// The robot that is asked about: one more press takes it apart.
    pub sure: Option<u32>,
}

impl Default for Draft {
    fn default() -> Draft {
        Draft {
            body: Body::Tin,
            mover: Mover::Legs,
            tool: Kind::Waterer,
            coat: 0,
            said: None,
            age: 1000,
            sure: None,
        }
    }
}

/// Why the bench did not do it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Told {
    NoLight,
    /// So many cogs short.
    Short(u32),
    MillsUp,
    Sure,
    Apart,
    /// It is in the cave just now.
    Below,
    /// So much metal short.
    Metal(u32),
    /// The piece it has is as good as any.
    Fits,
}

/// The places on the page after the parts: to weld, to raise a windmill, the metal once there is
/// any, and then each robot.
pub const WELD: u32 = PARTS as u32;
pub const MILL: u32 = WELD + 1;
pub const SMITH: u32 = MILL + 1;
pub const CREW: u32 = SMITH + 1;

impl Draft {
    pub fn has(&self, part: Part) -> bool {
        match part {
            Part::Body(body) => body == self.body,
            Part::Mover(mover) => mover == self.mover,
            Part::Tool(tool) => tool == self.tool,
        }
    }

    pub fn parts(&self) -> [Part; 3] {
        [
            Part::Body(self.body),
            Part::Mover(self.mover),
            Part::Tool(self.tool),
        ]
    }

    pub fn make(&self) -> Make {
        Make {
            body: self.body,
            mover: self.mover,
            coat: self.coat,
            name: 0,
            clean: 1.0,
            irons: [0.0; 3],
        }
    }

    fn take(&mut self, part: Part) {
        match part {
            Part::Body(body) => self.body = body,
            Part::Mover(mover) => self.mover = mover,
            Part::Tool(tool) => self.tool = tool,
        }
    }
}

impl World {
    /// The robots the farmer built.
    pub fn crew(&self) -> impl Iterator<Item = &Robot> {
        self.robots.iter().filter(|r| r.made.is_some())
    }

    /// Lights of power there are: the planet's own, and one for each windmill.
    pub fn power(&self) -> u32 {
        (self.tuning.power + self.forge.mills).min(MOST as u32)
    }

    pub fn forge_at(&self) -> Vec2 {
        self.map().forge
    }

    /// Where a new robot stands, and where oil is had.
    pub(crate) fn forge_front(&self) -> Vec2 {
        self.map().forge + vec2(-4.0, 34.0)
    }

    /// The box comes open, with parts for three robots in it.
    pub(crate) fn open_forge(&mut self) {
        if !self.forge.open {
            self.forge.open = true;
            for part in FIRST {
                self.forge.drawers[part.index()] += 1;
            }
        }
    }

    /// The cogs the draft costs: what is in the drawers is free.
    pub fn draft_costs(&self) -> u32 {
        let costs = |part: Part| {
            if self.forge.drawers[part.index()] > 0 {
                0
            } else {
                self.tuning.price_of(part)
            }
        };
        self.forge.draft.parts().map(costs).iter().sum()
    }

    /// What the next windmill costs, if there is one to be had.
    pub fn mill_costs(&self) -> Option<u32> {
        self.tuning.mills.get(self.forge.mills as usize).copied()
    }

    pub(crate) fn open_forge_page(&mut self, events: &mut Vec<Event>) {
        // the first of each row that lies in a drawer
        for row in [0..3, 3..7, 7..PARTS] {
            let there = |i: &usize| self.forge.drawers[*i] > 0;
            if !row
                .clone()
                .any(|i| self.forge.draft.has(Part::ALL[i]) && there(&i))
                && let Some(i) = row.clone().find(there)
            {
                self.forge.draft.take(Part::ALL[i]);
            }
        }
        self.forge.draft.age = 1000;
        self.say_forge(None);
        self.pick = Part::Body(self.forge.draft.body).index() as u32;
        self.farmer.moving = 0.0;
        self.go(Scene::Forge);
        events.push(Event::PanelOpened);
    }

    fn say_forge(&mut self, said: Option<Told>) {
        self.forge.draft.said = said;
        if said != Some(Told::Sure) {
            self.forge.draft.sure = None;
        }
    }

    /// How many places the page has just now.
    pub fn forge_places(&self) -> u32 {
        CREW + self.crew().count() as u32
    }

    pub(crate) fn step_forge(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        self.forge.draft.age = self.forge.draft.age.saturating_add(1);
        let pressed = input.newly_pressed(&self.prev);
        let places = self.forge_places();
        self.pick = self.pick.min(places - 1);
        let was = self.pick;
        let way = [
            (pressed.left, vec2(-1.0, 0.0)),
            (pressed.right, vec2(1.0, 0.0)),
            (pressed.up, vec2(0.0, -1.0)),
            (pressed.down, vec2(0.0, 1.0)),
        ];
        if let Some((_, way)) = way.into_iter().find(|w| w.0) {
            let (from, metal) = (self.pick, self.knows_metal());
            self.pick = toward(from, way, places, |i| {
                // nobody gets to what is not there
                let gone = i == SMITH && !metal;
                crate::forge_art::place(if gone { from } else { i })
            });
        }
        let mut acts = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let at = vec2(x as f32, y as f32);
            if let Some(i) = (0..places)
                .filter(|&i| i != SMITH || self.knows_metal())
                .find(|&i| crate::forge_art::place(i).contains(at))
            {
                self.pick = i;
                acts |= pressed.mouse_left;
            } else if pressed.mouse_left && crate::forge_art::done_pill().contains(at) {
                leaves = true;
            } else if pressed.mouse_left && crate::forge_art::STAGE.contains(at) {
                self.recoat(events);
            }
        }
        if self.pick != was {
            self.say_forge(None);
            events.push(Event::Chose);
        }
        if self.scene_age < 8 {
            return;
        }
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if pressed.held(PAINT) {
            self.recoat(events);
        } else if acts {
            self.use_forge(events);
        }
    }

    /// The next color: of the draft, or of the robot that is chosen.
    fn recoat(&mut self, events: &mut Vec<Event>) {
        let next = |coat: &mut u8| *coat = (*coat + 1) % COATS;
        if let Some(id) = self.chosen_robot() {
            if let Some(r) = self.robots.iter_mut().find(|r| r.id == id)
                && let Some(make) = &mut r.made
            {
                next(&mut make.coat);
            }
        } else {
            next(&mut self.forge.draft.coat);
        }
        self.forge.draft.age = 0;
        events.push(Event::Painted);
    }

    /// The robot chosen on the page.
    pub fn chosen_robot(&self) -> Option<u32> {
        let i = self.pick.checked_sub(CREW)?;
        self.crew().nth(i as usize).map(|r| r.id)
    }

    fn use_forge(&mut self, events: &mut Vec<Event>) {
        if (self.pick as usize) < PARTS {
            let part = Part::ALL[self.pick as usize];
            self.say_forge(None);
            if self.forge.draft.has(part) {
                events.push(Event::Chose);
            } else {
                self.forge.draft.take(part);
                self.forge.draft.age = 0;
                events.push(Event::Turned);
            }
        } else if self.pick == WELD {
            self.begin_robot(events);
        } else if self.pick == MILL {
            self.raise_mill(events);
        } else if self.pick == SMITH {
            self.open_smith(events);
        } else if let Some(id) = self.chosen_robot() {
            if self.robot(id).is_some_and(|r| r.trip.is_some()) {
                self.say_forge(Some(Told::Below));
                events.push(Event::Refused);
            } else if self.forge.draft.sure == Some(id) {
                self.take_apart(id, events);
            } else {
                self.say_forge(Some(Told::Sure));
                self.forge.draft.sure = Some(id);
                events.push(Event::Chose);
            }
        }
    }

    fn begin_robot(&mut self, events: &mut Vec<Event>) {
        let costs = self.draft_costs();
        if self.all_built() as u32 >= self.power() {
            self.say_forge(Some(Told::NoLight));
            events.push(Event::Refused);
        } else if costs > self.town.cogs {
            self.say_forge(Some(Told::Short(costs - self.town.cogs)));
            events.push(Event::Refused);
        } else {
            // it is paid for once it holds together: whoever walks away has lost nothing
            self.weld = Some(Weld::robot(&mut self.rng, self.forge.draft.make()));
            self.go(Scene::Weld);
            events.push(Event::WeldBegan);
        }
    }

    /// The weld is closed: the parts are a robot, and it stands before the bench.
    pub(crate) fn finish_robot(&mut self, clean: f32, events: &mut Vec<Event>) {
        self.town.cogs = self.town.cogs.saturating_sub(self.draft_costs());
        for part in self.forge.draft.parts() {
            let n = &mut self.forge.drawers[part.index()];
            *n = n.saturating_sub(1);
        }
        let make = Make {
            name: self.next_name(),
            clean,
            ..self.forge.draft.make()
        };
        self.forge.built += 1;
        // the next is another color, or they would be hard to tell apart
        self.forge.draft.coat = (self.forge.draft.coat + 1) % COATS;
        let id = self.ids.next_id();
        let at = self.forge_front();
        self.robots
            .push(Robot::built(id, self.forge.draft.tool, make, at));
        if self.knows_then {
            self.learn_then();
        }
        events.push(Event::Built { name: make.name });
    }

    /// A name nobody has, as long as there is one.
    fn next_name(&self) -> u8 {
        let taken = |name: &u8| {
            self.everybody()
                .any(|r| r.made.is_some_and(|m| m.name == *name))
        };
        let first = (self.forge.built % u32::from(NAMED)) as u8;
        (0..NAMED)
            .map(|i| (first + i) % NAMED)
            .find(|name| !taken(name))
            .unwrap_or(first)
    }

    fn raise_mill(&mut self, events: &mut Vec<Event>) {
        match self.mill_costs() {
            None => {
                self.say_forge(Some(Told::MillsUp));
                events.push(Event::Refused);
            }
            Some(cost) if cost > self.town.cogs => {
                self.say_forge(Some(Told::Short(cost - self.town.cogs)));
                events.push(Event::Refused);
            }
            Some(cost) => {
                self.town.cogs -= cost;
                self.forge.mills += 1;
                self.forge.draft.age = 0;
                self.say_forge(None);
                events.push(Event::MillUp);
            }
        }
    }

    /// Back into its drawers with it: the parts can be used again, and what it carried goes to
    /// the nearest crate.
    fn take_apart(&mut self, id: u32, events: &mut Vec<Event>) {
        let Some(i) = self.robots.iter().position(|r| r.id == id) else {
            return;
        };
        let r = self.robots.remove(i);
        let Some(make) = r.made else { return };
        self.forge.metal = self.forge.metal.saturating_sub(self.metal_in(&make));
        for part in [
            Part::Body(make.body),
            Part::Mover(make.mover),
            Part::Tool(r.kind),
        ] {
            self.forge.drawers[part.index()] += 1;
        }
        for chip in crate::Chip::ALL {
            self.forge.chips.spare[chip as usize] += u32::from(r.has_chip(chip));
        }
        let c = self.crate_at(r.pos);
        for (there, n) in self.crates[c].iter_mut().zip(r.load) {
            *there += n;
        }
        self.crate_odds[c].join(r.odds);
        for other in &mut self.robots {
            other.mate = other.mate.filter(|&mate| mate != id);
        }
        self.choice = (0, 0);
        self.pick = self.pick.min(self.forge_places() - 1);
        self.say_forge(Some(Told::Apart));
        self.forge.draft.age = 0;
        events.push(Event::TookApart);
    }

    /// What must hold of the bench and of what came off it.
    pub(crate) fn check_forge(&self) -> Result<(), String> {
        if self.all_built() > MOST || self.forge.mills > MOST as u32 {
            return Err(format!(
                "{} built robots and {} windmills",
                self.all_built(),
                self.forge.mills
            ));
        }
        if self.forge.metal > self.mine.ore[crate::Ore::Metal as usize] {
            return Err(format!("{} metal spent of less", self.forge.metal));
        }
        for r in self.everybody() {
            let odd = match r.made {
                Some(make) => {
                    let whole = |of: &f32| (0.0..=1.0).contains(of);
                    make.coat >= COATS || !whole(&make.clean) || !make.irons.iter().all(whole)
                }
                // nobody wakes with an oil can
                None => r.kind == Kind::Oiler,
            };
            if odd {
                return Err(format!("robot {} is made of {:?}", r.id, r.made));
            }
        }
        Ok(())
    }
}

/// How near the bench is walked up to.
pub(crate) const REACH: f32 = 62.0;

/// The bench's foot on each planet.
pub const FORGE: [Vec2; PLANETS] = [
    vec2(25.6 * T, 14.0 * T),
    vec2(25.6 * T, 14.1 * T),
    vec2(9.4 * T, 13.6 * T),
    vec2(26.4 * T, 14.6 * T),
    vec2(31.4 * T, 13.4 * T),
];
