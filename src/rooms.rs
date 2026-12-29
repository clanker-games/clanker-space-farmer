//! Inside the houses in town. Each has one room, with whoever lives there at home in it and one
//! thing to use. The farm goes on outside while the farmer is in, as it does behind any back.
//!
//! A room is laid out in its own pixels, as large as the farm's, from the top left of its wall.
//! `room_art.rs` draws it half as large again.

use crate::crops::Crops;
use crate::decor::Placed;
use crate::farm::{Chore, Facing, Stuck};
use crate::folk_art::Who;
use crate::home::INDOORS;
use crate::looks::LONG;
use crate::planet::{Globe, Wrap, walk};
use crate::town::{HOUSE, Villager};
use crate::town_art::House;
use crate::weld::Weld;
use crate::{Event, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The size of a room, wall and floor.
pub const ROOM: Vec2 = vec2(634.0, 400.0);
/// Where the wall ends and the floor begins.
pub const FLOOR: f32 = 262.0;
/// Where the farmer comes in, on the mat, and where the mat is.
pub const MAT: Vec2 = vec2(317.0, 388.0);
/// A room is far smaller than any planet, so no wrap ever shows in it.
const NO_EDGE: Globe = Globe::new(Wrap::Square, (32, 28));
/// A room is small, and nobody hurries in it.
const SLOWER: f32 = 0.8;

/// What stands in a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Oven,
    Table,
    Sacks,
    Bench,
    Counter,
    Rack,
    Tube,
    Desk,
    Parcels,
    Switchboard,
    Chair,
    Stove,
    Bed,
    Trunk,
    Blocks,
    /// The farmer's bed, and the box their decorations come out of.
    Cot,
    Chest,
}

impl Piece {
    /// Half as wide as its foot, and as deep.
    pub(crate) fn foot(self) -> Vec2 {
        match self {
            Piece::Oven => vec2(80.0, 22.0),
            Piece::Table => vec2(78.0, 22.0),
            Piece::Sacks => vec2(34.0, 14.0),
            Piece::Bench => vec2(88.0, 22.0),
            Piece::Counter => vec2(92.0, 22.0),
            Piece::Rack => vec2(30.0, 14.0),
            Piece::Tube => vec2(58.0, 20.0),
            Piece::Desk => vec2(74.0, 20.0),
            Piece::Parcels => vec2(42.0, 16.0),
            Piece::Switchboard => vec2(92.0, 20.0),
            Piece::Chair => vec2(36.0, 14.0),
            Piece::Stove => vec2(40.0, 16.0),
            Piece::Bed => vec2(90.0, 26.0),
            Piece::Trunk => vec2(66.0, 20.0),
            Piece::Blocks => vec2(26.0, 12.0),
            Piece::Cot => vec2(74.0, 22.0),
            Piece::Chest => vec2(44.0, 18.0),
        }
    }
}

pub struct Room {
    pub house: House,
    /// Nobody but the farmer lives in the farmer's own.
    pub host: Option<Who>,
    /// Where the host stands, and how far to either side they stroll.
    home: (Vec2, f32),
    /// The first of them is the one that can be used.
    pub pieces: &'static [(Piece, Vec2)],
    /// Where the farmer stands to use it and still see it.
    pub spot: Vec2,
    /// How far the walls let anybody go to the left and the right.
    sides: (f32, f32),
}

