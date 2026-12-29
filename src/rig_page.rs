//! The orders of the extractors, on the page the robots have theirs on: it has two tabs once the
//! first extractor runs. One sentence for each that runs on this planet, floor by floor, and a
//! button that tells all of them the same.

use crate::cave_art::Ore;
use crate::den::Job;
use crate::digs::{Blank, Dig, Seam};
use crate::later_art::{self, Extractor};
use crate::letters::{self, Face};
use crate::panel::{self, CARD, PAD, Placed, SIZE, button, turner};
use crate::pen::{pal::*, *};
use crate::{DECORATE, Event, Scene, TURN, World};
use engine::prelude::*;

const ROW_TOP: f32 = 122.0;
const ROW: f32 = 98.0;
/// Extractors to a page. No floor has more than two pages.
const ROWS: usize = 5;

/// An extractor that runs: its floor, its place there, and the heap it stands on.
pub type Told = (u32, usize, Ore);

/// The extractors by pages, each a floor or a part of one, by their places in the list.
fn pages(rigs: &[Told]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (i, rig) in rigs.iter().enumerate() {
        match out.last_mut() {
            Some(page) if page.len() < ROWS && rigs[page[0]].0 == rig.0 => page.push(i),
            _ => out.push(vec![i]),
        }
    }
    out
}

fn page_of(pages: &[Vec<usize>], rig: usize) -> usize {
    pages.iter().position(|p| p.contains(&rig)).unwrap_or(0)
}

fn placed(dig: &Dig, planet: u32, line: usize) -> Vec<Placed> {
    let top = ROW_TOP + ROW * line as f32;
    panel::place(&dig.sentence(planet), top - 2.0, 0, true)
}

/// Tells every extractor of the cave what the chosen one is told.
fn all_button() -> Rect {
    Rect::new(CARD.right() - 486.0, CARD.bottom() - 62.0, 236.0, 46.0)
}

/// The two tabs that stand out over the card, the robots' first.
pub fn tab(i: usize) -> Rect {
    Rect::new(CARD.x + 36.0 + i as f32 * 176.0, CARD.y - 34.0, 166.0, 44.0)
}

impl World {
    /// The extractors that run on this planet, floor by floor.
    pub fn told_rigs(&self) -> Vec<Told> {
        let mut out = Vec::new();
        for floor in 0..self.mine.floors() {
            if !self.mine.rigs(floor).iter().any(crate::Work::runs) {
                continue;
            }
            let heaps = crate::ores(crate::floor_plan(self.planet, floor));
            for (i, (w, (ore, _))) in self.mine.rigs(floor).iter().zip(heaps).enumerate() {
                if w.runs() {
                    out.push((floor, i, ore));
                }
            }
        }
        out
    }

    /// The extractor the farmer stands by in the cave, if it runs.
    pub fn rig_at_hand(&self) -> Option<(u32, usize)> {
        match self.job() {
            Job::Empty(i) | Job::Wait(i) => Some((self.floor(), i as usize)),
            _ => None,
        }
    }

    /// The page with the extractors' orders, at one of them or at the first.
    pub(crate) fn open_digs(&mut self, at: Option<(u32, usize)>, events: &mut Vec<Event>) {
        let rigs = self.told_rigs();
        if rigs.is_empty() {
            return;
        }
        let row = rigs.iter().position(|r| Some((r.0, r.1)) == at);
        self.rig_choice = Some((row.unwrap_or(0) as u32, 0));
        self.mine.read = true;
        self.farmer.moving = 0.0;
        self.go(Scene::Orders);
        events.push(Event::PanelOpened);
    }

    /// The other tab was asked for, by its button or by the mouse.
    pub(crate) fn turns_tab(&mut self, input: &Input, events: &mut Vec<Event>) -> bool {
        let digs = self.rig_choice.is_some();
        let other = if digs {
            !self.robots.is_empty()
        } else {
            !self.told_rigs().is_empty()
        };
        if !other {
            return false;
        }
        let pressed = input.newly_pressed(&self.prev);
        let at = input.pointer.map(|(x, y)| vec2(x as f32, y as f32));
        let click = pressed.mouse_left && at.is_some_and(|at| tab(usize::from(!digs)).contains(at));
        if !click && !pressed.held(DECORATE) {
            return false;
        }
        self.rig_choice = (!digs).then_some((0, 0));
        self.mine.read = true;
        if digs {
            self.choice = (0, 0);
        }
        events.push(Event::Chose);
        true
    }

