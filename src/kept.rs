//! What a save keeps: the farm as the player left it. What moves or shines starts afresh.

use crate::asks::Ask;
use crate::board::Board;
use crate::crew::KeptCrew;
use crate::crop_art::Crop;
use crate::decor::{Piece, Placed};
use crate::den::Mine;
use crate::farm::Tile;
use crate::hands::Ways;
use crate::lab::{Lab, Odds, Quirk, Quirks, SILENT, Stroller};
use crate::life::Life;
use crate::looks::LONG;
use crate::orders::{EVERY, Order};
use crate::parts::{Make, Part};
use crate::robot_art::Kind;
use crate::robots::Robot;
use crate::town::{Good, Told, Town};
use crate::trunk::Overalls;
use crate::{Scene, Tuning, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// A field added after a release needs `#[serde(default)]`, or older saves stop loading.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    planet: u32,
    steps: u32,
    farmer: KeptFarmer,
    tiles: Vec<KeptTile>,
    crates: [[u32; 2]; 2],
    cargo: [u32; 2],
    fills: u32,
    by_hand: u32,
    by_robots: u32,
    robots: Vec<KeptRobot>,
    knows_then: bool,
    /// Where the tractor stands, the tiles its weld still holds for, and its welds.
    tractor: (Vec2, u32, u32),
    round: bool,
    told_full: bool,
    filled: u32,
    lessons: Lessons,
    /// A farm put away before there was a town finds one when it is taken up again.
    #[serde(default)]
    town: KeptTown,
    /// A farm put away before its cave could be gone into has it still to clear.
    #[serde(default)]
    mine: Mine,
    #[serde(default)]
    decor: KeptDecor,
    /// A farm put away before there was a biology table finds its box shut, or open if the
    /// rocket holds enough.
    #[serde(default)]
    lab: Lab,
    #[serde(default)]
    crate_odds: [Odds; 2],
    #[serde(default)]
    strollers: Vec<KeptStroller>,
    /// A farm put away before there was a robot bench finds its box shut, or open if the rocket
    /// holds enough.
    #[serde(default)]
    forge: KeptForge,
    /// A farm put away before robots went into the cave has nobody there.
    #[serde(default)]
    crew: KeptCrew,
}

/// The parts by name, so one added later breaks no save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct KeptForge {
    open: bool,
    drawers: Vec<(Part, u32)>,
    mills: u32,
    built: u32,
}

/// A crop on its way to a crate: where, how many it is, and which crate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptStroller {
    pos: Vec2,
    crop: Crop,
    quirks: Quirks,
    n: u32,
    to: u32,
}

