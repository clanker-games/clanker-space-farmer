//! What the game asks of a new player, one thing at a time.

use crate::farm::Farmer;
use crate::planet::*;
use crate::robot_art::Kind;
use crate::{Scene, World};
use engine::prelude::*;

type Step = LessonStep<World>;

fn planted(w: &World) -> usize {
    w.tiles.iter().filter(|t| t.crop.is_some()).count()
}

/// The tile nearest the farmer that passes.
fn nearest(w: &World, pass: impl Fn(usize) -> bool) -> Option<Marker> {
    let far = |i: usize| w.tuning.wrap.distance(w.farmer.pos, tile_at(i));
    let tile = (0..TILES)
        .filter(|&i| pass(i))
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))?;
    Some(Marker::Over(tile_at(tile) + vec2(0.0, -34.0)))
}

fn ripe(w: &World) -> bool {
    w.tiles.iter().any(|t| t.ripe().is_some())
}

fn got(w: &World, any: impl Fn(&Farmer) -> bool) -> bool {
    any(&w.farmer) || w.by_hand > 0
}

fn pond(w: &World) -> Option<Marker> {
    let far = |i: &usize| w.tuning.wrap.distance(w.farmer.pos, PONDS[*i].0);
    let i = (0..2).min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some(Marker::Over(PONDS[i].0 + vec2(0.0, -10.0)))
}

const FIRST: Lesson<World> = Lesson::new(
    "first_crops",
    |w| w.scene == Scene::Farm,
    &[
        Step::new(
            "first_plant",
            "Walk to the soil with the arrows and press {a} to plant",
            |w| planted(w) > 0,
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled)),
        Step::new(
            "first_row",
            "Hold {a} as you walk to plant a whole row",
            |w| planted(w) >= 6 || w.by_hand > 0,
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
        Step::new(
            "first_water",
            "Now water them: the same button, hold {a}",
            |w| w.tiles.iter().filter(|t| t.wet > 0.0).count() >= 4 || ripe(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].thirsty() && w.tiles[i].wet <= 0.0)),
        Step::new(
            "first_can",
            "Your can runs dry. Hold {a} by a pond to fill it",
            |w| w.fills > 0 || ripe(w),
        )
        .marker(pond),
        Step::new(
            "first_ripe",
            "Water again when the soil goes pale, until the crops open their eyes",
            |w| ripe(w) || got(w, |f| f.carries() > 0),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].thirsty() && w.tiles[i].wet <= 0.0)),
        Step::new("first_pick", "They are ripe. Hold {a} to pick them", |w| {
            got(w, |f| f.carries() >= 4)
        })
        .marker(|w| nearest(w, |i| w.tiles[i].ripe().is_some())),
        Step::new(
            "first_load",
            "Tip your basket into the rocket's gold funnel",
            |w| w.by_hand > 0,
        )
        .marker(|_| Some(Marker::Over(HOPPER + vec2(0.0, -128.0)))),
        Step::new(
            "first_berry",
            "It needs droopberries too. Press {b} to change the seed in your hand",
            |w| w.by_hand > 0 && w.farmer.seed == crate::Crop::Berry || !w.robots.is_empty(),
        ),
        Step::new(
            "first_robot",
            "Eight crops in the rocket wake your first robot",
            |w| !w.robots.is_empty(),
        ),
    ],
);

fn told(w: &World, kind: Kind) -> bool {
    w.robots.iter().any(|r| r.kind == kind && r.ordered)
}

fn robot(w: &World, kind: Kind) -> Option<Marker> {
    let r = w.robots.iter().find(|r| r.kind == kind)?;
    let up = if kind == Kind::Hauler { -118.0 } else { -76.0 };
    Some(Marker::Over(r.pos + vec2(0.0, up)))
}

macro_rules! order_lesson {
    ($name:literal, $step:literal, $kind:expr, $text:literal) => {
        Lesson::new(
            $name,
            |w| w.robots.iter().any(|r| r.kind == $kind),
            &[Step::new($step, $text, |w| told(w, $kind)).marker(|w| robot(w, $kind))],
        )
    };
}

const TRACTOR_DAY: Lesson<World> = Lesson::new(
    "tractor",
    |w| w.robots.len() >= 2 && w.robots.iter().all(|r| r.ordered),
    &[
        Step::new(
            "tractor_weld",
            "Your tractor is cracked. Press {a} beside it to weld it",
            |w| w.tractor.welds > 0,
        )
        .marker(|w| Some(Marker::Over(w.tractor.pos + vec2(0.0, -150.0)))),
        Step::new(
            "tractor_drive",
            "Press {a} to climb on, and drive to the dashed line",
            |w| w.tiles[PLOT * 2..].iter().any(|t| t.tilled),
        )
        .marker(|w| {
            Some(Marker::Over(if w.farmer.driving {
                vec2(w.tractor.pos.x, RING_Y)
            } else {
                w.tractor.pos + vec2(0.0, -150.0)
            }))
        }),
        Step::new(
            "tractor_round",
            "Keep going one way. The furrow goes all the way round",
            |w| w.round > 0,
        ),
    ],
);

const LAUNCH: Lesson<World> = Lesson::new(
    "launch",
    |w| w.full(),
    &[Step::new(
        "launch_door",
        "The rocket is full. Press {a} at its door when you are ready to go",
        |w| w.scene == Scene::Launch,
    )
    .marker(|_| Some(Marker::Over(DOOR + vec2(0.0, -76.0))))],
);

pub const LESSONS: &[Lesson<World>] = &[
    LAUNCH,
    order_lesson!(
        "waterer",
        "order_waterer",
        Kind::Waterer,
        "Press {start} to give the waterer its order"
    ),
    order_lesson!(
        "picker",
        "order_picker",
        Kind::Picker,
        "Press {start} to give the picker its order"
    ),
    order_lesson!(
        "planter",
        "order_planter",
        Kind::Planter,
        "Press {start} to give the planter its order"
    ),
    order_lesson!(
        "hauler",
        "order_hauler",
        Kind::Hauler,
        "Press {start} to give the hauler its order"
    ),
    FIRST,
    TRACTOR_DAY,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lessons_are_sound() {
        engine::lessons::check_lessons(LESSONS).unwrap();
    }
}
