//! What a robot of the farmer's own is made of: a body, a way to move and a tool. The body sets
//! how much it carries, the way to move how it gets about, and the tool its chore. Every number
//! is under `# Robots built from parts` in tuning.toml.

use crate::Tuning;
use crate::robot_art::Kind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    Thimble,
    Tin,
    Barrel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mover {
    Legs,
    Wheel,
    Spring,
    Balloon,
}

impl Body {
    pub const ALL: [Body; 3] = [Body::Thimble, Body::Tin, Body::Barrel];
}

impl Mover {
    pub const ALL: [Mover; 4] = [Mover::Legs, Mover::Wheel, Mover::Spring, Mover::Balloon];
}

/// How many colors a body comes in.
pub const COATS: u8 = 6;

/// What one of the farmer's robots is made of. Its tool is its `Kind`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Make {
    pub body: Body,
    pub mover: Mover,
    pub coat: u8,
    pub name: u8,
    /// How clean its weld is, 0 to 1: a clean one lasts longer.
    pub clean: f32,
    /// How well its metal belly, feet and grip fit, 0 for one it has not got: `irons.rs`.
    #[serde(default)]
    pub irons: [f32; 3],
}

const NAMES: [&str; 24] = [
    "Biscuit", "Rivet", "Dot", "Pickle", "Otto", "Fizz", "Mabel", "Clank", "Socks", "Hinge",
    "Yoyo", "Gus", "Tuppence", "Lugnut", "Ivy", "Wobble", "Kip", "Jangle", "Nibs", "Vim", "Ulla",
    "Quill", "Zip", "Bolt",
];

/// So many names there are.
pub const NAMED: u8 = NAMES.len() as u8;

/// The name behind a number.
pub fn called(name: u8) -> &'static str {
    NAMES[name as usize % NAMES.len()]
}

impl Make {
    pub fn name(&self) -> &'static str {
        called(self.name)
    }
}

/// Anything there is a drawer for at the bench.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Body(Body),
    Mover(Mover),
    Tool(Kind),
}

/// How many kinds of part there are.
pub const PARTS: usize = 13;

impl Part {
    pub const ALL: [Part; PARTS] = [
        Part::Body(Body::Thimble),
        Part::Body(Body::Tin),
        Part::Body(Body::Barrel),
        Part::Mover(Mover::Legs),
        Part::Mover(Mover::Wheel),
        Part::Mover(Mover::Spring),
        Part::Mover(Mover::Balloon),
        Part::Tool(Kind::Waterer),
        Part::Tool(Kind::Picker),
        Part::Tool(Kind::Planter),
        Part::Tool(Kind::Hauler),
        Part::Tool(Kind::Oiler),
        Part::Tool(Kind::Mender),
    ];

    /// Its place in `ALL`, in the drawers and in the prices.
    pub fn index(self) -> usize {
        match self {
            Part::Body(body) => body as usize,
            Part::Mover(mover) => 3 + mover as usize,
            Part::Tool(kind) => 7 + kind as usize,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Body(Body::Thimble) => "Thimble",
            Part::Body(Body::Tin) => "Tin",
            Part::Body(Body::Barrel) => "Barrel",
            Part::Mover(Mover::Legs) => "Hose legs",
            Part::Mover(Mover::Wheel) => "Wheel",
            Part::Mover(Mover::Spring) => "Spring",
            Part::Mover(Mover::Balloon) => "Balloon",
            Part::Tool(Kind::Waterer) => "Spout",
            Part::Tool(Kind::Picker) => "Gloves",
            Part::Tool(Kind::Planter) => "Seed drill",
            Part::Tool(Kind::Hauler) => "Crate hooks",
            Part::Tool(Kind::Oiler) => "Oil can",
            Part::Tool(Kind::Mender) => "Torch",
        }
    }

    /// What it does for a robot, in a line.
    pub fn does(self, k: &Tuning, with: Kind) -> String {
        match self {
            Part::Body(body) => {
                let n = k.body_room(body, with);
                let holds = match with {
                    Kind::Waterer => format!("waters {n} tiles before it runs dry"),
                    Kind::Picker => format!("carries {n} crops at a time"),
                    Kind::Planter if n == 1 => "plants one tile at a time".into(),
                    Kind::Planter => format!("plants up to {n} tiles at once"),
                    Kind::Hauler => format!("carries {n} crops at a time"),
                    Kind::Oiler => format!("oils {n} robots before it needs more"),
                    Kind::Mender => format!("does {n} welds before it needs more rods"),
                };
                match body {
                    Body::Thimble => format!("Small and quick on its feet. It {holds}."),
                    Body::Tin => format!("A bit of everything. It {holds}."),
                    Body::Barrel => format!("Big and slow, and it {holds}."),
                }
            }
            Part::Mover(mover) => match mover {
                Mover::Legs => "Goes anywhere at the same pace, and needs the least oil.",
                Mover::Wheel => "Fast over open ground, and slow in the beds.",
                Mover::Spring => "Takes its time getting there, and is quick at its job.",
                Mover::Balloon => "Straight over everything, and slow at its job.",
            }
            .into(),
            Part::Tool(kind) => match kind {
                Kind::Waterer => "It waters what it is told to.",
                Kind::Picker => "It picks into a crate.",
                Kind::Planter => "It plants empty tiles.",
                Kind::Hauler => "It takes crates to the rocket.",
                Kind::Oiler => "It oils the other robots, so you don't have to.",
                Kind::Mender => "It welds, as well as you do.",
            }
            .into(),
        }
    }
}

impl Tuning {
    /// How much a body holds for a chore: tiles of water, crops, tiles sown at a time, robots
    /// oiled, or welds.
    pub fn body_room(&self, body: Body, kind: Kind) -> u32 {
        let of = match kind {
            Kind::Planter => self.body_sows,
            Kind::Oiler => self.body_oils,
            Kind::Mender => self.body_rods,
            _ => self.body_carries,
        };
        of[body as usize]
    }

    pub fn price_of(&self, part: Part) -> u32 {
        self.part_prices[part.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_has_its_own_place() {
        for (i, part) in Part::ALL.into_iter().enumerate() {
            assert_eq!(part.index(), i, "{part:?}");
        }
        for (i, name) in NAMES.iter().enumerate() {
            assert!(!NAMES[..i].contains(name), "{name} twice");
        }
    }
}