pub static ROOMS: [Room; 6] = [
    Room {
        house: House::Pies,
        host: Some(Who::Crumb),
        home: (vec2(338.0, 296.0), 34.0),
        pieces: &[
            (Piece::Oven, vec2(158.0, 294.0)),
            (Piece::Table, vec2(484.0, 318.0)),
            (Piece::Sacks, vec2(560.0, 278.0)),
        ],
        spot: vec2(232.0, 324.0),
        sides: (76.0, 558.0),
    },
    Room {
        house: House::Tools,
        host: Some(Who::Burr),
        home: (vec2(326.0, 294.0), 26.0),
        pieces: &[
            (Piece::Bench, vec2(156.0, 300.0)),
            (Piece::Counter, vec2(488.0, 304.0)),
            (Piece::Rack, vec2(70.0, 356.0)),
        ],
        spot: vec2(214.0, 332.0),
        sides: (62.0, 572.0),
    },
    Room {
        house: House::Post,
        host: Some(Who::Dash),
        home: (vec2(350.0, 304.0), 40.0),
        pieces: &[
            (Piece::Tube, vec2(136.0, 296.0)),
            (Piece::Desk, vec2(514.0, 328.0)),
            (Piece::Parcels, vec2(556.0, 282.0)),
        ],
        spot: vec2(196.0, 326.0),
        sides: (76.0, 558.0),
    },
    Room {
        house: House::Boiler,
        host: Some(Who::Gasket),
        home: (vec2(300.0, 300.0), 40.0),
        pieces: &[
            (Piece::Switchboard, vec2(470.0, 292.0)),
            (Piece::Chair, vec2(196.0, 338.0)),
            (Piece::Stove, vec2(112.0, 284.0)),
        ],
        spot: vec2(398.0, 326.0),
        sides: (84.0, 550.0),
    },
    Room {
        house: House::Melon,
        host: Some(Who::Blip),
        home: (vec2(316.0, 306.0), 60.0),
        pieces: &[
            (Piece::Trunk, vec2(474.0, 298.0)),
            (Piece::Bed, vec2(166.0, 296.0)),
            (Piece::Blocks, vec2(214.0, 358.0)),
        ],
        spot: vec2(420.0, 330.0),
        sides: (98.0, 536.0),
    },
    // the farmer's own, with a bed and a box in it, and room for whatever they like
    Room {
        house: House::Home,
        host: None,
        home: (vec2(316.0, 320.0), 0.0),
        pieces: &[
            (Piece::Chest, vec2(532.0, 288.0)),
            (Piece::Cot, vec2(116.0, 292.0)),
        ],
        spot: vec2(470.0, 318.0),
        sides: (62.0, 572.0),
    },
];

/// The farmer in a house.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inside {
    pub room: u32,
    pub pos: Vec2,
    /// Whoever lives here, in the room's pixels. The one in the street stands still meanwhile.
    pub host: Option<Villager>,
    /// Seconds since the thing here was last used.
    pub used: f32,
}

impl Inside {
    pub fn room(&self) -> &'static Room {
        &ROOMS[self.room as usize % ROOMS.len()]
    }
}

/// The farmer's own.
pub(crate) fn home_room() -> &'static Room {
    &ROOMS[5]
}

/// Who lives in a house that can be gone into.
pub fn room_of(house: House) -> Option<usize> {
    ROOMS.iter().position(|r| r.house == house)
}

/// Where a house's door is, on the ground before it.
pub fn doorstep(house: House, at: Vec2) -> Vec2 {
    let x = match house {
        House::Tools => 45.0,
        House::Boiler => -20.0,
        _ => 0.0,
    };
    at + vec2(x * HOUSE, 10.0)
}

fn blocks(room: &Room, home: &[Placed]) -> Vec<(Vec2, Vec2)> {
    room.pieces
        .iter()
        .map(|&(piece, at)| (at + vec2(0.0, -4.0), piece.foot()))
        .chain(
            home.iter()
                .filter(|p| room.house == House::Home && !p.piece.flat())
                .map(|p| (p.at(INDOORS), p.half() * 0.94)),
        )
        .collect()
}

/// How far a place is from the front of a thing, for whoever would use it.
fn before((piece, at): (Piece, Vec2), from: Vec2) -> f32 {
    let (e, r) = (from - at, piece.foot());
    vec2((e.x.abs() - r.x).max(0.0), (e.y - r.y).max(0.0)).length()
}

/// A step inside four walls.
fn pace(room: &Room, home: &[Placed], at: Vec2, step: Vec2) -> Vec2 {
    let to = walk(NO_EDGE, &blocks(room, home), at, step);
    vec2(
        to.x.clamp(room.sides.0, room.sides.1),
        to.y.clamp(FLOOR + 14.0, ROOM.y - 8.0),
    )
}

impl World {
    /// The door the farmer stands before, looking at it.
    pub(crate) fn door_at_hand(&self) -> Option<House> {
        if self.farmer.facing != Facing::Up {
            return None;
        }
        let wrap = self.globe();
        self.map()
            .houses
            .iter()
            .filter(|(house, _)| room_of(*house).is_some())
            .find(|&&(house, at)| {
                let e = wrap.delta(doorstep(house, at), self.farmer.pos);
                e.x.abs() < 30.0 && (0.0..34.0).contains(&e.y)
            })
            .map(|&(house, _)| house)
    }

    pub(crate) fn go_into(&mut self, house: House, events: &mut Vec<Event>) {
        let Some(i) = room_of(house) else { return };
        let room = &ROOMS[i];
        // whoever is off somewhere is not at home; whoever is near by comes in after you
        let host = room.host.filter(|&host| self.hosts(host));
        self.inside = Some(Inside {
            room: i as u32,
            pos: MAT,
            host: host.map(|host| Villager::new(host, room.home.0)),
            used: LONG,
        });
        self.farmer.moving = 0.0;
        self.farmer.facing = Facing::Up;
        self.farmer.busy = 0.2;
        self.iris = 0;
        self.go(Scene::Inside);
        events.push(Event::WentIn { house });
    }

