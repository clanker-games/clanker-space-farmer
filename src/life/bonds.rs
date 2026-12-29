//! How fond of the farmer each of them is, what they remember, and what they like to be given.

use crate::crop_art::Crop;
use crate::folk_art::{Mood, Who};
use crate::planet::*;
use crate::view::hash;
use crate::{Event, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The points at which somebody becomes a neighbor, a friend, a good friend and an old friend.
pub const LEVELS: [u32; 4] = [4, 12, 24, 38];

/// What a talk is worth, the first of a day.
const TALKED: u32 = 2;
/// What a favor done is worth.
const FAVOR: u32 = 3;
/// What an evening together is worth, with everybody who is there.
pub(crate) const EVENING: u32 = 2;

/// How things stand with one of them. Points only ever rise.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bond {
    pub points: u32,
    /// How far you both know you are: it moves on in a talk.
    pub level: u32,
    /// The days, from 1, of the last talk, the last present and the last helping hand.
    pub talked: u32,
    pub gifted: u32,
    pub helped: u32,
    /// Presents so far, the last of them, and the last one they loved, which they keep.
    pub gifts: u32,
    pub last: Option<Thing>,
    pub keeps: Option<Thing>,
    /// A bit for each thing whose liking is known: finds first, then crops.
    pub tastes: u32,
    /// Talks today, and the day a favor was turned down.
    pub chats: u32,
    pub declined: u32,
}

impl Bond {
    /// Fond enough for the next step, which the next talk takes.
    pub fn is_closer(&self) -> bool {
        LEVELS
            .get(self.level as usize)
            .is_some_and(|&at| self.points >= at)
    }

    /// How they like a thing, if you have seen them get one.
    pub fn knows(&self, who: Who, thing: Thing) -> Option<Taste> {
        (self.tastes & thing.bit() != 0).then(|| taste(who, thing))
    }

    /// How they would call it.
    pub fn name(&self) -> &'static str {
        match self.level {
            0 => "Just met",
            1 => "Neighbor",
            2 => "Friend",
            3 => "Good friend",
            _ => "Old friend",
        }
    }
}

/// The small things that lie about on a planet of a morning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Find {
    Crumb,
    Button,
    Shell,
    Feather,
    Sock,
    Stone,
    Ticket,
    Spring,
}

impl Find {
    pub const ALL: [Find; 8] = [
        Find::Crumb,
        Find::Button,
        Find::Shell,
        Find::Feather,
        Find::Sock,
        Find::Stone,
        Find::Ticket,
        Find::Spring,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Find::Crumb => "Star crumb",
            Find::Button => "Odd button",
            Find::Shell => "Moon shell",
            Find::Feather => "Feather",
            Find::Sock => "Lone sock",
            Find::Stone => "Good stone",
            Find::Ticket => "Old ticket",
            Find::Spring => "Humming spring",
        }
    }

    /// In the middle of somebody's sentence.
    pub fn told(self) -> &'static str {
        match self {
            Find::Crumb => "a star crumb",
            Find::Button => "an odd button",
            Find::Shell => "a moon shell",
            Find::Feather => "a feather",
            Find::Sock => "a lone sock",
            Find::Stone => "a good stone",
            Find::Ticket => "an old ticket",
            Find::Spring => "a humming spring",
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Find::Crumb => "A bit of a fallen star. Still warm.",
            Find::Button => "Somewhere, a coat hangs open.",
            Find::Shell => "Hold it to your ear. It's the moon, thinking.",
            Find::Feather => "Nothing here has feathers.",
            Find::Sock => "Striped, warm, and only the one.",
            Find::Stone => "It's just a very good stone.",
            Find::Ticket => "Good for one ride, in any direction.",
            Find::Spring => "It hums when you squeeze it.",
        }
    }
}

/// What can be handed to somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Thing {
    Find(Find),
    Crop(Crop),
}

impl Thing {
    fn bit(self) -> u32 {
        match self {
            Thing::Find(find) => 1 << find as u32,
            Thing::Crop(crop) => 1 << (16 + crop as u32),
        }
    }

    pub fn name(self) -> String {
        match self {
            Thing::Find(find) => find.name().into(),
            Thing::Crop(crop) => {
                let name = crop.one();
                let mut out = name[..1].to_uppercase();
                out.push_str(&name[1..]);
                out
            }
        }
    }

