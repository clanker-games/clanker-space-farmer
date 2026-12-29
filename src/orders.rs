//! A robot's order: a sentence with blanks. What, where from and where to are shared by the
//! robots that need them; the last blank is each kind's own choice.

use crate::crop_art::{CROPS, Crop};
use crate::lab::Quirks;
use crate::plots::FLAGS;
use crate::robot_art::Kind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    /// The first of the planet's crops: melons, or on the second planet bellvines.
    Melons,
    /// The second: droopberries, or pinkroots.
    Berries,
    Either,
    /// For the planter: the first crop from the seed mixed at the biology table, or the second.
    QuirkyMelons,
    QuirkyBerries,
    /// For who picks or hauls: whatever has no quirk.
    Plain,
    /// Where every crop grows, one of them by its name, and the same from the table's seed.
    Of(Crop),
    Quirky(Crop),
}

/// Whether these are the crops of the farmer's own planet, where all of them grow.
fn is_all(crops: &[Crop]) -> bool {
    crops.len() > 2
}

impl What {
    pub fn takes(self, crop: Crop, quirks: Quirks) -> bool {
        match self {
            What::Melons | What::QuirkyMelons => crop.index() == 0,
            What::Berries | What::QuirkyBerries => crop.index() == 1,
            What::Either => true,
            What::Plain => quirks.is_none(),
            What::Of(one) | What::Quirky(one) => crop == one,
        }
    }

    /// What a robot of a kind can be told, where there is quirky seed of these crops.
    fn all(kind: Kind, crops: &[Crop], quirky: [bool; CROPS]) -> Vec<What> {
        use What::*;
        if is_all(crops) {
            let mut out = vec![Either];
            for &crop in crops {
                out.push(Of(crop));
                if kind == Kind::Planter && quirky[crop as usize] {
                    out.push(Quirky(crop));
                }
            }
            if kind != Kind::Planter && quirky.contains(&true) {
                out.push(Plain);
            }
            return out;
        }
        let quirky = [quirky[crops[0] as usize], quirky[crops[1] as usize]];
        // a planter plants one thing; the rest may take either
        let (list, given): (&[What], [bool; 4]) = if kind == Kind::Planter {
            (
                &[Melons, QuirkyMelons, Berries, QuirkyBerries],
                [true, quirky[0], true, quirky[1]],
            )
        } else {
            (
                &[Melons, Berries, Either, Plain],
                [true, true, true, quirky[0] || quirky[1]],
            )
        };
        let given = list.iter().zip(given).filter(|(_, given)| *given);
        given.map(|(&what, _)| what).collect()
    }
}

/// 0 the north field, 1 the south field, 2 the long row, 3 every field, and from `OWN` on the
/// fields of the farmer's own, by their flags.
pub const EVERY: u8 = 3;
const FIELDS: [&str; 4 + FLAGS] = [
    "the north field",
    "the south field",
    "the long row",
    "every field",
    "the red field",
    "the blue field",
    "the yellow field",
    "the green field",
    "the purple field",
    "the white field",
    "the orange field",
    "the pink field",
    "the teal field",
    "the brown field",
    "the lime field",
    "the black field",
];

/// How a field is called: "the red field".
pub fn field_name(field: u8) -> &'static str {
    FIELDS[usize::from(field) % FIELDS.len()]
}

/// The fields an order can name where the farmer has these of their own, in the order a blank
/// turns through them. No planet but the farmer's own comes without the first three.
fn places(crops: &[Crop], own: &[u8]) -> impl Iterator<Item = u8> {
    let first = if is_all(crops) { 0 } else { EVERY };
    (0..first).chain(own.iter().copied())
}

