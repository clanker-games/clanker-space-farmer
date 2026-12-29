//! The hand that decorates: a tray of pieces along the bottom, and a glove over the farm that
//! sets them down, takes them up, turns and paints them. The farm goes on meanwhile.

use crate::decor::{Body, CELL, Cost, No, PAINTS, Piece, Placed, Set, Use, cell_for};
use crate::decor_art::{self, About, coat};
use crate::letters::{self, Face};
use crate::looks::LONG;
use crate::pen::{pal::*, *};
use crate::rooms::{FLOOR, ROOM};
use crate::talk::purse;
use crate::view::VIEW;
use crate::{Event, Ore, Scene, World, planet::T};
use engine::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// What the glove holds. It is still in the box until it is set down, so nothing is ever only
/// in the hand.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub piece: Piece,
    /// It was taken up from the ground, and the hand is empty once it stands again.
    pub moved: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hands {
    /// Where on the planet the hand is.
    pub at: Vec2,
    pub held: Option<Held>,
    pub turn: u8,
    pub paint: u8,
    /// The arrows choose from the tray and not a place on the ground.
    pub tray: bool,
    /// Which set the tray shows, and which of its cards is chosen.
    pub set: u32,
    pub pick: u32,
    /// Steps an arrow has been held.
    held_for: u32,
    /// The mouse moved last, so the hand is where it points, and steps since it did.
    by_mouse: bool,
    still: u32,
    /// Where the last piece of a run was laid with the button held since.
    laid: Option<Vec2>,
    /// Why the last piece did not go down, and seconds since.
    pub no: Option<No>,
    since_no: f32,
    /// For the eye alone: where the held piece is on its way to the hand, how it swings from
    /// it, and seconds since it was taken.
    seen: Vec2,
    swing: f32,
    swung: f32,
    since: f32,
}

const TRAY: Rect = Rect::new(18.0, 566.0, 1244.0, 142.0);
const CARDS_X: f32 = TRAY.x + 12.0;
const CARD_W: f32 = 118.0;

fn card_at(i: u32) -> Rect {
    Rect::new(
        CARDS_X + i as f32 * CARD_W,
        TRAY.y + 10.0,
        CARD_W - 5.0,
        TRAY.h - 20.0,
    )
}

fn tab_at(i: u32) -> Rect {
    Rect::new(TRAY.x + 22.0 + i as f32 * 146.0, TRAY.y - 34.0, 140.0, 40.0)
}

/// Turn, paint and done.
fn knob(i: u32) -> Rect {
    Rect::new(
        CARDS_X + 8.0 * CARD_W + 8.0,
        TRAY.y + 10.0 + i as f32 * 42.0,
        TRAY.right() - CARDS_X - 8.0 * CARD_W - 20.0,
        38.0,
    )
}

/// Over the floor of the farmer's room, and no farther.
fn indoors(at: Vec2) -> Vec2 {
    vec2(at.x.clamp(60.0, 588.0), at.y.clamp(FLOOR + 12.0, 392.0))
}

impl World {
    /// The pieces the tray shows.
    fn tray_pieces(set: u32) -> Vec<Piece> {
        Set::ALL[set as usize % Set::ALL.len()].pieces().collect()
    }

    /// The farmer may decorate: the first box has come.
    pub fn can_decorate(&self) -> bool {
        self.decor.begun
    }

    pub fn begin_decorating(&mut self, events: &mut Vec<Event>) {
        let at = if self.at_home() {
            vec2(ROOM.x * 0.5 + 6.0, 330.0)
        } else {
            self.globe().norm(self.farmer.pos + vec2(0.0, 40.0))
        };
        self.hands = Some(Hands {
            at,
            held: None,
            turn: 0,
            paint: 0,
            tray: true,
            set: 0,
            pick: 0,
            held_for: 0,
            by_mouse: false,
            still: 0,
            laid: None,
            no: None,
            since_no: LONG,
            seen: at,
            swing: 0.0,
            swung: 0.0,
            since: LONG,
        });
        self.farmer.moving = 0.0;
        if self.rest.take().is_some() {
            self.farmer.begin(crate::farmer_art::Act::None);
        }
        self.farmer.facing = crate::Facing::Down;
        self.go(Scene::Decorate);
        events.push(Event::PanelOpened);
    }

