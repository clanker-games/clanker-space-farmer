//! The biology table: quirks for crops. A quirk is found out from an odd thing in the pocket,
//! caught by hand under the lens (`lens.rs`), and from then on mixed into a crop's seed or left
//! out of it as you like, two at a time. What is grown from such seed is a quirky crop: it is
//! still a melon or a berry wherever one is wanted, and a few places want it more.
//!
//! Nothing here draws from `World::rng`, and a farm that never uses the table grows as it did.
//! `lab_art.rs` draws it all.

use crate::CROPS;
use crate::crop_art::{Crop, RIPE};
use crate::crops::Crops;
use crate::farm::Tile;
use crate::lens::Lens;
use crate::life::{Find, Part};
use crate::looks::LONG;
use crate::planet::*;
use crate::{Event, Fly, Mote, Scene, World};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quirk {
    /// Slow, and every picking is two crops.
    Big,
    /// It grows nearly twice as fast.
    Hasty,
    /// Its soil dries three times as slowly.
    Thrifty,
    /// It is a lamp, and at night it grows on its own light, without water.
    Glowing,
    /// It sings, and robots near it work faster.
    Singing,
    /// Ripe, it walks to a crate by itself.
    Strolling,
}

impl Quirk {
    pub const ALL: [Quirk; 6] = [
        Quirk::Big,
        Quirk::Hasty,
        Quirk::Thrifty,
        Quirk::Glowing,
        Quirk::Singing,
        Quirk::Strolling,
    ];

    /// As it stands before a crop's name.
    pub fn name(self) -> &'static str {
        match self {
            Quirk::Big => "big",
            Quirk::Hasty => "hasty",
            Quirk::Thrifty => "thrifty",
            Quirk::Glowing => "glowing",
            Quirk::Singing => "singing",
            Quirk::Strolling => "strolling",
        }
    }

    /// On its jar.
    pub fn label(self) -> &'static str {
        match self {
            Quirk::Big => "Big",
            Quirk::Hasty => "Hasty",
            Quirk::Thrifty => "Thrifty",
            Quirk::Glowing => "Glowing",
            Quirk::Singing => "Singing",
            Quirk::Strolling => "Strolling",
        }
    }

    pub fn does(self) -> &'static str {
        match self {
            Quirk::Big => "Slow to grow, and each one counts for two.",
            Quirk::Hasty => "Grows nearly twice as fast.",
            Quirk::Thrifty => "One watering lasts three times as long.",
            Quirk::Glowing => "Lights the farm, and needs no water at night.",
            Quirk::Singing => "Robots near it work faster.",
            Quirk::Strolling => "Walks to a crate by itself, once it's ripe.",
        }
    }

    /// What a pie takes after when most of its filling had this one.
    pub fn in_a_pie(self) -> &'static str {
        match self {
            Quirk::Big => "A big one. It lasts and lasts.",
            Quirk::Hasty => "It tastes of hurry. Your gloves can hardly wait.",
            Quirk::Thrifty => "So juicy that your can stays full.",
            Quirk::Glowing => "You're glowing. No, really.",
            Quirk::Singing => "You can't stop humming, and the robots like it.",
            Quirk::Strolling => "Your boots want to go somewhere.",
        }
    }
}

/// Some quirks: none, one, or the two that a crop has room for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Quirks(u8);

impl Quirks {
    pub const NONE: Quirks = Quirks(0);

    pub fn of(quirks: &[Quirk]) -> Quirks {
        quirks.iter().fold(Quirks::NONE, |all, &q| all.with(q))
    }
    pub fn has(self, quirk: Quirk) -> bool {
        self.0 & (1 << quirk as u8) != 0
    }
    pub fn with(self, quirk: Quirk) -> Quirks {
        Quirks(self.0 | 1 << quirk as u8)
    }
    pub fn without(self, quirk: Quirk) -> Quirks {
        Quirks(self.0 & !(1 << quirk as u8))
    }
    pub fn how_many(self) -> usize {
        self.0.count_ones() as usize
    }
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
    pub fn within(self, other: Quirks) -> bool {
        self.0 & !other.0 == 0
    }
    pub fn iter(self) -> impl Iterator<Item = Quirk> {
        Quirk::ALL.into_iter().filter(move |&q| self.has(q))
    }

