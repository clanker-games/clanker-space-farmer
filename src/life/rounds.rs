//! Where everybody goes. Each part of the day gives everybody a few places to be and something
//! to do there, all of it worked out from the number of the day, so the same day is always the
//! same day and no two in a week are.

use super::clock::{Part, Weekday};
use super::paths::Grid;
use crate::folk_art::{Act, Mood, Who};
use crate::planet::*;
use crate::rooms::{doorstep, room_of};
use crate::town::{DOORSTEP, STRIDE, Villager};
use crate::town_art::House;
use crate::view::hash;
use crate::{Event, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Whether somebody is to be seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Where {
    #[default]
    Out,
    /// Behind their own door.
    Home,
    /// On another planet.
    Away,
}

/// Where somebody means to be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spot {
    /// Before their own house.
    #[default]
    Door,
    Indoors,
    Stall,
    Board,
    Bench,
    Pump,
    /// Where Burr's secret stands.
    Secret,
    Square,
    /// Beside a friend, wherever that is.
    By(Who),
    // on the farm
    Mailbox,
    Rocket,
    Field(u8),
    Crates,
    Tractor,
    Robots,
    Pond(u8),
    /// Where the lamps hang, and at the foot of the lighthouse.
    Lamps,
    Lighthouse,
    /// Before the way into the cave.
    Cave,
    /// By the skybean.
    Bean,
    /// At one of the farmer's decorations.
    Yard,
    /// Wherever the evening is.
    Evening,
    /// At the rocket's door, with the first mail.
    Doorstep,
    /// Off to another planet.
    Gone,
}

impl Spot {
    /// Whether it is on the farm's side of the long row.
    pub fn on_farm(self) -> bool {
        matches!(
            self,
            Spot::Mailbox
                | Spot::Rocket
                | Spot::Field(_)
                | Spot::Crates
                | Spot::Tractor
                | Spot::Robots
                | Spot::Pond(_)
                | Spot::Lamps
                | Spot::Lighthouse
                | Spot::Cave
                | Spot::Bean
                | Spot::Yard
                | Spot::Doorstep
        )
    }
}

/// The next thing somebody does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stop {
    pub spot: Spot,
    pub at: Vec2,
    pub act: Act,
    /// How high it sits, or 0 for the ground.
    pub seat: f32,
    /// Seconds.
    pub stay: f32,
}

/// The mailbox by the rocket.
pub const MAILBOX: Vec2 = vec2(HOME.x + 166.0, HOME.y + 20.0);
/// Where Burr's secret stands, on the first planet.
pub const SECRET: [Vec2; PLANETS] = [
    vec2(30.7 * T, 1.35 * T),
    vec2(21.6 * T, 26.3 * T),
    vec2(56.4 * T, 42.0 * T),
    vec2(10.8 * T, 27.6 * T),
    vec2(10.4 * T, 27.3 * T),
    vec2(10.2 * T, 27.4 * T),
];
/// Where the bench is on each planet.
const BENCH: [Vec2; PLANETS] = [
    vec2(1.2 * T, 1.0 * T),
    vec2(9.4 * T, 25.6 * T),
    vec2(46.2 * T, 45.8 * T),
    vec2(25.9 * T, 26.2 * T),
    vec2(28.6 * T, 26.2 * T),
    vec2(24.6 * T, 26.4 * T),
];

/// Seconds between leaving, so that nobody sets off all at once.
const STAGGER: f32 = 9.0;