    fn end_decorating(&mut self, events: &mut Vec<Event>) {
        self.hands = None;
        self.farmer.busy = self.farmer.busy.max(0.3);
        self.back();
        events.push(Event::Decorated);
    }

    /// The farm by itself, while the farmer's hands are elsewhere.
    fn farm_by_itself(&mut self, events: &mut Vec<Event>) {
        let blocks = self.map().blocks();
        self.steps += 1;
        if self.round > 0 {
            self.round = self.round.saturating_add(1);
        }
        self.tick_looks();
        self.step_lights();
        self.grow(events);
        self.park();
        crate::robots::step(self, blocks, events);
        self.step_water(events);
        self.step_quirks(blocks, events);
        // before the day goes on, so it is as late there as it is here
        self.step_afar(events);
        self.step_town(blocks, events);
        self.step_decor(events);
        self.extract(events);
        self.step_crew(events);
        self.step_pups(events);
        self.tick_news();
    }

    pub(crate) fn step_decorate(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.farm_by_itself(events);
        let Some(mut h) = self.hands.take() else {
            self.go(Scene::Farm);
            return;
        };
        let pressed = input.newly_pressed(&self.prev);
        h.since = (h.since + DT).min(LONG);
        h.since_no = (h.since_no + DT).min(LONG);
        let pointer = input.pointer.map(|(x, y)| vec2(x as f32, y as f32));
        if input.pointer != self.prev.pointer && self.scene_age > 1 || pressed.mouse_left {
            h.by_mouse = true;
            h.still = 0;
        } else {
            h.still = h.still.saturating_add(1);
        }
        let arrows = vec2(input.axis_x(), input.axis_y());
        if arrows != Vec2::ZERO && h.still > 120 || pressed.a {
            h.by_mouse = false;
        }
        let over = pointer
            .filter(|_| h.by_mouse)
            .is_some_and(|at| TRAY.contains(at) || self.tab_under(at).is_some());
        let mut leaves = pressed.held(crate::DECORATE);
        if over {
            if let Some(at) = pointer {
                leaves |= self.click_tray(&mut h, at, pressed.mouse_left, events);
            }
        } else if h.tray && !h.by_mouse {
            leaves |= self.choose_from_tray(&mut h, &pressed, events);
        } else {
            self.move_hand(&mut h, input, pointer, arrows);
            leaves |= self.use_hand(&mut h, input, &pressed, events);
        }
        if pressed.start && !over {
            h.tray = !h.tray;
            h.by_mouse = false;
            events.push(Event::Chose);
        }
        if pressed.held(crate::TURN) {
            self.turn(&mut h, events);
        }
        if pressed.held(crate::PAINT) {
            self.paint(&mut h, events);
        }
        self.swing(&mut h);
        self.look_after(&h);
        self.hands = Some(h);
        if leaves && self.scene_age > 8 {
            self.end_decorating(events);
        }
    }

    fn tab_under(&self, at: Vec2) -> Option<u32> {
        (0..Set::ALL.len() as u32).find(|&i| tab_at(i).contains(at))
    }

    /// The mouse over the tray. True when it leaves.
    fn click_tray(
        &mut self,
        h: &mut Hands,
        at: Vec2,
        click: bool,
        events: &mut Vec<Event>,
    ) -> bool {
        let n = World::tray_pieces(h.set).len() as u32;
        if let Some(i) = (0..n).find(|&i| card_at(i).contains(at)) {
            if h.pick != i {
                h.pick = i;
                events.push(Event::Chose);
            }
            if click {
                self.take_from_tray(h, events);
            }
        } else if click && let Some(set) = self.tab_under(at) {
            h.set = set;
            h.pick = 0;
            events.push(Event::Turned);
        } else if click && let Some(k) = (0..3).find(|&i| knob(i).contains(at)) {
            match k {
                0 => self.turn(h, events),
                1 => self.paint(h, events),
                _ => return true,
            }
        }
        false
    }

