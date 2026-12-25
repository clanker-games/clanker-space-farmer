//! Space Farmer: a farm on a tiny planet that wraps round, and small robots that take it over.
//!
//! `tuning.toml` holds the numbers. `docs/plan.md` says what this first playable is for.

mod cave;
mod cave_art;
mod crop_art;
mod farm;
mod farmer_art;
mod glyphs;
mod hud;
mod later_art;
mod launch;
mod lessons;
mod letters;
mod looks;
mod orders;
mod panel;
mod pen;
mod place_art;
mod planet;
mod robot_art;
mod robots;
mod scenarios;
mod sheet;
mod tractor_art;
mod view;
mod weld;
mod weld_art;

pub use crop_art::{Crop, RIPE};
pub use farm::{Chore, Facing, Farmer, Stuck, Tile, Tractor};
pub use lessons::LESSONS;
pub use orders::{Blank, Order, What};
pub use planet::*;
pub use robot_art::Kind;
pub use robots::{Nap, Robot};
pub use sheet::SHEETS;
pub use weld::{SEAM, Weld};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The numbers a person tunes while watching: `tuning.toml` says what each is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub start: String,
    pub wrap: Wrap,
    pub goal: u32,
    pub wakes: [u32; 4],
    pub walk_speed: f32,
    pub chore: f32,
    pub can: u32,
    pub big_can: u32,
    pub big_can_at: u32,
    pub basket: u32,
    pub stage: f32,
    pub wet: f32,
    pub reseed: f32,
    pub robot_speed: [f32; 4],
    pub robot_chore: f32,
    pub robot_can: u32,
    pub picker_load: u32,
    pub hauler_load: u32,
    pub crate_room: u32,
    pub wind: f32,
    pub robot_life: f32,
    pub wear_slows: f32,
    pub drive_speed: f32,
    pub weld_tiles: f32,
    pub torch_speed: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Began,
    Stepped,
    Swapped {
        crop: Crop,
    },
    Planted {
        crop: Crop,
        by_hand: bool,
        x: f32,
        y: f32,
    },
    Watered {
        by_hand: bool,
        x: f32,
        y: f32,
    },
    Filled {
        by_hand: bool,
        x: f32,
        y: f32,
    },
    Ripened {
        crop: Crop,
        x: f32,
        y: f32,
    },
    Reseeded {
        crop: Crop,
        x: f32,
        y: f32,
    },
    Picked {
        crop: Crop,
        by_hand: bool,
        x: f32,
        y: f32,
    },
    Crated {
        x: f32,
        y: f32,
    },
    Lifted {
        x: f32,
        y: f32,
    },
    Delivered {
        n: u32,
        by_hand: bool,
    },
    Woke {
        kind: Kind,
    },
    /// The farmer has the big can.
    BigCan,
    PanelOpened,
    Chose,
    Turned,
    PanelClosed {
        ordered: bool,
    },
    Oiled {
        robot: u32,
        x: f32,
        y: f32,
    },
    WeldBegan,
    Welded {
        clean: f32,
    },
    Engine,
    Plowed {
        x: f32,
        y: f32,
    },
    Cracked {
        x: f32,
        y: f32,
    },
    /// The furrow met its own start.
    Round,
    Full,
    Launched,
    Away,
    Ended,
}