/// Where somebody stands who is at their own door.
pub(crate) fn home(who: Who, planet: u32) -> Vec2 {
    const STREET: f32 = 26.55 * T;
    match (who, nth(planet)) {
        (Who::Crumb, 0) => vec2(6.6 * T, STREET),
        (Who::Burr, 0) => vec2(12.2 * T, STREET + 4.0),
        (Who::Dash, 0) => vec2(16.9 * T, STREET),
        (Who::Gasket, 0) => vec2(22.4 * T, STREET + 2.0),
        (Who::Blip, 0) => vec2(29.6 * T, STREET + 8.0),
        (Who::Crumb, 2) => vec2(41.2 * T, 38.4 * T),
        (Who::Burr, 2) => vec2(45.0 * T, 39.4 * T),
        (Who::Dash, 2) => vec2(50.4 * T, 38.6 * T),
        (Who::Gasket, 2) => vec2(36.6 * T, 39.8 * T),
        (Who::Blip, 2) => vec2(57.2 * T, 39.2 * T),
        (Who::Crumb, 3 | 5) => vec2(12.9 * T, 28.6 * T),
        (Who::Burr, 3 | 5) => vec2(21.4 * T, 28.0 * T),
        (Who::Dash, 3 | 5) => vec2(17.3 * T, 26.8 * T),
        (Who::Gasket, 3 | 5) => vec2(20.4 * T, 26.9 * T),
        (Who::Blip, 3 | 5) => vec2(15.0 * T, 27.6 * T),
        (Who::Crumb, 4) => vec2(12.0 * T, 28.3 * T),
        (Who::Burr, 4) => vec2(25.2 * T, 26.9 * T),
        (Who::Dash, 4) => vec2(16.3 * T, 26.8 * T),
        (Who::Gasket, 4) => vec2(20.6 * T, 27.2 * T),
        (Who::Blip, 4) => vec2(14.4 * T, 27.4 * T),
        (Who::Dash, _) => vec2(16.6 * T, STREET - 24.0),
        (Who::Blip, _) => vec2(11.6 * T, STREET - 16.0),
        (Who::Crumb, _) => vec2(13.2 * T, STREET + 10.0),
        (Who::Burr, _) => vec2(15.6 * T, STREET + 14.0),
        (Who::Gasket, _) => vec2(12.4 * T, STREET + 6.0),
    }
}

/// Whether somebody is on a planet every day, and not only for a visit. Burr and Gasket stay
/// where they are old, Crumb and Blip moved up with the town, and Dash is wherever the mail is.
/// On the dry planet Gasket keeps a second boiler, for the good of his joints, and on the dark
/// one Burr keeps the lighthouse.
pub fn lives(who: Who, planet: u32) -> bool {
    match planet {
        0 => matches!(who, Who::Burr | Who::Gasket | Who::Dash),
        1 => matches!(who, Who::Dash | Who::Blip),
        DRY => matches!(who, Who::Dash | Who::Gasket),
        DARK => matches!(who, Who::Dash | Who::Burr),
        // nobody but the farmer, and the mail
        YOURS => who == Who::Dash,
        _ => matches!(who, Who::Crumb | Who::Blip | Who::Dash),
    }
}

/// The house somebody lives in.
pub(crate) fn house_of(who: Who) -> House {
    match who {
        Who::Crumb => House::Pies,
        Who::Burr => House::Tools,
        Who::Dash => House::Post,
        Who::Gasket => House::Boiler,
        Who::Blip => House::Melon,
    }
}