    /// A crop with these, as it is called.
    pub fn name(self, crop: Crop) -> String {
        let mut out = String::new();
        for quirk in self.iter() {
            out.push_str(quirk.name());
            out.push(' ');
        }
        out.push_str(crop.plural());
        out
    }
}

/// Quirks a crop has room for.
pub const ROOM: usize = 2;

/// So many crops with the same quirks, of a kind by its place in `Crop`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Odd {
    pub crop: u32,
    pub quirks: Quirks,
    pub n: u32,
}

/// Which of the crops in a basket, a crate or a robot's load are quirky. How many crops there
/// are is told elsewhere: these are some of them, and `trim` keeps it so.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Odds(pub Vec<Odd>);

impl Odds {
    pub fn add(&mut self, crop: usize, quirks: Quirks, n: u32) {
        if quirks.is_none() || n == 0 {
            return;
        }
        let crop = crop as u32;
        match self
            .0
            .iter_mut()
            .find(|o| o.crop == crop && o.quirks == quirks)
        {
            Some(odd) => odd.n += n,
            None => {
                self.0.push(Odd { crop, quirks, n });
                self.0.sort_by_key(|o| (o.crop, o.quirks));
            }
        }
    }

    pub fn join(&mut self, other: Odds) {
        for o in other.0 {
            self.add(o.crop as usize, o.quirks, o.n);
        }
    }

    /// How many of one crop are quirky.
    pub fn of(&self, crop: usize) -> u32 {
        let these = self.0.iter().filter(|o| o.crop as usize == crop);
        these.map(|o| o.n).sum()
    }

    pub fn all(&self) -> u32 {
        self.0.iter().map(|o| o.n).sum()
    }

    /// How many have a quirk, or any at all: of one crop, or of both.
    pub fn count(&self, quirk: Option<Quirk>, crop: Option<usize>) -> u32 {
        let these = self.0.iter().filter(|o| fits(o, quirk, crop));
        these.map(|o| o.n).sum()
    }

    /// Takes `n` of those `count` counts, and tells how many of each crop they were.
    pub fn take(&mut self, quirk: Option<Quirk>, crop: Option<usize>, n: u32) -> Crops {
        let mut left = n;
        let mut out = Crops::NONE;
        for o in &mut self.0 {
            if fits(o, quirk, crop) {
                let n = o.n.min(left);
                left -= n;
                o.n -= n;
                out.0[o.crop as usize % CROPS] += n;
            }
        }
        self.0.retain(|o| o.n > 0);
        out
    }

    /// `n` of the `had` crops of a kind go: the plain ones first, then these, which it gives.
    pub fn shift(&mut self, crop: usize, n: u32, had: u32) -> Odds {
        let plain = had.saturating_sub(self.of(crop));
        self.pull(crop, n.saturating_sub(plain))
    }

    fn pull(&mut self, crop: usize, n: u32) -> Odds {
        let mut left = n;
        let mut out = Odds::default();
        for o in &mut self.0 {
            if o.crop as usize == crop {
                let n = o.n.min(left);
                left -= n;
                o.n -= n;
                out.add(crop, o.quirks, n);
            }
        }
        self.0.retain(|o| o.n > 0);
        out
    }

    /// There can be no more of these than there are crops.
    pub fn trim(&mut self, all: Crops) {
        for (crop, n) in all.0.into_iter().enumerate() {
            let over = self.of(crop).saturating_sub(n);
            if over > 0 {
                self.pull(crop, over);
            }
        }
    }
}

fn fits(o: &Odd, quirk: Option<Quirk>, crop: Option<usize>) -> bool {
    quirk.is_none_or(|q| o.quirks.has(q)) && crop.is_none_or(|c| o.crop as usize == c)
}

