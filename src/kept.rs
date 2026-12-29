//! What a save keeps: the farm as the player left it. What moves or shines starts afresh.

use crate::asks::Ask;
use crate::board::Board;
use crate::crew::KeptCrew;
use crate::crop_art::Crop;
use crate::crops::Crops;
use crate::decor::{Piece, Placed};
use crate::den::Mine;
use crate::farm::Tile;
use crate::hands::Ways;
use crate::lab::{Lab, Odds, Quirk, Quirks, SILENT, Stroller};
use crate::lamps::Lights;
use crate::life::Life;
use crate::looks::LONG;
use crate::mender::{Pans, Tray};
use crate::opens::LOCKS;
use crate::orders::{EVERY, Order};
use crate::parts::{Make, Part};
use crate::planet::Globe;
use crate::plots::{FLAGS, OWN, Plot};
use crate::pups::Pup;
use crate::robot_art::Kind;
use crate::robots::Robot;
use crate::town::{Good, Told, Town};
use crate::trunk::Overalls;
use crate::water::Works;
use crate::{Left, Scene, Tuning, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// As many of a thing as there are planets or crops by now, of a save that may have fewer.
pub(crate) fn padded<'de, D, X, const N: usize>(from: D) -> Result<[X; N], D::Error>
where
    D: serde::Deserializer<'de>,
    X: Deserialize<'de> + Default,
{
    let mut all = Vec::<X>::deserialize(from)?.into_iter();
    Ok(std::array::from_fn(|_| all.next().unwrap_or_default()))
}

/// So many of each crop, in a save: of all there are, or of the planet's two in one from before
/// anywhere grew more than those.
type Held = Vec<u32>;

fn crops_of(held: &Held, planet: u32) -> Crops {
    match held[..] {
        [one, two] => Crops::pair(planet, [one, two]),
        _ => {
            let mut all = held.iter().copied();
            Crops(std::array::from_fn(|_| all.next().unwrap_or_default()))
        }
    }
}

/// The quirky ones among them, which such a save numbers in the same way.
fn odds_of(mut odds: Odds, held: &Held, planet: u32) -> Odds {
    if held.len() == 2 {
        for o in &mut odds.0 {
            o.crop += Crop::pair(planet)[0] as u32;
        }
    }
    odds
}

fn held(crops: Crops) -> Held {
    crops.0.to_vec()
}

/// A field added after a release needs `#[serde(default)]`, or older saves stop loading.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    planet: u32,
    steps: u32,
    farmer: KeptFarmer,
    tiles: Vec<KeptTile>,
    /// Where the last of them lie, which the farmer plowed. None, in a save from before one could.
    #[serde(default)]
    plots: Vec<Plot>,
    crates: [Held; 2],
    cargo: Held,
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
    /// What lies by the rocket: in a save from before there was a store, all it was filled with.
    #[serde(default)]
    store: Option<Vec<u32>>,
    /// The planets a rocket was filled on, a bit for each, and the farms left behind.
    #[serde(default)]
    flown: Option<u32>,
    /// The planets that are open. Before they opened one by one all of them were, once any
    /// rocket had been filled.
    #[serde(default)]
    opened: Option<u32>,
    #[serde(default)]
    toward: u32,
    #[serde(default)]
    away: Vec<KeptLeft>,
    #[serde(default)]
    home: KeptHome,
    /// The pups with all that is aboard them, wherever they are on their way. In a save from
    /// before there were any, those that are due come at once.
    #[serde(default)]
    pups: Vec<Pup>,
    #[serde(default)]
    water: Works,
    #[serde(default)]
    lights: Lights,
    /// The planets the farmer was asked on who stays, a bit for each.
    #[serde(default)]
    asked: u32,
    /// Burr's pans by the bench.
    #[serde(default)]
    pans: Pans,
    /// The skybean, which nobody had heard of in an older save.
    #[serde(default)]
    bean: crate::Bean,
    /// The farmer's own planet. In an older save it opens as soon as the bean is in flower.
    #[serde(default)]
    quilt: crate::Quilt,
}

/// The farmer's own room on a planet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct KeptHome {
    pub placed: Vec<KeptPlaced>,
    pub paper: u8,
    pub boards: u8,
}

