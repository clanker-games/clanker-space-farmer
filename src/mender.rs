//! The repair robot, any robot of parts with a torch. It takes over the welds the farmer has
//! already done well, and does each as cleanly as the farmer's own best: the tractor's crack,
//! robots whose seam or metal could be better, whatever is left for it at the robot bench, and
//! Burr's pans, which come by post to wherever one of them works and are paid in cogs. Nothing
//! breaks more often because there is one. It works by the same rules on a farm the farmer is
//! not on. Nothing here draws from `World::rng`, and a farm without one goes on as it did. The
//! numbers are under `# The repair robot` in tuning.toml.

use crate::forge::Told;
use crate::irons::Iron;
use crate::orders::{Mend, Order};
use crate::parts::{Body, Make, Mover, Part};
use crate::planet::DARK;
use crate::robot_art::Kind;
use crate::robots::{Nap, Robot};
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The kinds of weld there are. A robot with a torch does only those it was shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Knack {
    /// The tractor's, and Burr's pans.
    Crack,
    /// A robot's, body to feet.
    Joint,
    /// A piece of metal, cut out and welded on.
    Metal,
}

impl Knack {
    pub const ALL: [Knack; 3] = [Knack::Crack, Knack::Joint, Knack::Metal];

    /// What it is of, as the bench says it.
    pub fn of(self) -> &'static str {
        match self {
            Knack::Crack => "cracks",
            Knack::Joint => "robots",
            Knack::Metal => "metal",
        }
    }
}

/// One weld of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fix {
    Crack,
    /// A piece for the tractor.
    Fitting(Iron),
    /// The seam of the robot with this id, and a piece of metal for it.
    Joint(u32),
    Piece(u32, Iron),
    /// The next robot whose parts lie on the bench for it.
    Tray,
    Pan,
    /// The skybean's next hoop.
    Hoop,
}

impl Fix {
    pub fn knack(self) -> Knack {
        match self {
            Fix::Crack | Fix::Pan | Fix::Hoop => Knack::Crack,
            Fix::Joint(_) | Fix::Tray => Knack::Joint,
            Fix::Fitting(_) | Fix::Piece(..) => Knack::Metal,
        }
    }

    /// The robot it is done to.
    pub fn mate(self) -> Option<u32> {
        match self {
            Fix::Joint(id) | Fix::Piece(id, _) => Some(id),
            _ => None,
        }
    }

    /// How high the flame is held for it, as a share of a small robot's height.
    pub(crate) fn high(self, pans: u32) -> f32 {
        match self {
            Fix::Crack | Fix::Fitting(_) | Fix::Hoop => 1.0,
            Fix::Joint(_) | Fix::Tray => 0.3,
            Fix::Piece(..) => 0.55,
            // the uppermost of the stack
            Fix::Pan => 0.12 + 0.225 * pans as f32,
        }
    }
}

/// Burr's cracked pans on a farm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pans {
    /// Those that wait by the bench, and seconds until the next one comes.
    pub n: u32,
    pub next: f32,
    /// Cogs for those that were mended while the farmer was elsewhere.
    pub jar: u32,
}

/// The parts of a robot that somebody with a torch is to weld together. They are paid for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tray {
    pub body: Body,
    pub mover: Mover,
    pub tool: Kind,
    pub coat: u8,
}

/// So many may wait at once.
pub const TRAYS: usize = 4;

/// It is worth its while once it makes this much of a difference.
const BETTER: f32 = 0.03;

impl World {
    /// Whoever has a torch here, in the cave or not.
    pub fn mender(&self) -> Option<&Robot> {
        self.robots.iter().find(|r| r.kind == Kind::Mender)
    }

    /// The farmer's cleanest weld of a kind.
    pub fn best(&self, knack: Knack) -> f32 {
        self.forge.best[knack as usize]
    }

    /// Whether that was good enough to go by.
    pub fn is_shown(&self, knack: Knack) -> bool {
        self.best(knack) >= self.tuning.mend_learns
    }