/// What lasts of the table, and all of it is saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lab {
    /// Its box has come open.
    pub open: bool,
    /// The quirks in the jars.
    pub known: Quirks,
    /// Those caught for each crop, by its place in `Crop`.
    #[serde(deserialize_with = "crate::kept::padded")]
    pub caught: [Quirks; CROPS],
    /// Those in the quirky seed of each.
    #[serde(deserialize_with = "crate::kept::padded")]
    pub mix: [Quirks; CROPS],
    /// Crops that walked to a crate by themselves.
    pub strolled: u32,
    /// Drops looked at under the lens, so no two are the same.
    pub drops: u32,
}

impl Lab {
    pub fn mix(&self, crop: Crop) -> Quirks {
        self.mix[crop as usize]
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        for (mix, caught) in self.mix.iter().zip(&self.caught) {
            if mix.how_many() > ROOM || !mix.within(*caught) || !caught.within(self.known) {
                return Err(format!("the table holds {self:?}"));
            }
        }
        if !self.known.within(Quirks::of(&Quirk::ALL)) {
            return Err(format!("the jars hold {:?}", self.known));
        }
        Ok(())
    }
}

/// What the odd thing in the pocket turns out to have in it.
pub fn germ_in(find: Find) -> Quirk {
    match find {
        Find::Crumb | Find::Feather => Quirk::Glowing,
        Find::Shell | Find::Spring => Quirk::Singing,
        Find::Sock | Find::Ticket => Quirk::Strolling,
        Find::Stone | Find::Button => Quirk::Thrifty,
    }
}

/// The last thing the table said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Said {
    /// A jar with nothing in it yet.
    Empty,
    /// This find had this in it.
    Found(Find, Quirk),
    /// The jar for it is full: the find goes back in the pocket.
    Known(Find),
    /// None of these is in the pocket.
    NoFind,
    /// There are two already.
    Full,
    /// A pinkroot has no use for it.
    NeverDrinks,
}

/// The table's page while it is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bench {
    /// The crop on it, by its place in the planet's pair.
    pub crop: u32,
    pub said: Option<Said>,
    /// Steps since that, or since the mix last changed.
    pub age: u32,
}

/// What can be chosen on the page: two dishes, six jars and eight finds, in that order.
pub const PLACES: u32 = 16;
pub const JARS: u32 = 2;
pub const FINDS: u32 = 8;

/// A ripe crop on its way to a crate, on its own two feet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroller {
    pub pos: Vec2,
    pub crop: Crop,
    pub quirks: Quirks,
    pub n: u32,
    /// The crate it goes to.
    pub to: u32,
    /// 1 when it looks right, -1 left.
    pub face: f32,
    pub phase: f32,
    /// How far it goes in a radian of its phase.
    pub stride: Vec2,
    /// Seconds since it set off.
    pub age: f32,
}

/// Radians of a stroll in a second.
const STEPS: f32 = 11.0;
/// Whoever is still under way after so long goes over whatever is in the way.
const LOST: f32 = 40.0;
/// How far off singing is heard, by robots and by the farmer.
pub const EARSHOT: f32 = 190.0;
/// Steps from one note of the crops' song to the next.
const BEAT: u32 = 22;

/// How many a ripe plant counts for: two hang on a limestalk, and a big one is one more.
fn counts(crop: Crop, quirks: Quirks) -> u32 {
    1 + u32::from(crop == Crop::Stalk) + u32::from(quirks.has(Quirk::Big))
}

impl World {
    /// Where the table stands.
    pub fn table(&self) -> Option<Vec2> {
        let lab = |p: &&(crate::town_art::Prop, Vec2)| p.0 == crate::town_art::Prop::Lab;
        self.map().props.iter().find(lab).map(|p| p.1)
    }

