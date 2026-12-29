//! The robots at work. Each reads its order, picks a job nobody else has, and walks there.

use crate::crop_art::Crop;
use crate::crops::Crops;
use crate::lab::Odds;
use crate::looks::LONG;
use crate::mender::{Fix, Knack};
use crate::orders::{EVERY, Order, Rule, Trade, What, When};
use crate::parts::{Body, Make, Mover};
use crate::planet::*;
use crate::plots::OWN;
use crate::robot_art::Kind;
use crate::{Event, Fly, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Why a robot stands still.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nap {
    NoOrder,
    NothingDry,
    NothingRipe,
    NoRoom,
    CrateFull,
    CrateEmpty,
    NotTen,
    NotPlowed,
    /// A built hauler waits for as much as it can carry.
    NotFull,
    NobodyWorn,
    /// Nothing wants welding, or nobody showed it how yet.
    NothingCracked,
    NotShown(Knack),
    /// The field it is told of went back to grass.
    FieldGone(u8),
    /// Its rule says not now.
    Until(Rule),
}

impl Nap {
    pub fn says(self) -> &'static str {
        match self {
            Nap::NoOrder => "What should I do?",
            Nap::NothingDry => "All watered",
            Nap::NothingRipe => "Nothing is ripe",
            Nap::NoRoom => "Every tile is planted",
            Nap::CrateFull => "The crate is full",
            Nap::CrateEmpty => "The crate is empty",
            Nap::NotTen => "Waiting for ten",
            Nap::NotPlowed => "It needs plowing first",
            Nap::NotFull => "Waiting for a full load",
            Nap::NobodyWorn => "Nobody squeaks",
            Nap::NothingCracked => "Nothing to weld",
            Nap::NotShown(Knack::Crack) => "Weld a crack, and I'll watch",
            Nap::NotShown(Knack::Joint) => "Weld a robot, and I'll watch",
            Nap::NotShown(Knack::Metal) => "Weld some metal, and I'll watch",
            Nap::FieldGone(field) => match field - OWN {
                0 => "Where did the red field go?",
                1 => "Where did the blue field go?",
                2 => "Where did the yellow field go?",
                3 => "Where did the green field go?",
                4 => "Where did the purple field go?",
                5 => "Where did the white field go?",
                6 => "Where did the orange field go?",
                7 => "Where did the pink field go?",
                8 => "Where did the teal field go?",
                9 => "Where did the brown field go?",
                10 => "Where did the lime field go?",
                _ => "Where did the black field go?",
            },
            Nap::Until(rule) => match (rule.when, rule.so) {
                (When::Needed, _) => "All done",
                (When::RedCrate, false) => "The red crate has plenty",
                (When::BlueCrate, false) => "The blue crate has plenty",
                (When::RedCrate, true) => "Waiting for the red crate",
                (When::BlueCrate, true) => "Waiting for the blue crate",
                (When::Rocket, _) => "The rocket has plenty of those",
                (When::Sky, false) => "Waiting for the night",
                (When::Sky, true) => "Waiting for the morning",
                (When::You, false) => "That's for when you're away",
                (When::You, true) => "That's for when you're here",
                (When::Tower, false) => "The tower is still full",
                (When::Tower, true) => "Waiting for the tower",
                (When::Own, _) => "Not yet",
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Robot {
    pub id: u32,
    pub kind: Kind,
    /// What it is built of, if the farmer built it. The first four came with the rocket.
    pub made: Option<Make>,
    pub pos: Vec2,
    /// 1 when it faces right, -1 left.
    pub face: f32,
    pub phase: f32,
    pub moving: f32,
    pub away: bool,
    pub order: Order,
    /// Its second order, for when the first wants nothing. None until it has the chip for it.
    #[serde(default)]
    pub also: Option<Order>,
    /// It is at its second one, and what it holds goes where that says.
    #[serde(default)]
    pub at_also: bool,
    /// Its next can is for the second one: a waterer takes the two in turns.
    #[serde(default)]
    pub can_also: bool,
    /// What the rule of its first order, or of its second, waited for has come, and it sees
    /// that through.
    #[serde(default)]
    pub begun: Option<bool>,
    pub ordered: bool,
    /// The tile it has picked out.
    pub job: Option<u32>,
    /// The robot it is on its way to oil, or to weld.
    pub mate: Option<u32>,
    /// What it is on its way to weld.
    #[serde(default)]
    pub fix: Option<Fix>,
    /// Pieces of metal somebody with a torch is to make for it, by their slot. They are paid for.
    #[serde(default)]
    pub wanted: [bool; 3],
    /// The side of the tile it works from: -1 when it stands left of it.
    pub side: f32,
    /// How far through a chore it is, 0 when it is not at one.
    pub work: f32,
    pub can: u32,
    /// A waterer told "then" takes its places in turns, a canful each: this one is the next's.
    pub second: bool,
    pub load: Crops,
    /// Which of them are quirky.
    pub odds: Odds,
    /// From 0, fresh, to 1: a worn robot is slow and never stops.
    pub wear: f32,
    pub nap: Option<Nap>,
    /// Steps since it came.
    pub age: u32,
    /// For the eye alone, as `looks.rs` says: seconds since it got its first order and since it
    /// was oiled, how much it is under way, and how far round it has turned.
    pub glad: f32,
    pub oiled: f32,
    pub run: f32,
    /// How far to the side it naps from where it is, for the eye: `clear.rs`.
    #[serde(default)]
    pub over: f32,
    pub turn: f32,
    /// How far it goes in a radian of its phase.
    pub stride: Vec2,
    /// Seconds it has been all but there with the oil can.
    pub beside: f32,
    /// Its part in a trip to the cave, and what it is told to do there.
    pub trip: Option<crate::crew::Leg>,
    pub ways: Option<crate::hands::Ways>,
    /// What it was told on the other planets, so that it goes on with that there.
    pub past: Vec<(u32, Order)>,
    /// And the second orders of those, once it had them.
    #[serde(default)]
    pub past_also: Vec<(u32, Order)>,
    /// It belongs to its farm, and stays there when the farmer flies.
    #[serde(default)]
    pub stays: bool,
    /// What it carries for the skybean, with nothing else to do.
    #[serde(default)]
    pub lends: Option<crate::Lend>,
}

impl Robot {
    pub fn new(id: u32, kind: Kind) -> Robot {
        Robot {
            id,
            kind,
            made: None,
            pos: DOOR,
            face: 1.0,
            phase: 0.0,
            moving: 0.0,
            away: false,
            order: Order::first(kind),
            also: None,
            at_also: false,
            can_also: false,
            begun: None,
            ordered: false,
            job: None,
            mate: None,
            fix: None,
            wanted: [false; 3],
            side: -1.0,
            work: 0.0,
            can: 0,
            second: false,
            load: Crops::NONE,
            odds: Odds::default(),
            wear: 0.0,
            nap: Some(Nap::NoOrder),
            age: 0,
            glad: LONG,
            oiled: LONG,
            run: 0.0,
            over: 0.0,
            turn: 1.0,
            stride: Vec2::ZERO,
            beside: 0.0,
            trip: None,
            ways: None,
            past: Vec::new(),
            past_also: Vec::new(),
            stays: false,
            lends: None,
        }
    }

    /// Up here, and not in the cave.
    pub fn here(&self) -> bool {
        self.trip != Some(crate::crew::Leg::Under)
    }

    /// One of the farmer's own, before the bench.
    pub fn built(id: u32, kind: Kind, make: Make, at: Vec2) -> Robot {
        Robot {
            made: Some(make),
            pos: at,
            ..Robot::new(id, kind)
        }
    }

    pub fn flies(&self) -> bool {
        match self.made {
            Some(make) => make.mover == Mover::Balloon,
            None => self.kind == Kind::Hauler,
        }
    }

    /// What its order has to know of it.
    pub fn trade(&self) -> Trade {
        Trade {
            kind: self.kind,
            flies: self.flies(),
            built: self.made.is_some(),
        }
    }

    /// The order it goes by just now.
    pub fn told(&self) -> &Order {
        match &self.also {
            Some(also) if self.at_also => also,
            _ => &self.order,
        }
    }

    /// All it was told: its order, and its second one.
    pub fn orders(&self) -> impl Iterator<Item = &Order> {
        std::iter::once(&self.order).chain(&self.also)
    }

    /// Its orders get "only when", with nothing to wait for yet.
    pub(crate) fn learn_when(&mut self) {
        for order in std::iter::once(&mut self.order).chain(&mut self.also) {
            order.rule = order.rule.or(Some(Rule::default()));
        }
    }

    /// Rules that mean nothing where it is now are let go: there is a tower on one planet only.
    pub(crate) fn keep_to_rules(&mut self, crops: &[Crop]) {
        for order in std::iter::once(&mut self.order).chain(&mut self.also) {
            order.rule = order.rule.map(|rule| rule.read(self.kind, crops));
        }
    }

    /// It was given another order: what it was at is dropped, half done or not.
    pub fn start_over(&mut self) {
        self.job = None;
        self.mate = None;
        self.fix = None;
        self.work = 0.0;
        self.second = false;
        self.at_also = false;
        self.can_also = false;
        self.begun = None;
    }

    /// How far aside of what it works at it stands.
    pub fn reach(&self) -> f32 {
        match self.made {
            Some(make) => crate::build_art::reach(&make, self.kind),
            None => [34.0, 25.0, 0.0, 36.0, 0.0, 0.0][self.kind as usize],
        }
    }

    pub fn loaded(&self) -> u32 {
        self.load.sum()
    }

    /// The crop there is most of in its load.
    pub fn showing(&self) -> Option<(Crop, u32)> {
        self.load.most().map(|crop| (crop, self.loaded()))
    }
}

impl World {
    /// How much a robot holds: tiles of water, crops, or robots' worth of oil.
    pub fn room_of(&self, r: &Robot) -> u32 {
        let k = &self.tuning;
        match (r.made, r.kind) {
            (Some(make), kind) => k.holds(&make, kind),
            (None, Kind::Waterer) => k.robot_can,
            (None, Kind::Picker) => k.picker_load,
            (None, Kind::Hauler) => k.hauler_load,
            (None, Kind::Planter | Kind::Oiler | Kind::Mender) => 1,
        }
    }

    /// Pixels a second over the ground it is on, rested and without wind.
    pub fn speed_of(&self, r: &Robot) -> f32 {
        let k = &self.tuning;
        match &r.made {
            Some(make) => self.speed_on(
                make,
                self.map().in_beds(r.pos) || self.on_own_soil(r.pos, vec2(T / 2.0 + 2.0, 30.0)),
            ),
            None => k.robot_speed[r.kind as usize % k.robot_speed.len()],
        }
    }

    /// The same of what is built so, in the beds or on open ground.
    pub fn speed_on(&self, make: &Make, beds: bool) -> f32 {
        let k = &self.tuning;
        let by_mover = match make.mover {
            Mover::Legs => 1.0,
            Mover::Wheel if beds => k.wheel_beds,
            Mover::Wheel => k.wheel_open,
            Mover::Spring => k.spring_pace,
            Mover::Balloon => k.balloon_pace,
        };
        let irons = 1.0 + k.iron_pace * make.iron(crate::Iron::Feet);
        k.built_speed * k.body_pace[make.body as usize] * by_mover * irons
    }

    /// How many times as quick it is at a chore.
    fn hands_of(&self, r: &Robot) -> f32 {
        r.made.map_or(1.0, |make| self.hands_on(&make))
    }

    pub fn hands_on(&self, make: &Make) -> f32 {
        let by_mover = match make.mover {
            Mover::Spring => self.tuning.spring_chore,
            Mover::Balloon => self.tuning.balloon_chore,
            _ => 1.0,
        };
        let irons = 1.0 + self.tuning.iron_hands * make.iron(crate::Iron::Grip);
        self.tuning.body_hands[make.body as usize] * by_mover * irons
    }

    /// Seconds it walks from one oiling until it is worn out.
    pub fn lasts(&self, r: &Robot) -> f32 {
        self.life_of(r.made.as_ref())
    }

    /// The same of what is built so, or nothing for who carries the oil.
    pub fn lasts_for(&self, make: &Make, kind: Kind) -> Option<f32> {
        (kind != Kind::Oiler).then(|| self.life_of(Some(make)))
    }

    fn life_of(&self, made: Option<&Make>) -> f32 {
        let k = &self.tuning;
        let mut life = k.robot_life;
        if let Some(make) = made {
            life *= k.weld_lasts[0] + (k.weld_lasts[1] - k.weld_lasts[0]) * make.clean;
            if make.mover == Mover::Legs {
                life *= k.legs_last;
            }
        }
        if self.town.owns(crate::town::Good::Grease) {
            life /= k.grease;
        }
        life
    }

    /// The crate a place is nearest to.
    pub(crate) fn crate_at(&self, pos: Vec2) -> usize {
        let far = |c: usize| self.globe().distance(pos, self.map().crates[c]);
        usize::from(far(1) < far(0))
    }

    /// How many of a crop in a crate a hauler told this much would take.
    fn stock_for(&self, what: What, c: usize, crop: Crop) -> u32 {
        let (all, odd) = (self.crates[c][crop], self.crate_odds[c].of(crop as usize));
        match what {
            What::Plain => all.saturating_sub(odd),
            _ if what.takes(crop, crate::Quirks::NONE) => all,
            _ => 0,
        }
    }
}

/// What it does this step.
enum Do {
    /// Walk there, then start the chore.
    Go(Vec2),
    /// There is nothing to do, and this is where it waits for something.
    Wait(Vec2),
    Nap(Nap),
}

/// How it goes by an order.
#[derive(Clone, Copy)]
struct By<'a> {
    order: &'a Order,
    /// It may begin something, and not only end what it is at.
    begins: bool,
    /// It may help out where nobody was told to be.
    helps: bool,
}

/// Of the tiles that pass, the one with the least of `cost`.
fn least(
    world: &World,
    robot: usize,
    field: u8,
    pass: impl Fn(usize) -> bool,
    cost: impl Fn(usize) -> f32,
) -> Option<u32> {
    let mut best = None;
    let mut low = f32::MAX;
    for tile in 0..world.tiles.len() {
        if !(field == EVERY || field as usize == world.field_of(tile)) || !pass(tile) {
            continue;
        }
        if world.robots.iter().enumerate().any(|(i, r)| {
            i != robot && r.job == Some(tile as u32) && r.kind == world.robots[robot].kind
        }) {
            continue;
        }
        let cost = cost(tile);
        if cost < low {
            low = cost;
            best = Some(tile as u32);
        }
    }
    best
}

/// A crate on a farm the farmer is not on that no hauler was told to empty.
fn no_hauler_at(world: &World, c: u8) -> bool {
    let there = |order: &Order| order.crate_ == c || order.next_place() == Some(c);
    let told = |o: &Robot| o.kind == Kind::Hauler && o.orders().any(there);
    world.afar && !world.robots.iter().any(told)
}

/// The tile it is at or the next one: of its own field first, then of the one it goes on to.
/// One waterer never gets a whole field wet enough to leave it, so it takes them in turns.
///
/// With the farmer on another planet there is nobody to tell it that a field is short of hands:
/// once its own places want nothing, it helps out where nobody of its trade was told to be.
fn find(
    world: &World,
    robot: usize,
    by: By,
    pass: impl Fn(usize) -> bool,
    cost: impl Fn(usize) -> f32,
) -> Option<u32> {
    let r = &world.robots[robot];
    let (first, next) = (by.order.field, by.order.next_place());
    let ours = |tile: usize| {
        by.order.sees_to(world.field_of(tile)) || is_short(world, r, world.field_of(tile))
    };
    let look = |field: u8| least(world, robot, field, &pass, &cost);
    // a job begun is a job done, wherever it is
    let job = r.job.filter(|&t| ours(t as usize) && pass(t as usize));
    if !by.begins {
        return job;
    }
    job.or_else(|| next.filter(|_| r.second).and_then(look))
        .or_else(|| look(first))
        .or_else(|| next.and_then(look))
        .or_else(|| {
            let fields = (0..EVERY).chain(world.own_fields());
            let mut short = fields.filter(|&f| by.helps && is_short(world, r, f as usize));
            short.find_map(look)
        })
}

/// A field on a farm the farmer is not on that nobody of a robot's trade was told to look after.
fn is_short(world: &World, r: &Robot, field: usize) -> bool {
    let told = |o: &Robot| o.kind == r.kind && o.orders().any(|order| order.sees_to(field));
    world.afar && !world.robots.iter().any(told)
}

fn far(world: &World, robot: usize, tile: usize) -> f32 {
    world
        .globe()
        .distance(world.robots[robot].pos, world.tile_at(tile))
}

/// The bank of a pond nearest to a place.
pub fn bank(world: &World, pond: usize, from: Vec2) -> Vec2 {
    let (at, r) = world.map().water(pond);
    let e = world.globe().delta(at, from);
    let q = vec2(e.x / r.x, e.y / r.y);
    let q = if q.length() < 0.01 {
        vec2(0.0, 1.0)
    } else {
        q.normalized()
    };
    at + vec2(q.x * (r.x + 18.0), q.y * (r.y + 20.0))
}

/// Whether a picker told to leave some for seed leaves this one.
pub fn left_for_seed(tile: usize) -> bool {
    tile % 4 == 1
}

/// So many ripe or bare tiles are worth beginning with, for whoever was told to wait for them.
const WORTH: usize = 10;
/// Worn this much, a robot can hardly walk.
const CREEPS: f32 = 0.8;

impl World {
    /// Whether a crop is no more in the store by the rocket than the other one that grows here:
    /// with as many of both it is short of either.
    pub fn is_short_of(&self, crop: Crop) -> bool {
        self.store[crop as usize] <= self.store[crop.other() as usize]
    }

    /// Whether things are as the rule of an order wants them, for a robot told so.
    fn is_time(&self, r: &Robot, order: &Order, second: bool) -> bool {
        let Some(rule) = order.rule else {
            return true;
        };
        // half is half: with twenty of forty in a crate it is both half empty and half full
        let half = |n: f32, of: f32| {
            if rule.so {
                n * 2.0 >= of
            } else {
                n * 2.0 <= of
            }
        };
        let in_crate = |c: usize| {
            let n: u32 = self.crates[c].sum();
            half(n as f32, self.crate_room() as f32)
        };
        match rule.when {
            When::Needed => true,
            When::RedCrate => in_crate(0),
            When::BlueCrate => in_crate(1),
            When::Rocket => self.is_short_of(self.crops()[usize::from(rule.so)]),
            When::Sky => (self.part() == crate::life::Part::Night) != rule.so,
            When::You => self.afar != rule.so,
            When::Tower => {
                self.map().well.is_none() || half(self.water.works.level, self.tuning.tower_holds)
            }
            When::Own => r.begun == Some(second) || self.is_worth(r, order),
        }
    }

    /// The rule that each kind has for itself.
    fn is_worth(&self, r: &Robot, order: &Order) -> bool {
        let tiles = |pass: &dyn Fn(usize, &crate::Tile) -> bool| {
            (self.tiles.iter().enumerate())
                .filter(|&(t, tile)| order.sees_to(self.field_of(t)) && pass(t, tile))
                .take(WORTH)
                .count()
        };
        match r.kind {
            // which ground it waters is up to `plan_by`
            Kind::Waterer | Kind::Hauler | Kind::Mender => true,
            Kind::Picker => {
                let ripe = |t: usize, tile: &crate::Tile| is_for_picking(order, t, tile);
                tiles(&ripe) >= WORTH
            }
            Kind::Planter => {
                let bare = |_: usize, tile: &crate::Tile| tile.tilled && tile.crop.is_none();
                tiles(&bare) >= WORTH
            }
            Kind::Oiler => self
                .robots
                .iter()
                .any(|o| o.kind != Kind::Oiler && o.trip.is_none() && o.wear > CREEPS),
        }
    }
}

/// Whether a picker told so takes what grows on a tile.
fn is_for_picking(order: &Order, t: usize, tile: &crate::Tile) -> bool {
    tile.ripe().is_some_and(|crop| {
        // what drops no seed is not left for it
        let seeds = !crop.regrows();
        order.what.takes(crop, tile.quirks) && !(order.own && seeds && left_for_seed(t))
    })
}

fn plan(world: &mut World, i: usize) -> Do {
    let r = &world.robots[i];
    if !r.ordered {
        return Do::Nap(Nap::NoOrder);
    }
    let (order, also) = (r.order, r.also);
    if r.kind == Kind::Mender && world.is_asked_to_weld(i) {
        // what the farmer left for it comes before all it was told
        let by = By {
            order: &order,
            begins: true,
            helps: false,
        };
        return plan_by(world, i, by);
    }
    if also.is_none() && order.rule.is_none_or(|rule| rule.when == When::Needed) {
        let by = By {
            order: &order,
            begins: true,
            helps: true,
        };
        return plan_by(world, i, by);
    }
    // first it ends what it is at, by the order it began that by
    let r = &world.robots[i];
    let (told, laden) = (*r.told(), r.loaded() > 0);
    if laden || r.job.is_some() || r.mate.is_some() || r.fix.is_some() {
        let by = By {
            order: &told,
            // room for more in its arms, and it goes on picking
            begins: laden && world.is_time(r, &told, r.at_also),
            helps: false,
        };
        match plan_by(world, i, by) {
            Do::Go(to) => return Do::Go(to),
            // with its hands full there is nothing else it can do
            stuck if laden => return stuck,
            _ => {}
        }
    }
    // then whatever its orders want, the first of them first
    let is_picker = world.robots[i].kind == Kind::Picker;
    let turns = world.robots[i].kind == Kind::Waterer && world.robots[i].can_also;
    let mut idle = None;
    for helps in [false, true] {
        if helps && !world.afar {
            break;
        }
        for second in [turns, !turns] {
            let Some(order) = (if second { also } else { Some(order) }) else {
                continue;
            };
            if !world.is_time(&world.robots[i], &order, second) {
                let rule = order.rule.unwrap_or_default();
                idle.get_or_insert(Do::Nap(Nap::Until(rule)));
                continue;
            }
            // a picker with another order does not fill its arms for a crate with no room left
            let brim = world.crates[order.crate_ as usize].sum();
            if also.is_some() && is_picker && brim >= world.crate_room() {
                idle.get_or_insert(Do::Nap(Nap::CrateFull));
                continue;
            }
            let by = By {
                order: &order,
                begins: true,
                helps,
            };
            // whoever carries nothing goes by the order it is asked about
            world.robots[i].at_also = second;
            match plan_by(world, i, by) {
                Do::Go(to) => {
                    world.robots[i].begun = Some(second);
                    return Do::Go(to);
                }
                nap => {
                    let r = &mut world.robots[i];
                    r.begun = r.begun.filter(|&at| at != second);
                    idle.get_or_insert(nap);
                }
            }
        }
    }
    world.robots[i].at_also = false;
    idle.unwrap_or(Do::Nap(Nap::NothingDry))
}

/// What it does by one of its orders.
fn plan_by(world: &mut World, i: usize, by: By) -> Do {
    let wrap = world.globe();
    let order = by.order;
    let r = &world.robots[i];
    let (kind, pos) = (r.kind, r.pos);
    match kind {
        Kind::Waterer => {
            if r.can == 0 && !by.begins {
                return Do::Nap(Nap::NothingDry);
            }
            if r.can == 0 {
                world.robots[i].job = None;
                return Do::Go(bank(world, world.fills_at(order.pond, pos), pos));
            }
            // told to wait until the ground is bone dry, it leaves what is only drying
            let low = match order.rule {
                Some(Rule {
                    when: When::Own, ..
                }) => world.tuning.wet * 0.05,
                _ => world.tuning.wet * 0.45,
            };
            // a row on the pipes sees to itself
            let thirsty = |t: usize| {
                world.tiles[t].thirsty() && world.tiles[t].wet < low && !world.is_piped(t)
            };
            let job = find(world, i, by, thirsty, |t| {
                if order.own {
                    world.row_by_row(t) as f32 * 1000.0 + far(world, i, t)
                } else {
                    world.tiles[t].wet * 60.0 + far(world, i, t)
                }
            });
            let aside = world.robots[i].reach();
            take(world, i, job, aside, -15.0).unwrap_or(Do::Nap(rests(
                world,
                order,
                Nap::NothingDry,
            )))
        }
        Kind::Planter => {
            let empty = |t: usize| world.tiles[t].tilled && world.tiles[t].crop.is_none();
            let job = find(world, i, by, empty, |t| far(world, i, t));
            let furrow = |t: usize| field_of(t) == 2 && world.tiles[t].tilled;
            let nap = if order.field == 2 && !(0..world.first_own()).any(furrow) {
                Nap::NotPlowed
            } else {
                rests(world, order, Nap::NoRoom)
            };
            let aside = world.robots[i].reach();
            take(world, i, job, aside, -4.0).unwrap_or(Do::Nap(nap))
        }
        Kind::Picker => {
            let at = world.map().crates[order.crate_ as usize];
            let full = r.loaded() >= world.room_of(r);
            let near = near_enough(r);
            let ripe = |t: usize| is_for_picking(order, t, &world.tiles[t]);
            let job = if full {
                None
            } else {
                find(world, i, by, ripe, |t| far(world, i, t))
            };
            if job.is_none() && r.loaded() > 0 {
                let room = world.crate_room() > world.crates[order.crate_ as usize].sum();
                world.robots[i].job = None;
                let side = if wrap.delta(at, pos).x < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let to = at + vec2(side * 36.0, 2.0);
                return if room || wrap.distance(pos, to) > near {
                    Do::Go(to)
                } else {
                    Do::Nap(Nap::CrateFull)
                };
            }
            let aside = world.robots[i].reach();
            take(world, i, job, aside, -13.0).unwrap_or(Do::Nap(rests(
                world,
                order,
                Nap::NothingRipe,
            )))
        }
        Kind::Hauler => {
            if r.loaded() > 0 {
                return Do::Go(HOPPER + vec2(0.0, 10.0));
            }
            if !by.begins {
                return Do::Nap(Nap::CrateEmpty);
            }
            let load = world.room_of(r);
            let (flies, near) = (r.flies(), near_enough(r));
            let stock = |c: u8| -> u32 {
                let of = |crop: Crop| world.stock_for(order.what, c as usize, crop);
                world.crops().iter().map(|&crop| of(crop)).sum()
            };
            let enough = |c: u8| stock(c) >= if order.own { load } else { 1 };
            // the other crate only while its own has no load for it
            let next = order.next_place();
            let c = next
                .or(Some(1 - order.crate_).filter(|&c| by.helps && no_hauler_at(world, c)))
                .filter(|&c| !enough(order.crate_) && enough(c))
                .unwrap_or(order.crate_);
            let there = stock(c);
            let at = world.map().crates[c as usize];
            let to = if flies {
                at + vec2(0.0, 3.0)
            } else {
                // whoever cannot hang over a crate stands beside it
                let side = if wrap.delta(at, pos).x < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                at + vec2(side * 36.0, 2.0)
            };
            let nap = if there == 0 {
                Nap::CrateEmpty
            } else if order.own && there < load {
                if r.made.is_some() {
                    Nap::NotFull
                } else {
                    Nap::NotTen
                }
            } else {
                return Do::Go(to);
            };
            if wrap.distance(pos, to) > near {
                Do::Wait(to)
            } else {
                Do::Nap(nap)
            }
        }
        Kind::Oiler => {
            if r.can == 0 {
                world.robots[i].mate = None;
                return if by.begins {
                    Do::Go(world.forge_front())
                } else {
                    Do::Nap(Nap::NobodyWorn)
                };
            }
            let mate = squeaky(world, i, by);
            world.robots[i].mate = mate.map(|j| world.robots[j].id);
            let Some(j) = mate else {
                return Do::Nap(Nap::NobodyWorn);
            };
            let (at, aside) = (world.robots[j].pos, world.robots[i].reach());
            // the rocket or a crate may stand where it would: then it oils from where it is
            let me = &mut world.robots[i];
            me.beside = if wrap.distance(pos, at) < WAITS {
                me.beside + DT
            } else {
                0.0
            };
            if me.beside > 1.6 {
                return Do::Go(pos);
            }
            if world.robots[i].side * wrap.delta(at, pos).x < -30.0 {
                world.robots[i].side *= -1.0;
            }
            Do::Go(at + vec2(world.robots[i].side * aside, -2.0))
        }
        Kind::Mender => {
            let fix = world.next_fix(i, order, by.begins);
            let r = &mut world.robots[i];
            (r.fix, r.mate) = (fix, fix.and_then(Fix::mate));
            let Some(fix) = fix else {
                return Do::Nap(world.rests_its_torch(i, order));
            };
            if world.robots[i].can == 0 {
                // more rods, from the bench
                (world.robots[i].fix, world.robots[i].mate) = (None, None);
                return Do::Go(world.forge_front());
            }
            world.face_fix(i, fix);
            let to = world.stand_for(i, fix);
            // something may stand where it would: then it welds from where it is
            let me = &mut world.robots[i];
            me.beside = if wrap.distance(pos, to) < WAITS {
                me.beside + DT
            } else {
                0.0
            };
            Do::Go(if me.beside > 3.5 { pos } else { to })
        }
    }
}

/// What a robot says that finds nothing to do: that, or that its field is not there any more.
fn rests(world: &World, order: &Order, nap: Nap) -> Nap {
    let gone = order.field >= OWN && !world.own_fields().contains(&order.field);
    if gone && order.next_place().is_none() {
        Nap::FieldGone(order.field)
    } else {
        nap
    }
}

/// How near is near enough to wait: several built ones may want the same place.
fn near_enough(r: &Robot) -> f32 {
    if r.made.is_some() { 64.0 } else { 6.0 }
}

/// Worn this much, a robot is one for the oil can.
const SQUEAKS: f32 = 0.3;

/// The robot an oiler sees to next: the one it is after, as long as that still wants oil, or
/// by its order the most worn or the nearest of those nobody else is after.
fn squeaky(world: &World, i: usize, by: By) -> Option<usize> {
    let me = &world.robots[i];
    let wants = |j: usize| {
        let r = &world.robots[j];
        let taken = |o: &Robot| o.id != me.id && o.mate == Some(r.id);
        r.kind != Kind::Oiler
            && r.trip.is_none()
            && r.wear > SQUEAKS
            && by.order.crew.is_none_or(|kind| kind == r.kind)
            && !world.robots.iter().any(taken)
    };
    let cost = |j: usize| {
        let r = &world.robots[j];
        if by.order.own {
            world.globe().distance(me.pos, r.pos)
        } else {
            -r.wear
        }
    };
    let all = 0..world.robots.len();
    me.mate
        .and_then(|id| world.robots.iter().position(|r| r.id == id))
        .filter(|&j| wants(j))
        .or_else(|| {
            all.filter(|&j| by.begins && wants(j))
                .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
        })
}

/// Sets out for a tile, to stand `aside` of it and `behind`, so the crop stays in front.
fn take(world: &mut World, i: usize, job: Option<u32>, aside: f32, behind: f32) -> Option<Do> {
    let wrap = world.globe();
    let Some(tile) = job else {
        world.robots[i].job = None;
        return None;
    };
    let at = world.tile_at(tile as usize);
    let r = &mut world.robots[i];
    if r.job != job {
        r.job = job;
        // from the side it comes from, once and for all
        r.side = if wrap.delta(at, r.pos).x < 0.0 {
            -1.0
        } else {
            1.0
        };
    }
    Some(Do::Go(at + vec2(r.side * aside, behind)))
}

pub fn step(world: &mut World, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
    let springs = world.boon_of(crate::Ore::Curl);
    for i in 0..world.robots.len() {
        world.robots[i].age += 1;
        if world.robots[i].trip.is_some() {
            if world.robots[i].here()
                && let Some(to) = world.walks_in(i)
            {
                let pace = 1.0 - world.tuning.wear_slows * world.robots[i].wear;
                go(world, i, blocks, to, pace);
                world.robots[i].work = 0.0;
            }
            continue;
        }
        if world.robots[i].work <= 0.0 && is_waited_on(world, i) {
            // it holds still for the oil can
            world.robots[i].moving = 0.0;
            continue;
        }
        let pace = 1.0 - world.tuning.wear_slows * world.robots[i].wear;
        // whoever is sung to works to the beat
        let pace = pace * world.to_the_beat(world.robots[i].pos);
        if world.robots[i].work > 0.0 && world.lost_its_fix(i) {
            // it drove off, or somebody was quicker
            world.robots[i].start_over();
        }
        let takes = world.chore_takes(i);
        if world.robots[i].work > 0.0 {
            let was = world.robots[i].work;
            let hands = world.hands_of(&world.robots[i]);
            let r = &mut world.robots[i];
            r.work += DT * pace * springs * hands / takes;
            r.moving = 0.0;
            if r.kind == Kind::Planter && r.made.is_none() {
                r.phase += DT * 1.6 * pace;
            }
            if was < 0.5 && world.robots[i].work >= 0.5 && world.robots[i].lends.is_none() {
                half_way(world, i, events);
            }
            if world.robots[i].work >= 1.0 {
                world.robots[i].work = 0.0;
                if world.robots[i].lends.is_some() {
                    world.bring_armful(i, events);
                    continue;
                }
                finish(world, i, events);
            }
            continue;
        }
        // what it has in its arms for the bean goes there first
        if world.robots[i].lends.is_some_and(|l| l.carries().is_some())
            && let Some(to) = world.lends_a_hand(i, None)
        {
            go(world, i, blocks, to, pace);
            continue;
        }
        let does = plan(world, i);
        // and with nothing to do it fetches some
        let nap = match does {
            Do::Nap(nap) => Some(nap),
            Do::Wait(_) => Some(Nap::CrateEmpty),
            Do::Go(_) => None,
        };
        if world.bean.planted
            && let Some(to) = world.lends_a_hand(i, nap)
        {
            go(world, i, blocks, to, pace);
            continue;
        }
        match does {
            Do::Nap(nap) => {
                let globe = world.globe();
                let r = &mut world.robots[i];
                r.nap = Some(nap);
                r.moving = 0.0;
                r.away = false;
                // out of the doorway while it waits for its first order
                if nap == Nap::NoOrder && r.age < 70 {
                    let k = if r.made.is_some() { r.id % 3 } else { i as u32 } as f32;
                    let step = vec2(-0.55 - 0.42 * k, 0.62) * (pace * 60.0 * DT);
                    r.pos = globe.norm(r.pos + step);
                    let turns = match r.made {
                        Some(make) => beat(make, step.length() / DT, 1.0),
                        None if r.kind == Kind::Planter => 1.6,
                        None => 9.0,
                    };
                    r.phase += DT * turns;
                    r.stride = step / (DT * turns);
                    r.moving = 1.0;
                }
            }
            Do::Go(to) | Do::Wait(to) => go(world, i, blocks, to, pace),
        }
    }
    apart(world);
}

/// How near an oil can or a torch has to be for a robot to hold still for it.
const WAITS: f32 = 84.0;

/// Whether somebody with an oil can or a torch has all but reached it.
fn is_waited_on(world: &World, i: usize) -> bool {
    let r = &world.robots[i];
    // whoever is off to somebody itself does not, or two could wait for each other for good
    r.mate.is_none()
        && world.robots.iter().any(|o| {
            o.mate == Some(r.id)
                && (o.can > 0 || o.kind == Kind::Mender)
                && world.globe().distance(o.pos, r.pos) < WAITS
        })
}

/// How fast a built one's phase runs, in radians a second, or hops for a spring.
pub(crate) fn beat(make: Make, speed: f32, pace: f32) -> f32 {
    match make.mover {
        // short legs take more steps
        Mover::Legs => {
            pace * match make.body {
                Body::Thimble => 19.0,
                Body::Tin => 15.0,
                Body::Barrel => 11.5,
            }
        }
        // its wheel rolls just as far as it goes
        Mover::Wheel => speed / (crate::build_art::wheel(make.body) * crate::view::SMALL),
        Mover::Spring => 1.9 * pace,
        Mover::Balloon => 9.0 * pace,
    }
}

fn go(world: &mut World, i: usize, blocks: &[(Vec2, Vec2)], to: Vec2, pace: f32) {
    let wrap = world.globe();
    let life = world.lasts(&world.robots[i]);
    // a fire of embers in their boilers
    let pace = pace * world.boon_of(crate::Ore::Ember);
    let base = world.speed_of(&world.robots[i]);
    let wind = world.tuning.wind;
    let job = world.robots[i].job.map(|job| world.tile_at(job as usize));
    let r = &mut world.robots[i];
    r.nap = None;
    // whoever carries the oil never wants for any
    if r.kind != Kind::Oiler {
        r.wear = (r.wear + DT / life).min(1.0);
    }
    let mut way = wrap.delta(r.pos, to);
    let flies = r.flies();
    if way.length() <= 4.0 {
        r.moving = 0.0;
        r.away = false;
        r.beside = 0.0;
        r.work = 0.001;
        if let Some(at) = job {
            let x = wrap.delta(r.pos, at).x;
            if x.abs() > 4.0 {
                r.face = x.signum();
            }
        } else if r.mate.is_some() || r.fix.is_some() {
            r.face = -r.side;
        }
        return;
    }
    let mut speed = base * pace;
    if flies {
        // with the wind: always east, unless the way is up and down or nearly there
        if r.told().wind && way.x < -40.0 {
            way.x += wrap.w;
        }
        speed *= 1.0 + wind * (way.x / way.length());
    }
    let step = way * ((speed * DT).min(way.length()) / way.length());
    r.pos = if flies {
        wrap.norm(r.pos + step)
    } else {
        walk(wrap, blocks, r.pos, step)
    };
    r.moving = (r.moving + DT * 6.0).min(1.0);
    let turns = match (r.made, r.kind) {
        (Some(make), _) => beat(make, speed, pace),
        (None, Kind::Planter) => pace * 1.6,
        // its wheel rolls just as far as it goes
        (None, Kind::Picker) => pace * base / (crate::robot_art::WHEEL * crate::view::SMALL),
        _ => pace * 15.0,
    };
    r.phase += DT * turns;
    r.stride = step / (DT * turns);
    if way.x.abs() > 8.0 {
        r.face = way.x.signum();
    }
    r.away = way.y < -way.x.abs() * 1.4;
}

/// Two robots never stand in one place.
fn apart(world: &mut World) {
    let wrap = world.globe();
    for i in 0..world.robots.len() {
        for j in 0..i {
            let (a, b) = (&world.robots[i], &world.robots[j]);
            // only what keeps to the same height is in each other's way
            if !a.here() || !b.here() || a.flies() != b.flies() || a.work > 0.0 && b.work > 0.0 {
                continue;
            }
            let e = wrap.delta(b.pos, a.pos);
            let d = vec2(e.x, e.y * 1.6).length();
            if d < 30.0 {
                let push = if d < 1.0 {
                    vec2(1.0, 0.0)
                } else {
                    e.normalized()
                } * 0.9;
                if world.robots[i].work <= 0.0 {
                    world.robots[i].pos = wrap.norm(world.robots[i].pos + push);
                }
                if world.robots[j].work <= 0.0 {
                    world.robots[j].pos = wrap.norm(world.robots[j].pos - push);
                }
            }
        }
    }
}

/// The empty tiles of its row either side of one, as many as it sows at once besides.
fn sown_with(world: &World, i: usize, tile: usize) -> Vec<usize> {
    let r = &world.robots[i];
    let Some(make) = r.made else {
        return Vec::new();
    };
    let ours = |t: usize| r.told().sees_to(world.field_of(t));
    let taken = |t: usize| {
        let after = |o: &Robot| o.kind == Kind::Planter && o.job == Some(t as u32);
        world.robots.iter().any(after)
    };
    let more = world.tuning.holds(&make, r.kind).max(1) - 1;
    (world.next_to(tile).into_iter().flatten())
        .filter(|&t| world.tiles[t].tilled && world.tiles[t].crop.is_none())
        .filter(|&t| ours(t) && !taken(t))
        .take(more as usize)
        .collect()
}

/// The middle of a chore: the crop leaves the ground.
fn half_way(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let r = &world.robots[i];
    if r.kind == Kind::Oiler && r.can > 0 {
        return oil(world, i, events);
    }
    let Some(tile) = r.job.map(|job| job as usize) else {
        return;
    };
    match r.kind {
        Kind::Picker => {
            if let Some((crop, n, quirks)) = world.reap(tile, events) {
                world.robots[i].load[crop] += n;
                world.robots[i].odds.add(crop as usize, quirks, n);
                world.robots[i].job = None;
                world.clods(world.tile_at(tile), 4, 0.0);
                events.push(Event::Picked {
                    crop,
                    by_hand: false,
                    x: world.tile_at(tile).x,
                    y: world.tile_at(tile).y,
                });
            }
        }
        Kind::Planter => {
            if world.tiles[tile].tilled && world.tiles[tile].crop.is_none() {
                let row = world.planters_row(tile);
                let crop = r.told().plants(row, world.ground_suits(tile));
                let quirks = if r.told().plants_quirky(row) {
                    world.lab.mix(crop)
                } else {
                    crate::Quirks::NONE
                };
                world.tiles[tile].plant_quirky(crop, quirks);
                world.clods(world.tile_at(tile) + vec2(0.0, 2.0), 3, 0.0);
                events.push(Event::Planted {
                    crop,
                    by_hand: false,
                    x: world.tile_at(tile).x,
                    y: world.tile_at(tile).y,
                });
                // a big one sows what is beside it in the same go
                for beside in sown_with(world, i, tile) {
                    world.tiles[beside].plant_quirky(crop, quirks);
                    let at = world.tile_at(beside);
                    world.clods(at + vec2(0.0, 2.0), 2, 0.0);
                }
            }
            world.robots[i].job = None;
        }
        _ => {}
    }
}

/// The mate an oiler is at gets its oil, if it is still there.
fn oil(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let id = world.robots[i].mate;
    let Some(j) = world.robots.iter().position(|r| Some(r.id) == id) else {
        return;
    };
    let mate = &mut world.robots[j];
    mate.wear = 0.0;
    mate.oiled = 0.0;
    let (x, y) = (mate.pos.x, mate.pos.y);
    world.stars(vec2(x, y - 30.0), 4, 0.0);
    // whoever asked for it to be done gets it done
    world.town.oiled += 1;
    events.push(Event::Greased { x, y });
}

fn finish(world: &mut World, i: usize, events: &mut Vec<Event>) {
    let wet = world.stays_wet();
    let r = &world.robots[i];
    let (pos, order) = (r.pos, *r.told());
    match r.kind {
        Kind::Waterer => {
            if let Some(tile) = r.job.map(|job| job as usize) {
                let at = world.tile_at(tile);
                world.tiles[tile].wet = wet;
                let r = &mut world.robots[i];
                r.can = r.can.saturating_sub(1);
                if r.can == 0 {
                    // the next can is for its other order, and by turns for that one's places
                    r.can_also = r.also.is_some() && !r.can_also;
                    r.second ^= !r.can_also;
                }
                r.job = None;
                events.push(Event::Watered {
                    by_hand: false,
                    x: at.x,
                    y: at.y,
                });
            } else {
                let room = world.room_of(&world.robots[i]);
                let spot = world.fills_at(order.pond, pos);
                world.robots[i].can = world.draw_from(spot, room);
                events.push(Event::Filled {
                    by_hand: false,
                    x: pos.x,
                    y: pos.y,
                });
            }
        }
        Kind::Picker => {
            // at the crate; a pick was done half way
            let c = order.crate_ as usize;
            let near = world.globe().distance(pos, world.map().crates[c]) < 60.0;
            if near && r.job.is_none() && r.loaded() > 0 {
                let mut room = world.crate_room().saturating_sub(world.crates[c].sum());
                for crop in world.crops().iter().copied() {
                    let had = world.robots[i].load[crop];
                    let n = had.min(room);
                    room -= n;
                    let odds = world.robots[i].odds.shift(crop as usize, n, had);
                    world.crate_odds[c].join(odds);
                    world.robots[i].load[crop] -= n;
                    world.crates[c][crop] += n;
                    if n > 0 {
                        world.fly(crop, pos + vec2(0.0, -40.0), Fly::Crate(c as u32), n);
                        world.thuds[c] = -0.4;
                    }
                }
                events.push(Event::Crated { x: pos.x, y: pos.y });
            }
        }
        Kind::Hauler => {
            if r.loaded() > 0 {
                let load = r.load;
                world.robots[i].load = Crops::NONE;
                world.deliver(load, false, pos + vec2(0.0, -20.0), events);
            } else {
                let c = world.crate_at(pos);
                let mut room = world.room_of(r);
                // first what the rocket still lacks
                let mut crops = world.crops().to_vec();
                crops.sort_by_key(|&crop| world.cargo[crop] >= world.goal());
                for crop in crops {
                    let had = world.crates[c][crop];
                    let n = world.stock_for(order.what, c, crop).min(room);
                    if n > 0 {
                        room -= n;
                        let odds = world.crate_odds[c].shift(crop as usize, n, had);
                        world.robots[i].odds.join(odds);
                        world.crates[c][crop] -= n;
                        world.robots[i].load[crop] += n;
                    }
                }
                if world.robots[i].loaded() > 0 {
                    world.thuds[c] = 0.0;
                    events.push(Event::Lifted { x: pos.x, y: pos.y });
                }
            }
        }
        Kind::Oiler => {
            let full = world.room_of(r);
            let r = &mut world.robots[i];
            r.can = if r.mate.take().is_some() {
                r.can.saturating_sub(1)
            } else {
                full
            };
        }
        Kind::Mender => {
            if r.fix.is_some() {
                world.mend(i, events);
            } else {
                world.robots[i].can = world.room_of(&world.robots[i]);
            }
        }
        Kind::Planter => {}
    }
}