    /// The farmer has closed a seam, and whoever has a torch remembers the best one there was.
    pub(crate) fn show_weld(&mut self, knack: Knack, clean: f32, events: &mut Vec<Event>) {
        let was = self.is_shown(knack);
        let best = &mut self.forge.best[knack as usize];
        *best = best.max(clean.clamp(0.0, 1.0));
        if !was && self.is_shown(knack) && self.everybody().any(|r| r.kind == Kind::Mender) {
            events.push(Event::Shown { knack });
        }
    }

    /// What a farm that was put away before anybody counted shows of the farmer's welds.
    pub(crate) fn guess_best(&self) -> [f32; 3] {
        let most = |all: &mut dyn Iterator<Item = f32>| all.fold(0.0, f32::max).clamp(0.0, 1.0);
        let makes = || self.everybody().filter_map(|r| r.made);
        let holds = self.weld_tiles().max(1.0);
        let here = (self.tractor.strength, self.tractor.welds);
        let all = std::iter::once(here).chain(self.away.iter().map(|l| (l.tractor.1, l.tractor.2)));
        [
            most(&mut all.filter(|t| t.1 > 0).map(|t| t.0 as f32 / holds)),
            most(&mut makes().map(|make| make.clean)),
            most(&mut (makes().flat_map(|make| make.irons)).chain(self.forge.tractor)),
        ]
    }

    /// Tiles a perfect weld of the tractor plows.
    pub(crate) fn weld_tiles(&self) -> f32 {
        let rods = if self.town.owns(crate::town::Good::Rods) {
            self.tuning.rods
        } else {
            1.0
        };
        self.tuning.weld_tiles * rods
    }

    /// The tractor's crack is closed: a poor weld still holds a while.
    pub(crate) fn weld_tractor(&mut self, clean: f32) {
        let holds = ((clean * self.weld_tiles()).round() as u32).max(6);
        self.tractor.strength = holds;
        self.tractor.welds += 1;
    }

    /// Where the pans lie, beside the bench: on Nightcap a mushroom stands on that side.
    pub fn pans_at(&self) -> Vec2 {
        let x = if self.planet == DARK { -74.0 } else { 74.0 };
        self.globe().norm(self.forge_at() + vec2(x, 26.0))
    }

    fn robot_at(&self, id: u32) -> Option<&Robot> {
        self.robots.iter().find(|r| r.id == id)
    }

    /// Where a fix is done.
    fn fix_at(&self, fix: Fix) -> Vec2 {
        match fix {
            // before its hood, where the crack is
            Fix::Crack | Fix::Fitting(_) => self.tractor.pos + vec2(18.0 * self.tractor.face, 5.0),
            Fix::Joint(id) | Fix::Piece(id, _) => self.robot_at(id).map_or(Vec2::ZERO, |r| r.pos),
            Fix::Tray => self.forge_front(),
            Fix::Pan => self.pans_at(),
            Fix::Hoop => self.bean_at().unwrap_or(Vec2::ZERO) + vec2(0.0, 10.0),
        }
    }