    /// The quirks of the seed in the farmer's hand.
    pub fn in_hand(&self) -> Quirks {
        if self.farmer.quirky {
            self.lab.mix(self.farmer.seed)
        } else {
            Quirks::NONE
        }
    }

    /// Which of the planet's crops there is quirky seed of.
    pub fn quirky_seeds(&self) -> [bool; CROPS] {
        Crop::ALL.map(|crop| !self.lab.mix(crop).is_none())
    }

    /// The next seed in the pouch: each crop, and after it its quirky kind if there is one.
    pub(crate) fn next_seed(&mut self) {
        let f = &mut self.farmer;
        if !f.quirky && !self.lab.mix[f.seed as usize].is_none() {
            f.quirky = true;
        } else {
            f.quirky = false;
            f.seed = f.seed.other();
        }
    }

    /// Takes what is ripe on a tile: which crop, how many it counts for, and its quirks.
    pub(crate) fn reap(
        &mut self,
        tile: usize,
        events: &mut Vec<Event>,
    ) -> Option<(Crop, u32, Quirks)> {
        let quirks = self.tiles[tile].quirks;
        let crop = self.tiles[tile].pick(self.tuning.vine_picks)?;
        self.sew_on(tile, crop, events);
        Some((crop, counts(crop, quirks), quirks))
    }

    /// Seconds a crop with these quirks needs for each stage.
    pub fn stage_for(&self, crop: Crop, quirks: Quirks) -> f32 {
        let mut lasts = self.tuning.stage_of(crop);
        if quirks.has(Quirk::Big) {
            lasts *= self.tuning.big_slow;
        }
        if quirks.has(Quirk::Hasty) {
            lasts /= self.tuning.hasty;
        }
        // a cloudberry does its growing after dark
        if crop == Crop::Cloud && self.part() == Part::Night {
            lasts /= 2.0;
        }
        lasts
    }

    /// How much a tile dries in this step, in steps, and whether it has light of its own to
    /// grow by with no water.
    pub(crate) fn pace_of(&self, tile: &Tile) -> (f32, bool) {
        let dries = 1.0 / self.holds_water(tile);
        let lit = tile.quirks.has(Quirk::Glowing) && (self.is_dark() || self.part() == Part::Night);
        (dries, lit)
    }

    /// Whether a place is within earshot of a crop that sings.
    pub fn is_sung_to(&self, at: Vec2) -> bool {
        self.tiles
            .iter()
            .enumerate()
            .any(|(i, t)| sings(t) && self.globe().distance(at, self.tile_at(i)) < EARSHOT)
    }

    /// How many times as fast the robot at a place goes for the music, crops' or pie's.
    pub(crate) fn to_the_beat(&self, at: Vec2) -> f32 {
        if self.taste() == Some(Quirk::Singing) || self.is_sung_to(at) {
            self.tuning.sung
        } else {
            1.0
        }
    }

    /// What the warm pie inside the farmer takes after.
    pub fn taste(&self) -> Option<Quirk> {
        // it is the farmer's, and does nothing on a farm they are not on
        (self.town.flavor).filter(|_| self.town.warm > 0.0 && !self.afar)
    }

    /// One step of what quirky crops do by themselves: some walk off, and some sing.
    pub(crate) fn step_quirks(&mut self, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        self.set_off(events);
        self.stroll(blocks, events);
        self.sing(events);
    }