/// What each of them does of a day in town, by turns.
fn habits(who: Who, planet: u32) -> &'static [(Spot, Act)] {
    use Act::*;
    use Spot::*;
    if nth(planet) == 1 {
        return match who {
            Who::Dash => &[
                (Door, Own),
                (Bench, Own),
                (By(Who::Blip), Own),
                (Pond(1), Look),
            ],
            Who::Blip => &[
                (Door, Own),
                (Bench, Sit),
                (By(Who::Dash), Own),
                (Pond(0), Splash),
                (Rocket, Look),
            ],
            Who::Crumb => &[
                (Door, Own),
                (Field(1), Look),
                (By(Who::Blip), Eat),
                (Bench, Sit),
            ],
            Who::Burr => &[
                (Door, Own),
                (Tractor, Look),
                (By(Who::Dash), Own),
                (Rocket, Look),
            ],
            Who::Gasket => &[
                (Bench, Nap),
                (Robots, Look),
                (By(Who::Dash), Own),
                (Door, Own),
            ],
        };
    }
    if planet == DRY {
        return match who {
            Who::Dash => &[
                (Door, Own),
                (By(Who::Gasket), Own),
                (Pond(1), Look),
                (Bench, Own),
            ],
            Who::Gasket => &[
                (Door, Own),
                (Bench, Nap),
                (By(Who::Dash), Own),
                (Pond(0), Look),
                (Bench, Sit),
                (Door, Nap),
            ],
            Who::Crumb => &[
                (Door, Own),
                (By(Who::Gasket), Eat),
                (Field(1), Look),
                (Bench, Sit),
            ],
            Who::Burr => &[
                (Door, Own),
                (Pond(0), Look),
                (By(Who::Gasket), Own),
                (Tractor, Look),
            ],
            Who::Blip => &[
                (Pond(0), Dance),
                (By(Who::Gasket), Own),
                (Pond(1), Splash),
                (Bench, Sit),
                (Rocket, Look),
            ],
        };
    }
    if planet == DARK {
        return match who {
            Who::Dash => &[
                (Door, Own),
                (By(Who::Burr), Own),
                (Pond(0), Look),
                (Bench, Own),
            ],
            Who::Burr => &[
                (Lighthouse, Work),
                (Door, Own),
                (Lamps, Look),
                (Lighthouse, Look),
                (Bench, Sit),
                (By(Who::Dash), Own),
            ],
            Who::Crumb => &[
                (Door, Own),
                (By(Who::Burr), Eat),
                (Field(0), Look),
                (Bench, Sit),
            ],
            Who::Gasket => &[
                (Bench, Nap),
                (Door, Nap),
                (By(Who::Burr), Own),
                (Pond(0), Look),
            ],
            Who::Blip => &[
                (Lamps, Dance),
                (By(Who::Burr), Own),
                (Pond(1), Splash),
                (Bench, Sit),
                (Lighthouse, Look),
            ],
        };
    }
    if planet == YOURS {
        // guests, who look at how it's coming along
        return match who {
            Who::Dash => &[
                (Door, Own),
                (Field(0), Look),
                (Bench, Own),
                (Pond(1), Look),
            ],
            Who::Crumb => &[
                (Field(0), Look),
                (By(Who::Dash), Eat),
                (Bench, Sit),
                (Rocket, Look),
            ],
            Who::Burr => &[
                (Tractor, Look),
                (Robots, Look),
                (By(Who::Dash), Own),
                (Door, Own),
            ],
            Who::Gasket => &[
                (Bench, Nap),
                (By(Who::Dash), Own),
                (Pond(0), Look),
                (Bench, Sit),
            ],
            Who::Blip => &[
                (Square, Dance),
                (Pond(1), Splash),
                (Field(1), Look),
                (By(Who::Dash), Own),
            ],
        };
    }
    match who {
        Who::Crumb => &[
            (Door, Own),
            (Stall, Look),
            (Indoors, Own),
            (By(Who::Gasket), Own),
            (Pump, Own),
            (By(Who::Blip), Eat),
            (Bench, Sit),
            (By(Who::Dash), Own),
        ],
        Who::Burr => &[
            (Door, Own),
            (Secret, Work),
            (By(Who::Crumb), Eat),
            (Indoors, Own),
            (Board, Look),
            (Pump, Look),
            (By(Who::Gasket), Own),
            (Stall, Look),
        ],
        Who::Dash => &[
            (By(Who::Crumb), Own),
            (Door, Own),
            (Board, Own),
            (By(Who::Burr), Own),
            (Indoors, Own),
            (By(Who::Blip), Own),
            (Stall, Look),
            (By(Who::Gasket), Own),
        ],
        Who::Gasket => &[
            (Door, Own),
            (Bench, Sit),
            (By(Who::Burr), Own),
            (Bench, Nap),
            (Stall, Look),
            (By(Who::Dash), Own),
            (Door, Nap),
            (Pump, Look),
        ],
        Who::Blip => &[
            (Pump, Splash),
            (By(Who::Gasket), Own),
            (Square, Dance),
            (Stall, Look),
            (Secret, Look),
            (By(Who::Crumb), Eat),
            (Door, Own),
            (Bench, Sit),
            (By(Who::Burr), Look),
        ],
    }
}

/// What each looks at on the farm, one after another.
fn farm_round(who: Who, day: u32) -> [(Spot, Act); 3] {
    use Act::*;
    use Spot::*;
    let odd = (day / 2 % 2) as u8;
    match who {
        Who::Crumb => [(Rocket, Help), (Field(odd), Look), (Crates, Look)],
        Who::Burr => [(Tractor, Help), (Rocket, Look), (Cave, Look)],
        Who::Dash => [(Crates, Help), (Mailbox, Own), (Field(odd), Look)],
        Who::Gasket => [(Robots, Help), (Crates, Sit), (Field(1 - odd), Look)],
        Who::Blip => [(Field(odd), Help), (Pond(odd), Splash), (Rocket, Look)],
    }
}

