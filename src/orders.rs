//! A robot's order: a sentence with blanks. What, where from and where to are shared by the
//! robots that need them; the last blank is each kind's own choice.

use crate::crop_art::Crop;
use crate::robot_art::Kind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Melons,
    Berries,
    Either,
}

impl What {
    pub const ALL: [What; 3] = [What::Melons, What::Berries, What::Either];
    pub fn takes(self, crop: Crop) -> bool {
        match self {
            What::Melons => crop == Crop::Melon,
            What::Berries => crop == Crop::Berry,
            What::Either => true,
        }
    }
}

/// 0 the north field, 1 the south field, 2 the long row, 3 every field.
pub const EVERY: u8 = 3;
const FIELDS: [&str; 4] = [
    "the north field",
    "the south field",
    "the long row",
    "every field",
];

/// The robots' order, whatever their kind: each reads the parts its sentence names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub what: What,
    pub field: u8,
    pub pond: u8,
    pub crate_: u8,
    /// Its kind's own choice, false for the first way.
    pub own: bool,
    /// The hauler's way: with the wind, always east.
    pub wind: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blank {
    What,
    Field,
    Pond,
    Crate,
    Own,
    Wind,
}

/// A bit of an order's sentence.
#[derive(Clone, Debug, PartialEq)]
pub enum Bit {
    Say(&'static str),
    Fill(Blank, &'static str),
}

impl Order {
    /// What a robot is offered to begin with.
    pub fn first(kind: Kind) -> Order {
        let what = if kind == Kind::Planter {
            What::Melons
        } else {
            What::Either
        };
        Order {
            what,
            field: 0,
            pond: 0,
            crate_: 0,
            own: false,
            wind: false,
        }
    }

    pub fn in_field(&self, field: usize) -> bool {
        self.field == EVERY || self.field as usize == field
    }

    pub fn blanks(kind: Kind) -> &'static [Blank] {
        match kind {
            Kind::Waterer => &[Blank::Field, Blank::Pond, Blank::Own],
            Kind::Picker => &[Blank::What, Blank::Field, Blank::Crate, Blank::Own],
            Kind::Planter => &[Blank::What, Blank::Field, Blank::Own],
            Kind::Hauler => &[Blank::What, Blank::Crate, Blank::Own, Blank::Wind],
        }
    }

    fn words(&self, kind: Kind, blank: Blank) -> &'static str {
        match blank {
            Blank::What => match self.what {
                What::Melons => "gold melons",
                What::Berries => "droopberries",
                What::Either => {
                    if kind == Kind::Picker {
                        "whatever is ripe"
                    } else {
                        "whatever is there"
                    }
                }
            },
            Blank::Field => FIELDS[self.field as usize % 4],
            Blank::Pond => ["the star pond", "the little pond"][self.pond as usize % 2],
            Blank::Crate => ["the red crate", "the blue crate"][self.crate_ as usize % 2],
            Blank::Wind => ["the shortest way", "with the wind"][self.wind as usize],
            Blank::Own => match (kind, self.own) {
                (Kind::Waterer, false) => "driest first",
                (Kind::Waterer, true) => "row by row",
                (Kind::Picker, false) => "take everything",
                (Kind::Picker, true) => "leave some for seed",
                (Kind::Planter, false) => "in every row",
                (Kind::Planter, true) => "in every other row",
                (Kind::Hauler, false) => "right away",
                (Kind::Hauler, true) => "once ten are waiting",
            },
        }
    }

    /// The whole order, as it is read.
    pub fn sentence(&self, kind: Kind) -> Vec<Bit> {
        use Bit::{Fill, Say};
        let fill = |blank| Fill(blank, self.words(kind, blank));
        match kind {
            Kind::Waterer => {
                vec![
                    Say("Water"),
                    fill(Blank::Field),
                    Say("from"),
                    fill(Blank::Pond),
                    Say(","),
                    fill(Blank::Own),
                    Say("."),
                ]
            }
            Kind::Picker => vec![
                Say("Pick"),
                fill(Blank::What),
                Say("in"),
                fill(Blank::Field),
                Say("for"),
                fill(Blank::Crate),
                Say(","),
                Say("and"),
                fill(Blank::Own),
                Say("."),
            ],
            Kind::Planter => {
                let mut out = vec![
                    Say("Plant"),
                    fill(Blank::What),
                    Say("in"),
                    fill(Blank::Field),
                    Say(","),
                    fill(Blank::Own),
                    Say("."),
                ];
                if self.own {
                    out.pop();
                    out.extend([
                        Say(","),
                        Say(if self.what == What::Melons {
                            "with droopberries between."
                        } else {
                            "with gold melons between."
                        }),
                    ]);
                }
                out
            }
            Kind::Hauler => vec![
                Say("Carry"),
                fill(Blank::What),
                Say("from"),
                fill(Blank::Crate),
                Say("to the rocket"),
                Say(","),
                fill(Blank::Own),
                Say(","),
                Say("flying"),
                fill(Blank::Wind),
                Say("."),
            ],
        }
    }

    /// The next answer for a blank, or the one before.
    pub fn turn(&mut self, kind: Kind, blank: Blank, by: i32) {
        let next = |now: u8, n: i32| (i32::from(now) + by).rem_euclid(n) as u8;
        match blank {
            Blank::What => {
                // a planter plants one thing; the rest may take either
                let n = if kind == Kind::Planter { 2 } else { 3 };
                self.what = What::ALL[next(self.what as u8, n) as usize];
            }
            Blank::Field => self.field = next(self.field, 4),
            Blank::Pond => self.pond = next(self.pond, 2),
            Blank::Crate => self.crate_ = next(self.crate_, 2),
            Blank::Own => self.own = !self.own,
            Blank::Wind => self.wind = !self.wind,
        }
    }

    /// The crop a planter puts in a row.
    pub fn plants(&self, row: usize) -> Crop {
        let main = if self.what == What::Berries {
            Crop::Berry
        } else {
            Crop::Melon
        };
        if self.own && row % 2 == 1 {
            main.other()
        } else {
            main
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(order: &Order, kind: Kind) -> String {
        let mut out = String::new();
        for bit in order.sentence(kind) {
            let (Bit::Say(words) | Bit::Fill(_, words)) = bit;
            if !out.is_empty() && !words.starts_with([',', '.']) {
                out.push(' ');
            }
            out.push_str(words);
        }
        out
    }

    #[test]
    fn orders_read_as_sentences() {
        let mut planter = Order::first(Kind::Planter);
        assert_eq!(
            read(&planter, Kind::Planter),
            "Plant gold melons in the north field, in every row."
        );
        planter.turn(Kind::Planter, Blank::Own, 1);
        planter.turn(Kind::Planter, Blank::Field, -1);
        assert_eq!(
            read(&planter, Kind::Planter),
            "Plant gold melons in every field, in every other row, with droopberries between."
        );
        assert_eq!(
            read(&Order::first(Kind::Waterer), Kind::Waterer),
            "Water the north field from the star pond, driest first."
        );
        assert_eq!(
            read(&Order::first(Kind::Hauler), Kind::Hauler),
            "Carry whatever is there from the red crate to the rocket, right away, flying the shortest way."
        );
    }

    #[test]
    fn every_blank_turns_and_comes_back() {
        for kind in Kind::ALL {
            for &blank in Order::blanks(kind) {
                let first = Order::first(kind);
                let mut order = first;
                order.turn(kind, blank, 1);
                assert_ne!(order, first, "{kind:?} {blank:?}");
                order.turn(kind, blank, -1);
                assert_eq!(order, first, "{kind:?} {blank:?}");
            }
        }
    }
}