    /// The nearest crate with room for one more crop than is on its way already.
    fn crate_for(&self, at: Vec2, n: u32) -> Option<usize> {
        let free = |c: usize| {
            let coming = self.strollers.iter().filter(|s| s.to as usize == c);
            let there: u32 = self.crates[c].sum() + coming.map(|s| s.n).sum::<u32>();
            there + n <= self.crate_room()
        };
        let far = |c: &usize| self.globe().distance(at, self.map().crates[*c]);
        (0..2)
            .filter(|&c| free(c))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    fn set_off(&mut self, events: &mut Vec<Event>) {
        for i in 0..self.tiles.len() {
            let tile = &self.tiles[i];
            if !tile.quirks.has(Quirk::Strolling)
                || tile.ripe().is_none()
                || tile.since < self.tuning.stroll_after
            {
                continue;
            }
            let at = self.tile_at(i);
            let n = tile.crop.map_or(1, |crop| counts(crop, tile.quirks));
            let Some(to) = self.crate_for(at, n) else {
                continue;
            };
            let Some((crop, n, quirks)) = self.reap(i, events) else {
                continue;
            };
            let way = self.globe().delta(at, self.map().crates[to]);
            self.strollers.push(Stroller {
                pos: at,
                crop,
                quirks,
                n,
                to: to as u32,
                face: if way.x < 0.0 { -1.0 } else { 1.0 },
                phase: 0.0,
                stride: Vec2::ZERO,
                age: 0.0,
            });
            self.clods(at, 4, 0.0);
            events.push(Event::SetOff {
                crop,
                x: at.x,
                y: at.y,
            });
        }
    }

    fn stroll(&mut self, blocks: &[(Vec2, Vec2)], events: &mut Vec<Event>) {
        let wrap = self.globe();
        let mut walkers = std::mem::take(&mut self.strollers);
        walkers.retain_mut(|s| {
            s.age += DT;
            // first it climbs out
            if s.age < 0.45 {
                return true;
            }
            let c = s.to as usize;
            let to = self.map().crates[c] + vec2(0.0, 12.0);
            let way = wrap.delta(s.pos, to);
            if way.length() < 26.0 {
                self.crates[c][s.crop] += s.n;
                self.crate_odds[c].add(s.crop as usize, s.quirks, s.n);
                self.lab.strolled += s.n;
                self.fx.push(crate::Fx {
                    mote: Mote::Crop {
                        crop: s.crop,
                        to: Fly::Crate(c as u32),
                        late: 0.0,
                        rooted: false,
                        quirks: s.quirks,
                    },
                    at: s.pos,
                    age: 0.0,
                });
                self.thuds[c] = -0.4;
                events.push(Event::Strolled {
                    crop: s.crop,
                    x: to.x,
                    y: to.y,
                });
                return false;
            }
            let quick = if s.quirks.has(Quirk::Hasty) { 1.6 } else { 1.0 };
            let step = way.normalized() * (self.tuning.stroll_speed * quick * DT);
            s.pos = if s.age > LOST {
                wrap.norm(s.pos + step)
            } else {
                walk(wrap, blocks, s.pos, step)
            };
            // up and down the picture its steps are half as long, and twice as many
            let beat = STEPS * quick * (1.0 + step.normalized().y.abs()) * DT;
            s.phase += beat;
            s.stride = step / beat;
            if way.x.abs() > 6.0 {
                s.face = way.x.signum();
            }
            true
        });
        self.strollers = walkers;
    }

    /// The place in the song that is sung now: which of so many beats.
    pub fn beat(&self, of: u32) -> u32 {
        self.steps / BEAT % of
    }

    /// The crops near the farmer sing in turn, along their row: each has a note of its own, so
    /// what is planted where makes the tune.
    fn sing(&mut self, events: &mut Vec<Event>) {
        if !self.steps.is_multiple_of(BEAT) || self.inside.is_some() || self.afar {
            return;
        }
        let mut sung = 0;
        for i in 0..self.tiles.len() {
            let Some(note) = self.note_of(i) else {
                continue;
            };
            let at = self.tile_at(i);
            if sung == 3
                || self.beat(note.1) != note.2
                || self.globe().distance(self.farmer.pos, at) > EARSHOT * 1.8
            {
                continue;
            }
            sung += 1;
            self.tiles[i].sang = 0.0;
            events.push(Event::Sang {
                note: note.0,
                x: at.x,
                y: at.y,
            });
        }
    }

    /// The note a singing tile has, out of how many beats its turn comes, and on which.
    fn note_of(&self, i: usize) -> Option<(u8, u32, u32)> {
        let tile = &self.tiles[i];
        let crop = tile.crop.filter(|_| sings(tile) && tile.stage >= RIPE)?;
        // five notes that go together whatever is sung with whatever
        const NOTES: [u8; 8] = [1, 3, 5, 8, 2, 5, 6, 8];
        let (row, beat, of) = if let Some(plot) = self.plot(i) {
            // an own field sings eight to a row, as the long one does
            let (c, r) = (usize::from(plot.cell.0), usize::from(plot.cell.1));
            (r % 4, c % 8, 8)
        } else if field_of(i) == 2 {
            ((i - PLOT * 2) / 8 % 4, (i - PLOT * 2) % 8, 8)
        } else {
            (row_of(i), i % COLS, COLS)
        };
        let note = NOTES[(row + crop.index() * 4) % 8];
        Some((note, of as u32, beat as u32))
    }

    /// Nothing counts more quirky crops than it holds.
    pub(crate) fn trim_odds(&mut self) {
        self.farmer.odds.trim(self.farmer.basket);
        for c in 0..2 {
            self.crate_odds[c].trim(self.crates[c]);
        }
        for r in &mut self.robots {
            r.odds.trim(r.load);
        }
    }

    /// The box comes open: the first two jars are full.
    pub(crate) fn open_lab(&mut self) {
        self.lab.open = true;
        self.lab.known = self.lab.known.with(Quirk::Big).with(Quirk::Hasty);
    }

    pub(crate) fn open_bench(&mut self, events: &mut Vec<Event>) {
        self.bench = Bench {
            crop: (self.crops().iter())
                .position(|&c| c == self.farmer.seed)
                .unwrap_or(0) as u32,
            said: None,
            age: 1000,
        };
        self.pick = JARS;
        self.farmer.moving = 0.0;
        self.go(Scene::Lab);
        events.push(Event::PanelOpened);
    }

    /// The crop on the table.
    pub fn on_bench(&self) -> Crop {
        let there = self.crops();
        there[self.bench.crop as usize % there.len()]
    }

    /// The two in the dishes: the one on the table, and the other of its planet.
    pub fn dishes(&self) -> [Crop; 2] {
        Crop::pair(self.on_bench().planet() as u32)
    }

    fn say(&mut self, said: Option<Said>) {
        self.bench.said = said;
        self.bench.age = 0;
    }

    pub(crate) fn step_bench(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick_looks();
        self.bench.age = self.bench.age.saturating_add(1);
        let pressed = input.newly_pressed(&self.prev);
        let way = [
            (pressed.left, vec2(-1.0, 0.0)),
            (pressed.right, vec2(1.0, 0.0)),
            (pressed.up, vec2(0.0, -1.0)),
            (pressed.down, vec2(0.0, 1.0)),
        ];
        let was = self.pick;
        if let Some((_, way)) = way.into_iter().find(|w| w.0) {
            self.pick = toward(self.pick, way, PLACES, crate::lab_art::place);
        }
        let mut acts = pressed.a;
        let mut leaves = pressed.b || pressed.start;
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left)
        {
            let at = vec2(x as f32, y as f32);
            if let Some(i) = (0..PLACES).find(|&i| crate::lab_art::place(i).contains(at)) {
                self.pick = i;
                acts |= pressed.mouse_left;
            } else if pressed.mouse_left && crate::lab_art::done_pill().contains(at) {
                leaves = true;
            }
        }
        if self.pick != was {
            events.push(Event::Chose);
        }
        if self.scene_age < 8 {
            return;
        }
        if leaves {
            self.back();
            self.farmer.busy = self.farmer.busy.max(0.3);
        } else if acts {
            self.use_bench(events);
        }
    }

