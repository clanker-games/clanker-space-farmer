//! What the neighbors make of the farmer's decorations: they look at one or two when they drop
//! by, sit on the seats, start whatever goes round or makes a noise, and on Snoozeday evenings,
//! once there is a place for it, all of them come over.

use super::clock::{Part, Weekday};
use super::paths::soil;
use super::rounds::{Spot, Where};
use crate::decor::{Piece, Placed, Set, Use};
use crate::folk_art::{Act, Who};
use crate::planet::*;
use crate::view::hash;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Where everybody sits when they come over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Yard {
    /// The middle of it.
    pub at: Vec2,
    /// One for each of `Who::ALL`.
    pub places: Vec<Place>,
    /// The place kept for the farmer.
    pub kept: Vec2,
}

/// Somewhere to be beside a piece, or on it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub at: Vec2,
    pub act: Act,
    /// How high it sits, or 0 for the ground.
    pub seat: f32,
}

/// How far from the rocket a piece is still on the farm.
const FARM: f32 = 1150.0;
/// How far round its middle a yard reaches, and the pieces it takes to be one.
const ROUND: f32 = 300.0;
pub const YARD: usize = 8;
/// How near somebody is to a piece they speak of.
const BESIDE: f32 = 120.0;

/// The set each of them likes best.
pub fn best_set(who: Who) -> Set {
    match who {
        Who::Crumb => Set::Farmyard,
        Who::Burr => Set::Cavern,
        Who::Dash => Set::Fairground,
        Who::Gasket => Set::Tinworks,
        Who::Blip => Set::Stargazer,
    }
}

/// What somebody does beside a piece.
fn does(who: Who, piece: Piece, night: bool) -> Act {
    match piece {
        Piece::Gramophone | Piece::Checkers | Piece::Carousel => Act::Dance,
        Piece::Stove | Piece::Parasol | Piece::Popcorn | Piece::PieStand => Act::Eat,
        Piece::Telescope | Piece::Orrery | Piece::Kite | Piece::StarBowl => Act::Gaze,
        Piece::Fountain if who == Who::Blip => Act::Splash,
        // they talk to it
        Piece::StrawFriend | Piece::GardenBot | Piece::StoneGrump => Act::Tell,
        _ if night => Act::Gaze,
        _ => Act::Look,
    }
}

impl World {
    /// Whether a place belongs to the farm, and not to the street.
    fn is_farm(&self, at: Vec2) -> bool {
        let street = at.y > 23.4 * T || at.y < 1.6 * T;
        !street && self.tuning.wrap.distance(HOME, at) < FARM
    }

    /// Whether somebody can stand there and be in nobody's way.
    fn is_clear(&self, at: Vec2, taken: &[Place]) -> bool {
        let (wrap, map) = (self.tuning.wrap, self.map());
        // ponds, rocks and trees, and whatever else nobody walks through
        let is_blocked = map.blocks().into_iter().any(|(middle, r)| {
            let e = wrap.delta(middle, at);
            vec2(e.x / (r.x + 20.0), e.y / (r.y + 15.0)).length() < 1.0
        });
        let on_piece = |(it, middle): (&Placed, Vec2)| {
            let (e, r) = (wrap.delta(middle, at), it.half());
            !it.piece.flat() && e.x.abs() < r.x + 14.0 && e.y.abs() < r.y + 10.0
        };
        !is_blocked
            && !soil(map, wrap.norm(at))
            && !map.built(wrap, at, 24.0)
            && wrap.distance(HOME, at) > 90.0
            && {
                // nor by the tractor, long as it is, nor at a crate
                let e = wrap.delta(self.tractor.pos, at);
                vec2((e.x.abs() - 60.0).max(0.0), e.y).length() > 44.0
            }
            && map.crates.iter().all(|&c| wrap.distance(c, at) > 56.0)
            && taken.iter().all(|p| {
                let e = wrap.delta(p.at, at);
                vec2(e.x, e.y * 1.6).length() > 54.0
            })
            && !self.pieces().any(on_piece)
    }

    /// A free place on a seat or beside a piece.
    fn place_at(&self, who: Who, it: &Placed, taken: &[Place]) -> Option<Place> {
        let wrap = self.tuning.wrap;
        let (at, half) = (it.at(wrap), it.half());
        let night = self.part() >= Part::Evening;
        if it.piece.card().touch == Some(Use::Seat) {
            // Dash has nothing to sit with
            if who == Who::Dash || it.piece == Piece::Bench && it.turn != 0 {
                return None;
            }
            return [-90.0, 90.0].into_iter().find_map(|side| {
                let (seat, _, high) = it.seat(wrap, at + vec2(side, 0.0))?;
                let free = taken.iter().all(|p| wrap.distance(p.at, seat) > 30.0)
                    && self.is_free_seat(seat);
                free.then_some(Place {
                    at: seat,
                    act: Act::Sit,
                    seat: high,
                })
            });
        }
        let act = does(who, it.piece, night);
        if it.piece == Piece::Checkers {
            let free = self.is_clear(at, taken);
            return free.then_some(Place { at, act, seat: 0.0 });
        }
        let wide = half.x + if who == Who::Dash { 44.0 } else { 30.0 };
        [
            vec2(-wide, 8.0),
            vec2(wide, 8.0),
            vec2(0.0, half.y + 26.0),
            vec2(-wide, half.y + 22.0),
        ]
        .into_iter()
        .map(|off| wrap.norm(at + off))
        .find(|&at| self.is_clear(at, taken))
        .map(|at| Place { at, act, seat: 0.0 })
    }

