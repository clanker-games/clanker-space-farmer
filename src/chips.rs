//! The chips that make a robot's order go deeper: one gives it "only when", the other a second
//! order for when the first wants nothing. A box of them comes once the rocket has flown
//! somewhere, and they are fitted on the page with the orders. Each robot has its own, takes them
//! along wherever it goes, and one without any reads and works just as it did.

use crate::{Event, World};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chip {
    /// "Only when".
    Maybe,
    /// A second order.
    Also,
}

impl Chip {
    pub const ALL: [Chip; 2] = [Chip::Maybe, Chip::Also];

    /// What it is and does, as the page with the orders says it.
    pub(crate) fn does(self) -> &'static str {
        match self {
            Chip::Maybe => "A maybe chip adds \"only when\" to its order.",
            Chip::Also => "An also chip adds a second order, for after the first.",
        }
    }
}

/// The box of chips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chips {
    pub open: bool,
    /// Those that lie in it, by `Chip`: they cost nothing any more.
    pub spare: [u32; 2],
}

impl crate::Robot {
    pub fn has_chip(&self, chip: Chip) -> bool {
        match chip {
            Chip::Maybe => self.order.rule.is_some(),
            Chip::Also => self.also.is_some(),
        }
    }
}

impl World {
    /// Whether the box is due: the rocket has been somewhere, and enough lies in this one.
    pub(crate) fn chips_due(&self) -> bool {
        !self.forge.chips.open
            && (self.planet > 0 || self.has_flown())
            && self.cargo[0] + self.cargo[1] >= self.tuning.chips_at
    }

    pub(crate) fn open_chips(&mut self) {
        if !self.forge.chips.open {
            self.forge.chips.open = true;
            for (there, n) in self.forge.chips.spare.iter_mut().zip(self.tuning.chips) {
                *there += n;
            }
        }
    }

    /// The cogs a chip costs: one that lies in the box is free.
    pub fn chip_costs(&self, chip: Chip) -> u32 {
        if self.forge.chips.spare[chip as usize] > 0 {
            0
        } else {
            self.tuning.chip_prices[chip as usize]
        }
    }

    /// A chip into a robot of this farm, and its order has the blanks for it.
    pub(crate) fn fit_chip(&mut self, robot: usize, chip: Chip, events: &mut Vec<Event>) {
        let costs = self.chip_costs(chip);
        if !self.forge.chips.open || self.robots[robot].has_chip(chip) || costs > self.town.cogs {
            events.push(Event::Refused);
            return;
        }
        self.town.cogs -= costs;
        let spare = &mut self.forge.chips.spare[chip as usize];
        *spare = spare.saturating_sub(1);
        let r = &mut self.robots[robot];
        match chip {
            Chip::Maybe => r.learn_when(),
            Chip::Also => r.also = Some(r.order.otherwise(r.kind)),
        }
        r.start_over();
        r.glad = 0.0;
        events.push(Event::Fitted { chip });
    }
}