    pub fn told(self) -> String {
        match self {
            Thing::Find(find) => find.told().into(),
            Thing::Crop(crop) => format!("a {}", crop.one()),
        }
    }
}

/// How a present goes down. Nobody here minds a present.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Taste {
    Fine,
    Likes,
    Loves,
}

impl Taste {
    pub fn points(self) -> u32 {
        self as u32 * 2 + 1
    }
}

/// What each of them likes.
pub fn taste(who: Who, thing: Thing) -> Taste {
    use Find::*;
    let (loves, likes): (&[Find], &[Find]) = match who {
        Who::Crumb => (&[Feather, Shell], &[Crumb, Button]),
        Who::Burr => (&[Spring, Stone], &[Button, Crumb]),
        Who::Dash => (&[Ticket, Feather], &[Shell, Crumb]),
        Who::Gasket => (&[Button, Sock], &[Spring, Crumb]),
        Who::Blip => (&[Crumb, Stone], &[Spring, Sock, Shell]),
    };
    match thing {
        Thing::Find(find) if loves.contains(&find) => Taste::Loves,
        Thing::Find(find) if likes.contains(&find) => Taste::Likes,
        Thing::Find(_) => Taste::Fine,
        Thing::Crop(crop) => match (who, crop) {
            (Who::Crumb, _) => Taste::Likes,
            (Who::Blip, Crop::Berry | Crop::Vine | Crop::Cloud) => Taste::Likes,
            (Who::Gasket, Crop::Melon | Crop::Cloud) => Taste::Likes,
            (Who::Burr, Crop::Root | Crop::Stalk) => Taste::Likes,
            (Who::Dash, Crop::Vine | Crop::Melon) => Taste::Likes,
            _ => Taste::Fine,
        },
    }
}

/// Something the farmer did that the town talks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deed {
    Woke,
    BigCan,
    Learned,
    Welded,
    Round,
    Full,
    Landed,
    Baked,
    MendedPan,
    Shopped,
    Dressed,
    Traded,
    OddJob,
    Mailed,
    Oiled,
    Harvest,
    Cleared,
    ThrownOut,
    SetUp,
    /// A present to somebody: the others hear of it.
    Gave(Who),
    /// Something set down on the farm to look at.
    Decorated,
    /// Somebody's birthday, and you were there.
    Party(Who),
    /// An evening with everybody.
    Joined(super::Weekday),
}

/// A deed, the day of it, and a bit for each who has spoken of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memo {
    pub deed: Deed,
    pub day: u32,
    pub told: u32,
}

impl Memo {
    /// An evening is spoken of from the next day on; anything else at once.
    pub fn is_over(&self, day: u32) -> bool {
        !matches!(self.deed, Deed::Joined(_) | Deed::Party(_)) || day > self.day
    }
}

/// How many deeds they hold in mind, and for how many days one is news.
const MEMOS: usize = 16;
pub(crate) const FRESH: u32 = 3;

/// How many finds lie about at most.
const LYING: usize = 4;