    /// What somebody would go and see on the farm: something of the set they like, by turns.
    pub(crate) fn sight_for(&self, who: Who, leg: u32) -> Option<Place> {
        let day = self.town.life.day;
        let best = best_set(who);
        let mut all: Vec<(u32, &Placed)> = self
            .pieces()
            .filter(|(it, at)| is_a_sight(it.piece) && self.is_farm(*at))
            .enumerate()
            .map(|(i, (it, _))| {
                let luck = hash(day * 8 + leg, i as u32 * 5 + who as u32) * 100.0;
                let set = it.piece.card().set;
                let fond = if set == best { 45 } else { 0 };
                let seat = u32::from(it.piece.card().touch == Some(Use::Seat)) * 10;
                (luck as u32 + fond + seat, it)
            })
            .collect();
        all.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        let taken: Vec<Place> = self
            .about()
            .filter(|v| v.who != who)
            .map(|v| Place {
                at: v.path.first().copied().unwrap_or(v.pos),
                act: v.act,
                seat: 0.0,
            })
            .collect();
        all.into_iter()
            .take(6)
            .find_map(|(_, it)| self.place_at(who, it, &taken))
    }

    /// The piece somebody is at.
    pub(crate) fn piece_by(&self, who: Who) -> Option<Piece> {
        let v = self.town.find(who).filter(|v| v.place == Where::Out)?;
        self.pieces_near(v.pos, BESIDE)
            .into_iter()
            .map(|(it, _)| it.piece)
            .find(|&p| is_a_sight(p))
    }

    /// Finds where everybody could come together among what stands about on the farm.
    pub(crate) fn find_yard(&mut self) {
        self.town.yard = self.yard();
    }

    fn yard(&self) -> Option<Yard> {
        let wrap = self.tuning.wrap;
        let sights: Vec<(&Placed, Vec2)> = self
            .pieces()
            .filter(|(it, at)| is_a_sight(it.piece) && self.is_farm(*at))
            .collect();
        if sights.len() < YARD {
            return None;
        }
        let worth = |it: &Placed| match it.piece.card().touch {
            Some(Use::Seat) => 5,
            Some(Use::Play(_)) => 3,
            Some(Use::Light) => 2,
            None => 1,
        };
        // the piece with the most round it, the first of them where there are two
        let (_, _, at) = sights
            .iter()
            .enumerate()
            .map(|(i, &(_, at))| {
                let round: u32 = sights
                    .iter()
                    .filter(|(_, there)| wrap.distance(at, *there) < ROUND)
                    .map(|(it, _)| worth(it))
                    .sum();
                (round, std::cmp::Reverse(i), at)
            })
            .max_by_key(|&(round, i, _)| (round, i))?;
        // among what is round it, not at its edge
        let near: Vec<(&Placed, Vec2)> = sights
            .iter()
            .copied()
            .filter(|(_, there)| wrap.distance(at, *there) < ROUND)
            .collect();
        let sum = near
            .iter()
            .fold(Vec2::ZERO, |sum, (_, there)| sum + wrap.delta(at, *there));
        let middle = wrap.norm(at + sum * (1.0 / near.len() as f32));
        let mut order: Vec<&Placed> = near.iter().map(|(it, _)| *it).collect();
        order.sort_by_key(|it| {
            let far = wrap.distance(middle, it.at(wrap)) as u32;
            (std::cmp::Reverse(worth(it).max(2)), far)
        });
        let mut taken: Vec<Place> = Vec::new();
        for who in Who::ALL {
            let best = best_set(who);
            // seats first, then what each likes, then whatever there is
            let place = order
                .iter()
                .filter(|it| it.piece.card().touch == Some(Use::Seat))
                .chain(order.iter().filter(|it| it.piece.card().set == best))
                .chain(order.iter())
                .find_map(|it| self.place_at(who, it, &taken))
                .or_else(|| self.beside(middle, &taken));
            taken.push(place.unwrap_or(Place {
                at: middle,
                act: Act::Sit,
                seat: 0.0,
            }));
        }
        // with room to be seen: the farmer takes up as much as two of them
        let kept = self
            .spots(middle)
            .filter(|&at| taken.iter().all(|p| wrap.distance(p.at, at) > 88.0))
            .filter(|&at| self.is_clear(at, &taken));
        // and with nothing before it, if that can be
        let is_seen = |at: Vec2| {
            let behind = |p: &Place| {
                let e = wrap.delta(at, p.at);
                e.x.abs() < 60.0 && (0.0..110.0).contains(&e.y)
            };
            !taken.iter().any(behind)
                && !self.pieces().any(|(it, there)| {
                    let e = wrap.delta(at, there);
                    !it.piece.flat()
                        && e.x.abs() < it.half().x + 26.0
                        && (0.0..it.piece.card().tall).contains(&e.y)
                })
        };
        let kept: Vec<Vec2> = kept.collect();
        let kept = (kept.iter().copied())
            .find(|&at| is_seen(at))
            .or(kept.first().copied())
            .unwrap_or(middle);
        Some(Yard {
            at: middle,
            places: taken,
            kept,
        })
    }