impl World {
    /// Whether somebody is on another planet today. Each day one of those who live elsewhere
    /// comes over with the mail; for the evening all of them do.
    pub fn is_away(&self, who: Who) -> bool {
        if lives(who, self.planet) {
            return false;
        }
        // whoever looks after the skybean just now is where that is
        if self.bean_at().is_some() && self.keeper() == Some(who) {
            return false;
        }
        // on an evening with something on, the rest of them come over too
        if self.gathering().is_some() {
            return false;
        }
        let guests = Who::ALL.into_iter().filter(|&w| !lives(w, self.planet));
        let n = guests.clone().count();
        guests.clone().nth(self.town.life.day as usize % n) != Some(who)
    }

    /// Who drops by the farm in the morning and at midday: whoever has got to know you, by turns.
    pub fn visitors(&self) -> [Option<Who>; 2] {
        let life = &self.town.life;
        let known: Vec<Who> = Who::ALL
            .into_iter()
            .filter(|&who| life.bond(who).level > 0 && !self.is_away(who))
            .collect();
        let n = known.len();
        if n == 0 || life.weekday() == Weekday::Snoozeday {
            return [None, None];
        }
        // on by two each day, and by one more every other day, as the guests change too
        let day = life.day as usize;
        let first = (day * 2 + day / 2) % n;
        // the only friend comes every other morning
        if n == 1 {
            return [life.day.is_multiple_of(2).then_some(known[0]), None];
        }
        [Some(known[first]), Some(known[(first + 1) % n])]
    }

    /// Where a spot is for somebody.
    fn stand(&self, who: Who, spot: Spot) -> Vec2 {
        let map = self.map();
        let planet = nth(self.planet);
        // each a little to a side of their own
        let own = who as u32 as f32 - 2.0;
        match spot {
            Spot::Door | Spot::Gone => home(who, self.planet),
            Spot::Indoors => self.door_of(who),
            Spot::Stall if let Some(at) = self.stall() => at + vec2(own * 26.0, 14.0),
            Spot::Board if let Some(at) = self.board() => at + vec2(own * 26.0, 6.0),
            Spot::Pump if let Some(at) = map.prop(crate::town_art::Prop::Pump) => {
                at + vec2(if own > 0.0 { 46.0 } else { -46.0 }, 0.4 * T)
            }
            Spot::Secret => {
                SECRET[planet]
                    + vec2(
                        if who == Who::Burr {
                            -40.0
                        } else {
                            34.0 + own * 6.0
                        },
                        14.0,
                    )
            }
            Spot::Stall | Spot::Board | Spot::Pump | Spot::Square => {
                self.square() + vec2(own * 34.0, 20.0)
            }
            Spot::Bench => BENCH[planet] + vec2(self.seat(who), 3.0),
            Spot::By(friend) => {
                let there = match self.town.find(friend) {
                    Some(v) if v.place == Where::Out && !v.is_going() && v.spot != Spot::Bench => {
                        v.pos
                    }
                    _ => home(friend, self.planet),
                };
                let side = if who > friend { 1.0 } else { -1.0 };
                let wide = if who == Who::Dash || friend == Who::Dash {
                    84.0
                } else {
                    62.0
                };
                there + vec2(side * wide, 4.0)
            }
            Spot::Mailbox => MAILBOX + vec2(56.0, 12.0),
            Spot::Rocket => DOOR + vec2(-96.0 + own * 14.0, 74.0),
            Spot::Field(_) | Spot::Robots if !map.has_beds() => {
                // by the head of a field of the farmer's, if there is one yet
                let own_fields = self.own_fields();
                let at = own_fields.get(who as usize % own_fields.len().max(1));
                at.and_then(|&field| self.head_of(field))
                    .unwrap_or(TRACTOR + vec2(0.0, 74.0))
                    + vec2(-70.0, own * 12.0)
            }
            Spot::Field(f) => {
                map.fields[f as usize % 2] + vec2(-52.0, ROW_PITCH * (1.0 + own * 0.3))
            }
            Spot::Crates => map.crates[0] + vec2(-54.0, 14.0),
            Spot::Tractor => self.tractor.pos + vec2(-30.0 + own * 12.0, 46.0),
            Spot::Robots => {
                map.fields[0] + vec2(COLS as f32 * T + 8.0, ROW_PITCH * 1.5 + own * 8.0)
            }
            Spot::Pond(i) => {
                // or by the pump, or under the tower
                let (at, r) = map.water(i as usize);
                at + vec2(own * 30.0, r.y + 30.0)
            }
            Spot::Lamps => self.rack().unwrap_or(HOME) + vec2(-84.0 - own * 14.0, 30.0),
            Spot::Lighthouse => self.lighthouse().unwrap_or(HOME) + vec2(own * 24.0 - 14.0, 38.0),
            Spot::Cave => map.cave.unwrap_or(HOME) + vec2(own * 12.0 - 70.0, 52.0),
            Spot::Bean => {
                let at = self.bean_at().unwrap_or(HOME);
                at + vec2(if own > 0.0 { 84.0 } else { -84.0 }, 22.0)
            }
            Spot::Evening => self.evening_place(who).0,
            // each time another: `plan` says which
            Spot::Yard => HOME,
            Spot::Doorstep => DOORSTEP,
        }
    }