    /// The arrows over the tray. True when it leaves.
    fn choose_from_tray(
        &mut self,
        h: &mut Hands,
        pressed: &Input,
        events: &mut Vec<Event>,
    ) -> bool {
        let sets = Set::ALL.len() as u32;
        let was = (h.set, h.pick);
        if pressed.up {
            h.set = (h.set + sets - 1) % sets;
        } else if pressed.down {
            h.set = (h.set + 1) % sets;
        }
        let n = World::tray_pieces(h.set).len() as u32;
        h.pick = h.pick.min(n - 1);
        if pressed.right {
            h.pick = (h.pick + 1) % n;
        } else if pressed.left {
            h.pick = (h.pick + n - 1) % n;
        }
        if was != (h.set, h.pick) {
            events.push(if was.0 == h.set {
                Event::Chose
            } else {
                Event::Turned
            });
        }
        if pressed.a && self.scene_age > 8 {
            self.take_from_tray(h, events);
        }
        pressed.b
    }

    /// The chosen card's piece into the hand, or a pack of them bought first.
    fn take_from_tray(&mut self, h: &mut Hands, events: &mut Vec<Event>) {
        let Some(&piece) = World::tray_pieces(h.set).get(h.pick as usize) else {
            return;
        };
        if self.decor.stored(piece) == 0 && !self.buy_pack(piece, events) {
            return;
        }
        if h.held.is_none_or(|held| held.piece != piece) {
            // it comes as it is on its card
            h.turn = 0;
            h.paint = 0;
        }
        h.held = Some(Held {
            piece,
            moved: false,
        });
        h.since = 0.0;
        h.tray = false;
        h.laid = None;
        h.seen = h.at;
        events.push(Event::Chose);
    }

    fn move_hand(&mut self, h: &mut Hands, input: &Input, pointer: Option<Vec2>, arrows: Vec2) {
        let wrap = self.ground();
        if h.by_mouse {
            let Some(at) = pointer else { return };
            if self.at_home() {
                h.at = indoors(crate::room_art::in_room(at));
                return;
            }
            // the arrows and the window's edges move what is seen
            let mut pan = arrows * 8.0;
            if h.still < 240 {
                pan.x += f32::from(at.x > VIEW.x - 26.0) * 7.0 - f32::from(at.x < 26.0) * 7.0;
                pan.y += f32::from(at.y > VIEW.y - 6.0) * 7.0 - f32::from(at.y < 26.0) * 7.0;
            }
            self.cam = wrap.norm(self.cam + pan);
            h.at = wrap.norm(self.cam + at - VIEW * 0.5);
            return;
        }
        if arrows == Vec2::ZERO {
            h.held_for = 0;
            return;
        }
        // a step at once, and then more and more quickly
        let n = h.held_for;
        h.held_for += 1;
        let steps = n == 0 || n > 14 && (n - 14).is_multiple_of(if n > 70 { 2 } else { 4 });
        let fresh = input.newly_pressed(&self.prev);
        if steps || fresh.left || fresh.right || fresh.up || fresh.down {
            // from the middle of a cell to the next
            let at = vec2(
                (h.at.x / CELL).floor() + 0.5 + arrows.x,
                (h.at.y / CELL).floor() + 0.5 + arrows.y,
            );
            h.at = if self.at_home() {
                indoors(at * CELL)
            } else {
                wrap.norm(at * CELL)
            };
        }
    }