impl Event {
    /// Where it happened, if it has a place.
    fn place(&mut self) -> Option<(&mut f32, &mut f32)> {
        match self {
            Event::Planted { x, y, .. }
            | Event::Watered { x, y, .. }
            | Event::Filled { x, y, .. }
            | Event::Ripened { x, y, .. }
            | Event::Reseeded { x, y, .. }
            | Event::Picked { x, y, .. }
            | Event::Crated { x, y }
            | Event::Lifted { x, y }
            | Event::Oiled { x, y, .. }
            | Event::Plowed { x, y }
            | Event::Cracked { x, y } => Some((x, y)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    Title,
    Farm,
    Orders,
    Weld,
    Launch,
    End,
    /// A model sheet, for whoever draws the game.
    Sheet,
}

/// Where a flying crop goes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fly {
    Farmer,
    Rocket,
    Crate(u32),
}

/// Something small that shows for a moment.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mote {
    /// Shows once `late` is over; a rooted one stands in the ground until then.
    Crop {
        crop: Crop,
        to: Fly,
        late: f32,
        rooted: bool,
    },
    Drop {
        dx: f32,
    },
    Dust {
        dx: f32,
        size: f32,
    },
    Clod {
        dx: f32,
        up: f32,
    },
    Steam {
        dx: f32,
    },
    Star {
        dx: f32,
        dy: f32,
    },
    Plus {
        n: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fx {
    pub mote: Mote,
    pub at: Vec2,
    /// Seconds; below 0 it is still to come.
    pub age: f32,
}

impl Fx {
    pub fn life(&self) -> f32 {
        match self.mote {
            Mote::Crop { late, .. } => 0.45 + late,
            Mote::Drop { .. } => 0.4,
            Mote::Dust { .. } => 0.7,
            Mote::Clod { .. } => 0.5,
            Mote::Steam { .. } => 0.9,
            Mote::Star { .. } => 0.55,
            Mote::Plus { .. } => 1.1,
        }
    }
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub prev: Input,
    pub scene: Scene,
    /// Steps since the scene began.
    pub scene_age: u32,
    /// Steps on the farm, which the end card tells as the time.
    pub steps: u32,
    /// Steps since the start, whatever the scene: the clock of every pose.
    pub clock: u32,
    pub cam: Vec2,
    pub farmer: Farmer,
    pub tiles: Vec<Tile>,
    /// Melons and droopberries in the red crate and the blue one.
    pub crates: [[u32; 2]; 2],
    pub cargo: [u32; 2],
    /// Times the farmer has filled the can.
    pub fills: u32,
    pub by_hand: u32,
    pub by_robots: u32,
    pub robots: Vec<Robot>,
    pub ids: Ids,
    pub tractor: Tractor,
    pub weld: Option<Weld>,
    /// The robot and the blank chosen in the orders.
    pub choice: (u32, u32),
    pub fx: Vec<Fx>,
    /// The rocket's swallow, 1 to 0.
    pub gulp: f32,
    /// Seconds since something landed in each crate.
    pub thuds: [f32; 2],
    pub told_full: bool,
    /// Steps since the furrow met its start, 0 before.
    pub round: u32,
    /// The news across the screen: what it is of, and steps since.
    pub news: Option<(News, u32)>,
    pub lessons: Lessons,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum News {
    Woke(Kind),
    BigCan,
    Round,
    Cracked,
    Full,
}

impl World {
    fn blank(seed: u64, tuning: Tuning) -> World {
        let farmer = Farmer::new(tuning.can);
        World {
            rng: Rng::new(seed),
            prev: Input::NONE,
            scene: Scene::Title,
            scene_age: 0,
            steps: 0,
            clock: 0,
            cam: farmer.pos + vec2(0.0, -30.0),
            farmer,
            tiles: farm::field(false),
            crates: [[0; 2]; 2],
            cargo: [0; 2],
            fills: 0,
            by_hand: 0,
            by_robots: 0,
            robots: Vec::new(),
            ids: Ids::default(),
            tractor: Tractor {
                pos: TRACTOR,
                face: 1.0,
                roll: 0.0,
                moving: false,
                down: false,
                strength: 0,
                welds: 0,
                run: 0.0,
                nose: 0.0,
                pitch: 0.0,
                glad: looks::LONG,
                turn: 1.0,
            },
            weld: None,
            choice: (0, 0),
            fx: Vec::new(),
            gulp: 0.0,
            thuds: [looks::LONG; 2],
            told_full: false,
            round: 0,
            news: None,
            lessons: Lessons::default(),
            tuning,
        }
    }

    /// The rocket has all it needs.
    pub fn full(&self) -> bool {
        self.cargo.iter().all(|&n| n >= self.tuning.goal)
    }

    pub(crate) fn wake(&mut self, kind: Kind) {
        let id = self.ids.next_id();
        self.robots.push(Robot::new(id, kind));
        self.steam(DOOR + vec2(0.0, -14.0), 5, 0.0);
        self.stars(DOOR + vec2(0.0, -30.0), 5, 0.12);
    }

    pub(crate) fn fly(&mut self, crop: Crop, from: Vec2, to: Fly, n: u32) {
        for i in 0..n.min(6) {
            self.fx.push(Fx {
                mote: Mote::Crop {
                    crop,
                    to,
                    late: i as f32 * 0.07,
                    rooted: false,
                },
                at: from,
                age: 0.0,
            });
        }
        if to == Fly::Rocket {
            let dy = if crop == Crop::Melon { -70.0 } else { -96.0 };
            self.fx.push(Fx {
                mote: Mote::Plus { n },
                at: HOPPER + vec2(0.0, dy),
                age: 0.0,
            });
        }
    }

    pub(crate) fn splash(&mut self, at: Vec2, late: f32) {
        for i in 0..7 {
            let at = at + vec2(self.rng.range_f32(-9.0, 9.0), self.rng.range_f32(-7.0, 5.0));
            self.fx.push(Fx {
                mote: Mote::Drop {
                    dx: (i as f32 - 3.0) * 26.0,
                },
                at,
                age: -late,
            });
        }
    }

    pub(crate) fn dust(&mut self, at: Vec2) {
        for i in 0..5 {
            let at = at
                + vec2(
                    self.rng.range_f32(-20.0, 20.0),
                    self.rng.range_f32(-6.0, 12.0),
                );
            self.fx.push(Fx {
                mote: Mote::Dust {
                    dx: (i as f32 - 2.0) * 12.0,
                    size: 1.0,
                },
                at,
                age: 0.0,
            });
        }
    }

    fn go(&mut self, scene: Scene) {
        self.scene = scene;
        self.scene_age = 0;
    }

    fn step_farm(&mut self, input: &Input, events: &mut Vec<Event>) {
        let blocks = blocks();
        self.steps += 1;
        if self.round > 0 {
            self.round = self.round.saturating_add(1);
        }
        self.tick_looks();
        self.grow(events);
        self.step_farmer(input, &blocks, events);
        self.park();
        robots::step(self, &blocks, events);
        let e = self
            .tuning
            .wrap
            .delta(self.cam, self.farmer.pos + vec2(0.0, -30.0));
        self.cam = self.tuning.wrap.norm(self.cam + e * 0.11);
        if let Some((_, age)) = &mut self.news {
            *age += 1;
            if *age > 210 {
                self.news = None;
            }
        }
        let pressed = input.newly_pressed(&self.prev);
        if self.scene == Scene::Farm && !self.robots.is_empty() && !self.farmer.driving {
            if pressed.start {
                self.open_orders(None, events);
            } else if pressed.mouse_left
                && let Some(i) = self.robot_under(input.pointer)
            {
                self.open_orders(Some(i), events);
            }
        }
        Lessons::step_in(self, LESSONS, |w| &mut w.lessons);
    }

    /// The robot under the pointer, by its place in the list.
    fn robot_under(&self, pointer: Option<(i32, i32)>) -> Option<usize> {
        let (x, y) = pointer?;
        let at = vec2(x as f32, y as f32) + self.cam - view::VIEW * 0.5;
        self.robots.iter().position(|r| {
            let lift = if r.kind == Kind::Hauler { 70.0 } else { 26.0 };
            self.tuning.wrap.distance(at, r.pos + vec2(0.0, -lift)) < 34.0
        })
    }

    fn step_weld(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let Some(weld) = &mut self.weld else {
            self.go(Scene::Farm);
            return;
        };
        let was = weld.done;
        weld.step(input, &mut self.rng, self.tuning.torch_speed);
        let clean = weld.clean();
        if was == 0 && weld.done > 0 {
            events.push(Event::Welded { clean });
            // a poor weld still holds a while
            self.tractor.strength = ((clean * self.tuning.weld_tiles).round() as u32).max(6);
            self.tractor.welds += 1;
        }
        let leave = if weld.done > 0 {
            weld.done > 130 || weld.done > 30 && (pressed.a || pressed.start || pressed.mouse_left)
        } else {
            pressed.b
        };
        if leave {
            self.weld = None;
            self.go(Scene::Farm);
            if self.tractor.strength > 0 {
                self.tractor.glad = 0.0;
                self.stars(self.tractor.pos + vec2(14.0, -40.0), 7, 0.1);
                self.steam(self.tractor.pos + vec2(18.0, -40.0), 4, 0.0);
            }
        }
    }
}

impl Game for World {
    const NAME: &'static str = "space-farmer";
    const TITLE: &'static str = "Space Farmer";
    const ASSETS: &'static [AssetFile<'static>] = &[AssetFile {
        name: "sounds.toml",
        bytes: include_bytes!("../assets/sounds.toml"),
    }];

    const CANVAS_SIZE: (u32, u32) = (1280, 720);
    const FILL_WINDOW: bool = true;
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const POINTER: bool = true;
    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let start = tuning.start.clone();
        let mut world = World::blank(seed, tuning);
        scenarios::build(&mut world, &start);
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.clock = self.clock.wrapping_add(1);
        self.scene_age = self.scene_age.saturating_add(1);
        let pressed = input.newly_pressed(&self.prev);
        let from = events.len();
        match self.scene {
            Scene::Title => {
                if pressed.a || pressed.start || pressed.mouse_left {
                    self.go(Scene::Farm);
                    // the press that began the game plants nothing
                    self.farmer.busy = 0.3;
                    self.farmer.wave = 1.1;
                    events.push(Event::Began);
                }
            }
            Scene::Farm => self.step_farm(input, events),
            Scene::Orders => self.step_orders(input, events),
            Scene::Weld => self.step_weld(input, events),
            Scene::Launch => self.step_launch(events),
            Scene::Sheet => {}
            Scene::End => {
                if self.scene_age > 90 && (pressed.a || pressed.start) {
                    let (tuning, seed) = (self.tuning.clone(), u64::from(self.rng.u32()));
                    let clock = self.clock;
                    *self = World::blank(seed, tuning);
                    self.clock = clock;
                }
            }
        }
        for event in &mut events[from..] {
            // told from where the camera is, so what is over an edge is heard as near as it is
            if let Some((x, y)) = event.place() {
                let near = self.cam + self.tuning.wrap.delta(self.cam, vec2(*x, *y));
                (*x, *y) = (near.x, near.y);
            }
            let news = match *event {
                Event::Woke { kind } => News::Woke(kind),
                Event::BigCan => News::BigCan,
                Event::Round => News::Round,
                Event::Cracked { .. } => News::Cracked,
                Event::Full => News::Full,
                _ => continue,
            };
            self.news = Some((news, 0));
        }
        self.prev = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        match self.scene {
            Scene::Title => view::title(self, d),
            Scene::Farm => {
                view::farm(self, d);
                hud::draw(self, d);
            }
            Scene::Orders => {
                view::farm(self, d);
                panel::draw(self, d);
            }
            Scene::Weld => weld_art::draw(self, d),
            Scene::Sheet => sheet::draw(self, d),
            Scene::Launch | Scene::End => launch::draw(self, d),
        }
    }

    fn draw_cursor(&self, _seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        let Some((x, y)) = pointer else { return };
        if self.scene != Scene::Weld {
            hud::cursor(d, x as f32, y as f32);
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.lessons.check(LESSONS)?;
        if self.tiles.len() != TILES {
            return Err(format!("{} tiles, not {TILES}", self.tiles.len()));
        }
        for (i, tile) in self.tiles.iter().enumerate() {
            if tile.stage > RIPE
                || tile.crop.is_none() && tile.stage > 0
                || tile.crop.is_some() && !tile.tilled
            {
                return Err(format!("tile {i} is {tile:?}"));
            }
        }
        let on = |at: Vec2| (0.0..W).contains(&at.x) && (0.0..H).contains(&at.y);
        if !on(self.farmer.pos) || !on(self.tractor.pos) || !on(self.cam) {
            return Err(format!(
                "off the map: farmer {:?}, tractor {:?}",
                self.farmer.pos, self.tractor.pos
            ));
        }
        if self.farmer.can > self.can_room() || self.farmer.carries() > self.tuning.basket {
            return Err(format!(
                "the farmer holds {} water and {} crops",
                self.farmer.can,
                self.farmer.carries()
            ));
        }
        for robot in &self.robots {
            if !on(robot.pos) {
                return Err(format!(
                    "robot {} is off the map at {:?}",
                    robot.id, robot.pos
                ));
            }
        }
        if self.by_hand + self.by_robots != self.cargo[0] + self.cargo[1] {
            return Err(format!(
                "{} by hand and {} by robots are not {:?}",
                self.by_hand, self.by_robots, self.cargo
            ));
        }
        Ok(())
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Some(match event {
            Event::Began | Event::PanelOpened => "open",
            Event::Stepped => "step",
            Event::Swapped { .. } | Event::Chose => "tick",
            Event::Turned => "turn",
            Event::Planted { .. } | Event::Reseeded { .. } => "plant",
            Event::Watered { .. } => "water",
            Event::Filled { .. } => "fill",
            Event::Ripened { .. } => "ripe",
            Event::Picked { .. } => "pick",
            Event::Crated { .. } | Event::Lifted { .. } => "crate",
            Event::Delivered { .. } => "deliver",
            Event::Woke { .. } | Event::BigCan | Event::Round | Event::Full => "news",
            Event::PanelClosed { ordered } => {
                if *ordered {
                    "work"
                } else {
                    "tick"
                }
            }
            Event::Oiled { .. } => "oil",
            Event::WeldBegan | Event::Engine => "clank",
            Event::Welded { .. } => "welded",
            Event::Plowed { .. } => "plow",
            Event::Cracked { .. } => "crack",
            Event::Launched => "launch",
            Event::Away | Event::Ended => "news",
        })
    }

    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        event.clone().place().map(|(x, y)| (*x, *y))
    }

    fn ear(&self, _seat: u32) -> Option<(f32, f32)> {
        Some((self.cam.x, self.cam.y))
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        if self.scene == Scene::Farm && self.farmer.driving {
            voices
                .play("engine")
                .level(0.5)
                .pitch(if self.tractor.moving { 1.25 } else { 0.85 });
        }
        if self.weld.as_ref().is_some_and(|w| w.on) {
            voices.play("torch").level(0.6);
        }
        if self.scene == Scene::Launch {
            let level = 1.0 - (self.scene_age as f32 / 600.0).min(0.9);
            voices.play("roar").level(level);
        }
    }

    fn goals(&self, goals: &mut Goals) {
        self.lessons.goals(LESSONS, goals);
        goals.reach("rocket_full", self.full());
        goals.reach("furrow_round", self.round > 0);
        goals.reach("the_end", self.scene == Scene::End);
    }
}