    /// Which end of the bench is free.
    fn seat(&self, who: Who) -> f32 {
        let on = |v: &&Villager| v.who != who && v.spot == Spot::Bench && v.place == Where::Out;
        let Some(other) = self.town.folk.iter().find(on) else {
            return -19.0;
        };
        // where the other one sits, or is about to
        let at = other.path.first().copied().unwrap_or(other.pos);
        let middle = BENCH[nth(self.planet)];
        if self.globe().delta(middle, at).x < 0.0 {
            19.0
        } else {
            -19.0
        }
    }

    fn bench_is_full(&self, who: Who) -> bool {
        let on = |v: &&Villager| v.who != who && v.spot == Spot::Bench && v.place == Where::Out;
        self.town.folk.iter().filter(on).count() > 1
    }

    /// The first corner on the way between two places, round whatever stands there.
    pub fn corner(&self, from: Vec2, to: Vec2) -> Vec2 {
        let way = super::paths::Grid::of(self.map(), self.globe().wrap).way(from, to);
        let wrap = self.globe();
        let ahead = way
            .into_iter()
            .rev()
            .find(|&at| wrap.distance(from, at) > 18.0);
        ahead.unwrap_or(to)
    }

    /// Before the door somebody goes in by.
    fn door_of(&self, who: Who) -> Vec2 {
        let own = house_of(who);
        let houses = self.map().houses;
        // guests come and go with the mail
        let mail = |house| matches!(house, House::Stop | House::Post);
        houses
            .iter()
            .find(|(house, _)| *house == own)
            .or_else(|| houses.iter().find(|&&(house, _)| mail(house)))
            .map_or(home(who, self.planet), |&(house, at)| {
                doorstep(house, at) + vec2(0.0, 24.0)
            })
    }