const CRATES: [&str; 2] = ["the red crate", "the blue crate"];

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
    /// Where it goes on once the first place wants nothing: a field, or for the hauler a crate.
    /// None until the robots learn the word.
    #[serde(default)]
    pub then: Option<Then>,
    /// For who has the oil: only robots with this tool, or all of them.
    #[serde(default)]
    pub crew: Option<Kind>,
    /// "Only when": what has to be so before it begins. None until it has the chip for it.
    #[serde(default)]
    pub rule: Option<Rule>,
    /// For who has the torch: what it welds.
    #[serde(default)]
    pub mend: Mend,
}

/// What a robot with a torch sees to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mend {
    #[default]
    Whatever,
    Tractor,
    Robots,
    Pans,
}

impl Mend {
    pub const ALL: [Mend; 4] = [Mend::Whatever, Mend::Tractor, Mend::Robots, Mend::Pans];
}

/// What an order waits for. Any robot can be told most of these, and each kind has one of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    /// Whenever there is work: an order without a rule.
    #[default]
    Needed,
    RedCrate,
    BlueCrate,
    /// One crop is scarcer than the other in the store by the rocket.
    Rocket,
    Sky,
    /// The farmer is on another planet, or here.
    You,
    /// Where water comes from a tower.
    Tower,
    /// Its kind's own: the ground is dry, ten are ripe, ten tiles are bare, somebody creeps.
    Own,
}

/// A rule: what it looks at, and which of two ways that has to be, false for the first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub when: When,
    pub so: bool,
}

impl When {
    /// What a robot of a kind can be told to look at, on the planet where `crops` grow.
    fn all(kind: Kind, crops: &[Crop]) -> Vec<When> {
        use When::*;
        let (planet, all) = (crops[0].planet(), is_all(crops));
        let given = |when: &When| match when {
            // with ten kinds in the store none is the other
            Rocket if all => false,
            RedCrate | BlueCrate | Rocket => !matches!(kind, Kind::Oiler | Kind::Mender),
            Tower => kind == Kind::Waterer && planet == crate::planet::DRY as usize,
            // it never gets light there
            Sky => planet != crate::planet::DARK as usize,
            // a hauler has "once ten are waiting", and one with a torch when the tractor gets it
            Own => !matches!(kind, Kind::Hauler | Kind::Mender),
            Needed | You => true,
        };
        [Needed, RedCrate, BlueCrate, Rocket, Own, Tower, Sky, You]
            .into_iter()
            .filter(given)
            .collect()
    }

    /// Whether there are two ways to choose from.
    fn has_ways(self) -> bool {
        !matches!(self, When::Needed | When::Own)
    }
}

impl Rule {
    /// As it is read where these crops grow: an order can be taken along to where the tower or
    /// the night it names is not.
    pub fn read(self, kind: Kind, crops: &[Crop]) -> Rule {
        if When::all(kind, crops).contains(&self.when) {
            self
        } else {
            Rule::default()
        }
    }
}

/// What comes after the first job.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Then {
    Rest,
    /// A field, or for the hauler a crate, by its number.
    Go(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blank {
    What,
    Field,
    Pond,
    Crate,
    Own,
    Wind,
    Then,
    /// Whom to oil.
    Crew,
    /// What to weld.
    Mend,
    /// What its rule looks at, and which way that has to be.
    When,
    So,
}

/// What there is on a farm to choose from: the crops that grow there, for which of them there is
/// quirky seed, and the fields of the farmer's own.
#[derive(Clone, Copy, Debug)]
pub struct Here<'a> {
    pub crops: &'static [Crop],
    pub quirky: [bool; CROPS],
    pub own: &'a [u8],
}

/// What an order has to know of the robot it is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trade {
    pub kind: Kind,
    pub flies: bool,
    /// The farmer built it: it may carry more than ten, or less.
    pub built: bool,
}

/// One of the four that came with the rocket.
impl From<Kind> for Trade {
    fn from(kind: Kind) -> Trade {
        Trade {
            kind,
            flies: kind == Kind::Hauler,
            built: false,
        }
    }
}