/// A planet the farmer is not on, in a save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct KeptLeft {
    planet: u32,
    steps: u32,
    tiles: Vec<KeptTile>,
    plots: Vec<Plot>,
    crates: [Held; 2],
    crate_odds: [Odds; 2],
    cargo: Held,
    #[serde(deserialize_with = "padded")]
    store: [u32; crate::CROPS],
    fills: u32,
    by_hand: u32,
    by_robots: u32,
    round: bool,
    told_full: bool,
    filled: u32,
    tractor: (Vec2, u32, u32),
    strollers: Vec<KeptStroller>,
    placed: Vec<KeptPlaced>,
    home: KeptHome,
    mine: Mine,
    plan: crate::crew::CrewPlan,
    fetching: bool,
    water: Works,
    lights: Lights,
    pans: Pans,
    /// Those who stayed: nobody, in a save from before anybody could.
    robots: Vec<KeptRobot>,
    /// What its rocket held as the farmer left. A farm put away before farms went on by
    /// themselves has brought nothing in since.
    had: Option<Held>,
}

impl KeptLeft {
    fn of(l: &Left) -> KeptLeft {
        KeptLeft {
            planet: l.planet,
            steps: l.steps,
            tiles: l.tiles.iter().map(KeptTile::of).collect(),
            plots: l.plots.clone(),
            crates: l.crates.map(held),
            crate_odds: l.crate_odds.clone(),
            cargo: held(l.cargo),
            store: l.store,
            fills: l.fills,
            by_hand: l.by_hand,
            by_robots: l.by_robots,
            round: l.round,
            told_full: l.told_full,
            filled: l.filled,
            tractor: l.tractor,
            strollers: l.strollers.iter().map(KeptStroller::of).collect(),
            placed: l.placed.clone(),
            home: l.home.clone(),
            mine: l.mine.clone(),
            plan: l.plan,
            fetching: l.fetching,
            water: l.water.clone(),
            lights: l.lights.clone(),
            pans: l.pans,
            robots: l.robots.iter().map(KeptRobot::of).collect(),
            had: Some(held(l.had)),
        }
    }

    fn farm(self, ids: &mut Ids) -> Left {
        let map = crate::map(crate::nth(self.planet) as u32);
        Left {
            planet: self.planet,
            steps: self.steps,
            tiles: tiles_of(self.tiles, map),
            plots: self.plots,
            crates: [0, 1].map(|c: usize| crops_of(&self.crates[c], map.planet)),
            crate_odds: {
                let mut c = 0..2;
                (self.crate_odds)
                    .map(|odds| odds_of(odds, &self.crates[c.next().unwrap_or(0)], map.planet))
            },
            cargo: crops_of(&self.cargo, map.planet),
            store: self.store,
            fills: self.fills,
            by_hand: self.by_hand,
            by_robots: self.by_robots,
            round: self.round,
            told_full: self.told_full,
            filled: self.filled,
            tractor: self.tractor,
            strollers: self
                .strollers
                .into_iter()
                .map(KeptStroller::stroller)
                .collect(),
            placed: self.placed,
            home: self.home,
            mine: self.mine.fitted(map.planet),
            plan: self.plan,
            fetching: self.fetching,
            water: self.water,
            lights: self.lights,
            pans: self.pans,
            robots: self
                .robots
                .into_iter()
                .map(|r| r.robot(ids.next_id(), map.planet))
                .collect(),
            had: crops_of(&self.had.unwrap_or(self.cargo), map.planet),
            quiet: 0,
        }
    }
}

/// The parts by name, so one added later breaks no save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct KeptForge {
    open: bool,
    drawers: Vec<(Part, u32)>,
    mills: u32,
    built: u32,
    tractor: [f32; 2],
    metal: u32,
    chips: crate::Chips,
    /// The farmer's best welds. In a save from before they were counted, what can be seen of them.
    best: Option<[f32; 3]>,
    leaves: bool,
    trays: Vec<Tray>,
    wanted: [bool; 2],
}

/// A crop on its way to a crate: where, how many it is, and which crate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct KeptStroller {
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
pub struct KeptPlaced {
    pub piece: Piece,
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
    #[serde(deserialize_with = "padded")]
    met: [u32; crate::PLANETS],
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
    basket: Held,
    #[serde(default)]
    quirky: bool,
    #[serde(default)]
    odds: Odds,
}