    /// What somebody does next.
    pub(crate) fn plan(&self, who: Who) -> Stop {
        let life = &self.town.life;
        let (part, left) = (self.part(), self.part_left());
        let (day, leg) = (life.day, self.town.find(who).map_or(0, |v| v.leg));
        let own = who as u32;
        let k = |n: u32| hash(day * 16 + leg, own * 40 + n);
        let to = |spot: Spot, act: Act, stay: f32| Stop {
            spot,
            at: self.stand(who, spot),
            act,
            seat: if spot == Spot::Bench { 18.0 } else { 0.0 },
            stay,
        };
        if who == Who::Dash && self.mail_is_out() {
            return to(Spot::Doorstep, Act::Own, 0.0);
        }
        if self.is_away(who) {
            return to(Spot::Gone, Act::Own, left + 1.0);
        }
        if self.farewell() && life.weekday() != Weekday::Snoozeday {
            return to(Spot::Rocket, Act::Look, 5.0);
        }
        if self.gathering().is_some() {
            let (at, act, seat) = self.evening_place(who);
            return Stop {
                spot: Spot::Evening,
                at,
                act,
                seat,
                stay: left + k(1) * 3.0,
            };
        }
        if part == Part::Night || part == Part::Evening && leg > 1 {
            return to(Spot::Indoors, Act::Own, left + k(2) * STAGGER);
        }
        let lies_in = life.weekday() == Weekday::Snoozeday;
        if part == Part::Morning && leg == 0 {
            // out of bed by and by
            let late = if lies_in { 34.0 } else { 3.0 };
            return to(Spot::Indoors, Act::Own, late + k(3) * STAGGER);
        }
        // Dash brings what there is to the box by the rocket first of all
        if who == Who::Dash && !life.post.bag.is_empty() && self.has_mail() {
            return to(Spot::Mailbox, Act::Help, 9.0);
        }
        let stay = 15.0 + k(4) * 11.0;
        // the skybean has somebody to look after it
        if part < Part::Evening
            && leg % 3 != 2
            && self.bean_at().is_some()
            && self.keeper() == Some(who)
        {
            let act = if leg.is_multiple_of(2) {
                Act::Work
            } else {
                Act::Look
            };
            return to(Spot::Bean, act, stay);
        }
        let slot = usize::from(part == Part::Noon);
        let first = u32::from(part == Part::Morning);
        if part < Part::Evening && self.visitors()[slot] == Some(who) && leg < first + 4 {
            let n = leg - leg.min(first);
            // what stands about to be looked at, once there is something
            let many = self.decor.placed.len() >= super::yard::YARD / 2;
            // whoever comes to help does that first
            let helps = life.bond(who).level > 2 || day.is_multiple_of(3);
            if (n >= 2 || many && (n == 1 || !helps))
                && let Some(place) = self.sight_for(who, n)
            {
                return Stop {
                    spot: Spot::Yard,
                    at: place.at,
                    act: place.act,
                    seat: place.seat,
                    stay,
                };
            }
            let (mut spot, mut act) = farm_round(who, day)[n as usize % 3];
            if spot == Spot::Robots && self.robots.is_empty() {
                (spot, act) = (Spot::Rocket, Act::Look);
            }
            return to(spot, act, stay);
        }
        let habits = habits(who, self.planet);
        let n = habits.len() as u32;
        // on through them by an odd stride, so that no day begins as the last did
        let start = day * 3 + own + part as u32 * 2;
        let (mut spot, mut act) = habits[((start + leg) % n) as usize];
        if lies_in && spot != Spot::Indoors {
            // a day for lying about
            act = match spot {
                Spot::Door | Spot::Bench => Act::Nap,
                _ => Act::Sit,
            };
        }
        if spot == Spot::Bench && (self.bench_is_full(who) || who == Who::Dash && act == Act::Sit) {
            (spot, act) = (Spot::Door, Act::Own);
        }
        if let Spot::By(friend) = spot
            && !self
                .town
                .find(friend)
                .is_some_and(|v| v.place == Where::Out && !v.spot.on_farm())
        {
            (spot, act) = (Spot::Door, Act::Own);
        }
        to(spot, act, stay)
    }

    /// The rocket is just full: whoever is about comes to see it.
    fn farewell(&self) -> bool {
        self.filled > 0 && self.steps < self.filled + 60 * 50 && self.part() < Part::Night
    }

    /// Everybody where they would be at this time of the day, for a farm taken up again.
    pub(crate) fn settle(&mut self) {
        self.find_yard();
        for who in Who::ALL {
            let stop = self.plan(who);
            let night = self.part() == Part::Night;
            let planned = key(self.town.life.day, Part::of(0.0));
            let Some(v) = self.town.find_mut(who) else {
                continue;
            };
            v.planned = planned;
            v.place = match stop.spot {
                Spot::Gone => Where::Away,
                Spot::Indoors if night => Where::Home,
                _ => Where::Out,
            };
            v.stay = 2.0;
        }
        let now = self.now();
        for v in &mut self.town.folk {
            v.planned = now;
        }
    }

    /// Everybody already where they are off to: for a picture, or a moment to start from.
    pub(crate) fn settle_there(&mut self) {
        self.settle();
        for who in Who::ALL {
            let stop = self.plan(who);
            let at = self.globe().norm(stop.at);
            if let Some(v) = self.town.find_mut(who)
                && v.place == Where::Out
            {
                v.leg += 1;
                (v.pos, v.spot, v.act, v.stay) = (at, stop.spot, stop.act, stop.stay);
                v.seat = stop.seat;
            }
        }
    }

    fn now(&self) -> u32 {
        key(self.town.life.day, self.part())
    }