/// Where finds lie on each planet, by turns.
pub(crate) fn nooks(planet: u32) -> &'static [Vec2] {
    static NOOKS: [&[Vec2]; PLANETS] = [
        &[
            vec2(5.2 * T, 4.2 * T),
            vec2(13.4 * T, 23.6 * T),
            vec2(26.6 * T, 11.2 * T),
            vec2(0.8 * T, 18.2 * T),
            vec2(21.4 * T, 10.2 * T),
            vec2(6.8 * T, 23.7 * T),
            vec2(29.8 * T, 4.4 * T),
            vec2(18.0 * T, 18.4 * T),
            vec2(2.6 * T, 1.2 * T),
            vec2(27.4 * T, 23.9 * T),
            vec2(12.4 * T, 3.2 * T),
            vec2(30.2 * T, 21.9 * T),
        ],
        &[
            vec2(11.4 * T, 2.2 * T),
            vec2(6.4 * T, 23.4 * T),
            vec2(26.4 * T, 10.6 * T),
            vec2(0.8 * T, 8.4 * T),
            vec2(24.6 * T, 23.0 * T),
            vec2(30.2 * T, 5.2 * T),
            vec2(12.6 * T, 10.4 * T),
            vec2(1.8 * T, 18.4 * T),
            vec2(9.0 * T, 1.0 * T),
        ],
        // by the farm, along the road and about town, and a few where one has to go and look
        &[
            vec2(14.4 * T, 9.2 * T),
            vec2(24.8 * T, 26.0 * T),
            vec2(45.6 * T, 40.0 * T),
            vec2(33.0 * T, 24.2 * T),
            vec2(3.4 * T, 12.6 * T),
            vec2(36.6 * T, 32.2 * T),
            vec2(52.6 * T, 39.9 * T),
            vec2(60.4 * T, 59.4 * T),
            vec2(18.0 * T, 18.8 * T),
            vec2(35.6 * T, 44.6 * T),
            vec2(66.0 * T, 12.2 * T),
            vec2(28.8 * T, 32.6 * T),
            vec2(15.6 * T, 47.4 * T),
        ],
        &[
            vec2(15.4 * T, 9.4 * T),
            vec2(11.6 * T, 23.4 * T),
            vec2(33.6 * T, 14.0 * T),
            vec2(28.9 * T, 24.6 * T),
            vec2(1.6 * T, 11.4 * T),
            vec2(42.6 * T, 32.0 * T),
            vec2(46.6 * T, 30.0 * T),
            vec2(22.4 * T, 10.6 * T),
            vec2(32.6 * T, 31.0 * T),
        ],
        &[
            vec2(2.2 * T, 13.4 * T),
            vec2(16.6 * T, 6.6 * T),
            vec2(29.8 * T, 11.6 * T),
            vec2(12.6 * T, 18.8 * T),
            vec2(27.6 * T, 28.6 * T),
            vec2(36.4 * T, 27.4 * T),
            vec2(50.4 * T, 17.6 * T),
            vec2(3.4 * T, 29.4 * T),
            vec2(24.4 * T, 38.6 * T),
            vec2(46.0 * T, 42.0 * T),
            vec2(9.6 * T, 43.6 * T),
            vec2(38.4 * T, 4.6 * T),
        ],
        &[
            vec2(17.4 * T, 6.6 * T),
            vec2(4.4 * T, 13.0 * T),
            vec2(30.4 * T, 18.6 * T),
            vec2(12.4 * T, 22.6 * T),
            vec2(40.4 * T, 13.8 * T),
            vec2(50.8 * T, 14.6 * T),
            vec2(46.8 * T, 33.6 * T),
            vec2(27.8 * T, 29.0 * T),
            vec2(12.8 * T, 48.8 * T),
            vec2(55.0 * T, 21.8 * T),
        ],
    ];
    NOOKS[nth(planet)]
}

impl World {
    /// They think of something the farmer did. The same again is news again only later.
    pub(crate) fn remember(&mut self, deed: Deed) {
        let life = &mut self.town.life;
        let day = life.day;
        if let Some(i) = life.memos.iter().position(|m| m.deed == deed) {
            let old = life.memos.remove(i);
            let told = if day > old.day + 1 { 0 } else { old.told };
            life.memos.push(Memo { deed, day, told });
        } else {
            life.memos.push(Memo { deed, day, told: 0 });
        }
        if life.memos.len() > MEMOS {
            life.memos.remove(0);
        }
    }

    /// What of a step's events the town will talk about.
    pub fn notice(&mut self, events: &[Event]) {
        for event in events {
            let deed = match event {
                Event::Woke { .. } => Deed::Woke,
                Event::BigCan => Deed::BigCan,
                Event::Learned => Deed::Learned,
                Event::Welded { .. } => Deed::Welded,
                Event::Round => Deed::Round,
                Event::Full => Deed::Full,
                Event::Landed => Deed::Landed,
                Event::Baked => Deed::Baked,
                Event::PanMended { .. } => Deed::MendedPan,
                Event::Bought { .. } => Deed::Shopped,
                Event::Dressed { .. } => Deed::Dressed,
                Event::Traded { .. } => Deed::Traded,
                Event::JobDone { .. } => Deed::OddJob,
                Event::Sent { .. } => Deed::Mailed,
                Event::Oiled { .. } | Event::OiledAll => Deed::Oiled,
                Event::SetDown { .. } => Deed::Decorated,
                Event::Cleared => Deed::Cleared,
                Event::ThrownOut => Deed::ThrownOut,
                Event::SetUp { .. } => Deed::SetUp,
                Event::Picked { by_hand: true, .. } => {
                    self.town.life.picked += 1;
                    if self.town.life.picked != 25 {
                        continue;
                    }
                    Deed::Harvest
                }
                Event::AskDone { ask } => {
                    self.warm_to(ask.card().who, FAVOR);
                    continue;
                }
                _ => continue,
            };
            self.remember(deed);
        }
    }

