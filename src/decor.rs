//! Decorations: what each piece is, how it is come by, where it may stand, and what stands
//! where. `decorate.rs` is the hand that places them, `decor_art.rs` draws them.
//!
//! Nothing here is ever in anybody's way. No piece is solid: whoever walks hops over the low
//! ones, and the tall ones lean aside, as all things made of rubber hose can. No robot, no
//! chore and no crop reads where a piece stands, and nothing here draws from `World::rng`, so a
//! farm grows the same with or without them.

use crate::looks::LONG;
use crate::planet::*;
use crate::rooms::doorstep;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Pieces stand on cells of half a tile, which meet over every edge as the tiles do.
pub const CELL: f32 = T / 2.0;
const ACROSS: i32 = (W / CELL) as i32;
const DOWN: i32 = (H / CELL) as i32;

/// Add a new one at the end, and never take one away: saves hold them by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Piece {
    Picket,
    Gate,
    Pavers,
    FlowerBox,
    Bench,
    Lantern,
    Barrow,
    StrawFriend,
}

/// Pieces that look well together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Set {
    Farmyard,
}

impl Set {
    pub const ALL: [Set; 1] = [Set::Farmyard];
    pub fn name(self) -> &'static str {
        match self {
            Set::Farmyard => "Farmyard",
        }
    }
    pub fn pieces(self) -> impl Iterator<Item = Piece> {
        Piece::ALL.into_iter().filter(move |p| p.card().set == self)
    }
}

/// How a piece is got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    Cogs(u32),
}

/// What it does as somebody walks into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Body {
    /// Lies on the ground, and other pieces may stand on it.
    Flat,
    /// Walkers hop over it, this high.
    Low(f32),
    /// It leans out of their way.
    Tall,
}

/// What A does beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// On or off, and it stays so.
    Light,
    /// Somewhere to sit.
    Seat,
    /// It does something for a moment, in these words.
    Play(&'static str),
}

/// Everything there is to know of a piece. To add one, add its name to `Piece` and to
/// `Piece::ALL`, a card here and its drawing in `decor_art.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub set: Set,
    pub name: &'static str,
    /// How many come for the cost.
    pub pack: u32,
    pub cost: Cost,
    /// The cells it covers, across and down, seen from the front.
    pub foot: (u8, u8),
    /// How tall it is drawn.
    pub tall: f32,
    pub body: Body,
    pub touch: Option<Use>,
    /// It joins the next one of its kind: a fence, a path.
    pub joins: bool,
    /// How many ways it can stand: 1, 2 with its mirror, or 4 with its back and sides.
    pub turns: u8,
    /// The cells it covers turned to the side, if they are others.
    pub side: Option<(u8, u8)>,
    /// It comes in every paint.
    pub paints: bool,
}

const PLAIN: Card = Card {
    set: Set::Farmyard,
    name: "",
    pack: 1,
    cost: Cost::Cogs(1),
    foot: (1, 1),
    tall: 40.0,
    body: Body::Tall,
    touch: None,
    joins: false,
    turns: 1,
    side: None,
    paints: false,
};

impl Piece {
    pub const ALL: [Piece; 8] = [
        Piece::Picket,
        Piece::Gate,
        Piece::Pavers,
        Piece::FlowerBox,
        Piece::Bench,
        Piece::Lantern,
        Piece::Barrow,
        Piece::StrawFriend,
    ];

    pub fn card(self) -> Card {
        let farm = Card {
            set: Set::Farmyard,
            ..PLAIN
        };
        match self {
            Piece::Picket => Card {
                name: "Picket fence",
                pack: 6,
                cost: Cost::Cogs(3),
                foot: (2, 1),
                tall: 36.0,
                body: Body::Low(30.0),
                joins: true,
                paints: true,
                ..farm
            },
            Piece::Gate => Card {
                name: "Garden gate",
                cost: Cost::Cogs(3),
                foot: (2, 1),
                tall: 44.0,
                body: Body::Tall,
                turns: 2,
                side: Some((1, 2)),
                paints: true,
                ..farm
            },
            Piece::Pavers => Card {
                name: "Paving",
                pack: 6,
                cost: Cost::Cogs(2),
                foot: (2, 2),
                tall: 8.0,
                body: Body::Flat,
                joins: true,
                ..farm
            },
            Piece::FlowerBox => Card {
                name: "Flower box",
                cost: Cost::Cogs(4),
                foot: (2, 1),
                tall: 46.0,
                body: Body::Low(26.0),
                paints: true,
                ..farm
            },
            Piece::Bench => Card {
                name: "Garden bench",
                cost: Cost::Cogs(6),
                foot: (3, 1),
                tall: 42.0,
                body: Body::Low(20.0),
                touch: Some(Use::Seat),
                turns: 4,
                side: Some((1, 2)),
                paints: true,
                ..farm
            },
            Piece::Lantern => Card {
                name: "Lantern post",
                cost: Cost::Cogs(6),
                tall: 92.0,
                touch: Some(Use::Light),
                turns: 2,
                paints: true,
                ..farm
            },
            Piece::Barrow => Card {
                name: "Blossom barrow",
                cost: Cost::Cogs(7),
                foot: (3, 1),
                tall: 52.0,
                body: Body::Low(24.0),
                turns: 2,
                paints: true,
                ..farm
            },
            Piece::StrawFriend => Card {
                name: "Straw friend",
                cost: Cost::Cogs(8),
                tall: 96.0,
                touch: Some(Use::Play("Shake hands")),
                paints: true,
                ..farm
            },
        }
    }