    /// Down, up, away. True when it leaves.
    fn use_hand(
        &mut self,
        h: &mut Hands,
        input: &Input,
        pressed: &Input,
        events: &mut Vec<Event>,
    ) -> bool {
        let (down, first) = (input.a || input.mouse_left, pressed.a || pressed.mouse_left);
        if !down {
            h.laid = None;
        }
        if let Some(held) = h.held {
            if pressed.b || pressed.mouse_right {
                // back into the box, where it is already
                h.held = None;
                h.since = LONG;
                events.push(Event::PutAway);
                return false;
            }
            if first
                || down
                    && h.laid
                        .is_some_and(|was| self.next_in_run(h, held.piece, was))
            {
                self.set_down(h, held, first, events);
            }
            return false;
        }
        let under = self.piece_at(h.at);
        if first && let Some(i) = under {
            let placed = self.take_up(i, events);
            h.held = Some(Held {
                piece: placed.piece,
                moved: true,
            });
            h.turn = placed.turn;
            h.paint = placed.paint;
            h.at = placed.at(self.ground());
            h.seen = h.at;
            h.since = 0.0;
        } else if pressed.mouse_right
            && let Some(i) = under
        {
            self.take_up(i, events);
            events.push(Event::PutAway);
        }
        pressed.b
    }

    /// Whether the hand has come a whole piece on from the last one laid.
    fn next_in_run(&self, h: &Hands, piece: Piece, was: Vec2) -> bool {
        if !piece.card().joins {
            return false;
        }
        let e = self.ground().delta(was, self.lands(h, piece));
        let whole = |x: f32| {
            let n = x / T;
            (n - n.round()).abs() < 0.05
        };
        e.length() > 1.0 && whole(e.x) && whole(e.y)
    }

    /// The middle of where a piece in the hand would stand.
    fn lands(&self, h: &Hands, piece: Piece) -> Vec2 {
        self.would(h, piece).at(self.ground())
    }

    fn would(&self, h: &Hands, piece: Piece) -> Placed {
        let turn = h.turn % piece.card().turns;
        Placed {
            piece,
            cell: cell_for(self.ground(), piece, turn, h.at),
            turn,
            paint: if piece.card().paints { h.paint } else { 0 },
            on: true,
            since: LONG,
            touched: LONG,
        }
    }

    fn set_down(&mut self, h: &mut Hands, held: Held, first: bool, events: &mut Vec<Event>) {
        let new = self.would(h, held.piece);
        match self.put(new.piece, new.turn, new.paint, new.cell, events) {
            Ok(()) => {
                let at = new.at(self.ground());
                if !self.at_home() {
                    self.dust(at + vec2(0.0, 2.0));
                }
                h.laid = Some(at);
                h.no = None;
                if held.moved || self.decor.stored(held.piece) == 0 {
                    h.held = None;
                    // the arrows go back for more
                    h.tray = !held.moved;
                }
            }
            Err(no) => {
                if first {
                    h.no = Some(no);
                    h.since_no = 0.0;
                    events.push(Event::Refused);
                }
            }
        }
    }

    /// Turns what is in the hand, or what is under it, where it stands.
    fn turn(&mut self, h: &mut Hands, events: &mut Vec<Event>) {
        if let Some(held) = h.held {
            let turns = held.piece.card().turns;
            if turns > 1 {
                h.turn = (h.turn + 1) % turns;
                h.swung += 5.0;
                events.push(Event::Turned);
            }
        } else if let Some(i) = self.piece_at(h.at) {
            let mut p = self.laid_out_mut().remove(i);
            let turns = p.piece.card().turns;
            // the next way that has room, about the same middle
            for k in 1..turns {
                let turn = (p.turn + k) % turns;
                let cell = cell_for(self.ground(), p.piece, turn, p.at(self.ground()));
                if self.fits(p.piece, turn, cell).is_ok() {
                    (p.turn, p.cell, p.since) = (turn, cell, 0.0);
                    events.push(Event::Turned);
                    break;
                }
            }
            self.laid_out_mut().insert(i, p);
        } else if self.at_home() {
            self.home.boards = (self.home.boards + 1) % crate::room_art::BOARDS.len() as u8;
            events.push(Event::Turned);
        }
    }