    /// Off the page with the orders, to where the farmer was.
    pub(crate) fn leave_orders(&mut self, events: &mut Vec<Event>, ordered: bool) {
        self.rig_choice = None;
        self.go(if self.den.is_some() {
            Scene::Cave
        } else {
            Scene::Farm
        });
        self.farmer.busy = self.farmer.busy.max(0.2);
        events.push(Event::PanelClosed { ordered });
    }

    pub(crate) fn step_digs(&mut self, input: &Input, events: &mut Vec<Event>) {
        let rigs = self.told_rigs();
        let Some((row, blank)) = self.rig_choice.filter(|_| !rigs.is_empty()) else {
            self.leave_orders(events, false);
            return;
        };
        let pressed = input.newly_pressed(&self.prev);
        let (mut row, mut blank) = ((row as usize).min(rigs.len() - 1), blank as usize);
        let n = Dig::BLANKS.len();
        let mut turn = 0;
        let mut all = pressed.held(TURN);
        let mut close = pressed.b || pressed.start;
        if pressed.down {
            row = (row + 1) % rigs.len();
        } else if pressed.up {
            row = (row + rigs.len() - 1) % rigs.len();
        } else if pressed.right {
            blank = (blank + 1) % n;
        } else if pressed.left {
            blank = (blank + n - 1) % n;
        } else if pressed.a {
            turn = 1;
        }
        if let Some((x, y)) = input.pointer
            && (input.pointer != self.prev.pointer || pressed.mouse_left || pressed.mouse_right)
        {
            let at = vec2(x as f32, y as f32);
            let pages = pages(&rigs);
            let page = page_of(&pages, row);
            let hit = pages[page].iter().enumerate().find_map(|(line, &i)| {
                let (floor, rig, _) = rigs[i];
                let dig = &self.mine.rigs(floor)[rig].dig;
                let bits = placed(dig, self.planet, line);
                let bit = bits.iter().find(|bit| bit.pill().contains(at))?;
                Some((i, bit.blank?))
            });
            if let Some(hit) = hit {
                (row, blank) = hit;
                turn = i32::from(pressed.mouse_left) - i32::from(pressed.mouse_right);
            } else if pressed.mouse_left {
                if pages.len() > 1 && turner().contains(at) {
                    (row, blank) = (pages[(page + 1) % pages.len()][0], 0);
                } else if rigs.len() > 1 && all_button().contains(at) {
                    all = true;
                } else if !CARD.contains(at) && !tab(1).contains(at) || button().contains(at) {
                    close = true;
                }
            }
        }
        let choice = Some((row as u32, blank as u32));
        if choice != self.rig_choice {
            self.rig_choice = choice;
            events.push(Event::Chose);
        }
        let (floor, rig, own) = rigs[row];
        let dig = self.mine.rigs(floor)[rig].dig;
        if turn != 0 {
            let dig = dig.turned(Dig::BLANKS[blank], turn, own, self.planet);
            self.mine.rigs_mut(floor)[rig].tell(dig, own);
            events.push(Event::Turned);
        } else if all && rigs.len() > 1 {
            for &(floor, rig, heap) in &rigs {
                let dig = dig.meant(own, heap);
                self.mine.rigs_mut(floor)[rig].tell(dig, heap);
            }
            events.push(Event::Turned);
        }
        if close && self.scene_age > 8 {
            self.leave_orders(events, false);
        }
    }

    /// Whether all of them are told what this one is.
    fn all_told(&self, rigs: &[Told], row: usize) -> bool {
        let (floor, rig, own) = rigs[row];
        let dig = self.mine.rigs(floor)[rig].dig;
        rigs.iter()
            .all(|&(f, i, heap)| self.mine.rigs(f)[i].dig == dig.meant(own, heap))
    }
}