    /// The cells it covers as it stands.
    pub fn foot(self, turn: u8) -> (u8, u8) {
        let card = self.card();
        card.side.filter(|_| turn % 2 == 1).unwrap_or(card.foot)
    }

    pub fn flat(self) -> bool {
        self.card().body == Body::Flat
    }
}

/// How many paints there are: a piece's own, and five more.
pub const PAINTS: u8 = 6;

/// A piece somewhere on the planet.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    pub piece: Piece,
    /// The first of its cells, left and up.
    pub cell: (u8, u8),
    /// 0 the front; of 2, 1 is its mirror; of 4, 1 looks left, 2 away, 3 right.
    pub turn: u8,
    pub paint: u8,
    /// A light that is lit.
    pub on: bool,
    /// For the eye alone: seconds since it was set down, and since it was last touched.
    pub since: f32,
    pub touched: f32,
}

impl Placed {
    /// The middle of its foot.
    pub fn at(&self, wrap: Wrap) -> Vec2 {
        wrap.norm(middle(self.piece, self.turn, self.cell))
    }

    /// How far its foot reaches from its middle.
    pub fn half(&self) -> Vec2 {
        half(self.piece, self.turn)
    }
}

fn half(piece: Piece, turn: u8) -> Vec2 {
    let (w, h) = piece.foot(turn);
    vec2(w as f32, h as f32) * (CELL / 2.0)
}

fn middle(piece: Piece, turn: u8, cell: (u8, u8)) -> Vec2 {
    vec2(cell.0 as f32, cell.1 as f32) * CELL + half(piece, turn)
}

/// The cell a piece begins at when its middle is as near as can be to a place.
pub fn cell_for(wrap: Wrap, piece: Piece, turn: u8, at: Vec2) -> (u8, u8) {
    let corner = (at - half(piece, turn)) * (1.0 / CELL);
    cell_at(wrap, corner.x.round() as i32, corner.y.round() as i32)
}

/// The same cell on the one real map.
pub fn cell_at(wrap: Wrap, across: i32, down: i32) -> (u8, u8) {
    let turns = down.div_euclid(DOWN);
    let shift = if wrap == Wrap::Hexagon { ACROSS / 2 } else { 0 };
    (
        (across - turns * shift).rem_euclid(ACROSS) as u8,
        down.rem_euclid(DOWN) as u8,
    )
}

/// Why a piece cannot stand somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum No {
    Taken,
    Soil,
    Water,
    Built,
    /// Somebody goes in and out here, or works here.
    Way,
    Lost,
    Tractor,
    /// There are as many on this planet as there can be.
    Many,
}

impl No {
    pub fn says(self) -> &'static str {
        match self {
            No::Taken => "Something stands here",
            No::Soil => "Crops grow here",
            No::Water => "Too wet",
            No::Built => "No room here",
            No::Way => "Keep the way clear",
            No::Lost => "Something lies here",
            No::Tractor => "The tractor is in the way",
            No::Many => "This planet is full of things",
        }
    }
}

/// The most pieces on one planet.
pub const MOST: usize = 300;

/// All the pieces there are: those put away, and those that stand about here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decor {
    /// How many of each are put away, one for each of `Piece::ALL`.
    pub store: Vec<u32>,
    /// How many of each there ever were. Store and planet always add up to it: nothing is
    /// ever lost.
    pub got: Vec<u32>,
    pub placed: Vec<Placed>,
    /// The first box has come.
    pub begun: bool,
}