    /// Whether something wants doing for a robot told so, and can be done just now.
    fn is_due(&self, me: &Robot, order: &Order, fix: Fix) -> bool {
        let (tractor, robots, pans) = match order.mend {
            Mend::Whatever => (true, true, true),
            Mend::Tractor => (true, false, false),
            Mend::Robots => (false, true, false),
            Mend::Pans => (false, false, true),
        };
        let parked = self.afar || !self.farmer.driving;
        let there = |id: u32| {
            self.robot_at(id)
                .filter(|r| r.id != me.id && r.trip.is_none())
        };
        // a piece it was asked to make, or one it could do better
        let better = |wanted: bool, fit: f32| {
            wanted || fit > 0.0 && fit + BETTER < self.best(Knack::Metal).min(1.0)
        };
        match fix {
            Fix::Crack => {
                let k = &self.tractor;
                let thin = order.own && (k.strength as f32) < self.weld_tiles() * WORN;
                let metal = self.tractor_iron(Iron::Wheels) > 0.0;
                tractor && parked && (k.broken() || thin && !metal && k.welds > 0)
            }
            Fix::Fitting(iron) => {
                let (slot, wanted) = (iron.slot(), self.forge.wanted[iron.slot()]);
                !self.afar
                    && (tractor || wanted)
                    && parked
                    && better(wanted, self.forge.tractor[slot])
            }
            Fix::Joint(id) => {
                robots
                    && (there(id).and_then(|r| r.made))
                        .is_some_and(|make| make.clean + BETTER < self.best(Knack::Joint))
            }
            Fix::Piece(id, iron) => there(id).is_some_and(|r| {
                let (slot, make) = (iron.slot(), r.made);
                (robots || r.wanted[slot])
                    && make.is_some_and(|make| better(r.wanted[slot], make.irons[slot]))
            }),
            // the bench is wherever the farmer is
            Fix::Tray => !self.afar && !self.forge.trays.is_empty(),
            Fix::Pan => pans && self.pans.n > 0,
            // it shoots up for whoever is there to see it
            Fix::Hoop => !self.afar && self.bean_at().is_some() && self.wants_a_hoop(),
        }
    }

