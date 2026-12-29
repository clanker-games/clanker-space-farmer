//! What an extractor is told: a sentence with blanks, as a robot's is. What it digs for, how it
//! goes about it, and who carries it up. One that was never told anything digs what lies there,
//! fills its glass and waits, as extractors did before they took orders. Nothing here draws from
//! `World::rng`, and it is the same for a farm the farmer is not on.

use crate::cave;
use crate::cave_art::Ore;
use crate::den::{Mine, ORES, Work, ores};
use crate::later_art::Told;
use crate::orders::Bit;
use crate::{Event, Tuning, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// What it digs for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Seam {
    /// The heap it stands on.
    #[default]
    Here,
    /// One ore, wherever it stands: there is a little of each in all of the rock.
    Ore(Ore),
    /// Whatever the farmer has too little of, by what enough of each does.
    Short,
}

/// An extractor's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dig {
    pub what: Seam,
    /// Half as fast, into a glass that holds three times as much.
    pub slow: bool,
    /// The balloon takes it up, and loses half on the way.
    pub floats: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blank {
    What,
    Pace,
    Carry,
}

/// The balloon of a cave: there is one, for all of its floors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Balloon {
    /// The load on its way.
    pub up: Option<Load>,
    /// What it has brought up since the farmer flew away.
    pub pile: [u32; ORES],
    /// All it ever brought up.
    pub brought: u32,
    /// The extractor it was at last, by floor and place, so it goes round them all.
    last: (u32, u32),
}

/// What hangs from the balloon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Load {
    /// Where it comes from: the floor, and the extractor there.
    pub floor: u32,
    pub rig: u32,
    pub ore: Ore,
    /// What is left of it at the top.
    pub n: u32,
    /// Seconds it has been on its way.
    pub spent: f32,
}

impl Dig {
    pub const BLANKS: [Blank; 3] = [Blank::What, Blank::Pace, Blank::Carry];

    fn words(&self, blank: Blank, planet: u32) -> &'static str {
        match blank {
            Blank::What => match self.what {
                Seam::Here => "what lies there",
                Seam::Ore(Ore::Shard) => "shards",
                Seam::Ore(Ore::Ember) => "embers",
                Seam::Ore(Ore::Curl) => "curls",
                Seam::Ore(Ore::Metal) => "metal",
                Seam::Short => "whatever you're short of",
            },
            Blank::Pace => {
                ["quickly, ten to a glass", "slowly, thirty to a glass"][usize::from(self.slow)]
            }
            Blank::Carry if self.floats => "send half up by balloon",
            Blank::Carry if crate::cart::rails(planet).is_some() => "leave it to the cart",
            Blank::Carry => "keep it for you",
        }
    }

    /// The order as it is read on a planet.
    pub fn sentence(&self, planet: u32) -> Vec<Bit<Blank>> {
        use Bit::{Fill, Say};
        let fill = |blank| Fill(blank, self.words(blank, planet));
        vec![
            Say("Dig for"),
            fill(Blank::What),
            Say(","),
            fill(Blank::Pace),
            Say(","),
            Say("and"),
            fill(Blank::Carry),
            Say("."),
        ]
    }

    /// The next answer for a blank, or the one before, for an extractor on a heap of `own`.
    pub fn turned(mut self, blank: Blank, by: i32, own: Ore, planet: u32) -> Dig {
        match blank {
            Blank::What => {
                // its own heap has a name already
                let others = offers(planet).into_iter().filter(|&ore| ore != own);
                let all: Vec<Seam> = std::iter::once(Seam::Here)
                    .chain(others.map(Seam::Ore))
                    .chain([Seam::Short])
                    .collect();
                let now = all.iter().position(|&w| w == self.what).unwrap_or(0) as i32;
                self.what = all[(now + by).rem_euclid(all.len() as i32) as usize];
            }
            Blank::Pace => self.slow = !self.slow,
            Blank::Carry => self.floats = !self.floats,
        }
        self
    }

    /// The same order for an extractor on another heap: told to dig what this one stands on, it
    /// is told so by name.
    pub fn meant(self, from: Ore, to: Ore) -> Dig {
        let what = match self.what {
            Seam::Ore(ore) if ore == to => Seam::Here,
            Seam::Here if from != to => Seam::Here,
            what => what,
        };
        Dig { what, ..self }
    }

    /// How much its glass holds.
    pub fn room(&self, k: &Tuning) -> u32 {
        if self.slow { k.slow_glass } else { k.glass }
    }
}

/// The ores of a planet's cave, on any of its floors.
pub fn offers(planet: u32) -> Vec<Ore> {
    let there: Vec<Ore> = (0..cave::floors(planet))
        .flat_map(|floor| ores(cave::floor(planet, floor)))
        .map(|(ore, _)| ore)
        .collect();
    let mut all = Ore::ALL.to_vec();
    all.retain(|ore| there.contains(ore));
    all
}