    fn use_bench(&mut self, events: &mut Vec<Event>) {
        if self.pick < JARS {
            let crop = self.dishes()[self.pick as usize];
            let mut at = self.crops().iter().position(|&c| c == crop).unwrap_or(0);
            if crop == self.on_bench() {
                // where all ten grow, a second press brings the next two
                at = (at + 2) % self.crops().len().max(2);
            }
            self.bench.crop = at as u32;
            self.say(None);
            events.push(Event::Turned);
        } else if self.pick < FINDS {
            let quirk = Quirk::ALL[(self.pick - JARS) as usize];
            self.use_jar(quirk, events);
        } else {
            let find = Find::ALL[(self.pick - FINDS) as usize];
            self.try_find(find, events);
        }
    }

    /// What is in an odd thing: it is used up, unless there is nothing new in it.
    fn try_find(&mut self, find: Find, events: &mut Vec<Event>) {
        let quirk = germ_in(find);
        let n = &mut self.town.life.pocket[find as usize];
        if *n == 0 {
            self.say(Some(Said::NoFind));
            events.push(Event::Refused);
        } else if self.lab.known.has(quirk) {
            self.say(Some(Said::Known(find)));
            events.push(Event::Refused);
        } else {
            *n -= 1;
            self.lab.known = self.lab.known.with(quirk);
            self.say(Some(Said::Found(find, quirk)));
            self.pick = JARS + quirk as u32;
            events.push(Event::FoundOut { quirk });
        }
    }

