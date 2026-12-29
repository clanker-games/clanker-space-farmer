//! What the game asks of a new player, one thing at a time.

use crate::farm::Farmer;
use crate::folk_art::Who;
use crate::planet::*;
use crate::robot_art::Kind;
use crate::{Ask, Boss, Scene, World};
use engine::prelude::*;

type Step = LessonStep<World>;

fn planted(w: &World) -> usize {
    w.tiles.iter().filter(|t| t.crop.is_some()).count()
}

/// The tile nearest the farmer that passes.
fn nearest(w: &World, pass: impl Fn(usize) -> bool) -> Option<Marker> {
    let far = |i: usize| w.globe().distance(w.farmer.pos, w.tile_at(i));
    let tile = (0..w.tiles.len())
        .filter(|&i| pass(i))
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))?;
    Some(Marker::Over(w.tile_at(tile) + vec2(0.0, -34.0)))
}

fn ripe(w: &World) -> bool {
    w.tiles.iter().any(|t| t.ripe().is_some())
}

fn got(w: &World, any: impl Fn(&Farmer) -> bool) -> bool {
    any(&w.farmer) || w.by_hand > 0
}

fn pond(w: &World) -> Option<Marker> {
    let far = |i: &usize| w.globe().distance(w.farmer.pos, w.map().water(*i).0);
    let i = (0..2).min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some(Marker::Over(w.map().water(i).0 + vec2(0.0, -10.0)))
}

const FIRST: Lesson<World> = Lesson::new(
    "first_crops",
    |w| w.scene == Scene::Farm && w.planet == 0,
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
            |w| w.planet == 0 && w.robots.iter().any(|r| r.kind == $kind),
            &[Step::new($step, $text, |w| told(w, $kind)).marker(|w| robot(w, $kind))],
        )
    };
}