/// What the page says of what is chosen, in two lines.
fn help(w: &World, (floor, rig, own): Told, blank: Blank) -> [String; 2] {
    let work = &w.mine.rigs(floor)[rig];
    let dig = work.dig;
    let carts = crate::cart::rails(w.planet).is_some();
    match (blank, dig.what) {
        (Blank::What, _) if work.glass >= 1.0 && w.waits_for(work, own) => [
            format!(
                "There's still {} in its glass.",
                work.kind(own).count(work.glass as u32)
            ),
            "It begins once somebody empties it.".into(),
        ],
        (Blank::What, Seam::Here) => [
            "It digs the heap it stands on.".into(),
            "Nothing comes faster than that.".into(),
        ],
        (Blank::What, Seam::Ore(ore)) => [
            format!("{}. It isn't what lies there,", ore.does()),
            "so it comes half as fast.".into(),
        ],
        (Blank::What, Seam::Short) => [
            "It picks what you're farthest from having enough of.".into(),
            "What doesn't lie there comes half as fast.".into(),
        ],
        (Blank::Pace, _) if dig.slow => [
            "Half as fast, but it goes on for much longer.".into(),
            "For a glass you seldom come by.".into(),
        ],
        (Blank::Pace, _) => [
            "Its glass is full in no time, and then it stops.".into(),
            "For a glass that is emptied often.".into(),
        ],
        (Blank::Carry, _) if dig.floats => [
            "Nobody has to come for it. They go up one at a time,".into(),
            "and half of it falls out on the way.".into(),
        ],
        (Blank::Carry, _) if carts => [
            "The cart stops by it on every round,".into(),
            "and nothing is lost.".into(),
        ],
        (Blank::Carry, _) => [
            "You empty its glass, or your robots do,".into(),
            "and nothing is lost.".into(),
        ],
    }
}

/// The tabs over the card, once there is an extractor to tell anything.
pub fn tabs(w: &World, p: &mut Pen) {
    let digs = w.rig_choice.is_some();
    if !digs && w.told_rigs().is_empty() {
        return;
    }
    for (i, name) in ["Robots", "Extractors"].into_iter().enumerate() {
        let here = digs == (i == 1);
        if i == 0 && !here && w.robots.is_empty() {
            continue;
        }
        let at = tab(i);
        let color = if here { CREAM } else { GROUND_2 };
        p.tag("tab", i as u32)
            .sh1(color, 3.4, rr(at.x, at.y, at.w, at.h + 14.0, 14.0));
        let words = if here {
            name.to_string()
        } else {
            format!("{name} {{decorate}}")
        };
        let ink = if here { INK } else { BROWN };
        letters::centered(
            p.d,
            Face::Plain,
            at.center().x,
            at.y + 26.0,
            21.0,
            ink,
            &words,
        );
    }
}

pub fn draw(w: &World, p: &mut Pen) {
    let Some((row, chosen)) = w.rig_choice else {
        return;
    };
    let rigs = w.told_rigs();
    let row = (row as usize).min(rigs.len().saturating_sub(1));
    let pages = pages(&rigs);
    let Some(page) = pages.get(page_of(&pages, row)) else {
        return;
    };
    if pages.len() > 1 {
        let floor = rigs[page[0]].0;
        let name = if w.mine.floors() > 1 {
            ["The cave", "The cellar", "The bedroom"][floor.min(2) as usize].to_string()
        } else {
            format!("{} of {}", page_of(&pages, row) + 1, pages.len())
        };
        panel::draw_turner(p, &name);
    }
    for (line, &i) in page.iter().enumerate() {
        let (floor, rig, own) = rigs[i];
        let work = &w.mine.rigs(floor)[rig];
        let top = ROW_TOP + ROW * line as f32;
        let bits = placed(&work.dig, w.planet, line);
        p.tag("order", i as u32);
        if i == row {
            p.fill(
                GROUND_3,
                &rr(CARD.x + 16.0, top, CARD.w - 32.0, ROW - 6.0, 18.0),
            );
        }
        let (px, py) = (CARD.x + 84.0, top + 46.0);
        p.sh1(STONE, 2.6, ell(px, py, 43.0, 43.0));
        // a tall glass and a balloon want room, and stick out over the ring
        let k = if work.dig.slow { 0.47 } else { 0.58 };
        let told = later_art::Told {
            slow: work.dig.slow,
            balloon: None,
        };
        p.at(px, py + 27.0, 0.0, k, k, |p| {
            later_art::extractor(
                p,
                &Extractor {
                    on: true,
                    full: work.glass / work.dig.room(&w.tuning) as f32,
                    ore: work.kind(own).colors()[0],
                },
                told,
            );
        });
        if work.dig.floats {
            p.at(px + 25.0, py + 6.0, 0.0, 0.72, 0.72, |p| {
                later_art::balloon(p, vec2(0.0, 0.0), trig::sin(p.t * 1.7) * 4.0, 1.0);
            });
        }
        // the heap it stands on
        let name = match own {
            Ore::Metal => "Metal",
            Ore::Shard => "Shards",
            Ore::Ember => "Embers",
            Ore::Curl => "Curls",
        };
        let wide = letters::width(Face::Plain, name, 17.0) + 18.0;
        let plate = mix(own.colors()[0], CREAM, 0.55);
        p.sh1(plate, 1.8, rr(px - wide / 2.0, py + 22.0, wide, 23.0, 8.0));
        letters::centered(p.d, Face::Plain, px, py + 39.0, 17.0, INK, name);
        for bit in &bits {
            let Some(blank) = bit.blank else {
                letters::text(p.d, Face::Plain, bit.x, bit.y, SIZE, INK, bit.words);
                continue;
            };
            let on = i == row && blank as u32 == chosen;
            let color = match Dig::BLANKS[blank] {
                _ if on => GOLD,
                Blank::What => GLOVE,
                Blank::Pace | Blank::Carry => TEAL_L,
            };
            let at = bit.pill();
            p.sh1(
                color,
                if on { 3.4 } else { 2.0 },
                rr(at.x, at.y, at.w, at.h, 13.0),
            );
            letters::text(p.d, Face::Plain, bit.x + PAD, bit.y, SIZE, INK, bit.words);
        }
    }
    p.tag("panel", 3);
    if rigs.len() > 1 {
        let at = all_button();
        let same = w.all_told(&rigs, row);
        let color = if same { GROUND_2 } else { GOLD_L };
        p.sh1(color, 2.4, rr(at.x, at.y, at.w, at.h, 15.0));
        let (words, ink) = if same {
            ("All are told the same", BROWN)
        } else {
            ("Tell them all this {turn}", INK)
        };
        letters::centered(
            p.d,
            Face::Plain,
            at.center().x,
            at.y + 30.0,
            21.0,
            ink,
            words,
        );
    }
    let said = help(w, rigs[row], Dig::BLANKS[chosen as usize % 3]);
    for (i, words) in said.iter().enumerate() {
        let y = CARD.bottom() - 42.0 + i as f32 * 24.0;
        letters::text(p.d, Face::Plain, CARD.x + 36.0, y, 20.0, BROWN, words);
    }
}

