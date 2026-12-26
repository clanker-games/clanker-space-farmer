//! The farmer's own house, one on each planet: a bed, a box, and whatever they like to put about.
//! The hand that decorates the farm decorates the room too, with pieces out of the same box;
//! with nothing in it, it changes the paper on the walls and the boards of the floor. What
//! stands in a room stays there while the farmer is on another planet.

use crate::decor::{CELL, No, Piece, Placed, Use, foot_of, meets};
use crate::planet::{Globe, Wrap};
use crate::rooms::{FLOOR, MAT, ROOM};
use crate::town_art::House;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Home {
    pub placed: Vec<Placed>,
    /// Which paper is on its walls, and which boards on its floor.
    pub paper: u8,
    pub boards: u8,
}

/// The most pieces in a room.
pub const FULL: usize = 60;

/// The ground pieces are set down on in a room: no edge of it is ever in sight.
pub(crate) const INDOORS: Globe = Globe::new(Wrap::Square, (32, 28));

/// The boards there are: the first cell's corner, and the last one's far corner.
const LEFT: f32 = 48.0;
const RIGHT: f32 = 600.0;
const BACK: f32 = FLOOR + 2.0;
const FRONT: f32 = ROOM.y - 4.0;

impl World {
    /// The farmer is in their own house.
    pub fn at_home(&self) -> bool {
        (self.inside.as_ref()).is_some_and(|i| i.room().house == House::Home)
    }

    /// The pieces the hand has to do with: those of the room, or those about the farm.
    pub fn laid_out(&self) -> &Vec<Placed> {
        if self.at_home() {
            &self.home.placed
        } else {
            &self.decor.placed
        }
    }

    pub(crate) fn laid_out_mut(&mut self) -> &mut Vec<Placed> {
        if self.at_home() {
            &mut self.home.placed
        } else {
            &mut self.decor.placed
        }
    }

    /// The ground the hand is over.
    pub(crate) fn ground(&self) -> Globe {
        if self.at_home() {
            INDOORS
        } else {
            self.globe()
        }
    }

    /// Whether a piece may stand in the room here with its first cell at a place.
    pub(crate) fn has_room_inside(
        &self,
        piece: Piece,
        turn: u8,
        cell: (u8, u8),
    ) -> Result<(), No> {
        let r = foot_of(piece, turn);
        let at = vec2(cell.0 as f32, cell.1 as f32) * CELL + r;
        if self.home.placed.len() >= FULL {
            return Err(No::Many);
        }
        if at.x - r.x < LEFT || at.x + r.x > RIGHT || at.y - r.y < BACK || at.y + r.y > FRONT {
            return Err(No::Wall);
        }
        let flat = piece.flat();
        for p in &self.home.placed {
            if p.piece.flat() != flat {
                continue;
            }
            let (e, q) = (p.at(INDOORS) - at, p.half());
            if e.x.abs() < r.x + q.x - 1.0 && e.y.abs() < r.y + q.y - 1.0 {
                return Err(No::Taken);
            }
        }
        if flat {
            return Ok(());
        }
        // the bed, the box, and the way in
        let room = crate::rooms::home_room();
        let stands = room.pieces.iter().map(|&(p, at)| (at, p.foot()));
        for (there, foot) in stands {
            let e = there + vec2(0.0, -4.0) - at;
            if meets(e, r, foot) {
                return Err(No::Furniture);
            }
        }
        for (there, foot) in [(MAT, vec2(46.0, 40.0)), (room.spot, vec2(20.0, 16.0))] {
            if meets(there - at, r, foot) {
                return Err(No::Door);
            }
        }
        Ok(())
    }

    /// What A would touch in the room: a lamp, or something that does something. There is a
    /// bed to lie down on, so nobody sits.
    pub(crate) fn to_touch_inside(&self, from: Vec2) -> Option<usize> {
        let far = |p: &Placed| {
            let (e, r) = (p.at(INDOORS) - from, p.half());
            vec2((e.x.abs() - r.x).max(0.0), (e.y.abs() - r.y).max(0.0)).length()
        };
        let all = self.home.placed.iter().enumerate();
        all.filter(|(_, p)| matches!(p.piece.card().touch, Some(Use::Light | Use::Play(_))))
            .map(|(i, p)| (far(p), i))
            .filter(|(far, _)| *far < 30.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    pub(crate) fn touch_inside(&mut self, i: usize, events: &mut Vec<Event>) {
        let Some(p) = self.home.placed.get_mut(i) else {
            return;
        };
        p.touched = 0.0;
        if p.piece.card().touch == Some(Use::Light) {
            p.on = !p.on;
        }
        // heard as if it were right here
        events.push(Event::Touched {
            piece: p.piece,
            on: p.on,
            x: self.cam.x,
            y: self.cam.y,
        });
    }

    pub(crate) fn tick_home(&mut self) {
        for p in &mut self.home.placed {
            p.since = (p.since + DT).min(crate::looks::LONG);
            p.touched = (p.touched + DT).min(crate::looks::LONG);
        }
    }
}