/// A bit of an order's sentence. An extractor's has blanks of its own.
#[derive(Clone, Debug, PartialEq)]
pub enum Bit<B = Blank> {
    Say(&'static str),
    Fill(B, &'static str),
}

impl Order {
    /// The same where these crops grow, for whoever is told something there for the first time:
    /// what it names has to be there.
    pub fn suited(mut self, kind: Kind, crops: &[Crop]) -> Order {
        let named = matches!(self.what, What::Of(_) | What::Quirky(_));
        if is_all(crops) {
            if !named && self.what != What::Plain {
                self.what = What::Either;
            }
            if self.field < EVERY {
                self.field = EVERY;
            }
            let gone = |place: u8| kind != Kind::Hauler && place <= EVERY;
            if self.field == EVERY && kind != Kind::Hauler || self.next_place().is_some_and(gone) {
                self.then = self.then.map(|_| Then::Rest);
            }
        } else if named || self.what == What::Either && kind == Kind::Planter {
            self.what = Order::first(kind).what;
        }
        self
    }

    /// Its own field, or the one it goes on to.
    pub fn sees_to(&self, field: usize) -> bool {
        self.in_field(field) || self.next_place().is_some_and(|f| f as usize == field)
    }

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
            then: None,
            crew: None,
            rule: None,
            mend: Mend::Whatever,
        }
    }

    /// What a robot's second order is to begin with: its first one, at the next place.
    pub fn otherwise(&self, kind: Kind) -> Order {
        let mut next = *self;
        next.rule = self.rule.map(|_| Rule::default());
        next.then = self.then.map(|_| Then::Rest);
        next.own = false;
        match kind {
            Kind::Hauler => next.crate_ = 1 - self.crate_ % 2,
            Kind::Oiler => next.crew = None,
            Kind::Mender if self.mend == Mend::Pans => next.mend = Mend::Whatever,
            Kind::Mender => next.mend = Mend::Pans,
            _ if self.field > EVERY => next.field = 0,
            _ => next.field = (self.field + 1) % EVERY,
        }
        next
    }

    pub fn in_field(&self, field: usize) -> bool {
        self.field == EVERY || self.field as usize == field
    }

    /// The place it turns to once the first wants nothing.
    pub fn next_place(&self) -> Option<u8> {
        match self.then {
            Some(Then::Go(place)) => Some(place),
            _ => None,
        }
    }

    /// The blanks of its sentence, in the order they are read.
    pub fn blanks(&self, trade: impl Into<Trade>) -> Vec<Blank> {
        let trade = trade.into();
        let kind = trade.kind;
        let mut out = Order::all_blanks(trade).to_vec();
        if kind == Kind::Mender && !self.sees_to_the_tractor() {
            // its own choice is about the tractor
            out.retain(|&blank| blank != Blank::Own);
        }
        if kind == Kind::Planter && self.what == What::Either {
            out.retain(|&blank| blank != Blank::Own);
        }
        // after every field there is nowhere left to go
        let on = self.then.is_some() && (kind == Kind::Hauler || self.field != EVERY);
        if on && !matches!(kind, Kind::Oiler | Kind::Mender) {
            out.push(Blank::Then);
        }
        if let Some(rule) = self.rule {
            out.push(Blank::When);
            if rule.when.has_ways() {
                out.push(Blank::So);
            }
        }
        out
    }

    /// Of who has the torch: whether the tractor is any of its business.
    pub fn sees_to_the_tractor(&self) -> bool {
        matches!(self.mend, Mend::Whatever | Mend::Tractor)
    }

