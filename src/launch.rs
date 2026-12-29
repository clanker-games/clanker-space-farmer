//! The launch: the rocket lifts off the farm, the planet falls away, and a card tells how it went.

use crate::farmer_art::{Act, Farmer, farmer};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art::Rocket;
use crate::{Event, Scene, World, view};
use engine::prelude::*;

/// Steps the rocket stands shaking, then climbs, then flies among the stars.
const SHAKE: u32 = 80;
pub const CLIMB: u32 = 260;
const SPACE: u32 = 330;

impl World {
    pub(crate) fn step_launch(&mut self, events: &mut Vec<Event>) {
        self.tick_looks();
        if self.scene_age < CLIMB {
            // the farm goes on without you
            let blocks = self.map().blocks();
            let mut unheard = Vec::new();
            self.grow(&mut unheard);
            crate::robots::step(self, blocks, &mut unheard);
        }
        if self.scene_age == CLIMB {
            events.push(Event::Away);
        }
        if self.scene_age >= CLIMB + SPACE {
            self.scene = Scene::End;
            self.scene_age = 0;
            self.rocket_was_filled(events);
            events.push(Event::Ended);
        }
    }

    /// How high the rocket is over the farm.
    pub(crate) fn height(&self) -> f32 {
        if self.scene == Scene::Farm && self.landing > 0 {
            // down quickly at first, and gently at the last
            let u = self.landing as f32 / crate::LANDING as f32;
            return u * u * 560.0;
        }
        if self.scene != Scene::Launch {
            return 0.0;
        }
        let s = self.scene_age.saturating_sub(SHAKE) as f32 / 60.0;
        s * s * 105.0
    }

    pub(crate) fn lifting(&self) -> bool {
        self.scene == Scene::Launch || self.landing > 0
    }
}