    pub(crate) fn go_out(&mut self, events: &mut Vec<Event>) {
        self.inside = None;
        self.farmer.moving = 0.0;
        self.farmer.facing = Facing::Down;
        self.farmer.busy = self.farmer.busy.max(0.3);
        self.iris = 0;
        self.go(Scene::Farm);
        events.push(Event::WentOut);
    }

    /// Back to where the farmer was before a page or a talk was opened.
    pub(crate) fn back(&mut self) {
        self.go(if self.inside.is_some() {
            Scene::Inside
        } else {
            Scene::Farm
        });
    }

    /// What A would do in a room.
    pub(crate) fn room_chore(&self, inside: &Inside) -> Result<Chore, Option<Stuck>> {
        let room = inside.room();
        let host = inside.host.as_ref().map_or(f32::MAX, |v| {
            let e = v.pos - inside.pos;
            // a snail is long
            let wide = if v.who == Who::Dash { 24.0 } else { 0.0 };
            vec2((e.x.abs() - wide).max(0.0), e.y * 1.1).length()
        });
        let near = |i: usize| {
            let far = before(room.pieces[i], inside.pos);
            far < 32.0 && far < host
        };
        if room.house == House::Tools && near(1) {
            return Ok(Chore::Shop);
        }
        if near(0) {
            return match self.stuck_at(room.house) {
                Some(stuck) => Err(Some(stuck)),
                None => Ok(Chore::Use(room.house)),
            };
        }
        if host < 56.0
            && let Some(who) = room.host
        {
            return Ok(Chore::Talk(who));
        }
        if room.house == House::Home
            && let Some(i) = self.to_touch_inside(inside.pos)
        {
            return Ok(Chore::Touch(i as u32));
        }
        Err(None)
    }

    /// What is missing before the thing in a house can be used.
    fn stuck_at(&self, house: House) -> Option<Stuck> {
        let k = &self.tuning;
        let short = |price: u32| (self.town.cogs < price).then_some(Stuck::Cogs(price));
        match house {
            House::Pies => {
                let enough = self
                    .pair()
                    .iter()
                    .all(|&crop| self.farmer.basket[crop] >= k.pie_crops);
                (!enough).then_some(Stuck::NoFilling)
            }
            House::Tools => (self.town.pan_wait > 0.0).then_some(Stuck::NoPan),
            House::Post => {
                let load = self.farmer.carries() + self.crates.iter().map(Crops::sum).sum::<u32>();
                if load == 0 {
                    Some(Stuck::NothingToSend)
                } else {
                    short(k.postage)
                }
            }
            House::Boiler => {
                if self.robots.is_empty() {
                    Some(Stuck::NoRobots)
                } else if self.robots.iter().all(|r| r.wear < 0.15) {
                    Some(Stuck::NoneWorn)
                } else {
                    short(k.oil_all)
                }
            }
            House::Home => (!self.can_decorate()).then_some(Stuck::NoBox),
            House::Melon | House::Stop => None,
        }
    }

    /// Uses the one thing there is to use in a house.
    fn use_house(&mut self, house: House, events: &mut Vec<Event>) {
        if let Some(inside) = &mut self.inside {
            inside.used = 0.0;
        }
        match house {
            House::Pies => {
                let flavor = self.filling();
                for crop in self.pair() {
                    let n = self.tuning.pie_crops;
                    let k = Some(crop as usize);
                    // the oddest go in, since that is what they are saved for
                    let odd = flavor.map_or(0, |q| self.farmer.odds.take(Some(q), k, n)[crop]);
                    let had = self.farmer.basket[crop] - odd;
                    self.farmer.odds.shift(crop as usize, n - odd, had);
                    self.farmer.basket[crop] -= n;
                }
                self.town.flavor = flavor;
                self.town.warm = self.tuning.pie_lasts
                    * if flavor == Some(crate::Quirk::Big) {
                        1.6
                    } else {
                        1.0
                    };
                self.feel(Who::Crumb);
                events.push(Event::Baked);
            }
            House::Tools => {
                let mut weld = Weld::new(&mut self.rng);
                weld.pan = true;
                self.weld = Some(weld);
                self.go(Scene::Weld);
                events.push(Event::WeldBegan);
            }
            House::Post => {
                self.town.cogs -= self.tuning.postage;
                let mut load = std::mem::take(&mut self.farmer.basket);
                self.crate_odds = Default::default();
                for stock in &mut self.crates {
                    load.add(std::mem::take(stock));
                }
                let n = load.sum();
                self.deliver(
                    load,
                    true,
                    crate::planet::HOPPER + vec2(0.0, -300.0),
                    events,
                );
                self.feel(Who::Dash);
                events.push(Event::Sent { n });
            }
            House::Boiler => {
                self.town.cogs -= self.tuning.oil_all;
                for r in &mut self.robots {
                    if r.wear > 0.4 {
                        self.town.oiled += 1;
                    }
                    r.wear = 0.0;
                    r.oiled = -0.35;
                }
                self.feel(Who::Gasket);
                events.push(Event::OiledAll);
            }
            House::Melon => self.open_trunk(events),
            House::Home => self.begin_decorating(events),
            House::Stop => {}
        }
    }