    fn all_blanks(trade: Trade) -> &'static [Blank] {
        match trade.kind {
            Kind::Oiler => &[Blank::Crew, Blank::Own],
            Kind::Mender => &[Blank::Mend, Blank::Own],
            Kind::Waterer => &[Blank::Field, Blank::Pond, Blank::Own],
            Kind::Picker => &[Blank::What, Blank::Field, Blank::Crate, Blank::Own],
            Kind::Planter => &[Blank::What, Blank::Field, Blank::Own],
            Kind::Hauler if trade.flies => &[Blank::What, Blank::Crate, Blank::Own, Blank::Wind],
            Kind::Hauler => &[Blank::What, Blank::Crate, Blank::Own],
        }
    }

    fn words(&self, trade: Trade, blank: Blank, crops: &[Crop]) -> &'static str {
        let kind = trade.kind;
        let rule = self.rule.unwrap_or_default();
        match blank {
            Blank::When => match rule.when {
                When::Needed => "it is needed",
                When::RedCrate => CRATES[0],
                When::BlueCrate => CRATES[1],
                When::Rocket => "the rocket",
                When::Sky => "it",
                When::You => "you",
                When::Tower => "the tower",
                When::Own => match kind {
                    Kind::Waterer => "the ground is bone dry",
                    Kind::Picker => "ten are ripe",
                    Kind::Oiler => "somebody can hardly walk",
                    _ => "ten tiles are bare",
                },
            },
            Blank::So => match (rule.when, rule.so) {
                (When::Rocket, so) => crops[usize::from(so)].plural(),
                (When::Sky, false) => "is dark",
                (When::Sky, true) => "is light",
                (When::You, false) => "are away",
                (When::You, true) => "are here",
                (_, false) => "is half empty",
                (_, true) => "is half full",
            },
            Blank::Crew => match self.crew {
                Some(Kind::Waterer) => "only waterers",
                Some(Kind::Picker) => "only pickers",
                Some(Kind::Planter) => "only planters",
                Some(Kind::Hauler) => "only haulers",
                _ => "whoever squeaks",
            },
            Blank::Mend => match self.mend {
                Mend::Whatever => "whatever needs it",
                Mend::Tractor => "only the tractor",
                Mend::Robots => "only robots",
                Mend::Pans => "only Burr's pans",
            },
            Blank::What => match self.what {
                What::Melons => crops[0].plural(),
                What::Berries => crops[1].plural(),
                What::QuirkyMelons => crops[0].quirky(),
                What::QuirkyBerries => crops[1].quirky(),
                What::Plain => "only what is plain",
                What::Of(crop) => crop.plural(),
                What::Quirky(crop) => crop.quirky(),
                What::Either if kind == Kind::Planter => "what suits the ground",
                What::Either => {
                    if kind == Kind::Picker {
                        "whatever is ripe"
                    } else {
                        "whatever is there"
                    }
                }
            },
            Blank::Field => field_name(self.field),
            Blank::Pond if crops[0].planet() == crate::planet::DRY as usize => {
                ["the well", "the tower"][self.pond as usize % 2]
            }
            Blank::Pond if crops[0].planet() == crate::planet::DARK as usize => {
                ["the moon pond", "the little pond"][self.pond as usize % 2]
            }
            Blank::Pond if crops.len() > 2 => {
                ["the nearest pond", "the pond by home"][self.pond as usize % 2]
            }
            Blank::Pond => ["the star pond", "the little pond"][self.pond as usize % 2],
            Blank::Crate => CRATES[self.crate_ as usize % 2],
            Blank::Then => match self.then {
                Some(Then::Go(place)) if kind == Kind::Hauler => CRATES[place as usize % 2],
                Some(Then::Go(place)) => field_name(place),
                _ => "rest",
            },
            Blank::Wind => ["the shortest way", "with the wind"][self.wind as usize],
            Blank::Own => match (kind, self.own) {
                (Kind::Waterer, false) => "driest first",
                (Kind::Waterer, true) => "row by row",
                (Kind::Picker, false) => "take everything",
                (Kind::Picker, true) => "leave some for seed",
                (Kind::Planter, false) => "in every row",
                (Kind::Planter, true) => "in every other row",
                (Kind::Hauler, false) => "right away",
                (Kind::Hauler, true) if trade.built => "once it's worth the trip",
                (Kind::Hauler, true) => "once ten are waiting",
                (Kind::Oiler, false) => "the most worn first",
                (Kind::Oiler, true) => "the nearest first",
                (Kind::Mender, false) => "once it cracks",
                (Kind::Mender, true) => "before it cracks",
            },
        }
    }

    /// The whole order, as it is read on the planet where `crops` grow.
    pub fn sentence(&self, trade: impl Into<Trade>, crops: &[Crop]) -> Vec<Bit> {
        use Bit::{Fill, Say};
        let trade = trade.into();
        let kind = trade.kind;
        let fill = |blank| Fill(blank, self.words(trade, blank, crops));
        let mut out = match kind {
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
                if self.what == What::Either {
                    // the two of that ground, a row each, whatever it was told of rows
                    out.truncate(out.len() - 3);
                    out.push(Say("."));
                } else if self.own {
                    out.pop();
                    out.extend([
                        Say(","),
                        Say("with"),
                        Say(self.plants(1, [crops[0], crops[1]]).plural()),
                        Say("between"),
                        Say("."),
                    ]);
                }
                out
            }
            Kind::Hauler => {
                let mut out = vec![
                    Say("Carry"),
                    fill(Blank::What),
                    Say("from"),
                    fill(Blank::Crate),
                    Say("to the rocket"),
                    Say(","),
                    fill(Blank::Own),
                ];
                if trade.flies {
                    out.extend([Say(","), Say("flying"), fill(Blank::Wind)]);
                }
                out.push(Say("."));
                out
            }
            Kind::Oiler => vec![
                Say("Oil"),
                fill(Blank::Crew),
                Say(","),
                fill(Blank::Own),
                Say("."),
            ],
            Kind::Mender => {
                let mut out = vec![Say("Weld"), fill(Blank::Mend)];
                match self.mend {
                    Mend::Whatever => {
                        out.extend([Say(","), Say("and the tractor"), fill(Blank::Own)])
                    }
                    Mend::Tractor => out.extend([Say(","), fill(Blank::Own)]),
                    Mend::Robots | Mend::Pans => {}
                }
                out.push(Say("."));
                out
            }
        };
        let blanks = self.blanks(trade);
        if blanks.contains(&Blank::Then) {
            out.pop();
            out.extend([Say(","), Say("then"), fill(Blank::Then), Say(".")]);
        }
        if let Some(rule) = self.rule {
            out.pop();
            out.extend([Say(","), Say("only when"), fill(Blank::When)]);
            if rule.when == When::Rocket {
                out.push(Say("is short of"));
            }
            if blanks.contains(&Blank::So) {
                out.push(fill(Blank::So));
            }
            out.push(Say("."));
        }
        out
    }

    /// The same as a robot's second order: what it does once the first wants nothing. A waterer
    /// is never done with a growing field, so it takes the two in turns, a canful each.
    pub fn second_sentence(&self, trade: impl Into<Trade>, crops: &[Crop]) -> Vec<Bit> {
        let trade = trade.into();
        let mut out = self.sentence(trade, crops);
        let (lead, verb) = match trade.kind {
            Kind::Waterer => ("With the next can, water", "Water"),
            Kind::Picker => ("Otherwise, pick", "Pick"),
            Kind::Planter => ("Otherwise, plant", "Plant"),
            Kind::Hauler => ("Otherwise, carry", "Carry"),
            Kind::Oiler => ("Otherwise, oil", "Oil"),
            Kind::Mender => ("Otherwise, weld", "Weld"),
        };
        debug_assert_eq!(out[0], Bit::Say(verb));
        out[0] = Bit::Say(lead);
        out
    }

    /// The next answer for a blank, or the one before.
    pub fn turn(&mut self, kind: Kind, blank: Blank, by: i32) {
        let here = Here {
            crops: Crop::of(0),
            quirky: [false; CROPS],
            own: &[],
        };
        self.turn_among(kind, blank, by, &here);
    }

    /// The same on a farm where there is this to choose from.
    pub fn turn_among(&mut self, kind: Kind, blank: Blank, by: i32, here: &Here) {
        let &Here { crops, quirky, own } = here;
        let next = |now: u8, n: i32| (i32::from(now) + by).rem_euclid(n) as u8;
        match blank {
            Blank::What => {
                let all = What::all(kind, crops, quirky);
                let now = all.iter().position(|&what| what == self.what);
                self.what = match now {
                    Some(now) => all[next(now as u8, all.len() as i32) as usize],
                    // seed there is no longer
                    None => all[0],
                };
            }
            Blank::Field => {
                let all: Vec<u8> = places(crops, own).chain([EVERY]).collect();
                self.field = match all.iter().position(|&field| field == self.field) {
                    Some(now) => all[next(now as u8, all.len() as i32) as usize],
                    // that field went back to grass
                    None => all[0],
                };
            }
            Blank::Pond => self.pond = next(self.pond, 2),
            Blank::Crate => self.crate_ = next(self.crate_, 2),
            Blank::Own => self.own = !self.own,
            Blank::Crew => {
                let all = Kind::WOKEN.map(Some);
                let now = all
                    .iter()
                    .position(|&c| c == self.crew)
                    .map_or(0, |i| i + 1);
                let to = next(now as u8, 5) as usize;
                self.crew = to.checked_sub(1).and_then(|i| all[i]);
            }
            Blank::Mend => {
                self.mend = Mend::ALL[next(self.mend as u8, Mend::ALL.len() as i32) as usize];
            }
            Blank::Wind => self.wind = !self.wind,
            Blank::When => {
                let all = When::all(kind, crops);
                let rule = self.rule.get_or_insert_default();
                let now = all.iter().position(|&when| when == rule.when).unwrap_or(0);
                rule.when = all[next(now as u8, all.len() as i32) as usize];
                rule.so = false;
            }
            Blank::So => {
                let rule = self.rule.get_or_insert_default();
                rule.so = !rule.so;
            }
            Blank::Then => {
                // rest, then every place but the one it begins in
                let (all, first): (Vec<u8>, u8) = if kind == Kind::Hauler {
                    (vec![0, 1], self.crate_)
                } else {
                    (places(crops, own).collect(), self.field)
                };
                let others = all.into_iter().filter(|&place| place != first);
                let places: Vec<Then> = std::iter::once(Then::Rest)
                    .chain(others.map(Then::Go))
                    .collect();
                let now = places.iter().position(|&p| Some(p) == self.then);
                let now = now.unwrap_or(0) as u8;
                self.then = Some(places[next(now, places.len() as i32) as usize]);
            }
        }
        // the first place has moved to where it would have gone on
        if self.then.is_some() {
            if kind == Kind::Hauler {
                if self.next_place() == Some(self.crate_) {
                    self.then = Some(Then::Go(1 - self.crate_));
                }
            } else if self.field == EVERY || self.next_place() == Some(self.field) {
                self.then = Some(Then::Rest);
            }
        }
    }

    /// The crop a planter puts in a row, on ground that these two are at home on.
    pub fn plants(&self, row: usize, home: [Crop; 2]) -> Crop {
        let main = match self.what {
            What::Of(crop) | What::Quirky(crop) => crop,
            What::Either => return home[row % 2],
            What::Berries | What::QuirkyBerries => home[1],
            _ => home[0],
        };
        if self.own && row % 2 == 1 {
            main.other()
        } else {
            main
        }
    }

    /// Whether it is quirky seed in that row. What goes between the rows is always plain.
    pub fn plants_quirky(&self, row: usize) -> bool {
        let quirky = matches!(
            self.what,
            What::QuirkyMelons | What::QuirkyBerries | What::Quirky(_)
        );
        quirky && !(self.own && row % 2 == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(order: &Order, kind: impl Into<Trade>) -> String {
        let mut out = String::new();
        for bit in order.sentence(kind, Crop::of(0)) {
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
    fn a_robot_that_knows_then_goes_on() {
        let mut order = Order::first(Kind::Waterer);
        assert!(!order.blanks(Kind::Waterer).contains(&Blank::Then));
        order.then = Some(Then::Rest);
        order.turn(Kind::Waterer, Blank::Then, 1);
        assert_eq!(
            read(&order, Kind::Waterer),
            "Water the north field from the star pond, driest first, then the south field."
        );
        // it never goes on to where it already is, nor on from everywhere
        order.turn(Kind::Waterer, Blank::Field, 1);
        assert_eq!(order.then, Some(Then::Rest));
        order.turn(Kind::Waterer, Blank::Field, 2);
        assert_eq!(
            read(&order, Kind::Waterer),
            "Water every field from the star pond, driest first."
        );
        let mut order = Order {
            then: Some(Then::Go(1)),
            ..Order::first(Kind::Hauler)
        };
        order.turn(Kind::Hauler, Blank::Crate, 1);
        assert_eq!(order.then, Some(Then::Go(0)));
    }

    #[test]
    fn the_order_of_a_built_one_says_what_its_parts_can() {
        let order = Order {
            own: true,
            ..Order::first(Kind::Hauler)
        };
        let on_legs = Trade {
            kind: Kind::Hauler,
            flies: false,
            built: true,
        };
        assert_eq!(
            read(&order, on_legs),
            "Carry whatever is there from the red crate to the rocket, once it's worth the trip."
        );
        assert!(!order.blanks(on_legs).contains(&Blank::Wind));
        let mut order = Order::first(Kind::Oiler);
        assert_eq!(
            read(&order, Kind::Oiler),
            "Oil whoever squeaks, the most worn first."
        );
        order.turn(Kind::Oiler, Blank::Crew, 1);
        assert_eq!(
            read(&order, Kind::Oiler),
            "Oil only waterers, the most worn first."
        );
    }

    #[test]
    fn a_rule_ends_the_sentence() {
        let mut order = Order {
            what: What::Berries,
            rule: Some(Rule::default()),
            ..Order::first(Kind::Planter)
        };
        assert_eq!(
            read(&order, Kind::Planter),
            "Plant droopberries in the north field, in every row, only when it is needed."
        );
        for _ in 0..3 {
            order.turn(Kind::Planter, Blank::When, 1);
        }
        order.turn(Kind::Planter, Blank::So, 1);
        assert_eq!(
            read(&order, Kind::Planter),
            "Plant droopberries in the north field, in every row, \
             only when the rocket is short of droopberries."
        );
        let next = order.otherwise(Kind::Planter);
        assert_eq!((next.field, next.rule), (1, Some(Rule::default())));
        let bits = next.second_sentence(Kind::Planter, Crop::of(0));
        assert_eq!(bits[0], Bit::Say("Otherwise, plant"));
        // a tower is only named where there is one, and the night only where there is a day
        let named = |kind, planet: u32| When::all(kind, Crop::of(planet));
        assert!(named(Kind::Waterer, 3).contains(&When::Tower));
        assert!(!named(Kind::Waterer, 0).contains(&When::Tower));
        assert!(!named(Kind::Picker, 4).contains(&When::Sky));
        let tower = Rule {
            when: When::Tower,
            so: true,
        };
        assert_eq!(tower.read(Kind::Waterer, Crop::of(3)), tower);
        assert_eq!(tower.read(Kind::Waterer, Crop::of(0)), Rule::default());
    }

    #[test]
    fn every_blank_turns_and_comes_back() {
        for kind in Kind::ALL {
            let first = Order {
                then: (!matches!(kind, Kind::Oiler | Kind::Mender)).then_some(Then::Rest),
                rule: Some(Rule::default()),
                ..Order::first(kind)
            };
            for blank in first.blanks(kind) {
                let mut order = first;
                order.turn(kind, blank, 1);
                assert_ne!(order, first, "{kind:?} {blank:?}");
                order.turn(kind, blank, -1);
                assert_eq!(order, first, "{kind:?} {blank:?}");
            }
        }
    }
}