    fn use_jar(&mut self, quirk: Quirk, events: &mut Vec<Event>) {
        let crop = self.on_bench();
        let k = crop as usize;
        if !self.lab.known.has(quirk) {
            self.say(Some(Said::Empty));
            events.push(Event::Refused);
        } else if quirk == Quirk::Thrifty && !crop.drinks() {
            self.say(Some(Said::NeverDrinks));
            events.push(Event::Refused);
        } else if self.lab.mix[k].has(quirk) {
            self.lab.mix[k] = self.lab.mix[k].without(quirk);
            self.say(None);
            events.push(Event::Mixed { crop });
        } else if self.lab.mix[k].how_many() >= ROOM {
            self.say(Some(Said::Full));
            events.push(Event::Refused);
        } else if self.lab.caught[k].has(quirk) {
            self.lab.mix[k] = self.lab.mix[k].with(quirk);
            self.say(None);
            events.push(Event::Mixed { crop });
        } else {
            self.lab.drops += 1;
            self.lens = Some(Lens::new(crop, quirk, self.lab.drops));
            self.go(Scene::Lens);
            events.push(Event::LensOpened);
        }
    }

    pub(crate) fn step_lens(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let Some(lens) = &mut self.lens else {
            self.go(Scene::Lab);
            return;
        };
        let was = lens.done;
        lens.step(input, self.tuning.dropper_speed, events);
        let (crop, quirk, done) = (lens.crop, lens.quirk, lens.done);
        let k = crop as usize;
        if was == 0 && done > 0 {
            self.lab.caught[k] = self.lab.caught[k].with(quirk);
            self.lab.mix[k] = self.lab.mix[k].with(quirk);
            // that is the seed anybody would want to try now
            self.farmer.seed = crop;
            self.farmer.quirky = true;
            events.push(Event::Spliced { crop, quirk });
        }
        let leaves = if done > 0 {
            done > 260 || done > 130 && (pressed.a || pressed.start || pressed.mouse_left)
        } else {
            pressed.b || pressed.start
        };
        if leaves {
            self.lens = None;
            self.go(Scene::Lab);
            self.say(None);
            // the page is under the farm's clock again, and the press that left does nothing
            self.scene_age = 0;
        }
    }

    pub(crate) fn check_lab(&self) -> Result<(), String> {
        self.lab.check()?;
        let within = |odds: &Odds, all: Crops| (0..CROPS).all(|i| odds.of(i) <= all.0[i]);
        if !within(&self.farmer.odds, self.farmer.basket)
            || !(0..2).all(|c| within(&self.crate_odds[c], self.crates[c]))
            || !self.robots.iter().all(|r| within(&r.odds, r.load))
        {
            return Err("more quirky crops than crops".to_string());
        }
        for s in &self.strollers {
            let on = self.globe().holds(s.pos);
            if !on || s.to > 1 || !s.crop.grows_on(self.planet) || s.n > 2 {
                return Err(format!("{s:?} strolls"));
            }
        }
        for (i, tile) in self.tiles.iter().enumerate() {
            if tile.quirks.how_many() > ROOM || tile.crop.is_none() && !tile.quirks.is_none() {
                return Err(format!("tile {i} is {tile:?}"));
            }
        }
        Ok(())
    }