    fn paint(&mut self, h: &mut Hands, events: &mut Vec<Event>) {
        if let Some(held) = h.held {
            if held.piece.card().paints {
                h.paint = (h.paint + 1) % PAINTS;
                events.push(Event::Painted);
            }
        } else if let Some(i) = self.piece_at(h.at) {
            let p = &mut self.laid_out_mut()[i];
            if p.piece.card().paints {
                p.paint = (p.paint + 1) % PAINTS;
                p.touched = 0.0;
                events.push(Event::Painted);
            }
        } else if self.at_home() {
            self.home.paper = (self.home.paper + 1) % crate::room_art::PAPERS;
            events.push(Event::Painted);
        }
    }

    /// What is held hangs from the glove, and swings behind it.
    fn swing(&self, h: &mut Hands) {
        let to = match h.held {
            Some(held) => self.lands(h, held.piece),
            None => h.at,
        };
        let step = self.ground().delta(h.seen, to) * 0.34;
        h.seen = self.ground().norm(h.seen + step);
        h.swung += (-step.x * 1.1 - h.swing * 160.0 - h.swung * 9.0) * DT;
        h.swing = (h.swing + h.swung * DT).clamp(-0.6, 0.6);
    }

    /// The camera goes after the hand once it nears an edge.
    fn look_after(&mut self, h: &Hands) {
        if h.by_mouse || self.at_home() {
            return;
        }
        let wrap = self.ground();
        // the tray hides the lower part of the farm
        let e = wrap.delta(self.cam + vec2(0.0, -70.0), h.at);
        let past = |x: f32, room: f32| x - x.clamp(-room, room);
        let by = vec2(past(e.x, 300.0), past(e.y, 110.0));
        self.cam = wrap.norm(self.cam + by * 0.12);
    }

    /// What there is to say of what the hand is at.
    fn hand_says(&self, h: &Hands) -> String {
        if h.since_no < 1.4
            && let Some(no) = h.no
        {
            return no.says().into();
        }
        if h.tray && !h.by_mouse {
            let Some(&piece) = World::tray_pieces(h.set).get(h.pick as usize) else {
                return String::new();
            };
            let card = piece.card();
            if let (Cost::Earned(words), 0) = (card.cost, self.decor.got[piece as usize]) {
                return format!("A keepsake. {words}");
            }
            if matches!(card.cost, Cost::Earned(_)) && self.decor.stored(piece) == 0 {
                return format!("{}, out somewhere already", card.name);
            }
            return if self.decor.stored(piece) > 0 {
                format!("{}    {{a}} Take one", card.name)
            } else if card.pack > 1 {
                format!("{}    {{a}} Buy {}", card.name, card.pack)
            } else {
                format!("{}    {{a}} Buy one", card.name)
            };
        }
        if let Some(held) = h.held {
            let run = if held.piece.card().joins {
                ", held for a row"
            } else {
                ""
            };
            return format!("{{a}} Set it down{run}    {{b}} Put it away");
        }
        match self.piece_at(h.at) {
            Some(i) => format!(
                "{}    {{a}} Take it up",
                self.laid_out()[i].piece.card().name
            ),
            None if self.at_home() => {
                "{start} Tray    {paint} New paper    {turn} New floor    {b} Done".into()
            }
            None => "{start} The tray    {b} Done".into(),
        }
    }
}

pub fn draw(w: &World, d: &mut DrawList) {
    let Some(h) = &w.hands else { return };
    let t = (w.clock / 5) as f32 / 12.0;
    let shows = !(h.tray && !h.by_mouse);
    if w.at_home() {
        crate::room_art::draw(w, d);
        if shows {
            crate::room_art::over(w, &mut Pen::new(d, t), |p| hand(w, h, p, &|at| at));
        }
    } else {
        crate::view::farm(w, d);
        let cam = vec2(w.cam.x.round(), w.cam.y.round());
        let on = |at: Vec2| w.globe().delta(cam, at) + VIEW * 0.5;
        if shows {
            hand(w, h, &mut Pen::new(d, t), &on);
        }
    }
    let mut p = Pen::new(d, t);
    tray(w, h, &mut p);
    // what the buttons do, and what is there to spend
    let words = w.hand_says(h);
    if !words.is_empty() {
        let bad = h.since_no < 1.4;
        let shake = if bad {
            wobble(h.since_no / 0.5, 3.0) * 9.0
        } else {
            0.0
        };
        let wide = letters::width(Face::Plain, &words, 26.0) + 48.0;
        p.tag("hand_says", 0).sh1(
            if bad { RED_L } else { CREAM },
            3.0,
            rr(640.0 - wide / 2.0 + shake, 20.0, wide, 48.0, 16.0),
        );
        letters::centered(p.d, Face::Plain, 640.0 + shake, 53.0, 26.0, INK, &words);
    }
    spend(w, h, &mut p);
    if let Some((news, age)) = w.news {
        crate::hud::banner(w, &mut p, news, age);
    }
}