    /// One step of everybody on their rounds.
    pub(crate) fn step_folk(&mut self, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let wrap = self.globe();
        let farmer = self.farmer.pos;
        let now = self.now();
        // nobody dawdles when there is something on
        let on = self.gathering().is_some();
        let stagger = if on { STAGGER * 0.4 } else { STAGGER };
        let inside = self.inside.as_ref().map(|i| i.room().host);
        for i in 0..self.town.folk.len() {
            let who = self.town.folk[i].who;
            let errand = who == Who::Dash && self.mail_is_out();
            let v = &mut self.town.folk[i];
            v.waved = (v.waved - DT).max(0.0);
            if v.planned != now {
                // a new part of the day: off to something else before long
                v.planned = now;
                v.leg = 0;
                v.stay = v.stay.min(0.5 + hash(now, 7 + who as u32) * stagger);
            }
            if errand && v.spot != Spot::Doorstep {
                v.stay = 0.0;
                v.path.clear();
            }
            // nobody leaves a guest standing in their house
            let hosts = inside == Some(Some(who)) && v.place != Where::Away;
            if hosts || v.busy_talking {
                v.moving = (v.moving - DT * 5.0).max(0.0);
                continue;
            }
            if v.place != Where::Out {
                v.stay -= DT;
                if v.stay <= 0.0 {
                    self.set_out(i);
                }
                continue;
            }
            let near = wrap.distance(v.pos, farmer);
            if near < 105.0 && v.waved <= 0.0 && v.moving < 0.2 && v.act.greets() {
                v.feel(Mood::Wave);
                v.waved = 25.0;
            }
            if v.path.is_empty() {
                v.moving = (v.moving - DT * 5.0).max(0.0);
                let x = wrap.delta(v.pos, farmer).x;
                if near < 105.0 && x.abs() > 12.0 {
                    v.face = x.signum();
                }
                // who has somebody to look at stays a little longer, but for an evening
                let late = on && v.spot != Spot::Evening;
                if near > 105.0 || v.lingers > 12.0 || late {
                    v.stay -= DT;
                } else {
                    v.lingers += DT;
                }
                if v.act == Act::Help && !v.helped && v.stay < 7.0 {
                    v.helped = true;
                    self.lend_a_hand(who, events);
                    continue;
                }
                if v.stay <= 0.0 && !(errand && v.spot == Spot::Doorstep) {
                    self.set_out(i);
                }
                continue;
            }
            // it stops for whoever comes up to it, but not for ever
            if near < 70.0 && v.patience > 0.0 && !errand {
                v.patience -= DT;
                v.moving = (v.moving - DT * 5.0).max(0.0);
                let x = wrap.delta(v.pos, farmer).x;
                if x.abs() > 12.0 {
                    v.face = x.signum();
                }
                continue;
            }
            if near > 160.0 {
                v.patience = PATIENCE;
            }
            self.go_on(i, blocks, events);
        }
    }

    /// Somebody's next step along their way.
    fn go_on(&mut self, i: usize, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let wrap = self.globe();
        let speed = self.tuning.folk_speed * self.town.folk[i].pace;
        let v = &mut self.town.folk[i];
        let Some(&next) = v.path.last() else { return };
        let way = wrap.delta(v.pos, next);
        if way.length() < 5.0 {
            v.path.pop();
            if v.path.is_empty() {
                self.arrive(i, events);
            }
            return;
        }
        let step = way * ((speed * DT).min(way.length()) / way.length());
        let was = v.pos;
        v.pos = walk(wrap, blocks, v.pos, step);
        v.moving = (v.moving + DT * 5.0).min(1.0);
        // it steps just as far as it goes
        let went = wrap.distance(was, v.pos);
        v.phase += went / STRIDE;
        if way.x.abs() > 6.0 {
            v.face = way.x.signum();
        }
        v.heading += (way.normalized() - v.heading) * 0.2;
        let gained = way.length() - wrap.delta(v.pos, next).length();
        v.stuck = if gained < speed * DT * 0.3 {
            v.stuck + DT
        } else {
            (v.stuck - DT).max(0.0)
        };
        if v.stuck > 1.2 {
            // up against something that was not there before
            v.stuck = 0.0;
            let to = v.path[0];
            let path = Grid::of(self.map(), self.tuning.wrap).way(was, to);
            let v = &mut self.town.folk[i];
            v.path = path;
            v.tries += 1;
            if v.tries > 3 || v.path.is_empty() {
                v.path.clear();
                self.arrive(i, events);
            }
        }
    }