    /// How a pie of what is in the basket would turn out: the quirk most of its filling has.
    pub fn filling(&self) -> Option<Quirk> {
        let n = self.tuning.pie_crops;
        let of = |q: Quirk| {
            let each = (self.pair().into_iter())
                .map(|c| self.farmer.odds.count(Some(q), Some(c as usize)).min(n));
            each.sum::<u32>()
        };
        let best = Quirk::ALL.into_iter().rev().max_by_key(|&q| of(q))?;
        // half of it at least
        (of(best) >= n.max(1)).then_some(best)
    }
}

/// It has a mouth, and uses it.
fn sings(tile: &Tile) -> bool {
    tile.quirks.has(Quirk::Singing) && tile.stage + 1 >= RIPE
}

/// The next place on the page in a direction, or the same if there is none.
pub(crate) fn toward(from: u32, way: Vec2, places: u32, place: impl Fn(u32) -> Rect) -> u32 {
    let at = |i: u32| place(i).center();
    let cost = |i: u32| {
        let e = at(i) - at(from);
        let on = e.dot(way);
        let aside = (e.x * way.y - e.y * way.x).abs();
        (on > 8.0 && aside < on * 2.4).then_some(on + aside * 1.6)
    };
    (0..places)
        .filter_map(|i| Some((cost(i)?, i)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(from, |(_, i)| i)
}

/// Seconds since a tile last sang, before it ever did.
pub(crate) const SILENT: f32 = LONG;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_crops_go_first_and_odd_ones_are_never_made_up() {
        let mut odds = Odds::default();
        let big = Quirks::of(&[Quirk::Big]);
        let both = Quirks::of(&[Quirk::Big, Quirk::Singing]);
        odds.add(0, big, 3);
        odds.add(0, both, 2);
        odds.add(1, big, 1);
        assert_eq!((odds.of(0), odds.of(1), odds.all()), (5, 1, 6));
        assert_eq!(odds.count(Some(Quirk::Singing), None), 2);
        // ten melons, five of them plain: six that go are five plain and one odd
        let gone = odds.shift(0, 6, 10);
        assert_eq!((gone.all(), odds.of(0)), (1, 4));
        odds.trim(Crops::pair(0, [2, 9]));
        assert_eq!((odds.of(0), odds.of(1)), (2, 1));
        assert_eq!(odds.take(None, None, 9), Crops::pair(0, [2, 1]));
        assert_eq!(odds, Odds::default());
    }

    #[test]
    fn every_place_on_the_page_is_reached_with_the_arrows() {
        let ways = [
            vec2(1.0, 0.0),
            vec2(-1.0, 0.0),
            vec2(0.0, 1.0),
            vec2(0.0, -1.0),
        ];
        for from in 0..PLACES {
            let mut seen = vec![from];
            let mut next = 0;
            while next < seen.len() {
                for way in ways {
                    let to = toward(seen[next], way, PLACES, crate::lab_art::place);
                    if !seen.contains(&to) {
                        seen.push(to);
                    }
                }
                next += 1;
            }
            assert_eq!(seen.len() as u32, PLACES, "from {from}: {seen:?}");
        }
    }

    #[test]
    fn four_quirks_have_to_be_found_out_and_every_find_holds_one() {
        let found = Quirks::of(&Find::ALL.map(germ_in));
        assert_eq!(found.how_many(), 4);
        assert!(!found.has(Quirk::Big) && !found.has(Quirk::Hasty));
    }
}