    /// Somebody grows fonder of the farmer.
    pub(crate) fn warm_to(&mut self, who: Who, points: u32) {
        self.town.life.bonds[who as usize].points += points;
    }

    /// The first talk of a day counts.
    pub(crate) fn has_talked(&mut self, who: Who) {
        let today = self.town.life.day + 1;
        let bond = &mut self.town.life.bonds[who as usize];
        if bond.talked != today {
            bond.talked = today;
            bond.chats = 0;
            bond.points += TALKED;
        }
        bond.chats += 1;
    }

    /// What the farmer could hand over: what is in the pocket and in the basket.
    pub fn presents(&self) -> Vec<Thing> {
        let finds = Find::ALL
            .into_iter()
            .filter(|&f| self.town.life.pocket[f as usize] > 0)
            .map(Thing::Find);
        let crops = self
            .crops()
            .iter()
            .copied()
            .filter(|&c| self.farmer.basket[c] > 0)
            .map(Thing::Crop);
        finds.chain(crops).collect()
    }

    /// One present a day each.
    pub fn may_give(&self, who: Who) -> bool {
        self.town.life.bond(who).gifted != self.town.life.day + 1 && !self.presents().is_empty()
    }

    pub(crate) fn give(&mut self, who: Who, thing: Thing, events: &mut Vec<Event>) -> Taste {
        match thing {
            Thing::Find(find) => {
                let n = &mut self.town.life.pocket[find as usize];
                *n = n.saturating_sub(1);
            }
            Thing::Crop(crop) => {
                let n = &mut self.farmer.basket[crop];
                *n = n.saturating_sub(1);
                let from = self.farmer.pos + vec2(0.0, -100.0);
                self.fly(crop, from, crate::Fly::Folk(who), 1);
            }
        }
        let taste = taste(who, thing);
        // a present on a birthday counts twice
        let born = self.birthday() == Some(who);
        let today = self.town.life.day + 1;
        let bond = &mut self.town.life.bonds[who as usize];
        bond.gifted = today;
        bond.gifts += 1;
        bond.points += taste.points() * if born { 2 } else { 1 };
        bond.last = Some(thing);
        bond.tastes |= thing.bit();
        if taste == Taste::Loves {
            bond.keeps = Some(thing);
        }
        if let Some(v) = self.town.find_mut(who) {
            v.feel(Mood::Glad);
        }
        self.remember(Deed::Gave(who));
        events.push(Event::Gave { who, taste });
        taste
    }

    /// A morning's finds, where nothing lies yet.
    pub(crate) fn scatter(&mut self) {
        let planet = nth(self.planet);
        let day = self.town.life.day;
        for k in 0..2 {
            let nooks = nooks(self.planet);
            if self.town.life.lying[planet].len() >= LYING {
                return;
            }
            let first = (hash(day, 300 + k) * nooks.len() as f32) as usize;
            let free = (0..nooks.len())
                .map(|i| nooks[(first + i) % nooks.len()])
                .find(|at| {
                    let taken = &self.town.life.lying[planet];
                    taken.iter().all(|(_, there)| there != at) && !self.stands_on(*at)
                });
            // star crumbs come down on their own night
            let find = Find::ALL[1 + (day as usize * 2 + k as usize * 3) % 7];
            if let Some(at) = free {
                self.town.life.lying[planet].push((find, at));
            }
        }
    }

    /// What lies on this planet to be picked up.
    pub fn lying(&self) -> &[(Find, Vec2)] {
        &self.town.life.lying[nth(self.planet)]
    }

    pub(crate) fn pick_finds(&mut self, events: &mut Vec<Event>) {
        if self.inside.is_some() || self.farmer.driving {
            return;
        }
        let (wrap, at) = (self.globe(), self.farmer.pos);
        let planet = nth(self.planet);
        let near = |place: Vec2| wrap.distance(place, at) < 32.0;
        let lying = &mut self.town.life.lying[planet];
        let Some(i) = lying.iter().position(|&(_, place)| near(place)) else {
            return;
        };
        let (find, place) = lying.remove(i);
        self.pocket(find, events);
        self.stars(place + vec2(0.0, -14.0), 5, 0.0);
    }

