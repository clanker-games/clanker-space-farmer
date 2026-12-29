//! So many of each crop: what is in a basket, a crate, a robot's arms or a rocket. On most planets
//! two kinds grow, and on the farmer's own all ten do, so there is a place for every kind.

use crate::crop_art::{CROPS, Crop};
use serde::{Deserialize, Serialize};
use std::ops::{Index, IndexMut};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Crops(pub [u32; CROPS]);

impl Crops {
    pub const NONE: Crops = Crops([0; CROPS]);

    /// So many of the two that grow on a planet.
    pub fn pair(planet: u32, n: [u32; 2]) -> Crops {
        let mut out = Crops::NONE;
        for (crop, n) in Crop::pair(planet).into_iter().zip(n) {
            out[crop] = n;
        }
        out
    }

    /// How many there are of the two that grow on a planet.
    pub fn of(&self, planet: u32) -> [u32; 2] {
        Crop::pair(planet).map(|crop| self[crop])
    }

    pub fn sum(&self) -> u32 {
        self.0.iter().sum()
    }

    pub fn is_none(&self) -> bool {
        *self == Crops::NONE
    }

    pub fn iter(&self) -> impl Iterator<Item = (Crop, u32)> {
        Crop::ALL.into_iter().zip(self.0)
    }

    pub fn add(&mut self, other: Crops) {
        for (there, n) in self.0.iter_mut().zip(other.0) {
            *there += n;
        }
    }

    /// The kind there is most of, the first of those there are as many of.
    pub fn most(&self) -> Option<Crop> {
        let mut best: Option<(Crop, u32)> = None;
        for (crop, n) in self.iter() {
            if n > best.map_or(0, |b| b.1) {
                best = Some((crop, n));
            }
        }
        best.map(|b| b.0)
    }
}

impl Index<Crop> for Crops {
    type Output = u32;
    fn index(&self, crop: Crop) -> &u32 {
        &self.0[crop as usize]
    }
}

impl IndexMut<Crop> for Crops {
    fn index_mut(&mut self, crop: Crop) -> &mut u32 {
        &mut self.0[crop as usize]
    }
}

impl From<[u32; CROPS]> for Crops {
    fn from(all: [u32; CROPS]) -> Crops {
        Crops(all)
    }
}