const STONE: Color = Color::hex(0x5d6a8c);

impl World {
    /// Told to dig for something else than what is still in its glass.
    fn waits_for(&self, work: &crate::Work, own: Ore) -> bool {
        match work.dig.what {
            Seam::Here => work.kind(own) != own,
            Seam::Ore(ore) => work.kind(own) != ore,
            Seam::Short => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::digs::offers;
    use crate::{BOLTS, Tuning};

    fn everywhere(planet: u32) -> World {
        let mut w = World::new(1, Tuning::default());
        w.planet = planet;
        w.mine = crate::Mine::new(planet);
        for floor in 0..w.mine.floors() {
            w.mine.set_clear(floor);
            for work in w.mine.rigs_mut(floor) {
                work.bolts = BOLTS;
            }
        }
        w
    }

    /// Every sentence there is stays on the card and on its line, and what the page says of it
    /// beside its buttons.
    #[test]
    fn every_order_and_what_is_said_of_it_fit() {
        for planet in 0..5 {
            let mut w = everywhere(planet);
            let rigs = w.told_rigs();
            for &(floor, rig, own) in &rigs {
                let seams = offers(planet).into_iter().map(Seam::Ore);
                for what in seams.chain([Seam::Here, Seam::Short]) {
                    for (slow, floats) in
                        [(false, false), (true, false), (false, true), (true, true)]
                    {
                        let dig = Dig { what, slow, floats };
                        for bit in placed(&dig, planet, 0) {
                            let (right, bottom) = (bit.x + bit.w, bit.y + 11.0);
                            assert!(right < CARD.right() - 20.0, "{} ends at {right}", bit.words);
                            assert!(bottom <= ROW_TOP + ROW - 6.0, "{} at {bottom}", bit.words);
                        }
                        for glass in [0.0, 28.0] {
                            w.mine.rigs_mut(floor)[rig] = crate::Work {
                                bolts: BOLTS,
                                glass,
                                dig,
                                holds: Some(Ore::Shard),
                                ..crate::Work::default()
                            };
                            for blank in Dig::BLANKS {
                                for words in help(&w, (floor, rig, own), blank) {
                                    let wide = letters::width(Face::Plain, &words, 20.0);
                                    let room = all_button().x - CARD.x - 36.0 - 10.0;
                                    assert!(wide < room, "{words} is {wide} wide, for {room}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_page_is_of_one_floor() {
        for planet in 0..5 {
            let rigs = everywhere(planet).told_rigs();
            let pages = pages(&rigs);
            assert_eq!(pages.iter().map(Vec::len).sum::<usize>(), rigs.len());
            for page in &pages {
                assert!((1..=ROWS).contains(&page.len()));
                assert!(page.iter().all(|&i| rigs[i].0 == rigs[page[0]].0));
            }
        }
    }
}