/// The cogs there are, or before the cavern's cards the ore.
fn spend(w: &World, h: &Hands, p: &mut Pen) {
    if Set::ALL[h.set as usize % Set::ALL.len()] == Set::Cavern {
        p.tag("purse", 1)
            .sh1(CREAM, 3.0, rr(18.0, 20.0, 212.0, 48.0, 16.0));
        for (i, ore) in Ore::BOONS.into_iter().enumerate() {
            let x = 40.0 + i as f32 * 68.0;
            gem(p, x, 44.0, ore);
            let words = w.ore_left(ore).to_string();
            letters::text(p.d, Face::Loud, x + 14.0, 53.0, 22.0, INK, &words);
        }
        return;
    }
    let mine = w.town.cogs.to_string();
    let wide = letters::width(Face::Loud, &mine, 24.0) + 58.0;
    p.tag("purse", 1)
        .sh1(CREAM, 3.0, rr(18.0, 20.0, wide, 48.0, 16.0));
    purse(p, 42.0, 53.0, 24.0, INK, &mine);
}

/// The corners of the ground a piece covers.
fn corners(p: &mut Pen, q: Vec2, r: Vec2, color: Color, grow: f32) {
    let r = r + vec2(grow, grow);
    let arm = (r.x.min(r.y) * 0.8).min(12.0);
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let c = q + vec2(sx * r.x, sy * r.y);
        let points = [c + vec2(-sx * arm, 0.0), c, c + vec2(0.0, -sy * arm)];
        p.path(&points, 6.4, INK);
        p.path(&points, 3.2, color);
    }
}

fn hand(w: &World, h: &Hands, p: &mut Pen, on: &dyn Fn(Vec2) -> Vec2) {
    let beat = trig::sin(w.clock as f32 * 0.12);
    let Some(held) = h.held else {
        let q = on(h.at);
        if let Some(i) = w.piece_at(h.at) {
            let it = &w.laid_out()[i];
            let at = on(it.at(w.ground()));
            p.tag("mark", 1);
            corners(p, at, it.half(), GLOVE, 2.0 + beat * 1.5);
        }
        if !h.by_mouse {
            p.tag("hand", 0);
            glove(p, q + vec2(6.0, -10.0 + beat * 2.0), false);
        }
        return;
    };
    let new = w.would(h, held.piece);
    let fits = w.fits(new.piece, new.turn, new.cell);
    let at = on(new.at(w.ground()));
    p.tag("mark", 1);
    let color = if fits.is_ok() { LEAF } else { RED };
    p.fill_a(
        color,
        0.3,
        &rr(
            at.x - new.half().x,
            at.y - new.half().y,
            new.half().x * 2.0,
            new.half().y * 2.0,
            8.0,
        ),
    );
    corners(
        p,
        at,
        new.half(),
        if fits.is_ok() { GLOVE } else { RED_L },
        beat,
    );
    // it hangs from the glove by its top
    let card = held.piece.card();
    let up = 12.0 + beat * 2.0 + (1.0 - ease(h.since / 0.2)) * -12.0;
    let q = on(h.seen);
    let tall = card.tall;
    let k = 1.0 + wobble(h.since / 0.5, 1.5) * 0.16;
    p.tag("held", 0)
        .at(q.x, q.y - up - tall, h.swing, 1.0 / k, k, |p| {
            p.at(0.0, tall, 0.0, 1.0, 1.0, |p| {
                decor_art::piece(p, &new, &About::default())
            });
        });
    p.tag("hand", 0);
    glove(p, vec2(q.x, q.y - up - tall - 2.0), true);
}