impl Work {
    /// What is in its glass, or will be, for one on a heap of `own`.
    pub fn kind(&self, own: Ore) -> Ore {
        self.holds.unwrap_or(own)
    }

    /// So much out of its glass. With nothing left in it, it may begin with something else.
    pub(crate) fn take(&mut self, n: u32) {
        self.glass -= n as f32;
        self.since = 0.0;
        if self.glass < 1.0 {
            (self.holds, self.aside) = (None, false);
        }
    }

    /// Told something else. What is in its glass stays what it is until somebody empties it.
    pub(crate) fn tell(&mut self, dig: Dig, own: Ore) {
        if dig.what != self.dig.what {
            let kind = self.kind(own);
            self.holds = (self.glass >= 1.0).then_some(kind);
            self.aside = self.holds.is_some() && kind != own;
        }
        self.dig = dig;
    }

    /// One step of digging, into a glass that takes no more than it holds.
    fn digs(&mut self, k: &Tuning) {
        let room = self.dig.room(k) as f32;
        // told to be quick with twenty in its glass already, it stops, and keeps them
        if self.glass >= room {
            return;
        }
        let mut pull = k.pull;
        if self.dig.slow {
            pull *= k.slow_pull;
        }
        if self.aside {
            pull *= k.aside_pull;
        }
        self.glass = (self.glass + DT / pull).min(room);
    }
}

impl Mine {
    /// All there is in the glass of an extractor, out of it: of what, and how much.
    pub fn empties(&mut self, planet: u32, floor: u32, rig: usize) -> (Ore, u32) {
        let own = ores(cave::floor(planet, floor))[rig].0;
        let work = &mut self.rigs_mut(floor)[rig];
        let (ore, n) = (work.kind(own), work.glass.floor() as u32);
        work.take(n);
        (ore, n)
    }

    /// One step of every extractor: a bit of ore in so many seconds, until the glass is full.
    /// `has` is what the farmer has of each ore, and for metal what is not spent.
    pub(crate) fn extract(&mut self, planet: u32, k: &Tuning, has: [u32; ORES]) {
        for floor in 0..self.floors() {
            for i in 0..self.rigs(floor).len() {
                let w = self.rigs(floor)[i];
                if w.runs() && w.dig.what != Seam::Here && w.holds.is_none() {
                    let own = ores(cave::floor(planet, floor))[i].0;
                    let kind = match w.dig.what {
                        Seam::Ore(ore) => ore,
                        _ => self.scarcest(planet, k, has, own),
                    };
                    let w = &mut self.rigs_mut(floor)[i];
                    (w.holds, w.aside) = (Some(kind), kind != own);
                }
                let w = &mut self.rigs_mut(floor)[i];
                w.since = (w.since + DT).min(crate::looks::LONG);
                if w.runs() {
                    w.digs(k);
                }
            }
        }
    }

    /// The ore that is farthest from what enough of it does, with all that is being dug already
    /// counted; its own heap's once there is enough of everything.
    fn scarcest(&self, planet: u32, k: &Tuning, has: [u32; ORES], own: Ore) -> Ore {
        let mut has = has;
        for floor in 0..self.floors() {
            let plan = ores(cave::floor(planet, floor));
            for (w, (heap, _)) in self.rigs(floor).iter().zip(plan) {
                // whoever is told the same and has yet to choose says nothing
                let chosen = w.dig.what != Seam::Short || w.holds.is_some();
                if w.runs() && chosen {
                    has[w.kind(heap) as usize] += w.dig.room(k);
                }
            }
        }
        // 1 for what enough of it does, 2 for what a great deal of it does
        let along = |ore: Ore| {
            let n = has[ore as usize] as f32;
            let (once, twice) = match ore {
                // enough for the dearest piece there is
                Ore::Metal => (k.iron_prices[1] as f32, k.iron_prices[1] as f32),
                _ => (
                    k.boons[ore as usize] as f32,
                    k.deep_boons[ore as usize] as f32,
                ),
            };
            if n >= twice {
                2.0
            } else if n >= once {
                1.0 + (n - once) / (twice - once)
            } else {
                n / once
            }
        };
        let mut best = own;
        for ore in offers(planet) {
            if along(ore) < along(best) {
                best = ore;
            }
        }
        best
    }