impl Default for Decor {
    fn default() -> Decor {
        Decor {
            store: vec![0; Piece::ALL.len()],
            got: vec![0; Piece::ALL.len()],
            placed: Vec::new(),
            begun: false,
        }
    }
}

impl Decor {
    pub fn stored(&self, piece: Piece) -> u32 {
        self.store[piece as usize]
    }

    pub(crate) fn add(&mut self, piece: Piece, n: u32) {
        self.store[piece as usize] += n;
        self.got[piece as usize] += n;
    }

    /// Everything that stands about goes into the box again.
    pub(crate) fn pack_up(&mut self) {
        for placed in std::mem::take(&mut self.placed) {
            self.store[placed.piece as usize] += 1;
        }
    }
}

/// What is in the first box.
const FIRST_BOX: [(Piece, u32); 5] = [
    (Piece::Picket, 6),
    (Piece::Pavers, 6),
    (Piece::FlowerBox, 2),
    (Piece::Bench, 1),
    (Piece::Lantern, 1),
];

/// How near the edge of a round thing a box comes: below 1 they touch.
fn meets(e: Vec2, half: Vec2, r: Vec2) -> bool {
    let near = vec2(
        (e.x.abs() - half.x).max(0.0) / r.x,
        (e.y.abs() - half.y).max(0.0) / r.y,
    );
    near.length() < 1.0
}

impl World {
    /// Whether a piece may stand with its first cell here.
    pub fn fits(&self, piece: Piece, turn: u8, cell: (u8, u8)) -> Result<(), No> {
        let wrap = self.tuning.wrap;
        let at = wrap.norm(middle(piece, turn, cell));
        let r = half(piece, turn);
        let flat = piece.flat();
        if self.decor.placed.len() >= MOST {
            return Err(No::Many);
        }
        for other in &self.decor.placed {
            if other.piece.flat() != flat {
                continue;
            }
            let (e, q) = (wrap.delta(at, other.at(wrap)), other.half());
            if e.x.abs() < r.x + q.x - 1.0 && e.y.abs() < r.y + q.y - 1.0 {
                return Err(No::Taken);
            }
        }
        let map = self.map();
        // the beds, with the ground between their rows, which the robots work from
        for field in map.fields {
            let half = vec2(COLS as f32 * T / 2.0 + 4.0, ROW_PITCH + 24.0);
            let middle = field + vec2((COLS as f32 - 1.0) * T / 2.0, ROW_PITCH + 2.0);
            let e = wrap.delta(at, middle);
            if e.x.abs() < r.x + half.x && e.y.abs() < r.y + half.y {
                return Err(No::Soil);
            }
        }
        let row = wrap.delta(at, vec2(at.x, RING_Y + 2.0));
        if row.x.abs() < 1.0 && row.y.abs() < r.y + 25.0 {
            return Err(No::Soil);
        }
        for (pond, size) in map.ponds {
            if meets(wrap.delta(at, pond), r, size + vec2(14.0, 14.0)) {
                return Err(No::Water);
            }
        }
        for (block, size) in map.blocks() {
            if meets(wrap.delta(at, block), r, size) {
                return Err(No::Built);
            }
        }
        if flat {
            return Ok(());
        }
        // ways in and out, and where hands reach
        if self
            .ways_in()
            .iter()
            .any(|&(way, size)| meets(wrap.delta(at, way), r, size))
        {
            return Err(No::Way);
        }
        if meets(wrap.delta(at, self.tractor.pos), r, vec2(52.0, 16.0)) {
            return Err(No::Tractor);
        }
        if let Some((ask, places)) = self.finds()
            && places.iter().enumerate().any(|(i, &lost)| {
                self.town.told(ask).got & (1 << i) == 0
                    && meets(wrap.delta(at, lost), r, vec2(20.0, 20.0))
            })
        {
            return Err(No::Lost);
        }
        Ok(())
    }