    /// Off to the next place.
    fn set_out(&mut self, i: usize) {
        let who = self.town.folk[i].who;
        let stop = self.plan(who);
        let (wrap, door) = (self.globe(), self.door_of(who));
        let was = self.town.folk[i].place;
        let v = &mut self.town.folk[i];
        v.leg += 1;
        v.stay = stop.stay;
        v.next = stop.act;
        (v.seat, v.next_seat) = (0.0, stop.seat);
        (v.tries, v.stuck, v.lingers, v.helped) = (0, 0.0, 0.0, false);
        v.patience = PATIENCE;
        let stays_in = match stop.spot {
            Spot::Indoors => was == Where::Home,
            Spot::Gone => was == Where::Away,
            _ => false,
        };
        v.spot = stop.spot;
        if stays_in {
            return;
        }
        if was != Where::Out {
            v.place = Where::Out;
            v.pos = wrap.norm(door);
            v.moving = 0.0;
        }
        v.act = Act::Own;
        let far = wrap.distance(v.pos, stop.at);
        v.pace = match far {
            ..260.0 => 1.0,
            ..700.0 => 1.9,
            _ => 2.5,
        };
        let from = v.pos;
        let mut path = Grid::of(self.map(), self.tuning.wrap).way(from, wrap.norm(stop.at));
        if path.is_empty() {
            path.push(from);
        }
        self.town.folk[i].path = path;
    }

    /// Somebody is where they meant to be.
    fn arrive(&mut self, i: usize, events: &mut Vec<Event>) {
        let friend = match self.town.folk[i].spot {
            Spot::By(friend) => self.town.find(friend).map(|v| v.pos),
            _ => None,
        };
        let wrap = self.globe();
        let at = self.town.folk[i].pos;
        // whatever it meant to sit on may be gone by now, or taken
        let there = self.town.folk[i].spot == Spot::Bench || self.is_free_seat(at);
        if self.town.folk[i].spot == Spot::Yard {
            self.try_out(at, events);
        }
        let v = &mut self.town.folk[i];
        v.act = v.next;
        v.seat = if there { v.next_seat } else { 0.0 };
        match v.spot {
            Spot::Indoors => v.place = Where::Home,
            Spot::Gone => v.place = Where::Away,
            Spot::Doorstep => {
                v.act = Act::Own;
                events.push(Event::MailOut);
            }
            _ => {}
        }
        if let Some(at) = friend {
            let x = wrap.delta(v.pos, at).x;
            v.face = if x < 0.0 { -1.0 } else { 1.0 };
        }
    }

    /// Whoever lives in a house the farmer goes into comes in after them, unless they are off
    /// somewhere: is there anybody at home?
    pub(crate) fn hosts(&mut self, who: Who) -> bool {
        let wrap = self.globe();
        let Some(room) = room_of(house_of(who)) else {
            return false;
        };
        let house = crate::ROOMS[room].house;
        let Some(&(_, at)) = self.map().houses.iter().find(|h| h.0 == house) else {
            return false;
        };
        let errand = who == Who::Dash && self.mail_is_out();
        let Some(v) = self.town.find_mut(who) else {
            return false;
        };
        if errand {
            return false;
        }
        let near = wrap.distance(v.pos, at) < 330.0 && !v.spot.on_farm();
        let comes = near && v.spot != Spot::Evening && v.spot != Spot::Doorstep;
        if v.place == Where::Out && comes {
            v.place = Where::Home;
            v.spot = Spot::Indoors;
            v.path.clear();
            v.act = Act::Own;
            v.stay = 4.0;
        }
        v.place == Where::Home
    }

    /// Everybody who can be seen on the farm now.
    pub fn about(&self) -> impl Iterator<Item = &Villager> {
        self.town.folk.iter().filter(|v| v.place == Where::Out)
    }

    /// Whether the farmer could walk up to somebody now.
    pub fn is_out(&self, who: Who) -> bool {
        self.about().any(|v| v.who == who) && self.scene != Scene::Inside
    }
}

/// Seconds they stop for whoever stands in their way.
const PATIENCE: f32 = 5.0;

fn key(day: u32, part: Part) -> u32 {
    day * 4 + part as u32 + 1
}