    /// One step of the balloon: it goes round the extractors that were told to send theirs up,
    /// one load after the other. What it brings to the top.
    pub(crate) fn float(&mut self, planet: u32, k: &Tuning) -> Option<(Ore, u32)> {
        if let Some(load) = &mut self.balloon.up {
            load.spent += DT;
            if load.spent < k.balloon_flight {
                return None;
            }
            let (ore, n) = (load.ore, load.n);
            self.balloon.up = None;
            self.balloon.brought += n;
            return Some((ore, n));
        }
        let full = |w: &Work| w.runs() && w.dig.floats && w.glass >= k.balloon_load as f32;
        let rigs = |floor: u32| (0..self.rigs(floor).len()).map(move |i| (floor, i));
        let ready = (0..self.floors())
            .flat_map(rigs)
            .filter(|&(floor, i)| full(&self.rigs(floor)[i]));
        // on from the last one, and round to the first
        let last = self.balloon.last;
        let (floor, rig) = ready.min_by_key(|&(floor, i)| {
            let at = (floor, i as u32);
            (at <= last, at)
        })?;
        let own = ores(cave::floor(planet, floor))[rig].0;
        let w = &mut self.rigs_mut(floor)[rig];
        let ore = w.kind(own);
        w.take(k.balloon_load);
        let rig = rig as u32;
        self.balloon.last = (floor, rig);
        self.balloon.up = Some(Load {
            floor,
            rig,
            ore,
            n: k.balloon_load / 2,
            spent: 0.0,
        });
        None
    }
}

impl World {
    /// What the farmer has of each ore, as an extractor that digs what is short goes by it.
    pub(crate) fn has_ore(&self) -> [u32; ORES] {
        let mut has = self.mine.ore;
        has[Ore::Metal as usize] = self.metal_left();
        has
    }

    /// The balloon is up with a load.
    pub(crate) fn balloon_lands(&mut self, ore: Ore, n: u32, events: &mut Vec<Event>) {
        self.bank(ore, n, events);
        events.push(Event::Floated { ore, n });
        if self.den.is_none()
            && let Some(at) = self.balloon_top()
        {
            self.stars(at, 6, 0.0);
            self.fx.push(crate::Fx {
                mote: crate::Mote::Plus { n },
                at: at + vec2(-26.0, 60.0),
                age: 0.0,
            });
        }
    }

    /// How an extractor looks by its order. Its balloon is blown up again once it has flown.
    pub(crate) fn looks_told(&self, floor: u32, rig: usize) -> Told {
        let dig = self.mine.rigs(floor)[rig].dig;
        let up = self.mine.balloon.up;
        let gone = up.filter(|l| (l.floor, l.rig as usize) == (floor, rig));
        let air = gone.map_or(1.0, |l| l.spent / self.tuning.balloon_flight * 1.4 - 0.3);
        Told {
            slow: dig.slow,
            balloon: dig.floats.then_some(air),
        }
    }

    /// Where the balloon ends up on the farm, over the rock.
    pub fn balloon_top(&self) -> Option<Vec2> {
        Some(self.map().cave? + vec2(0.0, -RISE))
    }
}

/// How far over the rock's mouth the balloon rises.
pub(crate) const RISE: f32 = 190.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn read(dig: Dig, planet: u32) -> String {
        let mut out = String::new();
        for bit in dig.sentence(planet) {
            let (Bit::Say(words) | Bit::Fill(_, words)) = bit;
            if !out.is_empty() && !words.starts_with([',', '.']) {
                out.push(' ');
            }
            out.push_str(words);
        }
        out
    }

    #[test]
    fn it_reads_as_a_sentence() {
        assert_eq!(
            read(Dig::default(), 0),
            "Dig for what lies there, quickly, ten to a glass, and keep it for you."
        );
        let dig = Dig {
            what: Seam::Ore(Ore::Curl),
            slow: true,
            floats: true,
        };
        assert_eq!(
            read(dig, 0),
            "Dig for curls, slowly, thirty to a glass, and send half up by balloon."
        );
        assert_eq!(
            read(Dig::default(), crate::MAIN),
            "Dig for what lies there, quickly, ten to a glass, and leave it to the cart."
        );
    }

    #[test]
    fn every_blank_turns_and_comes_back() {
        for planet in 0..5 {
            for own in offers(planet) {
                for blank in Dig::BLANKS {
                    let first = Dig::default();
                    let next = first.turned(blank, 1, own, planet);
                    assert_ne!(next, first);
                    assert_eq!(next.turned(blank, -1, own, planet), first);
                    // round it goes, and its own heap is never offered twice
                    let mut dig = first;
                    let mut n = 0;
                    loop {
                        dig = dig.turned(blank, 1, own, planet);
                        n += 1;
                        assert_ne!(dig.what, Seam::Ore(own));
                        if dig == first {
                            break;
                        }
                    }
                    let want = if blank == Blank::What {
                        offers(planet).len() + 1
                    } else {
                        2
                    };
                    assert_eq!(n, want);
                }
            }
        }
        // metal lies under Nightcap and nowhere else
        let metal = |p: u32| offers(p).contains(&Ore::Metal);
        assert_eq!(
            [0, 1, 2, 3, 4].map(metal),
            [false, false, false, false, true]
        );
    }
}