/// How the rocket holds itself at a step of the launch: a squash at each count, a deep one
/// before it goes, then drawn out long by its own speed.
pub fn tall(age: u32) -> f32 {
    let third = SHAKE as f32 / 3.0;
    let age = age as f32;
    if age < third * 2.0 {
        return 1.0 - 0.05 * ease((age % third) / 6.0) * (1.0 - ease((age % third - 6.0) / 14.0));
    }
    let k = [
        (0.0, [1.0]),
        (20.0, [0.84]),
        (27.0, [0.84]),
        (36.0, [1.2]),
        (60.0, [1.09]),
        (90.0, [1.12]),
    ];
    keys(age - third * 2.0, &k)[0]
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn stars(p: &mut Pen, drift: f32) {
    p.tag("stars", 0);
    p.d.clear(NIGHT);
    for i in 0..90u32 {
        let (a, b) = (
            i.wrapping_mul(2_654_435_761) >> 8,
            i.wrapping_mul(1_597_334_677) >> 9,
        );
        let deep = 0.3 + (i % 3) as f32 * 0.35;
        let x = (a % 1280) as f32;
        let y = ((b % 720) as f32 + drift * deep).rem_euclid(720.0);
        let twinkle = trig::sin(p.t * 2.0 + i as f32) * 0.5;
        let color = if i % 7 == 0 { GOLD } else { CREAM };
        p.fill(
            color,
            &ell(x, y, 1.4 + deep + twinkle, 1.4 + deep + twinkle),
        );
    }
}

pub fn draw(world: &World, d: &mut DrawList) {
    let t = (world.clock / 5) as f32 / 12.0;
    if world.scene == Scene::Launch && world.scene_age < CLIMB {
        view::farm(world, d);
        let mut p = Pen::new(d, t);
        // the sky darkens as it climbs
        let dark = smooth((world.scene_age as f32 - 170.0) / 85.0);
        p.tag("launch", 0)
            .fill_a(NIGHT, dark, &rr(0.0, 0.0, 1280.0, 720.0, 0.0));
        if world.scene_age < SHAKE {
            let left = 3 - world.scene_age * 3 / SHAKE;
            letters::inked(
                p.d,
                Face::Loud,
                640.0,
                210.0,
                130.0,
                GOLD,
                9.0,
                &left.to_string(),
            );
        } else if world.scene_age < SHAKE + 70 {
            letters::inked(p.d, Face::Loud, 640.0, 210.0, 110.0, GOLD, 9.0, "Lift off!");
        }
        return;
    }
    let mut p = Pen::new(d, t);
    let age = if world.scene == Scene::End {
        SPACE
    } else {
        world.scene_age - CLIMB
    } as f32;
    let u = age / SPACE as f32;
    stars(&mut p, world.scene_age as f32 * 0.5 + u * 300.0);
    // the planet falls away
    let r = 620.0 - 500.0 * smooth(u * 1.15);
    let y = 1000.0 - 420.0 * smooth(u * 1.15);
    let x = 640.0 - 380.0 * smooth(u * 1.4 - 0.4);
    crate::hud::planet_at(world, &mut p, vec2(x, y), r, false);
    let bob = trig::sin(world.clock as f32 * 0.03) * 7.0;
    let k = 1.0 - 0.25 * smooth(u);
    let to = vec2(
        640.0 + 300.0 * smooth(u * 1.4 - 0.4),
        470.0 - 40.0 * smooth(u) + bob,
    );
    p.tag("rocket", 0)
        .at(to.x, to.y, 0.12 + 0.1 * smooth(u), k, k, |p| {
            let state = Rocket {
                fire: true,
                burn: 1.0,
                ready: true,
                tall: 1.05,
                aboard: Some(world.pair()[0]),
                ..Rocket::STILL
            };
            crate::place_art::rocket(p, &state)
        });
    if world.scene == Scene::End {
        card(world, &mut p);
    }
}

/// What the filled rocket brought.
fn what_now(world: &World) -> String {
    let first = world.flown.count_ones() == 1;
    let more = if first {
        "Now it flies back and forth"
    } else {
        "It takes a bigger load now"
    };
    match world.sprung {
        Some((planet, _)) => format!("{more}, and {} is open.", world.name_of(planet)),
        None => {
            let price = world.closed().next().and_then(|p| world.planet_price(p));
            match price.map(|n| n.saturating_sub(world.town.cogs)) {
                None => format!("{more}."),
                Some(0) => format!("{more}. Open a planet for it!"),
                Some(n) => format!("{more}. {n} more cogs open a planet."),
            }
        }
    }
}

fn card(world: &World, p: &mut Pen) {
    let up = 1.0 - smooth(world.scene_age as f32 / 30.0);
    let (x, y) = (640.0, 70.0 + up * 700.0);
    p.tag("end", 0)
        .sh1(CREAM, 4.0, rr(x - 330.0, y, 660.0, 560.0, 30.0));
    letters::centered(p.d, Face::Loud, x, y + 78.0, 50.0, RED, "Full and away!");
    // not the time spent on the farm since
    let seconds = if world.filled > 0 {
        world.filled
    } else {
        world.steps
    } / 60;
    letters::centered(
        p.d,
        Face::Plain,
        x,
        y + 124.0,
        27.0,
        INK,
        &format!(
            "You filled the rocket in {}:{:02}.",
            seconds / 60,
            seconds % 60
        ),
    );
    let whole = (world.by_hand + world.by_robots).max(1);
    let share = world.by_robots as f32 / whole as f32;
    let (bx, bw, by) = (x - 270.0, 540.0, y + 178.0);
    p.sh1(TEAL, 3.0, rr(bx, by, bw, 38.0, 14.0));
    let mine = bw * (1.0 - share);
    if mine > 20.0 {
        p.fill(GOLD, &rr(bx, by, mine, 38.0, 14.0));
    }
    letters::text(
        p.d,
        Face::Plain,
        bx,
        by + 72.0,
        25.0,
        INK,
        &format!("You carried {}", world.by_hand),
    );
    let robots = format!("Your robots carried {}", world.by_robots);
    let w = letters::width(Face::Plain, &robots, 25.0);
    letters::text(p.d, Face::Plain, bx + bw - w, by + 72.0, 25.0, INK, &robots);
    p.at(x - 120.0, y + 430.0, 0.0, 1.35, 1.35, |p| {
        farmer(
            p,
            &Farmer {
                act: Act::Wave,
                ..Farmer::STILL
            },
        );
    });
    for (i, r) in world.robots.iter().take(4).enumerate() {
        let pose = crate::robot_art::Pose {
            seed: i as u32,
            ..crate::robot_art::Pose::STILL
        };
        p.at(
            x - 40.0 + i as f32 * 76.0,
            y + 430.0,
            0.0,
            0.95,
            0.95,
            |p| crate::view::figure(p, r, &pose),
        );
    }
    letters::centered(
        p.d,
        Face::Plain,
        x,
        y + 482.0,
        24.0,
        BROWN_S,
        &what_now(world),
    );
    if world.scene_age > 90 {
        letters::centered(
            p.d,
            Face::Plain,
            x,
            y + 526.0,
            25.0,
            INK,
            "{a} to choose where to    {b} to stay a while",
        );
    }
}