    fn feel(&mut self, who: Who) {
        if let Some(v) = self.town.find_mut(who) {
            v.feel(crate::folk_art::Mood::Glad);
        }
    }

    /// One step of the farmer in a room.
    pub(crate) fn step_inside(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        self.farmer.busy = (self.farmer.busy - DT).max(0.0);
        self.farmer.wave = (self.farmer.wave - DT).max(0.0);
        let Some(mut inside) = self.inside.take() else {
            self.go(Scene::Farm);
            return;
        };
        let room = inside.room();
        inside.used = (inside.used + DT).min(LONG);
        self.tick_home();
        if let Some(host) = &mut inside.host {
            let (home, reach) = room.home;
            host.potter(home, reach, inside.pos, self.tuning.folk_speed);
        }
        let way = vec2(input.axis_x(), input.axis_y());
        // out by the way you came: on over the mat
        let on_mat = (inside.pos.x - MAT.x).abs() < 44.0 && inside.pos.y > MAT.y - 3.0;
        let leaves = pressed.b || way.y > 0.0 && on_mat && self.scene_age > 20;
        if way != Vec2::ZERO && self.farmer.busy <= 0.0 {
            let speed = self.tuning.walk_speed * SLOWER;
            self.farmer.stride_out(way, speed, SLOWER, events);
            inside.pos = pace(
                room,
                &self.home.placed,
                inside.pos,
                way.normalized() * (speed * DT),
            );
        } else {
            self.farmer.stand();
        }
        self.inside = Some(inside);
        if leaves {
            self.go_out(events);
            return;
        }
        if !pressed.a || self.farmer.busy > 0.0 {
            return;
        }
        let Ok(chore) = self.chore() else { return };
        self.farmer.busy = 0.3;
        match chore {
            Chore::Talk(who) => self.begin_talk(who, events),
            Chore::Shop => self.open_shop(events),
            Chore::Use(house) => self.use_house(house, events),
            Chore::Touch(i) => self.touch_inside(i as usize, events),
            _ => {}
        }
    }

    pub(crate) fn pan_pays(&self, clean: f32) -> u32 {
        (clean * self.tuning.pan_pay as f32).round() as u32
    }

    /// A pan mended at Burr's bench is paid by how clean its seam is.
    pub(crate) fn pay_pan(&mut self, clean: f32, events: &mut Vec<Event>) {
        let pay = self.pan_pays(clean);
        self.town.cogs += pay;
        self.town.pan_wait = self.tuning.pan_every;
        self.feel(Who::Burr);
        events.push(Event::PanMended { pay });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_in_a_room_can_be_walked_to() {
        for room in &ROOMS {
            let blocks = blocks(room, &[]);
            let clear = |at: Vec2, who: &str| {
                for &(middle, r) in &blocks {
                    let e = at - middle;
                    assert!(
                        vec2(e.x / r.x, e.y / r.y).length() > 1.0,
                        "{who} at {at:?} is in the block at {middle:?} of {:?}",
                        room.house
                    );
                }
                assert!(at.x >= room.sides.0 && at.x <= room.sides.1, "{at:?}");
                assert!(at.y >= FLOOR + 14.0 && at.y <= ROOM.y - 8.0, "{at:?}");
            };
            clear(MAT, "the mat");
            clear(room.spot, "the spot");
            for k in [-1.0, 0.0, 1.0] {
                clear(room.home.0 + vec2(k * room.home.1, 0.0), "the host");
            }
            // from the mat to the spot, straight at it and round whatever is there
            let mut at = MAT;
            for _ in 0..400 {
                let e = room.spot - at;
                if e.length() < 4.0 {
                    break;
                }
                at = pace(room, &[], at, e.normalized() * 2.0);
            }
            assert!(at.distance(room.spot) < 6.0, "{:?}: {at:?}", room.house);
        }
    }

    #[test]
    fn each_of_the_townsfolk_is_at_home_somewhere() {
        for who in Who::ALL {
            assert_eq!(ROOMS.iter().filter(|r| r.host == Some(who)).count(), 1);
        }
    }
}