    /// Where somebody has to see what they go to: doors, hatches, the hopper, the crates.
    fn ways_in(&self) -> Vec<(Vec2, Vec2)> {
        let map = self.map();
        let door = vec2(30.0, 34.0);
        let mut out = vec![
            (DOOR + vec2(0.0, 22.0), vec2(40.0, 30.0)),
            (HOPPER + vec2(6.0, 18.0), vec2(34.0, 24.0)),
            (
                crate::town::hatch(self.planet) + vec2(0.0, 10.0),
                vec2(40.0, 20.0),
            ),
        ];
        out.extend(
            map.crates
                .iter()
                .map(|&at| (at + vec2(0.0, 10.0), vec2(40.0, 20.0))),
        );
        out.extend(
            map.houses
                .iter()
                .map(|&(house, at)| (doorstep(house, at) + vec2(0.0, 16.0), door)),
        );
        if let Some(cave) = self.mouth() {
            out.push((cave + vec2(0.0, 16.0), vec2(60.0, 34.0)));
        }
        if self.planet == 0 {
            out.push((crate::STALL, vec2(60.0, 24.0)));
            out.push((crate::BOARD, vec2(46.0, 24.0)));
        }
        out
    }

    /// The piece at a place, by its number: one that stands before one that lies.
    pub fn piece_at(&self, at: Vec2) -> Option<usize> {
        let wrap = self.tuning.wrap;
        let covers = |p: &Placed| {
            let (e, r) = (wrap.delta(p.at(wrap), at), p.half());
            e.x.abs() <= r.x && e.y.abs() <= r.y
        };
        let placed = &self.decor.placed;
        placed
            .iter()
            .position(|p| !p.piece.flat() && covers(p))
            .or_else(|| placed.iter().position(covers))
    }

    /// Sets a piece down out of the box, if it fits and there is one.
    pub fn put(
        &mut self,
        piece: Piece,
        turn: u8,
        paint: u8,
        cell: (u8, u8),
        events: &mut Vec<Event>,
    ) -> Result<(), No> {
        if self.decor.stored(piece) == 0 {
            return Err(No::Many);
        }
        self.fits(piece, turn, cell)?;
        self.decor.store[piece as usize] -= 1;
        let placed = Placed {
            piece,
            cell,
            turn,
            paint,
            on: piece.card().touch == Some(Use::Light),
            since: 0.0,
            touched: LONG,
        };
        self.decor.placed.push(placed);
        let at = placed.at(self.tuning.wrap);
        events.push(Event::SetDown {
            piece,
            x: at.x,
            y: at.y,
        });
        Ok(())
    }

    /// Takes a piece up and into the box.
    pub fn take_up(&mut self, i: usize, events: &mut Vec<Event>) -> Placed {
        let placed = self.decor.placed.remove(i);
        self.decor.store[placed.piece as usize] += 1;
        let at = placed.at(self.tuning.wrap);
        events.push(Event::TakenUp {
            piece: placed.piece,
            x: at.x,
            y: at.y,
        });
        placed
    }

    /// Hands the farmer some pieces, as a gift: they are put away, and the news tells of it.
    pub fn give_pieces(&mut self, piece: Piece, n: u32, events: &mut Vec<Event>) {
        self.decor.add(piece, n);
        events.push(Event::GotPiece { piece, n });
    }

    /// Whether what a pack costs is there.
    pub fn can_buy(&self, piece: Piece) -> bool {
        match piece.card().cost {
            Cost::Cogs(n) => self.town.cogs >= n,
        }
    }

    pub(crate) fn buy_pack(&mut self, piece: Piece, events: &mut Vec<Event>) -> bool {
        if !self.can_buy(piece) {
            events.push(Event::Refused);
            return false;
        }
        let card = piece.card();
        match card.cost {
            Cost::Cogs(n) => self.town.cogs -= n,
        }
        self.decor.add(piece, card.pack);
        events.push(Event::BoughtPiece { piece });
        true
    }

    /// The first box comes once there is something of a farm.
    pub(crate) fn step_decor(&mut self, events: &mut Vec<Event>) {
        for p in &mut self.decor.placed {
            p.since = (p.since + DT).min(LONG);
            p.touched = (p.touched + DT).min(LONG);
        }
        if !self.decor.begun
            && self.planet == 0
            && self.cargo[0] + self.cargo[1] >= self.tuning.box_at
            // no other news goes unread for it
            && self.news.is_none()
        {
            self.decor.begun = true;
            for (piece, n) in FIRST_BOX {
                self.decor.add(piece, n);
            }
            events.push(Event::FirstBox);
        }
    }