/// The big glove, pointing down at what it is over or holding on to it.
fn glove(p: &mut Pen, at: Vec2, holds: bool) {
    p.at(at.x, at.y, PI * 0.5, 1.5, 1.5, |p| {
        p.at(-9.0, 0.0, 0.0, 1.0, 1.0, |p| {
            p.glove(
                0.0,
                0.0,
                0.0,
                1.0,
                false,
                if holds { Hand::Fist } else { Hand::Hold },
                RED,
            )
        });
    });
}

fn tray(w: &World, h: &Hands, p: &mut Pen) {
    // it comes up from below
    let down = (1.0 - ease(w.scene_age as f32 / 14.0)) * 200.0;
    p.at(0.0, down, 0.0, 1.0, 1.0, |p| {
        for i in 0..Set::ALL.len() {
            let at = tab_at(i as u32);
            let here = h.set == i as u32;
            let up = if here { 6.0 } else { 0.0 };
            p.tag("tab", i as u32).sh1(
                if here { CREAM } else { GLOVE_S },
                3.0,
                rr(at.x, at.y - up, at.w, at.h + 20.0, 14.0),
            );
        }
        p.tag("tray", 0)
            .sh1(CREAM, 3.4, rr(TRAY.x, TRAY.y, TRAY.w, TRAY.h, 20.0));
        let set = tab_at(h.set);
        p.fill(
            CREAM,
            &rr(set.x + 1.0, TRAY.y - 6.0, set.w - 2.0, 14.0, 0.0),
        );
    });
    for (i, set) in Set::ALL.into_iter().enumerate() {
        let at = tab_at(i as u32);
        let here = h.set == i as u32;
        letters::centered(
            p.d,
            Face::Plain,
            at.center().x,
            at.y + if here { 20.0 } else { 26.0 } + down,
            21.0,
            if here { INK } else { BROWN_S },
            set.name(),
        );
    }
    for (i, piece) in World::tray_pieces(h.set).into_iter().enumerate() {
        card(w, h, p, i as u32, piece, down);
    }
    let piece = h.held.map(|held| held.piece);
    let card = piece.map(|piece| piece.card());
    for (i, words) in ["{turn} Turn", "{paint} Paint", "Done"]
        .into_iter()
        .enumerate()
    {
        let at = knob(i as u32);
        let can = match i {
            0 => card.is_none_or(|c| c.turns > 1),
            1 => card.is_none_or(|c| c.paints),
            _ => true,
        };
        let color = if i == 2 {
            LEAF
        } else if can {
            GOLD_L
        } else {
            GLOVE_S
        };
        p.tag("knob", i as u32)
            .sh1(color, 2.6, rr(at.x, at.y + down, at.w, at.h, 13.0));
        letters::centered(
            p.d,
            Face::Plain,
            at.center().x,
            at.y + 26.0 + down,
            21.0,
            if i == 2 {
                GLOVE
            } else if can {
                INK
            } else {
                BROWN
            },
            words,
        );
        if i == 1
            && can
            && let Some(piece) = piece
        {
            let (light, _) = coat(piece, h.paint);
            p.sh1(
                light,
                2.0,
                ell(at.right() - 26.0, at.y + 19.0 + down, 10.0, 10.0),
            );
        }
    }
}

