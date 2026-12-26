//! The day. It runs on the farm's own clock, a few minutes long, and stands still while nobody
//! plays: so nothing is ever missed by staying away. Seven kinds of day go round and round,
//! each with an evening of its own.

use super::Life;
use crate::pen::{ease, mix};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// A part of the day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    #[default]
    Morning,
    Noon,
    Evening,
    Night,
}

/// The share of the day at which each part begins.
const BEGINS: [f32; 4] = [0.0, 0.3, 0.55, 0.8];

impl Part {
    pub const ALL: [Part; 4] = [Part::Morning, Part::Noon, Part::Evening, Part::Night];

    pub fn of(share: f32) -> Part {
        let i = BEGINS.iter().rposition(|&b| share >= b).unwrap_or(0);
        Part::ALL[i]
    }

    /// The share of the day at which it is over.
    pub fn ends(self) -> f32 {
        BEGINS.get(self as usize + 1).copied().unwrap_or(1.0)
    }

    pub fn begins(self) -> f32 {
        BEGINS[self as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Morning => "morning",
            Part::Noon => "midday",
            Part::Evening => "evening",
            Part::Night => "night",
        }
    }
}

/// The days of the town's week.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weekday {
    /// Buns for everybody, and a story on the bench.
    Bunday,
    /// The band plays.
    Tunesday,
    /// Burr works on his thing in the square, and everybody guesses.
    Weldsday,
    /// A picnic at the pond.
    Thirstday,
    /// Supper out of Burr's pans, at one long table.
    Fryday,
    /// Stars fall.
    Starday,
    /// Nobody does anything.
    Snoozeday,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Bunday,
        Weekday::Tunesday,
        Weekday::Weldsday,
        Weekday::Thirstday,
        Weekday::Fryday,
        Weekday::Starday,
        Weekday::Snoozeday,
    ];

    pub fn of(day: u32) -> Weekday {
        Weekday::ALL[day as usize % 7]
    }

    pub fn name(self) -> &'static str {
        match self {
            Weekday::Bunday => "Bunday",
            Weekday::Tunesday => "Tunesday",
            Weekday::Weldsday => "Weldsday",
            Weekday::Thirstday => "Thirstday",
            Weekday::Fryday => "Fryday",
            Weekday::Starday => "Starday",
            Weekday::Snoozeday => "Snoozeday",
        }
    }

    /// What the morning says of it.
    fn plan(self) -> &'static str {
        match self {
            Weekday::Bunday => "Buns are out, and a story this evening.",
            Weekday::Tunesday => "The band plays in town this evening.",
            Weekday::Weldsday => "Burr works on his secret this evening.",
            Weekday::Thirstday => "A picnic at the big pond this evening.",
            Weekday::Fryday => "One long supper in town this evening.",
            Weekday::Starday => "Stars fall tonight. Mind your hat.",
            Weekday::Snoozeday => "Nobody does anything today, on purpose.",
        }
    }

    /// What the evening says as it begins, in town and on another planet.
    pub fn call_on(self, planet: u32) -> Option<(&'static str, &'static str)> {
        if planet == 0 {
            return self.call();
        }
        match self {
            Weekday::Bunday => Some(("Story time!", "Somebody has one, down by the post stop.")),
            Weekday::Tunesday => Some((
                "The band is on!",
                "What there is of it, down by the post stop.",
            )),
            Weekday::Weldsday => Some((
                "Clang, clang!",
                "Blip is building something by the post stop.",
            )),
            Weekday::Fryday => Some(("Supper's up!", "There is a plate for you by the post stop.")),
            Weekday::Starday => Some(("Look up!", "The best seats are down by the post stop.")),
            Weekday::Thirstday | Weekday::Snoozeday => self.call(),
        }
    }

    /// What the morning says of it, on another planet.
    pub fn plan_on(self, planet: u32) -> &'static str {
        if planet == 0 {
            return self.plan();
        }
        match self {
            Weekday::Tunesday => "There is music by the post stop this evening.",
            Weekday::Weldsday => "Blip is building something this evening.",
            Weekday::Fryday => "One long supper by the post stop this evening.",
            _ => self.plan(),
        }
    }

    /// What the evening says as it begins.
    fn call(self) -> Option<(&'static str, &'static str)> {
        match self {
            Weekday::Bunday => Some(("Story time!", "Gasket is on the square, clearing his pipe.")),
            Weekday::Tunesday => Some(("The band is on!", "Follow the squeezebox to the square.")),
            Weekday::Weldsday => Some(("Clang, clang!", "Burr is at his secret, on the square.")),
            Weekday::Thirstday => Some(("Picnic!", "Everybody is off to the big pond.")),
            Weekday::Fryday => Some(("Supper's up!", "There is a plate for you on the square.")),
            Weekday::Starday => Some(("Look up!", "The best seats are on the square.")),
            Weekday::Snoozeday => None,
        }
    }

    /// Whether everybody comes together in this part of it.
    pub fn gathers(self, part: Part) -> bool {
        match self {
            Weekday::Snoozeday => false,
            Weekday::Starday => part >= Part::Evening,
            _ => part == Part::Evening,
        }
    }
}

impl Life {
    /// How much of the day is over, 0 to 1.
    pub fn share(&self, day: f32) -> f32 {
        (self.time / day.max(1.0)).clamp(0.0, 0.9999)
    }

    pub fn weekday(&self) -> Weekday {
        Weekday::of(self.day)
    }
}

/// The color the light turns everything toward, and how far: none by day.
pub fn daylight(share: f32, night: f32) -> (Color, f32) {
    const ROSE: Color = Color::hex(0xd9825f);
    const AMBER: Color = Color::hex(0xc9632f);
    const BLUE: Color = Color::hex(0x1f2f5c);
    let warm = night * 0.42;
    if share < 0.07 {
        // the last of the night, by way of rose
        let u = ease(share / 0.07);
        return (mix(BLUE, ROSE, u), night * (1.0 - u));
    }
    if share < 0.6 {
        return (AMBER, 0.0);
    }
    if share < 0.74 {
        return (AMBER, warm * ease((share - 0.6) / 0.14));
    }
    let u = ease((share - 0.74) / 0.09);
    (mix(AMBER, BLUE, u), warm + (night - warm) * u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_has_its_parts_in_order() {
        assert_eq!(Part::of(0.0), Part::Morning);
        assert_eq!(Part::of(0.31), Part::Noon);
        assert_eq!(Part::of(0.79), Part::Evening);
        assert_eq!(Part::of(0.999), Part::Night);
        for part in Part::ALL {
            assert!(part.begins() < part.ends());
            assert_eq!(Part::of(part.begins()), part);
        }
    }

    /// The light never jumps, or the whole picture would flash.
    #[test]
    fn the_light_changes_slowly() {
        let shown = |i: u32| {
            let (color, k) = daylight(i as f32 / 2000.0, 0.5);
            mix(Color::hex(0xe6cf9c), color, k)
        };
        for i in 0..2000 {
            let (a, b) = (shown(i), shown((i + 1) % 2000));
            let far = |a: u8, b: u8| a.abs_diff(b);
            let most = far(a.r, b.r).max(far(a.g, b.g)).max(far(a.b, b.b));
            // from night into the first of the morning it steps once, and a little
            assert!(most < 24, "at {i}: {a:?} then {b:?}");
        }
    }
}