/// The pieces by name, so one added later breaks no save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct KeptDecor {
    begun: bool,
    store: Vec<(Piece, u32)>,
    placed: Vec<KeptPlaced>,
    spent: [u32; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptPlaced {
    piece: Piece,
    cell: (u8, u8),
    turn: u8,
    paint: u8,
    on: bool,
}

/// The asks by name, so one added later breaks no save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct KeptTown {
    told: Vec<(Ask, Told)>,
    cogs: u32,
    owns: Vec<Good>,
    met: [u32; 2],
    chats: u32,
    oiled: u32,
    warm: f32,
    flavor: Option<Quirk>,
    pan_wait: f32,
    trunk: Vec<Overalls>,
    wears: Overalls,
    board: Board,
    /// A town saved before it had days begins with its first.
    life: Life,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptFarmer {
    pos: Vec2,
    seed: Crop,
    can: u32,
    big_can: bool,
    big_basket: bool,
    basket: [u32; 2],
    #[serde(default)]
    quirky: bool,
    #[serde(default)]
    odds: Odds,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptTile {
    tilled: bool,
    crop: Option<Crop>,
    stage: u8,
    grown: f32,
    wet: f32,
    picks: u32,
    #[serde(default)]
    quirks: Quirks,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptRobot {
    kind: Kind,
    pos: Vec2,
    order: Order,
    ordered: bool,
    can: u32,
    load: [u32; 2],
    wear: f32,
    /// Steps since it came, while that still matters: a new one walks out of the doorway.
    age: u32,
    #[serde(default)]
    odds: Odds,
    /// What it is built of. The first four came with the rocket.
    #[serde(default)]
    made: Option<Make>,
    /// What it is told for the cave.
    #[serde(default)]
    ways: Option<Ways>,
}

impl World {
    pub(crate) fn kept(&self) -> Kept {
        let f = &self.farmer;
        Kept {
            planet: self.planet,
            steps: self.steps,
            farmer: KeptFarmer {
                pos: f.pos,
                seed: f.seed,
                can: f.can,
                big_can: f.big_can,
                big_basket: f.big_basket,
                basket: f.basket,
                quirky: f.quirky,
                odds: f.odds.clone(),
            },
            tiles: self
                .tiles
                .iter()
                .map(|t| KeptTile {
                    tilled: t.tilled,
                    crop: t.crop,
                    stage: t.stage,
                    grown: t.grown,
                    wet: t.wet,
                    picks: t.picks,
                    quirks: t.quirks,
                })
                .collect(),
            crates: self.crates,
            cargo: self.cargo,
            fills: self.fills,
            by_hand: self.by_hand,
            by_robots: self.by_robots,
            robots: self
                .robots
                .iter()
                .map(|r| KeptRobot {
                    kind: r.kind,
                    pos: r.pos,
                    order: r.order,
                    ordered: r.ordered,
                    can: r.can,
                    load: r.load,
                    wear: r.wear,
                    age: r.age.min(1000),
                    odds: r.odds.clone(),
                    made: r.made,
                    ways: r.ways,
                })
                .collect(),
            knows_then: self.knows_then,
            tractor: (self.tractor.pos, self.tractor.strength, self.tractor.welds),
            round: self.round > 0,
            told_full: self.told_full,
            filled: self.filled,
            lessons: crate::lessons::before_launch(&self.lessons),
            town: KeptTown {
                told: Ask::ALL
                    .into_iter()
                    .map(|ask| (ask, *self.town.told(ask)))
                    .filter(|(_, told)| *told != Told::default())
                    .collect(),
                cogs: self.town.cogs,
                owns: self.town.owns.clone(),
                met: self.town.met,
                chats: self.town.chats,
                oiled: self.town.oiled,
                warm: self.town.warm,
                flavor: self.town.flavor,
                pan_wait: self.town.pan_wait,
                trunk: self.town.trunk.clone(),
                wears: self.town.wears,
                board: self.town.board.clone(),
                life: self.town.life.clone(),
            },
            decor: KeptDecor {
                begun: self.decor.begun,
                spent: self.decor.spent,
                store: Piece::ALL
                    .into_iter()
                    .map(|piece| (piece, self.decor.stored(piece)))
                    .filter(|&(_, n)| n > 0)
                    .collect(),
                placed: self
                    .decor
                    .placed
                    .iter()
                    .map(|p| KeptPlaced {
                        piece: p.piece,
                        cell: p.cell,
                        turn: p.turn,
                        paint: p.paint,
                        on: p.on,
                    })
                    .collect(),
            },
            forge: KeptForge {
                open: self.forge.open,
                drawers: Part::ALL
                    .into_iter()
                    .map(|part| (part, self.forge.drawers[part.index()]))
                    .filter(|&(_, n)| n > 0)
                    .collect(),
                mills: self.forge.mills,
                built: self.forge.built,
            },
            mine: {
                let mut mine = self.mine.clone();
                for (sum, n) in mine.ore.iter_mut().zip(self.ore_below()) {
                    *sum += n;
                }
                mine
            },
            crew: self.kept_crew(),
            lab: self.lab.clone(),
            crate_odds: self.crate_odds.clone(),
            strollers: self
                .strollers
                .iter()
                .map(|s| KeptStroller {
                    pos: s.pos,
                    crop: s.crop,
                    quirks: s.quirks,
                    n: s.n,
                    to: s.to,
                })
                .collect(),
        }
    }

    /// The farm a save holds, the farmer standing where they stood.
    pub(crate) fn from_kept(seed: u64, tuning: Tuning, kept: Kept) -> Result<World, String> {
        let mut w = World::blank(seed, tuning);
        w.scene = Scene::Farm;
        w.planet = kept.planet;
        w.steps = kept.steps;
        let f = kept.farmer;
        w.farmer.pos = f.pos;
        w.farmer.seed = f.seed;
        w.farmer.can = f.can;
        w.farmer.big_can = f.big_can;
        w.farmer.big_basket = f.big_basket;
        w.farmer.basket = f.basket;
        w.farmer.quirky = f.quirky;
        w.farmer.odds = f.odds;
        w.cam = w.globe().norm(f.pos + vec2(0.0, -30.0));
        w.tiles = kept
            .tiles
            .into_iter()
            .map(|t| Tile {
                tilled: t.tilled,
                crop: t.crop,
                stage: t.stage,
                grown: t.grown,
                wet: t.wet,
                since: LONG,
                picks: t.picks,
                quirks: t.quirks,
                sang: SILENT,
            })
            .collect();
        w.crates = kept.crates;
        w.cargo = kept.cargo;
        w.fills = kept.fills;
        w.by_hand = kept.by_hand;
        w.by_robots = kept.by_robots;
        for r in kept.robots {
            let id = w.ids.next_id();
            w.robots.push(Robot {
                pos: r.pos,
                order: r.order,
                ordered: r.ordered,
                can: r.can,
                load: r.load,
                wear: r.wear,
                age: r.age,
                odds: r.odds,
                made: r.made,
                ways: r.ways,
                ..Robot::new(id, r.kind)
            });
        }
        w.knows_then = kept.knows_then;
        (w.tractor.pos, w.tractor.strength, w.tractor.welds) = kept.tractor;
        // long enough ago that nobody waves about it
        w.round = if kept.round { 1000 } else { 0 };
        w.told_full = kept.told_full;
        w.filled = kept.filled;
        w.town = Town::new(w.planet);
        w.town.cogs = kept.town.cogs;
        w.town.owns = kept.town.owns;
        w.town.met = kept.town.met;
        w.town.chats = kept.town.chats;
        w.town.oiled = kept.town.oiled;
        w.town.warm = kept.town.warm;
        w.town.flavor = kept.town.flavor;
        w.town.pan_wait = kept.town.pan_wait;
        w.town.trunk = kept.town.trunk;
        w.town.wears = kept.town.wears;
        w.town.board = kept.town.board;
        w.town.life = kept.town.life;
        w.town.life.sort_post();
        for (ask, told) in kept.town.told {
            w.town.told[ask as usize] = told;
        }
        w.decor.begun = kept.decor.begun;
        w.decor.spent = kept.decor.spent;
        for (piece, n) in kept.decor.store {
            w.decor.add(piece, n);
        }
        for p in kept.decor.placed {
            // where something else has been built by now, it waits in the box
            w.decor.add(p.piece, 1);
            let cell = crate::cell_at(w.globe(), p.cell.0.into(), p.cell.1.into());
            let (turn, paint) = (p.turn % p.piece.card().turns, p.paint % crate::PAINTS);
            if w.has_room(p.piece, turn, cell).is_ok() {
                w.decor.store[p.piece as usize] -= 1;
                w.decor.placed.push(Placed {
                    piece: p.piece,
                    cell,
                    turn,
                    paint,
                    on: p.on,
                    since: LONG,
                    touched: LONG,
                });
            }
        }
        w.mine = if kept.mine.works.is_empty() {
            Mine::new(w.planet)
        } else {
            kept.mine
        };
        if w.mine.deep.is_empty() {
            w.mine.deep = Mine::floors(w.planet);
        }
        w.lab = kept.lab;
        if w.planet > 0 || w.cargo[0] + w.cargo[1] >= w.tuning.lab_at {
            w.open_lab();
        }
        w.forge.open = kept.forge.open;
        for (part, n) in kept.forge.drawers {
            w.forge.drawers[part.index()] += n;
        }
        w.forge.mills = kept.forge.mills;
        w.forge.built = kept.forge.built;
        if w.planet > 0 || w.cargo[0] + w.cargo[1] >= w.tuning.bench_at {
            w.open_forge();
        }
        w.crate_odds = kept.crate_odds;
        w.strollers = kept
            .strollers
            .into_iter()
            .map(|s| Stroller {
                pos: s.pos,
                crop: s.crop,
                quirks: s.quirks,
                n: s.n,
                to: s.to,
                face: 1.0,
                phase: 0.0,
                stride: Vec2::ZERO,
                age: 1.0,
            })
            .collect();
        w.take_up_crew(kept.crew);
        w.town.life.check()?;
        w.settle();
        w.lessons = kept.lessons;
        // a lesson that is no longer given is no reason to lose a farm
        w.lessons.taken.retain(|taken| {
            crate::lessons::every()
                .iter()
                .any(|l| l.name == taken.lesson)
        });
        w.check_farm()?;
        w.check_town()?;
        w.check_decor()?;
        w.check_mine()?;
        w.check_lab()?;
        w.check_forge()?;
        Ok(w)
    }

    /// The line a slot shows.
    pub(crate) fn told(&self) -> String {
        let n: u32 = self.cargo.iter().map(|&c| c.min(self.goal())).sum();
        format!("Planet {}, {n} crops", self.planet + 1)
    }

    /// What must hold of a farm, whatever the tuning.
    pub(crate) fn check_farm(&self) -> Result<(), String> {
        self.lessons.check(&crate::lessons::every())?;
        let tiles = self.map().tiles();
        if self.tiles.len() != tiles {
            return Err(format!("{} tiles, not {tiles}", self.tiles.len()));
        }
        if self.planet as usize >= Crop::PAIRS.len()
            || self.farmer.seed.planet() != self.planet as usize
        {
            return Err(format!("{:?} on planet {}", self.farmer.seed, self.planet));
        }
        for (i, tile) in self.tiles.iter().enumerate() {
            if tile.stage > crate::RIPE
                || tile.crop.is_none() && tile.stage > 0
                || tile
                    .crop
                    .is_some_and(|c| !tile.tilled || c.planet() != self.planet as usize)
            {
                return Err(format!("tile {i} is {tile:?}"));
            }
        }
        let globe = self.globe();
        let on = |at: Vec2| globe.holds(at);
        if !on(self.farmer.pos) || !on(self.tractor.pos) || !on(self.cam) {
            return Err(format!(
                "off the map: farmer {:?}, tractor {:?}",
                self.farmer.pos, self.tractor.pos
            ));
        }
        let came = self.robots.iter().filter(|r| r.made.is_none()).count();
        if came > Kind::WOKEN.len() {
            return Err(format!("{came} robots that came with the rocket"));
        }
        for robot in &self.robots {
            if !on(robot.pos) {
                return Err(format!(
                    "robot {} is off the map at {:?}",
                    robot.id, robot.pos
                ));
            }
            let o = &robot.order;
            let places = if robot.kind == Kind::Hauler { 2 } else { 3 };
            if o.field > EVERY
                || o.pond > 1
                || o.crate_ > 1
                || o.next_place().is_some_and(|place| place >= places)
            {
                return Err(format!("robot {} is told {o:?}", robot.id));
            }
        }
        if self.by_hand + self.by_robots != self.cargo[0] + self.cargo[1] {
            return Err(format!(
                "{} by hand and {} by robots are not {:?}",
                self.by_hand, self.by_robots, self.cargo
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn robots() -> World {
        World::new(
            1,
            Tuning {
                start: "robots".into(),
                ..Tuning::default()
            },
        )
    }

    #[test]
    fn a_save_that_is_no_farm_is_refused() {
        let load = |change: fn(&mut Kept)| {
            let mut kept = robots().kept();
            change(&mut kept);
            World::load(1, Tuning::default(), &Save::of(&kept)).map(|_| ())
        };
        assert_eq!(load(|_| ()), Ok(()));
        assert!(load(|k| k.tiles.truncate(9)).is_err());
        assert!(load(|k| k.tiles[0].stage = 90).is_err());
        assert!(load(|k| k.farmer.pos.x = -5.0).is_err());
        assert!(load(|k| k.cargo[0] += 1).is_err());
        assert!(load(|k| k.robots[0].order.pond = 2).is_err());
        assert!(load(|k| k.robots[1].order.crate_ = 2).is_err());
        assert!(load(|k| k.robots[1].order.field = 4).is_err());
        assert!(load(|k| k.robots[2].order.then = Some(crate::Then::Go(2))).is_ok());
        assert!(load(|k| k.robots[3].order.then = Some(crate::Then::Go(2))).is_err());
        assert!(World::load(1, Tuning::default(), &Save::of(&3)).is_err());
    }

    #[test]
    fn a_lesson_no_longer_given_is_forgotten() {
        let mut kept = robots().kept();
        kept.lessons.skip("an_old_one");
        let world = World::load(1, Tuning::default(), &Save::of(&kept)).unwrap();
        assert!(world.lessons.taken.iter().all(|t| t.lesson != "an_old_one"));
    }
}