    pub(crate) fn pocket(&mut self, find: Find, events: &mut Vec<Event>) {
        let life = &mut self.town.life;
        life.pocket[find as usize] += 1;
        life.known |= 1 << find as u32;
        let at = self.farmer.pos;
        events.push(Event::Kept {
            find,
            x: at.x,
            y: at.y,
        });
    }

    /// Whoever is a good friend does a small thing for the farm when they drop by.
    pub(crate) fn lend_a_hand(&mut self, who: Who, events: &mut Vec<Event>) {
        let today = self.town.life.day + 1;
        let at = self.town.find(who).map_or(HOME, |v| v.pos);
        let on_farm = self.town.find(who).is_some_and(|v| v.spot.on_farm());
        if who == Who::Dash
            && self
                .town
                .find(who)
                .is_some_and(|v| v.spot == super::Spot::Mailbox)
        {
            self.bring_letters(events);
            return;
        }
        let bond = self.town.life.bond(who);
        if bond.level < 3 || bond.helped == today || !on_farm {
            return;
        }
        let warm = self.tuning.pie_lasts;
        let holds = (self.tuning.weld_tiles * 0.5) as u32;
        let mut load = self.crates[0];
        load.add(self.crates[1]);
        let dry: Vec<usize> = (0..self.tiles.len())
            .filter(|&i| {
                let tile = &self.tiles[i];
                tile.thirsty()
                    && tile.wet < self.tuning.wet * 0.5
                    && self.globe().distance(self.tile_at(i), at) < 340.0
            })
            .collect();
        // with nothing to do they are only visiting, and say nothing of helping
        let has_work = match who {
            Who::Crumb => self.town.warm < warm,
            Who::Burr => self.tractor.welds > 0 && self.tractor.strength < holds,
            Who::Dash => !load.is_none(),
            Who::Gasket => !self.robots.is_empty(),
            Who::Blip => !dry.is_empty(),
        };
        if !has_work {
            return;
        }
        self.town.life.bonds[who as usize].helped = today;
        match who {
            Who::Crumb => self.town.warm = warm,
            Who::Burr => {
                self.tractor.strength = holds;
                self.tractor.glad = 0.0;
            }
            Who::Dash => {
                self.crates = Default::default();
                self.deliver(load, true, HOPPER + vec2(0.0, -300.0), events);
            }
            Who::Gasket => {
                for r in &mut self.robots {
                    r.wear = 0.0;
                    r.oiled = -0.35;
                }
            }
            Who::Blip => {
                for i in dry {
                    self.tiles[i].wet = self.tuning.wet;
                }
            }
        }
        self.stars(at + vec2(0.0, -60.0), 7, 0.0);
        if let Some(v) = self.town.find_mut(who) {
            v.feel(Mood::Glad);
        }
        events.push(Event::LentAHand { who });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_loves_something_that_lies_about() {
        for who in Who::ALL {
            let loved = Find::ALL
                .into_iter()
                .filter(|&f| taste(who, Thing::Find(f)) == Taste::Loves)
                .count();
            assert_eq!(loved, 2, "{who:?}");
        }
        for find in Find::ALL {
            let loved = |w: &Who| taste(*w, Thing::Find(find)) == Taste::Loves;
            assert!(Who::ALL.iter().any(loved), "nobody loves {find:?}");
        }
    }

    #[test]
    fn finds_lie_in_the_open() {
        for planet in 0..PLANETS as u32 {
            let blocks = map(planet).blocks();
            let wrap = map(planet).globe(Wrap::Hexagon);
            for &at in nooks(planet) {
                for &(middle, r) in blocks {
                    let e = wrap.delta(middle, at);
                    let q = vec2(e.x / (r.x + 14.0), e.y / (r.y + 14.0)).length();
                    assert!(q > 1.0, "{at:?} on {planet} is in {middle:?}");
                }
                for tile in 0..map(planet).tiles() {
                    let far = wrap.distance(at, map(planet).tile_at(tile));
                    assert!(far > 54.0, "{at:?} on {planet} is on tile {tile}");
                }
            }
        }
    }
}