    /// The nearest piece in reach that does something when it is touched.
    pub(crate) fn to_touch(&self, from: Vec2) -> Option<usize> {
        let wrap = self.tuning.wrap;
        self.decor
            .placed
            .iter()
            .enumerate()
            .filter(|(_, p)| p.piece.card().touch.is_some())
            .map(|(i, p)| {
                let (e, r) = (wrap.delta(p.at(wrap), from), p.half());
                let far = vec2((e.x.abs() - r.x).max(0.0), (e.y.abs() - r.y).max(0.0));
                (far.length(), i)
            })
            .filter(|(far, _)| *far < 26.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    pub(crate) fn touch(&mut self, i: usize, events: &mut Vec<Event>) {
        let wrap = self.tuning.wrap;
        let Some(p) = self.decor.placed.get_mut(i) else {
            return;
        };
        p.touched = 0.0;
        if p.piece.card().touch == Some(Use::Light) {
            p.on = !p.on;
        }
        let (piece, at, on) = (p.piece, p.at(wrap), p.on);
        events.push(Event::Touched {
            piece,
            on,
            x: at.x,
            y: at.y,
        });
    }

    /// How high whoever walks at a place is over the ground: up and over the low pieces.
    pub fn hop(&self, at: Vec2) -> f32 {
        let wrap = self.tuning.wrap;
        let mut high: f32 = 0.0;
        for p in &self.decor.placed {
            let Body::Low(tall) = p.piece.card().body else {
                continue;
            };
            let (e, r) = (wrap.delta(p.at(wrap), at), p.half());
            let far = vec2(
                (e.x.abs() - r.x).max(0.0),
                (e.y.abs() - r.y * 0.5).max(0.0) * 1.2,
            )
            .length();
            if far < HOP {
                high = high.max(tall * crate::pen::ease(1.0 - far / HOP));
            }
        }
        high
    }

    /// Every piece that stands about, and the middle of its foot: what a neighbor may look at,
    /// sit on or talk of. A piece's `card()` has its name, its set and what it does.
    pub fn pieces(&self) -> impl Iterator<Item = (&Placed, Vec2)> + '_ {
        let wrap = self.tuning.wrap;
        self.decor.placed.iter().map(move |p| (p, p.at(wrap)))
    }

    /// Those within reach of a place, the nearest first.
    pub fn pieces_near(&self, at: Vec2, reach: f32) -> Vec<(&Placed, Vec2)> {
        let far = |p: Vec2| self.tuning.wrap.distance(at, p);
        let mut out: Vec<_> = self.pieces().filter(|(_, p)| far(*p) < reach).collect();
        out.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        out
    }

    pub(crate) fn check_decor(&self) -> Result<(), String> {
        let d = &self.decor;
        if d.store.len() != Piece::ALL.len() || d.got.len() != Piece::ALL.len() {
            return Err(format!("{} kinds of pieces put away", d.store.len()));
        }
        for piece in Piece::ALL {
            let out = d.placed.iter().filter(|p| p.piece == piece).count() as u32;
            let (store, got) = (d.store[piece as usize], d.got[piece as usize]);
            if store + out != got {
                return Err(format!(
                    "{store} of {piece:?} put away and {out} out are not {got}"
                ));
            }
        }
        for p in &d.placed {
            let (x, y) = (p.cell.0 as i32, p.cell.1 as i32);
            if x >= ACROSS || y >= DOWN || p.turn >= p.piece.card().turns || p.paint >= PAINTS {
                return Err(format!("{p:?} stands nowhere"));
            }
        }
        Ok(())
    }
}

/// How far before a low piece a walker leaves the ground.
const HOP: f32 = 24.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_meet_over_every_edge() {
        for wrap in [Wrap::Hexagon, Wrap::Square] {
            for (x, y) in [(0, -1), (-1, 5), (64, 0), (3, 56), (70, -57), (20, 57)] {
                let cell = cell_at(wrap, x, y);
                let there = wrap.norm(vec2(x as f32 + 0.5, y as f32 + 0.5) * CELL);
                let here = vec2(cell.0 as f32 + 0.5, cell.1 as f32 + 0.5) * CELL;
                assert!((there - here).length() < 0.01, "{x},{y} is {cell:?}");
            }
        }
    }

    #[test]
    fn the_cards_are_in_order() {
        for (i, piece) in Piece::ALL.into_iter().enumerate() {
            assert_eq!(piece as usize, i);
            let card = piece.card();
            assert!(!card.name.is_empty() && card.pack > 0);
            assert!([1, 2, 4].contains(&card.turns));
            assert!(
                Set::ALL.iter().any(|set| set.pieces().any(|p| p == piece)),
                "{piece:?} is in no set"
            );
        }
        for set in Set::ALL {
            assert!(
                set.pieces().count() <= 8,
                "{} overflows its tray",
                set.name()
            );
        }
    }
}