    /// A clear place on the ground, as near to another as can be.
    fn beside(&self, middle: Vec2, taken: &[Place]) -> Option<Place> {
        self.spots(middle)
            .find(|&at| self.is_clear(at, taken))
            .map(|at| Place {
                at,
                act: Act::Sit,
                seat: 0.0,
            })
    }

    /// Places in rings round another, the nearest first.
    fn spots(&self, middle: Vec2) -> impl Iterator<Item = Vec2> {
        let wrap = self.tuning.wrap;
        (0..72).map(move |k| {
            let (ring, turn) = ((k / 12 + 1) as f32, (k % 12) as f32);
            let way = turn * std::f32::consts::TAU / 12.0 + ring * 0.3 + 1.57;
            let off = vec2(trig::cos(way), trig::sin(way) * 0.7);
            wrap.norm(middle + off * (ring * 58.0))
        })
    }

    /// Somebody tries what they have come to look at.
    pub(crate) fn try_out(&mut self, at: Vec2, events: &mut Vec<Event>) {
        let wrap = self.tuning.wrap;
        let near = |p: &Placed| wrap.distance(p.at(wrap), at);
        let Some(i) = (0..self.decor.placed.len())
            .filter(|&i| {
                let p = &self.decor.placed[i];
                matches!(p.piece.card().touch, Some(Use::Play(_))) && near(p) < BESIDE
            })
            .min_by(|&a, &b| near(&self.decor.placed[a]).total_cmp(&near(&self.decor.placed[b])))
        else {
            return;
        };
        let p = &mut self.decor.placed[i];
        p.touched = 0.0;
        events.push(Event::Touched {
            piece: p.piece,
            on: p.on,
            x: at.x,
            y: at.y,
        });
    }

    /// While they are over at yours, somebody is always at something.
    pub(crate) fn step_yard(&mut self, events: &mut Vec<Event>) {
        if !self.steps.is_multiple_of(60 * 7) {
            return;
        }
        let there: Vec<Vec2> = self
            .about()
            .filter(|v| v.is_at(Spot::Evening))
            .map(|v| v.pos)
            .collect();
        if let Some(&at) = there.get(self.steps as usize / (60 * 7) % there.len().max(1)) {
            self.try_out(at, events);
        }
    }

    /// Whether this evening is at the farmer's own place.
    pub fn comes_over(&self) -> bool {
        self.weekday() == Weekday::Snoozeday && self.town.yard.is_some()
    }

    /// Whether there is a seat here, and the farmer is not on it.
    pub(crate) fn is_free_seat(&self, at: Vec2) -> bool {
        let wrap = self.tuning.wrap;
        let seat = |(it, middle): (&Placed, Vec2)| {
            it.piece.card().touch == Some(Use::Seat) && wrap.distance(middle, at) < 40.0
        };
        self.rest.is_none_or(|r| wrap.distance(r.at, at) > 26.0) && self.pieces().any(seat)
    }

    /// Whoever sat on what is taken up is on their feet again.
    pub(crate) fn stand_up(&mut self) {
        for i in 0..self.town.folk.len() {
            let v = &self.town.folk[i];
            if v.seat > 0.0 && v.spot != Spot::Bench && !self.is_free_seat(v.pos) {
                self.town.folk[i].seat = 0.0;
            }
        }
    }

    /// Whether a seat has somebody on it there.
    pub(crate) fn is_sat_on(&self, seat: Vec2) -> bool {
        let wrap = self.tuning.wrap;
        self.about()
            .any(|v| v.is_still() && v.seat > 0.0 && wrap.distance(v.pos, seat) < 30.0)
    }

    /// What is left in the box after an evening at the farmer's place, a different one each week.
    pub(crate) fn guests_leave(&self) -> (Piece, u32) {
        const LEFT: [(Piece, u32); 8] = [
            (Piece::Parasol, 1),
            (Piece::FlowerBox, 3),
            (Piece::MoonSeat, 2),
            (Piece::FlagPole, 4),
            (Piece::Brazier, 2),
            (Piece::Spinner, 3),
            (Piece::Balloons, 1),
            (Piece::Lantern, 3),
        ];
        LEFT[self.town.life.day as usize / 7 % LEFT.len()]
    }
}

/// Whether a piece is worth a look: no fence and no path is, but for a dance floor.
pub(crate) fn is_a_sight(piece: Piece) -> bool {
    piece == Piece::Checkers || !piece.flat() && !piece.card().joins && piece != Piece::Gate
}
