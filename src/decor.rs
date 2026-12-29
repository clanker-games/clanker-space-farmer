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
use crate::{Ask, Event, Facing, Ore, Stage, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// Pieces stand on cells of half a tile, which meet over every edge as the tiles do.
pub const CELL: f32 = T / 2.0;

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
    StarFence,
    StarPath,
    MoonLamp,
    MoonSeat,
    Telescope,
    Fountain,
    Orrery,
    StarBowl,
    PipeFence,
    CogPath,
    TinLamp,
    Spinner,
    Stove,
    Gramophone,
    Stool,
    GardenBot,
    ToothFence,
    GlowPath,
    ShardLamp,
    Brazier,
    GlowCaps,
    CurlSpring,
    GeodeSeat,
    Gong,
    CandyFence,
    Checkers,
    FlagPole,
    Parasol,
    Balloons,
    Popcorn,
    Striker,
    Carousel,
    GoldPlow,
    PieStand,
    StoneGrump,
    Weathervane,
    Kite,
    LittleRocket,
}

/// Pieces that look well together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Set {
    Farmyard,
    Stargazer,
    Tinworks,
    Cavern,
    Fairground,
    Keepsakes,
}

impl Set {
    pub const ALL: [Set; 6] = [
        Set::Farmyard,
        Set::Stargazer,
        Set::Tinworks,
        Set::Cavern,
        Set::Fairground,
        Set::Keepsakes,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Set::Farmyard => "Farmyard",
            Set::Stargazer => "Stargazer",
            Set::Tinworks => "Tinworks",
            Set::Cavern => "Cavern",
            Set::Fairground => "Fairground",
            Set::Keepsakes => "Keepsakes",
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
    /// So much of what was carried out of the caves. What it does for the robots stays.
    Ore(Ore, u32),
    /// Never sold: it comes for something done, in these words.
    Earned(&'static str),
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

/// Everything there is to know of a piece. To add one, add its name to `Piece`, a card to
/// `CARDS` and to `Piece::ALL` in the same place, and its drawing in `decor_art.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub piece: Piece,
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
    piece: Piece::Picket,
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

pub static CARDS: [Card; 46] = [
    // Farmyard
    Card {
        piece: Piece::Picket,
        set: Set::Farmyard,
        name: "Picket fence",
        pack: 6,
        cost: Cost::Cogs(3),
        foot: (2, 1),
        tall: 36.0,
        body: Body::Low(30.0),
        joins: true,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Gate,
        set: Set::Farmyard,
        name: "Garden gate",
        cost: Cost::Cogs(3),
        foot: (2, 1),
        tall: 44.0,
        turns: 2,
        // as deep as leaves it in line with the fence before it and behind it
        side: Some((2, 3)),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Pavers,
        set: Set::Farmyard,
        name: "Paving",
        pack: 6,
        cost: Cost::Cogs(2),
        foot: (2, 2),
        tall: 8.0,
        body: Body::Flat,
        joins: true,
        ..PLAIN
    },
    Card {
        piece: Piece::FlowerBox,
        set: Set::Farmyard,
        name: "Flower box",
        cost: Cost::Cogs(4),
        foot: (2, 1),
        tall: 46.0,
        body: Body::Low(26.0),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Bench,
        set: Set::Farmyard,
        name: "Garden bench",
        cost: Cost::Cogs(6),
        foot: (3, 1),
        tall: 42.0,
        body: Body::Low(20.0),
        touch: Some(Use::Seat),
        turns: 4,
        side: Some((1, 2)),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Lantern,
        set: Set::Farmyard,
        name: "Lantern post",
        cost: Cost::Cogs(6),
        tall: 92.0,
        touch: Some(Use::Light),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Barrow,
        set: Set::Farmyard,
        name: "Blossom barrow",
        cost: Cost::Cogs(7),
        foot: (3, 1),
        tall: 52.0,
        body: Body::Low(24.0),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::StrawFriend,
        set: Set::Farmyard,
        name: "Straw friend",
        cost: Cost::Cogs(8),
        tall: 96.0,
        touch: Some(Use::Play("Shake hands")),
        paints: true,
        ..PLAIN
    },
    // Stargazer
    Card {
        piece: Piece::StarFence,
        set: Set::Stargazer,
        name: "Star fence",
        pack: 6,
        cost: Cost::Cogs(4),
        foot: (2, 1),
        tall: 44.0,
        body: Body::Low(28.0),
        joins: true,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::StarPath,
        set: Set::Stargazer,
        name: "Night path",
        pack: 6,
        cost: Cost::Cogs(3),
        foot: (2, 2),
        tall: 8.0,
        body: Body::Flat,
        joins: true,
        ..PLAIN
    },
    Card {
        piece: Piece::MoonLamp,
        set: Set::Stargazer,
        name: "Moon lamp",
        cost: Cost::Cogs(8),
        tall: 104.0,
        touch: Some(Use::Light),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::MoonSeat,
        set: Set::Stargazer,
        name: "Moon seat",
        cost: Cost::Cogs(12),
        foot: (3, 1),
        tall: 72.0,
        body: Body::Low(16.0),
        touch: Some(Use::Seat),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Telescope,
        set: Set::Stargazer,
        name: "Telescope",
        cost: Cost::Cogs(10),
        foot: (2, 1),
        tall: 66.0,
        touch: Some(Use::Play("Look at the stars")),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Fountain,
        set: Set::Stargazer,
        name: "Comet fountain",
        cost: Cost::Cogs(18),
        foot: (4, 2),
        tall: 92.0,
        body: Body::Low(18.0),
        touch: Some(Use::Play("Splash about")),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Orrery,
        set: Set::Stargazer,
        name: "Little planets",
        cost: Cost::Cogs(14),
        foot: (2, 1),
        tall: 96.0,
        touch: Some(Use::Play("Spin the planets")),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::StarBowl,
        set: Set::Stargazer,
        name: "Star bowl",
        cost: Cost::Cogs(4),
        tall: 44.0,
        body: Body::Low(20.0),
        paints: true,
        ..PLAIN
    },
    // Tinworks
    Card {
        piece: Piece::PipeFence,
        set: Set::Tinworks,
        name: "Pipe fence",
        pack: 6,
        cost: Cost::Cogs(4),
        foot: (2, 1),
        tall: 38.0,
        body: Body::Low(28.0),
        joins: true,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::CogPath,
        set: Set::Tinworks,
        name: "Cog plates",
        pack: 6,
        cost: Cost::Cogs(3),
        foot: (2, 2),
        tall: 8.0,
        body: Body::Flat,
        joins: true,
        ..PLAIN
    },
    Card {
        piece: Piece::TinLamp,
        set: Set::Tinworks,
        name: "Lamp head",
        cost: Cost::Cogs(7),
        tall: 88.0,
        touch: Some(Use::Light),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Spinner,
        set: Set::Tinworks,
        name: "Tin flower",
        cost: Cost::Cogs(4),
        tall: 78.0,
        touch: Some(Use::Play("Give it a spin")),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Stove,
        set: Set::Tinworks,
        name: "Kettle stove",
        cost: Cost::Cogs(9),
        foot: (2, 1),
        tall: 76.0,
        touch: Some(Use::Play("Put the kettle on")),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Gramophone,
        set: Set::Tinworks,
        name: "Gramophone",
        cost: Cost::Cogs(12),
        foot: (2, 1),
        tall: 78.0,
        touch: Some(Use::Play("Play a tune")),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Stool,
        set: Set::Tinworks,
        name: "Spring stool",
        cost: Cost::Cogs(5),
        tall: 30.0,
        body: Body::Low(24.0),
        touch: Some(Use::Seat),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::GardenBot,
        set: Set::Tinworks,
        name: "Garden bot",
        cost: Cost::Cogs(9),
        tall: 60.0,
        touch: Some(Use::Play("Say hello")),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    // Cavern
    Card {
        piece: Piece::ToothFence,
        set: Set::Cavern,
        name: "Stone teeth",
        pack: 6,
        cost: Cost::Ore(Ore::Shard, 3),
        foot: (2, 1),
        tall: 38.0,
        body: Body::Low(26.0),
        joins: true,
        ..PLAIN
    },
    Card {
        piece: Piece::GlowPath,
        set: Set::Cavern,
        name: "Glowing path",
        pack: 6,
        cost: Cost::Ore(Ore::Shard, 3),
        foot: (2, 2),
        tall: 8.0,
        body: Body::Flat,
        joins: true,
        ..PLAIN
    },
    Card {
        piece: Piece::ShardLamp,
        set: Set::Cavern,
        name: "Shard lamp",
        cost: Cost::Ore(Ore::Shard, 5),
        tall: 66.0,
        touch: Some(Use::Light),
        ..PLAIN
    },
    Card {
        piece: Piece::Brazier,
        set: Set::Cavern,
        name: "Ember bowl",
        cost: Cost::Ore(Ore::Ember, 5),
        tall: 58.0,
        touch: Some(Use::Light),
        ..PLAIN
    },
    Card {
        piece: Piece::GlowCaps,
        set: Set::Cavern,
        name: "Glow caps",
        cost: Cost::Ore(Ore::Ember, 3),
        foot: (2, 1),
        tall: 62.0,
        touch: Some(Use::Play("Tickle them")),
        ..PLAIN
    },
    Card {
        piece: Piece::CurlSpring,
        set: Set::Cavern,
        name: "Curly spring",
        cost: Cost::Ore(Ore::Curl, 3),
        tall: 72.0,
        touch: Some(Use::Play("Give it a push")),
        ..PLAIN
    },
    Card {
        piece: Piece::GeodeSeat,
        set: Set::Cavern,
        name: "Geode seat",
        cost: Cost::Ore(Ore::Curl, 5),
        foot: (2, 1),
        tall: 50.0,
        body: Body::Low(18.0),
        touch: Some(Use::Seat),
        ..PLAIN
    },
    Card {
        piece: Piece::Gong,
        set: Set::Cavern,
        name: "Crystal gong",
        cost: Cost::Ore(Ore::Shard, 8),
        foot: (2, 1),
        tall: 84.0,
        touch: Some(Use::Play("Strike the gong")),
        ..PLAIN
    },
    // Fairground
    Card {
        piece: Piece::CandyFence,
        set: Set::Fairground,
        name: "Ribbon fence",
        pack: 6,
        cost: Cost::Cogs(4),
        foot: (2, 1),
        tall: 38.0,
        body: Body::Low(28.0),
        joins: true,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Checkers,
        set: Set::Fairground,
        name: "Dance floor",
        pack: 6,
        cost: Cost::Cogs(3),
        foot: (2, 2),
        tall: 8.0,
        body: Body::Flat,
        joins: true,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::FlagPole,
        set: Set::Fairground,
        name: "Flag pole",
        pack: 2,
        cost: Cost::Cogs(5),
        tall: 104.0,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Parasol,
        set: Set::Fairground,
        name: "Tea table",
        cost: Cost::Cogs(11),
        foot: (3, 2),
        tall: 100.0,
        body: Body::Low(26.0),
        touch: Some(Use::Play("Pour some tea")),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Balloons,
        set: Set::Fairground,
        name: "Balloons",
        cost: Cost::Cogs(5),
        tall: 112.0,
        touch: Some(Use::Play("Boop a balloon")),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Popcorn,
        set: Set::Fairground,
        name: "Popcorn cart",
        cost: Cost::Cogs(14),
        foot: (3, 1),
        tall: 86.0,
        touch: Some(Use::Play("Pop some corn")),
        turns: 2,
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Striker,
        set: Set::Fairground,
        name: "Strong hammer",
        cost: Cost::Cogs(16),
        foot: (2, 1),
        tall: 136.0,
        touch: Some(Use::Play("Swing the hammer")),
        paints: true,
        ..PLAIN
    },
    Card {
        piece: Piece::Carousel,
        set: Set::Fairground,
        name: "Crop carousel",
        cost: Cost::Cogs(20),
        foot: (4, 2),
        tall: 112.0,
        body: Body::Low(12.0),
        touch: Some(Use::Play("Set it turning")),
        paints: true,
        ..PLAIN
    },
    // Keepsakes
    Card {
        piece: Piece::GoldPlow,
        set: Set::Keepsakes,
        name: "Golden plow",
        cost: Cost::Earned("Plow all the way round"),
        foot: (2, 1),
        tall: 52.0,
        turns: 2,
        ..PLAIN
    },
    Card {
        piece: Piece::PieStand,
        set: Set::Keepsakes,
        name: "The street's pie",
        cost: Cost::Earned("Bake pie for the whole street"),
        tall: 62.0,
        touch: Some(Use::Play("Smell the pie")),
        ..PLAIN
    },
    Card {
        piece: Piece::StoneGrump,
        set: Set::Keepsakes,
        name: "Old Grump",
        cost: Cost::Earned("Clear the cave"),
        foot: (2, 1),
        tall: 84.0,
        touch: Some(Use::Play("Poke him")),
        ..PLAIN
    },
    Card {
        piece: Piece::Weathervane,
        set: Set::Keepsakes,
        name: "Robot vane",
        cost: Cost::Earned("Give all four robots an order"),
        tall: 118.0,
        touch: Some(Use::Play("Send it round")),
        ..PLAIN
    },
    Card {
        piece: Piece::Kite,
        set: Set::Keepsakes,
        name: "Blip's kite",
        cost: Cost::Earned("Be a friend to Blip"),
        tall: 138.0,
        touch: Some(Use::Play("Tug the string")),
        turns: 2,
        ..PLAIN
    },
    Card {
        piece: Piece::LittleRocket,
        set: Set::Keepsakes,
        name: "Little rocket",
        cost: Cost::Earned("Fly to another planet"),
        tall: 76.0,
        touch: Some(Use::Play("Count down")),
        ..PLAIN
    },
];

impl Piece {
    pub const ALL: [Piece; 46] = [
        Piece::Picket,
        Piece::Gate,
        Piece::Pavers,
        Piece::FlowerBox,
        Piece::Bench,
        Piece::Lantern,
        Piece::Barrow,
        Piece::StrawFriend,
        Piece::StarFence,
        Piece::StarPath,
        Piece::MoonLamp,
        Piece::MoonSeat,
        Piece::Telescope,
        Piece::Fountain,
        Piece::Orrery,
        Piece::StarBowl,
        Piece::PipeFence,
        Piece::CogPath,
        Piece::TinLamp,
        Piece::Spinner,
        Piece::Stove,
        Piece::Gramophone,
        Piece::Stool,
        Piece::GardenBot,
        Piece::ToothFence,
        Piece::GlowPath,
        Piece::ShardLamp,
        Piece::Brazier,
        Piece::GlowCaps,
        Piece::CurlSpring,
        Piece::GeodeSeat,
        Piece::Gong,
        Piece::CandyFence,
        Piece::Checkers,
        Piece::FlagPole,
        Piece::Parasol,
        Piece::Balloons,
        Piece::Popcorn,
        Piece::Striker,
        Piece::Carousel,
        Piece::GoldPlow,
        Piece::PieStand,
        Piece::StoneGrump,
        Piece::Weathervane,
        Piece::Kite,
        Piece::LittleRocket,
    ];

    pub fn card(self) -> &'static Card {
        &CARDS[self as usize]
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

/// The farmer on a seat. For the eye alone: `farmer.pos` stays where they were, so getting up
/// never leaves them anywhere they could not walk.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rest {
    pub at: Vec2,
    pub facing: Facing,
    pub high: f32,
    /// Off as they get up.
    pub held: bool,
    /// How far down they are, 0 to 1.
    pub down: f32,
}

impl Placed {
    /// Where whoever comes from `from` sits on it: the ground under the seat, the way they look
    /// and how high it is. None if it is no seat.
    pub fn seat(&self, wrap: Globe, from: Vec2) -> Option<(Vec2, Facing, f32)> {
        if self.piece.card().touch != Some(Use::Seat) {
            return None;
        }
        let (at, half) = (self.at(wrap), self.half());
        let e = wrap.delta(at, from);
        // a bench has room to either side
        let along = |e: f32, half: f32| {
            let room = (half - 24.0).max(0.0);
            e.clamp(-room, room)
        };
        let bench = self.piece == Piece::Bench;
        let facing = match self.turn {
            1 if bench => Facing::Left,
            2 if bench => Facing::Up,
            3 if bench => Facing::Right,
            _ => Facing::Down,
        };
        let (off, high) = match self.piece {
            Piece::Bench if self.turn % 2 == 1 => (vec2(0.0, along(e.y, half.y)), 20.0),
            Piece::Bench => (vec2(along(e.x, half.x), 0.0), 20.0),
            Piece::MoonSeat => (vec2(0.0, 0.0), 17.0),
            Piece::Stool => (vec2(0.0, 0.0), 24.0),
            _ => (vec2(0.0, 0.0), 15.0),
        };
        Some((wrap.norm(at + off), facing, high))
    }

    /// Where on the ground the light of a lit lamp falls, and how far. None from anything dark.
    pub fn light(&self, wrap: Globe) -> Option<(Vec2, f32)> {
        if !self.on {
            return None;
        }
        // what hangs from an arm lights the ground under it
        let arm = match self.piece {
            Piece::Lantern => 17.0,
            Piece::MoonLamp => 8.0,
            _ => 0.0,
        };
        let x = if self.turn == 1 { -arm } else { arm };
        Some((wrap.norm(self.at(wrap) + vec2(x, 2.0)), 92.0))
    }

    /// The middle of its foot.
    pub fn at(&self, wrap: Globe) -> Vec2 {
        wrap.norm(middle(self.piece, self.turn, self.cell))
    }

    /// How far its foot reaches from its middle.
    pub fn half(&self) -> Vec2 {
        half(self.piece, self.turn)
    }
}

/// How far a piece reaches from its middle.
pub(crate) fn foot_of(piece: Piece, turn: u8) -> Vec2 {
    half(piece, turn)
}

fn half(piece: Piece, turn: u8) -> Vec2 {
    let (w, h) = piece.foot(turn);
    vec2(w as f32, h as f32) * (CELL / 2.0)
}

fn middle(piece: Piece, turn: u8, cell: (u8, u8)) -> Vec2 {
    vec2(cell.0 as f32, cell.1 as f32) * CELL + half(piece, turn)
}

/// The cell a piece begins at when its middle is as near as can be to a place.
pub fn cell_for(wrap: Globe, piece: Piece, turn: u8, at: Vec2) -> (u8, u8) {
    let corner = (at - half(piece, turn)) * (1.0 / CELL);
    cell_at(wrap, corner.x.round() as i32, corner.y.round() as i32)
}

/// How many cells a planet has across and down. A save tells one in two bytes, so no planet
/// is wider than 128 tiles.
fn cells(wrap: Globe) -> (i32, i32) {
    ((wrap.w / CELL) as i32, (wrap.h / CELL) as i32)
}

/// The same cell on the one real map.
pub fn cell_at(wrap: Globe, across: i32, down: i32) -> (u8, u8) {
    let (wide, high) = cells(wrap);
    let turns = down.div_euclid(high);
    let shift = if wrap.wrap == Wrap::Hexagon {
        wide / 2
    } else {
        0
    };
    (
        (across - turns * shift).rem_euclid(wide) as u8,
        down.rem_euclid(high) as u8,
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
    /// One screen would hold more than can be drawn in good time.
    Crowd,
    /// In the farmer's room: over its edge, on its furniture, or before its door.
    Wall,
    Furniture,
    Door,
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
            No::Crowd => "Too crowded here",
            No::Wall => "That is the wall",
            No::Furniture => "Something stands here",
            No::Door => "Keep the way clear",
        }
    }
}

/// How much there is to draw of a piece, in shapes, by its place in `Piece::ALL`. A test counts
/// them again.
pub static HEFT: [u16; 46] = [
    12, 25, 8, 36, 22, 28, 48, 86, 8, 7, 27, 13, 25, 47, 35, 22, 26, 9, 32, 33, 40, 31, 9, 58, 13,
    7, 34, 26, 46, 18, 21, 32, 16, 4, 18, 41, 48, 64, 46, 148, 23, 25, 44, 30, 32, 56,
];

/// The most shapes of pieces on one screen: a frame of them takes about two thirds as long as
/// the farm without any.
pub const CROWD: u32 = 2000;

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
    /// Ore given for pieces, of each kind.
    pub spent: [u32; 3],
}

impl Default for Decor {
    fn default() -> Decor {
        Decor {
            store: vec![0; Piece::ALL.len()],
            got: vec![0; Piece::ALL.len()],
            placed: Vec::new(),
            begun: false,
            spent: [0; 3],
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
pub(crate) fn meets(e: Vec2, half: Vec2, r: Vec2) -> bool {
    let near = vec2(
        (e.x.abs() - half.x).max(0.0) / r.x,
        (e.y.abs() - half.y).max(0.0) / r.y,
    );
    near.length() < 1.0
}

impl World {
    /// Whether a piece may stand with its first cell here.
    pub(crate) fn has_room(&self, piece: Piece, turn: u8, cell: (u8, u8)) -> Result<(), No> {
        let wrap = self.globe();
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
        let mut heft = u32::from(HEFT[piece as usize]);
        for other in &self.decor.placed {
            let e = wrap.delta(at, other.at(wrap));
            if e.x.abs() < 640.0 && e.y.abs() < 360.0 {
                heft += u32::from(HEFT[other.piece as usize]);
            }
        }
        if heft > CROWD {
            return Err(No::Crowd);
        }
        let map = self.map();
        // the beds, with the ground between their rows, which the robots work from
        for &field in map.beds() {
            let half = vec2(COLS as f32 * T / 2.0 + 4.0, ROW_PITCH + 24.0);
            let middle = field + vec2((COLS as f32 - 1.0) * T / 2.0, ROW_PITCH + 2.0);
            let e = wrap.delta(at, middle);
            if e.x.abs() < r.x + half.x && e.y.abs() < r.y + half.y {
                return Err(No::Soil);
            }
        }
        let row = wrap.delta(at, vec2(at.x, RING_Y + 2.0));
        if map.has_beds() && row.x.abs() < 1.0 && row.y.abs() < r.y + 25.0 {
            return Err(No::Soil);
        }
        if self.on_own_soil(at, r + vec2(T / 2.0 + 2.0, 27.0)) {
            return Err(No::Soil);
        }
        for &(pond, size) in map.ponds {
            if meets(wrap.delta(at, pond), r, size + vec2(14.0, 14.0)) {
                return Err(No::Water);
            }
        }
        for &(block, size) in map.blocks() {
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
        Ok(())
    }

    /// Whether a piece may be put down there now: where there is room, and nothing is parked or
    /// lies about.
    pub fn fits(&self, piece: Piece, turn: u8, cell: (u8, u8)) -> Result<(), No> {
        if self.at_home() {
            return self.has_room_inside(piece, turn, cell);
        }
        self.has_room(piece, turn, cell)?;
        if piece.flat() {
            return Ok(());
        }
        let wrap = self.globe();
        let at = wrap.norm(middle(piece, turn, cell));
        let r = half(piece, turn);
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
        if self
            .lying()
            .iter()
            .any(|&(_, find)| meets(wrap.delta(at, find), r, vec2(20.0, 20.0)))
        {
            return Err(No::Lost);
        }
        Ok(())
    }

    /// Where somebody has to see what they go to: doors, hatches, the hopper, the crates.
    pub(crate) fn ways_in(&self) -> Vec<(Vec2, Vec2)> {
        let map = self.map();
        let door = vec2(30.0, 34.0);
        let mut out = vec![
            (DOOR + vec2(0.0, 22.0), vec2(40.0, 30.0)),
            (HOPPER + vec2(6.0, 18.0), vec2(34.0, 24.0)),
        ];
        out.extend(map.hatch.map(|at| (at + vec2(0.0, 10.0), vec2(40.0, 20.0))));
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
        if let Some(table) = self.table() {
            out.push((table + vec2(0.0, 18.0), vec2(54.0, 24.0)));
        }
        out.push((self.forge_at() + vec2(0.0, 18.0), vec2(66.0, 26.0)));
        // where the pans lie, once there is somebody to mend them
        out.extend(self.mender().map(|_| (self.pans_at(), vec2(18.0, 12.0))));
        out.extend(self.stall().map(|at| (at, vec2(60.0, 24.0))));
        out.extend(self.board().map(|at| (at, vec2(46.0, 24.0))));
        // the letters, and where everybody comes together of an evening
        out.push((crate::MAILBOX + vec2(0.0, 14.0), vec2(30.0, 22.0)));
        out.push((self.square() + vec2(0.0, 6.0), vec2(150.0, 62.0)));
        let (pond, r) = map.picnic();
        out.push((pond + vec2(0.0, r.y + 40.0), vec2(150.0, 32.0)));
        let secret = crate::SECRET[crate::nth(self.planet)];
        out.push((secret + vec2(-46.0, 26.0), vec2(134.0, 54.0)));
        out
    }

    /// Whether a piece stands where something is to lie, or too near to see it by.
    pub(crate) fn stands_on(&self, at: Vec2) -> bool {
        let wrap = self.globe();
        self.decor.placed.iter().any(|p| {
            !p.piece.flat() && meets(wrap.delta(p.at(wrap), at), p.half(), vec2(20.0, 20.0))
        })
    }

    /// The piece at a place, by its number: one that stands before one that lies.
    pub fn piece_at(&self, at: Vec2) -> Option<usize> {
        let wrap = self.ground();
        let covers = |p: &Placed| {
            let (e, r) = (wrap.delta(p.at(wrap), at), p.half());
            e.x.abs() <= r.x && e.y.abs() <= r.y
        };
        let placed = self.laid_out();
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
        self.laid_out_mut().push(placed);
        let at = placed.at(self.ground());
        events.push(Event::SetDown {
            piece,
            x: at.x,
            y: at.y,
        });
        Ok(())
    }

    /// Takes a piece up and into the box.
    pub fn take_up(&mut self, i: usize, events: &mut Vec<Event>) -> Placed {
        let placed = self.laid_out_mut().remove(i);
        self.decor.store[placed.piece as usize] += 1;
        let at = placed.at(self.ground());
        events.push(Event::TakenUp {
            piece: placed.piece,
            x: at.x,
            y: at.y,
        });
        self.stand_up();
        placed
    }

    /// Hands the farmer some pieces, as a gift: they are put away, and the news tells of it.
    pub fn give_pieces(&mut self, piece: Piece, n: u32, events: &mut Vec<Event>) {
        self.decor.add(piece, n);
        events.push(Event::GotPiece { piece, n });
    }

    /// How much of an ore is there to spend. What was carried out goes on counting for the
    /// robots when it is spent.
    pub fn ore_left(&self, ore: Ore) -> u32 {
        self.mine.ore[ore as usize].saturating_sub(self.decor.spent[ore as usize])
    }

    /// Whether what a pack costs is there.
    pub fn can_buy(&self, piece: Piece) -> bool {
        match piece.card().cost {
            Cost::Cogs(n) => self.town.cogs >= n,
            Cost::Ore(ore, n) => self.ore_left(ore) >= n,
            Cost::Earned(_) => false,
        }
    }

    pub fn buy_pack(&mut self, piece: Piece, events: &mut Vec<Event>) -> bool {
        if !self.can_buy(piece) {
            events.push(Event::Refused);
            return false;
        }
        let card = piece.card();
        match card.cost {
            Cost::Cogs(n) => self.town.cogs -= n,
            Cost::Ore(ore, n) => self.decor.spent[ore as usize] += n,
            Cost::Earned(_) => return false,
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
            && (self.planet > 0 || self.cargo.sum() >= self.tuning.box_at)
            // no other news goes unread for it
            && self.news.is_none()
        {
            self.decor.begun = true;
            for (piece, n) in FIRST_BOX {
                self.decor.add(piece, n);
            }
            events.push(Event::FirstBox);
        }
        // a keepsake for each thing done, one at a time so each has its news
        if self.decor.begun
            && self.news.is_none()
            && let Some(piece) = Set::Keepsakes
                .pieces()
                .find(|&p| self.decor.got[p as usize] == 0 && self.earned(p))
        {
            self.give_pieces(piece, 1, events);
        }
    }

    /// Whether what a keepsake is for is done. A test on how things stand, so none can be
    /// missed.
    pub fn earned(&self, piece: Piece) -> bool {
        match piece {
            Piece::GoldPlow => self.round > 0,
            Piece::PieStand => self.street_is_glad(),
            Piece::StoneGrump => self.mine.cleared,
            Piece::Weathervane => {
                self.everybody().count() >= 4 && self.everybody().all(|r| r.ordered)
            }
            Piece::Kite => self.town.told(Ask::Friend).stage == Stage::Done,
            Piece::LittleRocket => self.planet > 0 || !self.away.is_empty(),
            _ => false,
        }
    }

    /// The nearest piece in reach that does something when it is touched.
    pub(crate) fn to_touch(&self, from: Vec2) -> Option<usize> {
        let wrap = self.globe();
        self.decor
            .placed
            .iter()
            .enumerate()
            .filter(|(_, p)| match p.piece.card().touch {
                Some(Use::Seat) => self.free_seat(p, from).is_some(),
                touch => touch.is_some(),
            })
            .map(|(i, p)| {
                let (e, r) = (wrap.delta(p.at(wrap), from), p.half());
                let far = vec2((e.x.abs() - r.x).max(0.0), (e.y.abs() - r.y).max(0.0));
                (far.length(), i)
            })
            .filter(|(far, _)| *far < 32.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }

    pub(crate) fn touch(&mut self, i: usize, events: &mut Vec<Event>) {
        let wrap = self.globe();
        let Some(p) = self.decor.placed.get_mut(i) else {
            return;
        };
        p.touched = 0.0;
        if p.piece.card().touch == Some(Use::Light) {
            p.on = !p.on;
        }
        let (piece, at, on) = (p.piece, p.at(wrap), p.on);
        self.sit(i);
        events.push(Event::Touched {
            piece,
            on,
            x: at.x,
            y: at.y,
        });
    }

    /// Where the farmer would sit on a piece, beside whoever sits there already.
    fn free_seat(&self, it: &Placed, from: Vec2) -> Option<(Vec2, Facing, f32)> {
        let wrap = self.globe();
        [Vec2::ZERO, vec2(-200.0, 0.0), vec2(200.0, 0.0)]
            .into_iter()
            .filter_map(|off| it.seat(wrap, from + off))
            .find(|&(at, ..)| !self.is_sat_on(at))
    }

    /// Down on a seat, or up again.
    pub(crate) fn sit(&mut self, i: usize) {
        let Some(it) = self.decor.placed.get(i) else {
            return;
        };
        if let Some((at, facing, high)) = self.free_seat(it, self.farmer.pos) {
            self.farmer.facing = facing;
            self.farmer.begin(crate::farmer_art::Act::Sit);
            self.rest = Some(Rest {
                at,
                facing,
                high,
                held: true,
                down: 0.0,
            });
        }
    }

    pub fn sits(&self) -> bool {
        self.rest.is_some_and(|r| r.held)
    }

    pub(crate) fn get_up(&mut self) {
        if let Some(rest) = &mut self.rest {
            rest.held = false;
            self.farmer.begin(crate::farmer_art::Act::None);
        }
    }

    pub(crate) fn step_rest(&mut self) {
        if let Some(r) = &mut self.rest {
            r.down = (r.down + if r.held { DT * 5.0 } else { -DT * 7.0 }).min(1.0);
            if r.down <= 0.0 {
                self.rest = None;
            }
        }
    }

    /// How high whoever walks at a place is over the ground: up and over the low pieces.
    pub fn hop(&self, at: Vec2) -> f32 {
        let wrap = self.globe();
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
        let wrap = self.globe();
        self.decor.placed.iter().map(move |p| (p, p.at(wrap)))
    }

    /// Those within reach of a place, the nearest first.
    pub fn pieces_near(&self, at: Vec2, reach: f32) -> Vec<(&Placed, Vec2)> {
        let far = |p: Vec2| self.globe().distance(at, p);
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
            let here = d.placed.iter().chain(&self.home.placed).map(|p| p.piece);
            let there = self.away.iter().flat_map(crate::Left::pieces);
            let out = here.chain(there).filter(|&p| p == piece).count() as u32;
            let (store, got) = (d.store[piece as usize], d.got[piece as usize]);
            if store + out != got {
                return Err(format!(
                    "{store} of {piece:?} put away and {out} out are not {got}"
                ));
            }
        }
        let (wide, high) = cells(self.globe());
        for p in &d.placed {
            let (x, y) = (p.cell.0 as i32, p.cell.1 as i32);
            if x >= wide || y >= high || p.turn >= p.piece.card().turns || p.paint >= PAINTS {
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
        for wrap in [Wrap::Hexagon, Wrap::Square].map(|w| Globe::new(w, (32, 28))) {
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
            assert_eq!(card.piece, piece);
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

    /// A piece costs what `HEFT` says.
    #[test]
    fn hefts_are_what_is_drawn() {
        use crate::decor_art::{About, Joins, flat_top, flat_under, piece};
        let count = |kind: Piece| {
            let mut most = 0;
            for turn in 0..kind.card().turns {
                for touched in [0.4, 1.0, LONG] {
                    let it = Placed {
                        piece: kind,
                        cell: (0, 0),
                        turn,
                        paint: 0,
                        on: true,
                        since: LONG,
                        touched,
                    };
                    let mut d = DrawList::default();
                    let mut p = crate::pen::Pen::new(&mut d, 3.0);
                    // in the middle, as what is off the picture is not drawn
                    p.at(640.0, 480.0, 0.0, 1.0, 1.0, |p| {
                        if kind.flat() {
                            for pass in 0..2 {
                                flat_under(p, &it, &Joins::NONE, pass);
                            }
                            flat_top(p, &it, &Joins::NONE);
                        } else {
                            piece(p, &it, &About::default());
                        }
                    });
                    most = most.max(d.len());
                }
            }
            most as u16
        };
        let counted: Vec<u16> = Piece::ALL.into_iter().map(count).collect();
        for (piece, n) in Piece::ALL.into_iter().zip(counted) {
            let says = HEFT[piece as usize];
            assert!(
                says.abs_diff(n) <= 6 + n / 5,
                "{piece:?} is {n}, not {says}"
            );
        }
    }
}