impl KeptPlaced {
    pub(crate) fn of(p: &Placed) -> KeptPlaced {
        KeptPlaced {
            piece: p.piece,
            cell: p.cell,
            turn: p.turn,
            paint: p.paint,
            on: p.on,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct KeptTile {
    tilled: bool,
    crop: Option<Crop>,
    stage: u8,
    grown: f32,
    wet: f32,
    picks: u32,
    #[serde(default)]
    quirks: Quirks,
    #[serde(default)]
    lit: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct KeptRobot {
    kind: Kind,
    pos: Vec2,
    order: Order,
    ordered: bool,
    can: u32,
    load: Held,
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
    /// What it was told on the other planets.
    #[serde(default)]
    past: Vec<(u32, Order)>,
    /// Its second order, once it has the chip for one, and those on the other planets.
    #[serde(default)]
    also: Option<Order>,
    #[serde(default)]
    past_also: Vec<(u32, Order)>,
    /// Which of the two what it carries belongs to.
    #[serde(default)]
    at_also: bool,
    /// It stays on its farm when the farmer flies.
    #[serde(default)]
    stays: bool,
    /// Metal that is laid out for it.
    #[serde(default)]
    wanted: [bool; 3],
}

impl KeptTile {
    fn of(t: &Tile) -> KeptTile {
        KeptTile {
            tilled: t.tilled,
            crop: t.crop,
            stage: t.stage,
            grown: t.grown,
            wet: t.wet,
            picks: t.picks,
            quirks: t.quirks,
            lit: t.lit,
        }
    }
}

impl KeptStroller {
    fn of(s: &Stroller) -> KeptStroller {
        KeptStroller {
            pos: s.pos,
            crop: s.crop,
            quirks: s.quirks,
            n: s.n,
            to: s.to,
        }
    }

    fn stroller(self) -> Stroller {
        Stroller {
            pos: self.pos,
            crop: self.crop,
            quirks: self.quirks,
            n: self.n,
            to: self.to,
            face: 1.0,
            phase: 0.0,
            stride: Vec2::ZERO,
            age: 1.0,
        }
    }
}

impl KeptRobot {
    fn of(r: &Robot) -> KeptRobot {
        KeptRobot {
            kind: r.kind,
            pos: r.pos,
            order: r.order,
            ordered: r.ordered,
            can: r.can,
            load: held(r.load),
            wear: r.wear,
            age: r.age.min(1000),
            odds: r.odds.clone(),
            made: r.made,
            ways: r.ways,
            past: r.past.clone(),
            also: r.also,
            past_also: r.past_also.clone(),
            at_also: r.at_also,
            stays: r.stays,
            wanted: r.wanted,
        }
    }

    fn robot(self, id: u32, planet: u32) -> Robot {
        Robot {
            pos: self.pos,
            order: self.order,
            ordered: self.ordered,
            can: self.can,
            load: crops_of(&self.load, planet),
            wear: self.wear,
            age: self.age,
            odds: odds_of(self.odds, &self.load, planet),
            made: self.made,
            ways: self.ways,
            past: self.past,
            also: self.also,
            past_also: self.past_also,
            at_also: self.at_also,
            stays: self.stays,
            wanted: self.wanted,
            ..Robot::new(id, self.kind)
        }
    }
}

/// The tiles of a save, and bare ones where the planet has grown since.
fn tiles_of(kept: Vec<KeptTile>, map: &crate::Places) -> Vec<Tile> {
    let was = kept.len();
    let mut tiles: Vec<Tile> = kept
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
            lit: t.lit,
        })
        .collect();
    // a planet's long row was once as long as the first one's
    if was == crate::map(0).tiles() && was < map.tiles() {
        let bare = crate::farm::field(map, false);
        tiles.extend(bare.into_iter().skip(was));
    }
    tiles
}

impl World {
    pub(crate) fn kept_home(&self) -> KeptHome {
        KeptHome {
            placed: self.home.placed.iter().map(KeptPlaced::of).collect(),
            paper: self.home.paper,
            boards: self.home.boards,
        }
    }

    /// Pieces out of the box to where they stood. Where something else has been built by now,
    /// one waits in the box.
    pub(crate) fn take_placed(&mut self, kept: Vec<KeptPlaced>, indoors: bool) {
        for p in kept {
            let cell = crate::cell_at(self.globe(), p.cell.0.into(), p.cell.1.into());
            let cell = if indoors { p.cell } else { cell };
            let (turn, paint) = (p.turn % p.piece.card().turns, p.paint % crate::PAINTS);
            let fits = if indoors {
                self.has_room_inside(p.piece, turn, cell)
            } else {
                self.has_room(p.piece, turn, cell)
            };
            if fits.is_err() || self.decor.stored(p.piece) == 0 {
                continue;
            }
            self.decor.store[p.piece as usize] -= 1;
            let placed = Placed {
                piece: p.piece,
                cell,
                turn,
                paint,
                on: p.on,
                since: LONG,
                touched: LONG,
            };
            if indoors {
                self.home.placed.push(placed);
            } else {
                self.decor.placed.push(placed);
            }
        }
    }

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
                basket: held(f.basket),
                quirky: f.quirky,
                odds: f.odds.clone(),
            },
            tiles: self.tiles.iter().map(KeptTile::of).collect(),
            plots: self.plots.clone(),
            crates: self.crates.map(held),
            cargo: held(self.cargo),
            fills: self.fills,
            by_hand: self.by_hand,
            by_robots: self.by_robots,
            robots: self.robots.iter().map(KeptRobot::of).collect(),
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
                placed: self.decor.placed.iter().map(KeptPlaced::of).collect(),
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
                tractor: self.forge.tractor,
                metal: self.forge.metal,
                chips: self.forge.chips,
                best: Some(self.forge.best),
                leaves: self.forge.leaves,
                trays: self.forge.trays.clone(),
                wanted: self.forge.wanted,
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
            strollers: self.strollers.iter().map(KeptStroller::of).collect(),
            store: Some(self.store.to_vec()),
            flown: Some(self.flown),
            opened: Some(self.opened),
            toward: self.toward,
            away: self.away.iter().map(KeptLeft::of).collect(),
            asked: self.asked,
            pups: self.pups.clone(),
            water: self.water.works.clone(),
            lights: self.night.works.clone(),
            home: self.kept_home(),
            pans: self.pans,
            bean: self.bean_kept(),
            quilt: self.quilt.clone(),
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
        w.farmer.basket = crops_of(&f.basket, w.planet);
        w.farmer.quirky = f.quirky;
        w.farmer.odds = odds_of(f.odds, &f.basket, w.planet);
        w.cam = w.globe().norm(f.pos + vec2(0.0, -30.0));
        w.tiles = tiles_of(kept.tiles, w.map());
        w.plots = kept.plots;
        w.crates = [0, 1].map(|c: usize| crops_of(&kept.crates[c], w.planet));
        w.cargo = crops_of(&kept.cargo, w.planet);
        w.fills = kept.fills;
        w.by_hand = kept.by_hand;
        w.by_robots = kept.by_robots;
        for r in kept.robots {
            let id = w.ids.next_id();
            w.robots.push(r.robot(id, w.planet));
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
        w.home.paper = kept.home.paper;
        w.home.boards = kept.home.boards;
        w.away = {
            let ids = &mut w.ids;
            kept.away.into_iter().map(|l| l.farm(ids)).collect()
        };
        w.asked = kept.asked;
        for left in &w.away {
            for piece in left.pieces() {
                w.decor.got[piece as usize] += 1;
            }
        }
        for (placed, indoors) in [(kept.decor.placed, false), (kept.home.placed, true)] {
            for p in &placed {
                w.decor.add(p.piece, 1);
            }
            w.take_placed(placed, indoors);
        }
        w.pups = kept.pups;
        w.take_bean(kept.bean);
        w.quilt = kept.quilt;
        w.take_works(kept.water);
        w.take_lights(kept.lights);
        w.mine = kept.mine.fitted(w.planet);
        w.lab = kept.lab;
        w.forge.open = kept.forge.open;
        for (part, n) in kept.forge.drawers {
            w.forge.drawers[part.index()] += n;
        }
        w.forge.mills = kept.forge.mills;
        w.forge.built = kept.forge.built;
        w.forge.tractor = kept.forge.tractor;
        w.forge.metal = kept.forge.metal;
        w.forge.chips = kept.forge.chips;
        w.forge.leaves = kept.forge.leaves;
        w.forge.trays = kept.forge.trays;
        w.forge.wanted = kept.forge.wanted;
        w.pans = kept.pans;
        w.forge.best = kept.forge.best.unwrap_or_else(|| w.guess_best());
        let mut c = 0..2;
        w.crate_odds = (kept.crate_odds)
            .map(|odds| odds_of(odds, &kept.crates[c.next().unwrap_or(0)], w.planet));
        w.strollers = kept
            .strollers
            .into_iter()
            .map(KeptStroller::stroller)
            .collect();
        w.flown = kept.flown.unwrap_or((1 << w.planet) - 1);
        w.toward = kept.toward;
        w.opened = (kept.opened).unwrap_or(if w.flown != 0 { LOCKS } else { 0 });
        match kept.store {
            Some(store) => {
                for (n, was) in w.store.iter_mut().zip(store) {
                    *n = was;
                }
            }
            None => {
                for crop in w.crops().iter().copied() {
                    w.store[crop as usize] = w.cargo[crop];
                }
            }
        }
        // an older save that never heard of them gets them with the next crops in its rocket, but
        // on the farmer's own planet none is filled
        if w.on_own() {
            w.open_lab();
            w.open_forge();
        }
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
        w.check_away()?;
        w.check_opened()?;
        w.check_water()?;
        w.check_lights()?;
        w.check_pups()?;
        w.check_bean()?;
        w.quilt.check()?;
        Ok(w)
    }

    /// The line a slot shows.
    pub(crate) fn told(&self) -> String {
        let n: u32 = self.cargo.iter().map(|(_, n)| n.min(self.goal())).sum();
        let name = self.name_of(self.planet);
        if self.has_flown() {
            return format!("{name}, {} cogs", self.town.cogs);
        }
        format!("{name}, {n} crops")
    }

    /// What must hold of a farm, whatever the tuning.
    pub(crate) fn check_farm(&self) -> Result<(), String> {
        self.lessons.check(&crate::lessons::every())?;
        if self.planet as usize >= crate::PLANETS || !self.farmer.seed.grows_on(self.planet) {
            return Err(format!("{:?} on planet {}", self.farmer.seed, self.planet));
        }
        check_tiles(&self.tiles, &self.plots, self.planet)?;
        let globe = self.globe();
        let on = |at: Vec2| globe.holds(at);
        if !on(self.farmer.pos) || !on(self.tractor.pos) || !on(self.cam) {
            return Err(format!(
                "off the map: farmer {:?}, tractor {:?}",
                self.farmer.pos, self.tractor.pos
            ));
        }
        let came = self.woken();
        if came > Kind::WOKEN.len() {
            return Err(format!("{came} robots that came with the rocket"));
        }
        check_robots(&self.robots, globe)?;
        if self.by_hand + self.by_robots != self.cargo.sum() {
            return Err(format!(
                "{} by hand and {} by robots are not {:?}",
                self.by_hand, self.by_robots, self.cargo
            ));
        }
        Ok(())
    }
}

/// Everybody stands on the map, and is told something there is.
pub(crate) fn check_robots(robots: &[Robot], globe: Globe) -> Result<(), String> {
    for robot in robots {
        if !globe.holds(robot.pos) {
            return Err(format!(
                "robot {} is off the map at {:?}",
                robot.id, robot.pos
            ));
        }
        let there = |field: u8| field < OWN + FLAGS as u8;
        for o in robot.orders() {
            if !there(o.field)
                || o.pond > 1
                || o.crate_ > 1
                || o.next_place().is_some_and(|place| match robot.kind {
                    Kind::Hauler => place >= 2,
                    _ => place == EVERY || !there(place),
                })
            {
                return Err(format!("robot {} is told {o:?}", robot.id));
            }
        }
        if (robot.also.iter()).any(|also| also.rule.is_some() != robot.order.rule.is_some()) {
            return Err(format!("robot {} has half a chip", robot.id));
        }
    }
    Ok(())
}

/// A farm's tiles are as many as its planet has, and nothing grows on one that could not.
pub(crate) fn check_tiles(all: &[Tile], plots: &[Plot], planet: u32) -> Result<(), String> {
    crate::plots::check(plots, all, planet)?;
    for (i, tile) in all.iter().enumerate() {
        if tile.stage > crate::RIPE
            || tile.crop.is_none() && tile.stage > 0
            || tile
                .crop
                .is_some_and(|c| !tile.tilled || !c.grows_on(planet))
        {
            return Err(format!("tile {i} is {tile:?}"));
        }
    }
    Ok(())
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
        assert!(load(|k| k.robots[1].order.field = 16).is_err());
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