    /// Everything there could be to weld here, what matters most first.
    fn fixes(&self, me: &Robot) -> Vec<Fix> {
        let mut near: Vec<&Robot> = self.robots.iter().filter(|r| r.made.is_some()).collect();
        let far = |r: &Robot| self.globe().distance(me.pos, r.pos);
        near.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.id.cmp(&b.id)));
        let mut out = vec![Fix::Crack, Fix::Hoop, Fix::Tray];
        out.extend(Iron::TRACTOR.map(Fix::Fitting));
        // what was asked for before what is only better
        for asked in [true, false] {
            for r in &near {
                let irons = Iron::ROBOT.into_iter();
                out.extend(
                    irons
                        .filter(|iron| r.wanted[iron.slot()] == asked)
                        .map(|iron| Fix::Piece(r.id, iron)),
                );
                if !asked {
                    out.push(Fix::Joint(r.id));
                }
            }
        }
        out.push(Fix::Pan);
        out
    }

    /// Whether the farmer has left something for whoever has a torch, which comes before all it
    /// was told.
    pub(crate) fn is_asked_to_weld(&self, i: usize) -> bool {
        let me = &self.robots[i];
        !self.afar && !self.forge.trays.is_empty() && self.is_shown(Knack::Joint)
            || self.is_shown(Knack::Metal)
                && (self.forge.wanted.contains(&true) && !self.afar
                    || (self.robots.iter())
                        .any(|r| r.id != me.id && r.trip.is_none() && r.wanted.contains(&true)))
    }

    /// What a robot with a torch sees to by an order: what it is at, as long as that still
    /// wants it, and then the first thing nobody else is at.
    pub(crate) fn next_fix(&self, i: usize, order: &Order, begins: bool) -> Option<Fix> {
        let me = &self.robots[i];
        let good = |&fix: &Fix| self.is_shown(fix.knack()) && self.is_due(me, order, fix);
        let taken = |fix: &Fix| {
            let same =
                |o: &Robot| o.fix == Some(*fix) || fix.mate().is_some() && o.mate == fix.mate();
            self.robots.iter().any(|o| o.id != me.id && same(o))
        };
        me.fix.filter(good).or_else(|| {
            let all = if begins { self.fixes(me) } else { Vec::new() };
            all.into_iter().find(|fix| good(fix) && !taken(fix))
        })
    }

    /// Why it has nothing to do: all is whole, or nobody showed it how.
    pub(crate) fn rests_its_torch(&self, i: usize, order: &Order) -> Nap {
        let me = &self.robots[i];
        let due = |fix: &Fix| self.is_due(me, order, *fix);
        // the first thing it could do, had it been shown
        match self.fixes(me).iter().find(|fix| due(fix)) {
            Some(fix) if !self.is_shown(fix.knack()) => Nap::NotShown(fix.knack()),
            _ => Nap::NothingCracked,
        }
    }

    /// Where it stands for a fix, and which way that is from there.
    pub(crate) fn stand_for(&self, i: usize, fix: Fix) -> Vec2 {
        let r = &self.robots[i];
        self.fix_at(fix) + vec2(r.side * r.reach(), 3.0)
    }

    /// Turns to the side of a fix that it comes from.
    pub(crate) fn face_fix(&mut self, i: usize, fix: Fix) {
        let x = self.globe().delta(self.fix_at(fix), self.robots[i].pos).x;
        let r = &mut self.robots[i];
        if r.side * x < -30.0 {
            r.side *= -1.0;
        }
    }

    /// Seconds a weld takes it, or a chore anybody else.
    pub(crate) fn chore_takes(&self, i: usize) -> f32 {
        let k = &self.tuning;
        match self.robots[i].fix {
            Some(Fix::Pan) => k.mend_takes[3],
            Some(fix) => k.mend_takes[fix.knack() as usize],
            None => k.robot_chore,
        }
    }

    /// What it is at is no longer there to be done: the tractor drives off, or the farmer was
    /// quicker.
    pub(crate) fn lost_its_fix(&self, i: usize) -> bool {
        let r = &self.robots[i];
        let every = Order {
            mend: Mend::Whatever,
            own: true,
            ..r.order
        };
        r.fix.is_some_and(|fix| !self.is_due(r, &every, fix))
    }

    /// The seam is closed, as clean as the farmer's best of the kind.
    pub(crate) fn mend(&mut self, i: usize, events: &mut Vec<Event>) {
        let Some(fix) = self.robots[i].fix.take() else {
            return;
        };
        self.robots[i].mate = None;
        self.robots[i].fix = Some(fix);
        let lost = self.lost_its_fix(i);
        self.robots[i].fix = None;
        if lost {
            return;
        }
        self.robots[i].can = self.robots[i].can.saturating_sub(1);
        let clean = self.best(fix.knack());
        let Vec2 { x, y } = self.fix_at(fix);
        match fix {
            Fix::Crack => {
                let was = self.tractor.strength;
                let first = self.tractor.welds == 0;
                self.weld_tractor(clean);
                self.tractor.strength = self.tractor.strength.max(was);
                self.tractor.glad = 0.0;
                if first && self.planet == 0 && self.mine.visits == 0 && !self.afar {
                    events.push(Event::Wrench);
                }
            }
            Fix::Fitting(iron) => {
                self.forge.wanted[iron.slot()] = false;
                self.fit_tractor(iron, clean);
                self.tractor.glad = 0.0;
            }
            Fix::Joint(id) => {
                if let Some(make) = self.made_mut(id) {
                    make.clean = make.clean.max(clean);
                }
            }
            Fix::Piece(id, iron) => {
                let slot = iron.slot();
                if let Some(make) = self.made_mut(id) {
                    make.irons[slot] = make.irons[slot].max(clean);
                }
                if let Some(r) = self.robots.iter_mut().find(|r| r.id == id) {
                    r.wanted[slot] = false;
                }
            }
            Fix::Tray => {
                if let Some(tray) =
                    (!self.forge.trays.is_empty()).then(|| self.forge.trays.remove(0))
                {
                    self.put_together(tray, clean, events);
                }
            }
            Fix::Hoop => self.hoop_on(clean, events),
            Fix::Pan => {
                self.pans.n = self.pans.n.saturating_sub(1);
                let pay = ((clean * self.tuning.post_pay as f32).round() as u32).max(1);
                if self.afar {
                    self.pans.jar = (self.pans.jar + pay).min(self.tuning.pan_jar);
                } else {
                    self.town.cogs += pay;
                }
                events.push(Event::PanDone { pay, x, y });
            }
        }
        if let Some(r) = fix
            .mate()
            .and_then(|id| self.robots.iter_mut().find(|r| r.id == id))
        {
            // a shiver, like the one for oil
            r.oiled = 0.0;
        }
        self.stars(vec2(x, y - 30.0), 6, 0.0);
        if !matches!(fix, Fix::Pan | Fix::Hoop) {
            let knack = fix.knack();
            let tractor = fix == Fix::Crack;
            events.push(Event::MendedBy {
                knack,
                tractor,
                x,
                y,
            });
        }
    }

    fn made_mut(&mut self, id: u32) -> Option<&mut Make> {
        let r = self.robots.iter_mut().find(|r| r.id == id)?;
        r.made.as_mut()
    }

    /// Pans come by post to wherever somebody has a torch, and what was left for one that is no
    /// longer here is given back.
    pub(crate) fn step_menders(&mut self) {
        let here = self.robots.iter().any(|r| r.kind == Kind::Mender);
        if here {
            if self.pans.n < self.tuning.pan_heap {
                self.pans.next -= DT;
                if self.pans.next <= 0.0 {
                    self.pans.n += 1;
                    self.pans.next = self.tuning.pan_post;
                }
            }
            return;
        }
        for i in 0..self.robots.len() {
            for iron in Iron::ROBOT {
                if std::mem::take(&mut self.robots[i].wanted[iron.slot()]) {
                    self.give_back_metal(iron);
                }
            }
        }
        if self.afar {
            return;
        }
        for iron in Iron::TRACTOR {
            if std::mem::take(&mut self.forge.wanted[iron.slot()]) {
                self.give_back_metal(iron);
            }
        }
        for tray in std::mem::take(&mut self.forge.trays) {
            for part in tray.parts() {
                self.forge.drawers[part.index()] += 1;
            }
        }
    }

    fn give_back_metal(&mut self, iron: Iron) {
        let costs = self.tuning.iron_costs(iron);
        self.forge.metal = self.forge.metal.saturating_sub(costs);
    }

    /// Why what the farmer wants welded cannot be left to somebody else.
    pub(crate) fn cannot_leave(&self, knack: Knack) -> Option<Told> {
        if self.mender().is_none() {
            Some(Told::NobodyWelds)
        } else if !self.is_shown(knack) {
            Some(Told::NotShown(knack))
        } else {
            None
        }
    }

    /// Whether what is made at the bench goes to whoever has a torch.
    pub fn leaves_it(&self) -> bool {
        self.forge.leaves && self.mender().is_some()
    }

    /// Lights that are taken: by every robot built, and by those whose parts lie ready.
    pub fn lights_taken(&self) -> usize {
        self.all_built() + self.forge.trays.len()
    }

    /// What must hold of all this.
    pub(crate) fn check_menders(&self) -> Result<(), String> {
        let best = &self.forge.best;
        if !best.iter().all(|of| (0.0..=1.0).contains(of)) {
            return Err(format!("the best welds are {best:?}"));
        }
        if self.forge.trays.len() > TRAYS || self.lights_taken() > crate::forge::MOST {
            return Err(format!(
                "{} robots to weld and {} built",
                self.forge.trays.len(),
                self.all_built()
            ));
        }
        let coats = |tray: &Tray| tray.coat < crate::parts::COATS;
        if !self.forge.trays.iter().all(coats) {
            return Err(format!("the trays are {:?}", self.forge.trays));
        }
        if self
            .everybody()
            .any(|r| r.made.is_none() && r.wanted.contains(&true))
        {
            return Err("metal is wanted for a robot that takes none".into());
        }
        Ok(())
    }
}

/// With less than this share of a good weld left, the crack is about to open.
const WORN: f32 = 0.4;

impl Tray {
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
}