const TRACTOR_DAY: Lesson<World> = Lesson::new(
    "tractor",
    |w| w.robots.len() >= 2 && w.robots.iter().all(|r| r.ordered) && w.map().has_beds(),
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
            |w| w.tiles.iter().skip(PLOT * 2).any(|t| t.tilled),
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

/// The planet that is all the farmer's own: nothing is there, and the first field is a line
/// anywhere.
const QUILT: Lesson<World> = Lesson::new(
    "quilt",
    |w| w.on_own() && !w.tractor.broken() && w.landing == 0,
    &[
        Step::new(
            "quilt_plow",
            "All of it is yours. Climb on the tractor and hold {a} to plow, anywhere you like",
            |w| w.own_tiles().0 >= 6,
        )
        .marker(|w| (!w.farmer.driving).then(|| Marker::Over(w.tractor.pos + vec2(0.0, -150.0)))),
        Step::new(
            "quilt_seeds",
            "Every crop there is grows here. Open the seed tray with {b}, and plant with {a}",
            |w| planted(w) >= 3,
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
        Step::new(
            "quilt_ground",
            "Pick enough of one planet's crops on a patch, and it takes on that ground",
            // who has the machine to look at knows, and nobody is asked for ever
            |w| w.quilt.grounds != 0 || w.scene == Scene::Sew || w.by_hand + w.by_robots >= 40,
        ),
    ],
);

/// Enough went by on ground that can be plowed, and nobody plowed it.
fn past_plowing(w: &World) -> bool {
    w.cargo.sum() >= 160
}

const OWN_FIELD: Lesson<World> = Lesson::new(
    "own_field",
    |w| w.has_yard() && !w.tractor.broken() && w.round > 0 && !w.full(),
    &[
        Step::new(
            "own_plow",
            "The ground between the stakes is yours. Hold {a} on the tractor to plow",
            // who wants none of it is not asked for ever
            |w| w.own_tiles().0 >= 6 || past_plowing(w),
        )
        .marker(|w| (!w.farmer.driving).then(|| Marker::Over(w.tractor.pos + vec2(0.0, -150.0)))),
        Step::new(
            "own_order",
            "Robots know the field by its flag. Send one there with {start}",
            |w| {
                let own = |o: &crate::Order| o.field >= crate::OWN;
                w.robots.iter().any(|r| r.orders().any(own)) || past_plowing(w)
            },
        ),
    ],
);

/// Past the point where the mail is news: who would rather farm is not asked for ever.
fn past_mail(w: &World) -> bool {
    w.robots.len() >= 4 || w.planet > 0
}

const MAIL: Lesson<World> = Lesson::new(
    "mail",
    |w| w.mail_is_out() && w.robots.iter().all(|r| r.ordered),
    &[
        Step::new(
            "mail_dash",
            "The mail is on its way to you. Press {a} beside Dash",
            |w| !w.mail_is_out() || past_mail(w),
        )
        .marker(|w| {
            Some(Marker::Over(
                w.town.find(Who::Dash)?.pos + vec2(6.0, -158.0),
            ))
        }),
        Step::new(
            "mail_town",
            "Take the letters to town, straight down past the long row",
            |w| w.progress(Ask::MailRound).0 > 0 || past_mail(w),
        )
        .marker(|w| {
            let far = |v: &&crate::Villager| w.globe().distance(v.pos, w.farmer.pos);
            let v = w
                .town
                .folk
                .iter()
                .filter(|v| v.place == crate::Where::Out && w.letter_for(v.who))
                .min_by(|a, b| far(a).total_cmp(&far(b)))?;
            Some(Marker::Over(v.pos + vec2(0.0, -62.0 - v.who.tall())))
        }),
    ],
);

const THEN: Lesson<World> = Lesson::new(
    "then",
    |w| w.knows_then && !w.full(),
    &[Step::new(
        "then_order",
        "Press {start} and tell a robot where to go next",
        // who wants none of it is not asked for ever
        |w| {
            w.robots.iter().any(|r| r.order.next_place().is_some())
                || w.cargo.sum() >= w.tuning.then_at[1] + 25
        },
    )],
);

const CHIPS: Lesson<World> = Lesson::new(
    "chips",
    |w| w.forge.chips.open && w.robots.iter().all(|r| r.ordered) && !w.full(),
    &[Step::new(
        "chips_fit",
        "A robot can take a chip now. Press {start} and pick one beside its picture",
        // who wants none of it is not asked for ever
        |w| {
            let fitted = |r: &crate::Robot| crate::Chip::ALL.iter().any(|&chip| r.has_chip(chip));
            w.everybody().any(fitted) || w.cargo.sum() >= w.tuning.chips_at[1] + 60
        },
    )],
);

const NEXT_ORDERS: Lesson<World> = Lesson::new(
    "next_orders",
    // where nothing is plowed yet there is nothing to send them to
    |w| w.planet > 0 && (w.map().has_beds() || w.own_tiles().0 >= 6),
    &[Step::new(
        "next_told",
        "New crops, new orders. Press {start} to tell your robots what to do",
        |w| w.robots.iter().all(|r| r.ordered),
    )],
);

fn of(w: &World, crop: crate::Crop) -> usize {
    w.tiles.iter().filter(|t| t.crop == Some(crop)).count()
}

/// Far enough on to have seen it all.
fn settled(w: &World) -> bool {
    w.cargo.sum() >= 30
}

const NEXT_CROPS: Lesson<World> = Lesson::new(
    "next_crops",
    |w| w.planet == 1,
    &[
        Step::new(
            "next_vine",
            "Bellvines grow back twice after a picking. Plant a row and water it",
            |w| of(w, crate::Crop::Vine) >= 6 || settled(w) || planted_full(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
        Step::new(
            "next_root",
            "Pinkroots never need water. Press {b} and plant a row of them",
            |w| of(w, crate::Crop::Root) >= 6 || settled(w) || planted_full(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
    ],
);

const MAIN_CROPS: Lesson<World> = Lesson::new(
    "main_crops",
    |w| w.planet == 2,
    &[
        Step::new(
            "main_stalk",
            "Limestalks drink for two, and two hang on each. Plant and water a row",
            |w| of(w, crate::Crop::Stalk) >= 6 || settled(w) || planted_full(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
        Step::new(
            "main_cloud",
            "Cloudberries grow twice as fast after dark. Press {b} and plant some",
            |w| of(w, crate::Crop::Cloud) >= 6 || settled(w) || planted_full(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
    ],
);

/// Whether the farmer has seen to the pipes already.
fn piped(w: &World) -> bool {
    !w.water.works.laid.is_empty()
}

const DRY_WATER: Lesson<World> = Lesson::new(
    "dry_water",
    |w| w.planet == DRY,
    &[
        Step::new(
            "dry_hose",
            "No pond, but a pump! Take the hose off the reel by the tower",
            |w| w.water.hose.is_some() || piped(w),
        )
        .marker(|w| {
            let well = w.map().well?;
            Some(Marker::Over(
                well.tower + crate::water::REEL + vec2(0.0, -46.0),
            ))
        }),
        Step::new(
            "dry_tap",
            "Walk it to the tap at the head of a row, and press {a}",
            piped,
        )
        .marker(|w| Some(Marker::Over(w.next_tap()? + vec2(0.0, -40.0)))),
        Step::new(
            "dry_plant",
            "That row waters itself now. Plant it, and see",
            |w| {
                let laid = |i: usize| w.is_laid(i);
                let on = |tap: &crate::water::Tap| {
                    tap.tiles
                        .iter()
                        .filter(|&&t| w.tiles[t].crop.is_some())
                        .count()
                        >= 4
                };
                (w.taps().iter().enumerate()).any(|(i, tap)| laid(i) && on(tap)) || planted_full(w)
            },
        )
        .marker(|w| {
            nearest(w, |i| {
                w.tiles[i].tilled && w.tiles[i].crop.is_none() && w.is_piped(i)
            })
        }),
        Step::new(
            "dry_on",
            "A hose goes on from any tap that has water. Hook up two rows more",
            |w| w.water.works.laid.len() >= 3,
        )
        .marker(|w| Some(Marker::Over(w.next_tap()? + vec2(0.0, -40.0)))),
    ],
);

const DRY_CROPS: Lesson<World> = Lesson::new(
    "dry_crops",
    |w| w.planet == DRY && w.water.works.laid.len() >= 3,
    &[
        Step::new(
            "dry_bulb",
            "Tealbulbs keep water: one drink lasts them ages. Plant a row",
            |w| of(w, crate::Crop::Bulb) >= 6 || settled(w) || planted_full(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
        Step::new(
            "dry_tip",
            "Rusttips dry fast, but creep along a row by themselves. {b}, then plant two",
            |w| of(w, crate::Crop::Tip) >= 2 || settled(w) || planted_full(w),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled && w.tiles[i].crop.is_none())),
        Step::new(
            "dry_wheel",
            "More rows drink more. For cogs, the pump gets a larger wheel",
            |w| w.water.works.wheel > 0 || w.cargo.sum() >= 60,
        )
        .marker(|w| {
            let well = w.map().well?;
            Some(Marker::Over(
                well.pump + crate::water::WHEEL + vec2(0.0, -60.0),
            ))
        }),
    ],
);

/// Crops that light falls on, wherever it comes from.
fn lit_crops(w: &World) -> usize {
    (0..w.tiles.len())
        .filter(|&i| w.tiles[i].crop.is_some() && !w.sleeps(i))
        .count()
}

const DARK_LAMPS: Lesson<World> = Lesson::new(
    "dark_lamps",
    |w| w.is_dark(),
    &[
        Step::new(
            "dark_take",
            "Nothing grows in the dark. Take a lamp off the rack with {a}",
            |w| w.night.held || !w.night.works.lamps.is_empty(),
        )
        .marker(|w| Some(Marker::Over(w.rack()? + vec2(0.0, -118.0)))),
        Step::new(
            "dark_stand",
            "Carry it to a row and press {a} to stand it there",
            |w| !w.night.works.lamps.is_empty(),
        )
        .marker(|w| nearest(w, |i| w.tiles[i].tilled)),
        Step::new(
            "dark_plant",
            "Plant and water where its light falls. The rest only sleeps",
            |w| lit_crops(w) >= 4 || planted_full(w),
        )
        .marker(|w| {
            nearest(w, |i| {
                w.tiles[i].tilled && w.tiles[i].crop.is_none() && w.is_lit(i)
            })
        }),
    ],
);

const DARK_CROPS: Lesson<World> = Lesson::new(
    "dark_crops",
    |w| w.is_dark() && !w.night.works.lamps.is_empty() && lit_crops(w) >= 4,
    &[
        Step::new(
            "dark_leek",
            "Moonleeks soak light up. Press {b} and plant some where the lighthouse looks",
            |w| of(w, crate::Crop::Leek) >= 6 || settled(w) || planted_full(w),
        )
        .marker(|w| {
            // the field that the beam goes over
            let open = |i: &usize| w.tiles[*i].tilled && w.tiles[*i].crop.is_none();
            let i = (PLOT..PLOT * 2).find(open)?;
            Some(Marker::Over(w.tile_at(i) + vec2(0.0, -34.0)))
        }),
        Step::new(
            "dark_stroll",
            "Take another lamp, and press {b} to send it strolling along a row",
            |w| w.night.works.lamps.iter().any(|l| l.strolls) || settled(w),
        )
        .marker(|w| Some(Marker::Over(w.rack()? + vec2(0.0, -118.0)))),
    ],
);

const MAIN_TOWN: Lesson<World> = Lesson::new(
    "main_town",
    |w| w.planet == 2 && w.robots.iter().all(|r| r.ordered),
    &[Step::new(
        "main_road",
        "The town is down the road, past the windmill. The tractor is quick on it",
        |w| w.globe().distance(w.farmer.pos, w.square()) < 700.0,
    )
    .marker(|w| {
        // along the road: the first of its turns that is still ahead
        let road = crate::roundabout::ROAD;
        let far = |at: Vec2| w.globe().distance(w.farmer.pos, at);
        let near = (0..road.len()).min_by(|&a, &b| far(road[a]).total_cmp(&far(road[b])))?;
        Some(Marker::Over(road[(near + 1).min(road.len() - 1)]))
    })],
);

/// The lessons of a farm whose rocket still stands there: a rocket is launched more than once.
pub(crate) fn before_launch(lessons: &Lessons) -> Lessons {
    let mut out = lessons.clone();
    if out.finished(&LAUNCH) {
        out.taken.retain(|taken| taken.lesson != LAUNCH.name);
    }
    out
}

/// The lessons to go on with on the next planet, where the tractor is cracked again.
pub(crate) fn landed(lessons: &Lessons) -> Lessons {
    let mut out = before_launch(lessons);
    if !out.finished(&TRACTOR_DAY) {
        out.taken.retain(|taken| taken.lesson != TRACTOR_DAY.name);
    }
    out
}

/// Every plowed tile has something on it, so nobody can be asked to plant.
fn planted_full(w: &World) -> bool {
    !w.tiles.iter().any(|t| t.tilled && t.crop.is_none())
}

const NEXT_SHORT: Lesson<World> = Lesson::new(
    "next_short",
    |w| w.planet == 1 && w.cargo.of(1)[0] >= w.goal() && w.cargo.of(1)[1] * 4 < w.goal() * 3,
    &[Step::new(
        "next_roots",
        "That is enough bellvines. Press {start} and have only pinkroots planted",
        |w| {
            let planter = w.robots.iter().find(|r| r.kind == Kind::Planter);
            planter.is_none_or(|r| {
                // or it sees to that by itself
                let ruled =
                    |o: &crate::Order| o.rule.is_some_and(|r| r.when == crate::When::Rocket);
                r.order.what == crate::What::Berries && !r.order.own || r.orders().any(ruled)
            }) || w.cargo.of(1)[1] >= w.goal()
        },
    )
    .marker(|w| robot(w, Kind::Planter))],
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

const MINES: Lesson<World> = Lesson::new(
    "mines",
    |w| w.wrench() && w.robots.len() >= 3 && w.robots.iter().all(|r| r.ordered) && w.planet == 0,
    &[Step::new(
        "mines_mouth",
        "Something growls in the big sleeping rock. Press {a} at its mouth",
        // who wants none of it is not asked for ever
        |w| w.mine.visits > 0 || well_on(w),
    )
    .marker(|w| Some(Marker::Over(w.map().cave? + vec2(5.0, -126.0))))],
);

/// Three quarters of what the rocket takes are in it.
fn well_on(w: &World) -> bool {
    w.cargo.sum() * 2 >= w.goal() * 3
}

/// Who wants none of a cave is not asked for ever.
fn leaves_it(w: &World) -> bool {
    let been = w.den.is_some() || w.mine.cleared || w.mine.pests > 0;
    been || w.crew.trips > 0 || well_on(w)
}

const MAIN_MINE: Lesson<World> = Lesson::new(
    "main_mine",
    |w| w.wrench() && w.planet == MAIN && w.robots.iter().all(|r| r.ordered),
    &[Step::new(
        "main_mouth",
        "A bell goes round and round in the big rock. Press {a} at its mouth",
        leaves_it,
    )
    .marker(|w| Some(Marker::Over(w.map().cave? + vec2(5.0, -126.0))))],
);

const DRY_CAVE: Lesson<World> = Lesson::new(
    "dry_cave",
    |w| w.wrench() && w.planet == DRY && w.water.works.laid.len() >= 3,
    &[Step::new(
        "dry_mouth",
        "It splashes in the big rock, on a planet with no lake! Press {a} at its mouth",
        leaves_it,
    )
    .marker(|w| Some(Marker::Over(w.map().cave? + vec2(5.0, -126.0))))],
);

const DARK_CAVE: Lesson<World> = Lesson::new(
    "dark_cave",
    |w| w.wrench() && w.is_dark() && lit_crops(w) >= 4 && w.robots.iter().all(|r| r.ordered),
    &[Step::new(
        "dark_mouth",
        "All the lamps here were made in the big rock once. Press {a} at its mouth",
        leaves_it,
    )
    .marker(|w| Some(Marker::Over(w.map().cave? + vec2(5.0, -126.0))))],
);

/// Something was made of metal, or enough went by since the first of it.
fn past_metal(w: &World) -> bool {
    w.forge.metal > 0 || w.mine.ore[crate::Ore::Metal as usize] >= 60
}

const METAL: Lesson<World> = Lesson::new(
    "metal",
    |w| w.metal_left() >= w.tuning.iron_prices[0] && w.forge.open,
    &[Step::new(
        "metal_bench",
        "That metal is good for something. Press {a} at the robot bench, and pick Metal work",
        // who wants none of it is not asked for ever
        |w| w.scene == Scene::Smith || past_metal(w),
    )
    .marker(|w| Some(Marker::Over(w.forge_at() + vec2(0.0, -136.0))))],
);

const QUIRKS: Lesson<World> = Lesson::new(
    "quirks",
    |w| w.lab.open && w.robots.iter().all(|r| r.ordered) && !w.full(),
    &[
        Step::new(
            "quirks_table",
            "The odd box behind the rocket is open. Press {a} at the biology table",
            // who wants none of it is not asked for ever
            |w| w.scene == Scene::Lab || has_mixed(w) || past_quirks(w),
        )
        .marker(|w| Some(Marker::Over(w.table()? + vec2(0.0, -120.0)))),
        Step::new(
            "quirks_seed",
            "Your seed has a quirk now. Press {b} to change seeds, and plant some",
            |w| w.tiles.iter().any(|t| !t.quirks.is_none()) || past_quirks(w),
        ),
    ],
);

const BUILD: Lesson<World> = Lesson::new(
    "build",
    |w| w.forge.open && w.robots.iter().all(|r| r.ordered) && !w.full(),
    &[
        Step::new(
            "build_bench",
            "The box past the tractor is open. Press {a} at the robot bench",
            // who wants none of it is not asked for ever
            |w| matches!(w.scene, Scene::Forge | Scene::Weld) || past_building(w),
        )
        .marker(|w| Some(Marker::Over(w.forge_at() + vec2(0.0, -136.0)))),
        Step::new(
            "build_robot",
            "Pick a body, a way to move and a tool, and weld them together",
            |w| w.forge.built > 0 || past_building(w),
        )
        .marker(|w| Some(Marker::Over(w.forge_at() + vec2(0.0, -136.0)))),
        Step::new(
            "build_order",
            "It wants to know what to do. Press {start} for its order",
            |w| w.crew().any(|r| r.ordered) || past_building(w) && w.crew().next().is_none(),
        ),
    ],
);

/// Enough went by since the bench opened, and nothing came of it.
fn past_building(w: &World) -> bool {
    w.forge.built > 0 || w.cargo.sum() >= w.tuning.bench_at[1] + 110
}

/// How many robots of parts know their work.
fn hands(w: &World) -> usize {
    w.crew().filter(|r| r.ordered).count()
}

const RING: Lesson<World> = Lesson::new(
    "ring",
    |w| hands(w) >= 2 && w.wrench() && w.map().cave.is_some() && !w.full(),
    &[Step::new(
        "ring_bell",
        "Your robots would go in the cave for you. Press {a} at the bell by the big rock",
        // who wants none of it is not asked for ever
        |w| w.crew.trips > 0 || w.cargo.sum() >= w.tuning.bench_at[1] + 170,
    )
    .marker(|w| Some(Marker::Over(w.map().bell? + vec2(0.0, -112.0))))],
);

const PUPS: Lesson<World> = Lesson::new(
    "pups",
    |w| !w.pups.is_empty() && w.robots.iter().all(|r| r.ordered),
    &[Step::new(
        "pups_route",
        "A small rocket came along. Press {a} by its ring and give it a route",
        // who wants none of it is not asked for ever
        |w| {
            w.scene == Scene::Routes
                || w.pups.iter().any(|p| p.on || p.brought > 0)
                || w.pups.iter().any(|p| p.sat > 60 * 100)
        },
    )
    .marker(|w| {
        // above what it says to a farmer who is near
        let near = w.globe().distance(w.ring(0), w.farmer.pos) < 130.0;
        let up = if near { 156.0 } else { 96.0 };
        Some(Marker::Over(w.ring(0) + vec2(0.0, -up)))
    })],
);

fn has_mixed(w: &World) -> bool {
    w.lab.mix.iter().any(|mix| !mix.is_none())
}

fn past_quirks(w: &World) -> bool {
    w.cargo.sum() >= w.tuning.lab_at[1] + 60 && !has_mixed(w)
}

fn foe(w: &World) -> Option<&crate::Foe> {
    w.den.as_ref()?.foe.as_ref()
}

fn hits(w: &World) -> u32 {
    foe(w).map_or(0, |f| w.brute_hits(w.floor()).saturating_sub(f.left))
}

/// Small ones gone from this cave, of all the lots.
fn swatted(w: &World) -> usize {
    w.den
        .as_ref()
        .map_or(0, |d| w.tally(d).iter().filter(|t| t.1).count())
}

/// The farmer is in the cave of one of them, who has not had enough yet.
fn fights(w: &World, who: Boss) -> bool {
    w.den.is_some() && !w.mine.cleared && crate::boss(w.planet) == who
}

/// The farmer is in a cave with nobody left in it.
fn cleared_out(w: &World) -> bool {
    w.mine.cleared && w.den.as_ref().is_some_and(|d| d.foe.is_none())
}

/// The old mine: rails, and a mole.
const OLD_MINE: Lesson<World> = Lesson::new(
    "old_mine",
    |w| fights(w, Boss::Mole),
    &[
        Step::new(
            "mine_rails",
            "A cart runs wild down here. When its bell rings, keep off the rails",
            |w| w.quiet() || swatted(w) > 1,
        ),
        Step::new(
            "mine_heap",
            "A heap of earth that follows you is a digger. Step off as it stops",
            crate::World::quiet,
        ),
        Step::new("mine_breath", "All quiet. Somebody snores up there", |w| {
            w.mine.cleared || foe(w).is_some_and(crate::Foe::awake)
        }),
        Step::new(
            "mine_mole",
            "He comes up under you. Step aside, and hit him as he gropes for his glasses",
            |w| w.mine.cleared || hits(w) >= 5,
        ),
        Step::new(
            "mine_cart",
            "Stand by the rails. Where he comes up after you, the cart does the rest",
            |w| w.mine.cleared,
        ),
    ],
);

const MINE_WORKS: Lesson<World> = Lesson::new(
    "mine_works",
    |w| cleared_out(w) && crate::boss(w.planet) == Boss::Mole,
    &[
        Step::new(
            "mine_bolt",
            "Set up an extractor on the ore: three turns of the wrench, {a}",
            |w| w.mine.works.iter().any(crate::Work::runs),
        ),
        Step::new(
            "mine_haul",
            "The cart stops by it now, and carries the ore up by itself",
            |w| w.mine.cart.brought > 0,
        ),
    ],
);

/// The wet cave: spouts, and a toad.
const WET_CAVE: Lesson<World> = Lesson::new(
    "wet_cave",
    |w| fights(w, Boss::Toad),
    &[
        Step::new(
            "wet_spout",
            "Where it bubbles, it blows. It only tosses you, but it lays them on their backs",
            |w| w.quiet() || swatted(w) > 1,
        ),
        Step::new(
            "wet_hop",
            "When a young toad crouches, step aside. It lands on its belly",
            crate::World::quiet,
        ),
        Step::new(
            "wet_breath",
            "All quiet. Somebody sits on the spring",
            |w| w.mine.cleared || foe(w).is_some_and(crate::Foe::awake),
        ),
        Step::new(
            "wet_tongue",
            "Step aside of her tongue. It sticks to the floor, so hit her then!",
            |w| w.mine.cleared || hits(w) >= 5,
        ),
        Step::new(
            "wet_leap",
            "She leaps to where you stand. Make it a spout that bubbles",
            |w| w.mine.cleared,
        ),
    ],
);

/// The lamp works: lamps to wind up, and who can't leave them alone.
const LAMP_WORKS: Lesson<World> = Lesson::new(
    "lamp_works",
    |w| fights(w, Boss::Moth),
    &[
        Step::new(
            "wick_wind",
            "The old lamps still go! Swing the wrench by one with {a} to wind it up",
            |w| {
                let lit = |d: &crate::Den| d.wicks.iter().any(crate::Wick::lit);
                w.quiet() || swatted(w) > 3 || w.den.as_ref().is_some_and(lit)
            },
        ),
        Step::new(
            "wick_moth",
            "Moths fly at a lit lamp until they drop. Hit them then!",
            |w| {
                let gone = |t: &(crate::Vermin, bool)| t.0 == crate::Vermin::Moth && t.1;
                w.quiet() || w.den.as_ref().is_some_and(|d| w.tally(d).iter().any(gone))
            },
        ),
        Step::new(
            "wick_dust",
            "Dust comes together again after a blow, but not where a lamp shines",
            crate::World::quiet,
        ),
        Step::new(
            "wick_breath",
            "All quiet. Somebody sleeps by the cold furnace",
            |w| w.mine.cleared || foe(w).is_some_and(crate::Foe::awake),
        ),
        Step::new(
            "wick_dive",
            "She comes down where you stand. Step aside, and hit her while she lies there",
            |w| w.mine.cleared || hits(w) >= 5,
        ),
        Step::new(
            "wick_glass",
            "She's a moth, too. Light a lamp near her, and she flies right into it",
            |w| w.mine.cleared,
        ),
    ],
);

/// What is told in the cave, and nowhere else.
pub(crate) const CAVE: &[Lesson<World>] = &[
    OLD_MINE,
    MINE_WORKS,
    WET_CAVE,
    LAMP_WORKS,
    Lesson::new(
        "cave_fight",
        |w| fights(w, Boss::Brute),
        &[
            Step::new("cave_in", "Your hat has a lamp. Somebody is home", |w| {
                w.quiet() || w.den.as_ref().is_some_and(|d| d.out)
            }),
            Step::new(
                "cave_pests",
                "They live in the walls! Swing the wrench with {a}",
                |w| w.quiet() || swatted(w) > 0,
            ),
            Step::new(
                "cave_dodge",
                "When one hunches down, step aside. It lands on its back",
                crate::World::quiet,
            ),
            Step::new("cave_breath", "All quiet. Catch your breath", |w| {
                w.mine.cleared || foe(w).is_some_and(crate::Foe::awake)
            }),
            Step::new(
                "cave_swing",
                "That woke him! Step back when he lifts his arm",
                |w| w.mine.cleared || hits(w) >= 5,
            ),
            Step::new(
                "cave_stuck",
                "When he misses, his claws stick. Hit him then!",
                |w| w.mine.cleared,
            ),
        ],
    ),
    Lesson::new(
        "cave_works",
        |w| cleared_out(w) && crate::boss(w.planet) != Boss::Mole,
        &[
            Step::new(
                "cave_bolt",
                "Set up an extractor on the ore: three turns of the wrench, {a}",
                |w| w.mine.works.iter().any(crate::Work::runs),
            ),
            Step::new(
                "cave_glass",
                "It works by itself now. Empty its glass with {a} when there is ore in it",
                |w| w.mine.ore.iter().any(|&n| n > 0),
            ),
        ],
    ),
    Lesson::new(
        "deep",
        |w| cleared_out(w) && w.mine.floors() > 1 && w.mine.works.iter().any(crate::Work::runs),
        &[
            Step::new(
                "deep_hole",
                "He slept on a hole, and there is a ladder in it. Climb down with {a}",
                |w| w.floor() > 0 || w.mine.clear(1) || w.mine.visits > 7,
            ),
            Step::new(
                "deep_shell",
                "Shells are shut tight. Step aside as one rolls, and hit it while it kicks",
                |w| {
                    let gone = |t: &(crate::Vermin, bool)| t.0 == crate::Vermin::Roller && t.1;
                    let den = w.den.as_ref();
                    w.mine.clear(1) || den.is_some_and(|d| w.tally(d).iter().any(gone))
                },
            ),
            Step::new(
                "deep_crew",
                "It's a lot for one. Your robots can come along: ring the bell by the rock",
                |w| w.crew.trips > 0 || w.mine.clear(1) || w.scene != Scene::Cave,
            ),
        ],
    ),
    Lesson::new(
        "rig_orders",
        |w| cleared_out(w) && w.mine.ore.iter().sum::<u32>() >= 20 && w.rig_at_hand().is_some(),
        &[Step::new(
            "rig_order",
            "Extractors take orders, as robots do. Read this one's with {b}",
            |w| w.mine.read,
        )],
    ),
];

/// All of them, for a save and its check.
pub(crate) fn every() -> Vec<Lesson<World>> {
    [LESSONS, CAVE].concat()
}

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
    NEXT_ORDERS,
    NEXT_CROPS,
    MAIN_CROPS,
    MAIN_TOWN,
    DRY_WATER,
    DRY_CROPS,
    DARK_LAMPS,
    DARK_CROPS,
    NEXT_SHORT,
    THEN,
    CHIPS,
    TRACTOR_DAY,
    OWN_FIELD,
    QUILT,
    MAIL,
    MINES,
    MAIN_MINE,
    DRY_CAVE,
    DARK_CAVE,
    QUIRKS,
    BUILD,
    METAL,
    RING,
    PUPS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lessons_are_sound() {
        engine::lessons::check_lessons(&every()).unwrap();
    }
}