fn card(w: &World, h: &Hands, p: &mut Pen, i: u32, piece: Piece, down: f32) {
    let at = card_at(i);
    let at = Rect::new(at.x, at.y + down, at.w, at.h);
    let card = piece.card();
    let here = h.pick == i && (h.tray || h.by_mouse && h.held.is_none())
        || h.held.is_some_and(|held| held.piece == piece);
    let n = w.decor.stored(piece);
    p.tag("card", i);
    let back = if here { GOLD_L } else { GROUND_3 };
    if here {
        p.sh1(back, 2.6, rr(at.x, at.y, at.w, at.h, 14.0));
    } else {
        p.fill(back, &rr(at.x, at.y, at.w, at.h, 14.0));
    }
    // as large as the card has room for
    let (wide, tall) = (card.foot.0 as f32 * CELL + 14.0, card.tall + 6.0);
    let k = ((at.w - 14.0) / wide).min((at.h - 38.0) / tall).min(1.25);
    let hop = if here { bounce(p.t).abs() * 3.0 } else { 0.0 };
    let foot = at.y + at.h
        - 34.0
        - if card.body == Body::Flat {
            26.0
        } else {
            // a deep one comes down past its middle
            (card.foot.1 as f32 - 1.0) * CELL / 2.0 * k
        };
    let shown = Placed {
        piece,
        cell: (0, 0),
        turn: 0,
        paint: if here && card.paints { h.paint } else { 0 },
        on: true,
        since: LONG,
        touched: LONG,
    };
    // what is still to be earned shows only its shape
    let was = p.gloom;
    if matches!(card.cost, Cost::Earned(_)) && w.decor.got[piece as usize] == 0 {
        p.gloom = (if here { GOLD } else { GLOVE_S }, 0.86);
    }
    p.at(at.center().x, foot - hop, 0.0, k, k, |p| {
        decor_art::piece(
            p,
            &shown,
            &About {
                seed: i,
                on_card: true,
                ..About::default()
            },
        )
    });
    p.gloom = was;
    let y = at.bottom() - 9.0;
    if n > 0 {
        letters::centered(
            p.d,
            Face::Loud,
            at.center().x,
            y,
            18.0,
            INK,
            &format!("x{n}"),
        );
    } else {
        let can = w.can_buy(piece);
        let color = if can { INK } else { RED };
        let middle = at.center().x;
        match card.cost {
            Cost::Cogs(n) => {
                let words = n.to_string();
                let wide = letters::width(Face::Loud, &words, 18.0) + 20.0;
                purse(p, middle - wide / 2.0 + 8.0, y, 18.0, color, &words);
            }
            Cost::Ore(ore, n) => {
                let words = n.to_string();
                let wide = letters::width(Face::Loud, &words, 18.0) + 20.0;
                gem(p, middle - wide / 2.0 + 8.0, y - 6.0, ore);
                letters::text(
                    p.d,
                    Face::Loud,
                    middle - wide / 2.0 + 20.0,
                    y,
                    18.0,
                    color,
                    &words,
                );
            }
            // not yet
            Cost::Earned(_) => {}
        }
    }
    if card.pack > 1 && n == 0 {
        letters::text(
            p.d,
            Face::Loud,
            at.x + 8.0,
            at.y + 20.0,
            14.0,
            BROWN_S,
            &format!("x{}", card.pack),
        );
    }
}

/// A bit of an ore, to count in.
fn gem(p: &mut Pen, x: f32, y: f32, ore: Ore) {
    let [color, dark, shine] = ore.colors();
    let out = match ore {
        Ore::Shard => poly(&[
            (x - 4.0, y + 8.0),
            (x - 5.6, y - 3.0),
            (x, y - 10.0),
            (x + 5.6, y - 2.0),
            (x + 4.0, y + 8.0),
        ]),
        _ => ell(x, y, 7.6, 7.6),
    };
    let out = p.sh1(color, 1.7, out);
    p.shade(dark, &out, &ell(x + 5.0, y + 5.0, 6.0, 6.0));
    p.fill(shine, &ell(x - 2.4, y - 3.0, 1.9, 1.5));
}

/// What A would do with a piece on the farm, in words.
pub fn touches(placed: &Placed) -> &'static str {
    match placed.piece.card().touch {
        Some(Use::Light) => {
            if placed.on {
                "Put out the light"
            } else {
                "Light it"
            }
        }
        Some(Use::Seat) => "Sit down",
        Some(Use::Play(words)) => words,
        None => "",
    }
}
