//! Model sheets: every pose laid out like the frames of a film, to judge motion by.
//! `start` in tuning.toml names one, such as "sheet:farmer". No player comes here.

use crate::crop_art::{self, Crop, Plant};
use crate::farmer_art::{Act, Farmer, View, farmer};
use crate::later_art::{self, Brutal, Extractor, Later};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::place_art::{self, Rocket};
use crate::robot_art::{Kind, Pose, robot};
use crate::tractor_art;
use crate::{RIPE, World};
use engine::prelude::*;
use std::f32::consts::TAU;

pub const SHEETS: [&str; 11] = [
    "walk", "later", "mines", "ahead", "farmer", "farmer2", "robots", "robots2", "crops",
    "machines", "cast",
];

/// A row of frames: its name, how long it lasts, and how a frame of it is drawn at a moment.
type Row<'a> = (&'a str, f32, &'a dyn Fn(&mut Pen, f32));

fn rows(d: &mut DrawList, scale: f32, columns: usize, rows: &[Row]) {
    let high = 700.0 / rows.len() as f32;
    let wide = 1180.0 / columns as f32;
    for (r, (name, lasts, frame)) in rows.iter().enumerate() {
        let y = 10.0 + high * (r as f32 + 1.0) - 14.0;
        letters::text(d, Face::Plain, 8.0, y - high * 0.4, 17.0, INK, name);
        for c in 0..columns {
            let u = c as f32 / columns as f32;
            let mut p = Pen::new(d, u * lasts + 0.02);
            p.at(100.0 + wide * (c as f32 + 0.5), y, 0.0, scale, scale, |p| {
                frame(p, u)
            });
        }
    }
}

pub fn draw(world: &World, d: &mut DrawList) {
    d.clear(GROUND);
    let walk = |view, basket| {
        move |p: &mut Pen, u: f32| {
            farmer(
                p,
                &Farmer {
                    view,
                    phase: u * TAU,
                    moving: 1.0,
                    stride: if view == View::Front {
                        vec2(0.0, 14.8)
                    } else {
                        vec2(14.8, 0.0)
                    },
                    basket,
                    ..Farmer::STILL
                },
            )
        }
    };
    let act = |view, act: Act, basket: [u32; 2]| {
        move |p: &mut Pen, u: f32| {
            farmer(
                p,
                &Farmer {
                    view,
                    act,
                    u: u * 1.3,
                    basket,
                    ..Farmer::STILL
                },
            )
        }
    };
    let work = |kind, away_job: bool, load| {
        move |p: &mut Pen, u: f32| {
            let load = if kind == Kind::Picker && !away_job && u < 0.5 {
                None
            } else {
                load
            };
            robot(
                p,
                kind,
                &Pose {
                    work: u.max(0.001),
                    away_job,
                    load,
                    phase: u * 0.88,
                    ..Pose::STILL
                },
            )
        }
    };
    let state = |kind, pose: Pose| move |p: &mut Pen, _: f32| robot(p, kind, &pose);
    let going = |kind, load| {
        move |p: &mut Pen, u: f32| {
            let phase = if kind == Kind::Planter { u } else { u * TAU };
            robot(
                p,
                kind,
                &Pose {
                    phase,
                    moving: 1.0,
                    load,
                    ..Pose::STILL
                },
            )
        }
    };
    let glad = |kind| {
        move |p: &mut Pen, u: f32| {
            robot(
                p,
                kind,
                &Pose {
                    glad: u,
                    ..Pose::STILL
                },
            )
        }
    };
    let oiled = |kind| {
        move |p: &mut Pen, u: f32| {
            robot(
                p,
                kind,
                &Pose {
                    oiled: u,
                    ..Pose::STILL
                },
            )
        }
    };
    match SHEETS[world.choice.0 as usize] {
        "farmer" => rows(
            d,
            0.95,
            12,
            &[
                ("Walk", 0.5, &walk(View::Side, [0, 0])),
                ("Carry", 0.5, &walk(View::Side, [2, 2])),
                ("Plant", 0.55, &act(View::Side, Act::Plant, [0, 0])),
                ("Water", 0.55, &act(View::Side, Act::Water, [0, 0])),
                ("Pick", 0.55, &act(View::Side, Act::Pick, [0, 0])),
            ],
        ),
        "farmer2" => rows(
            d,
            0.95,
            12,
            &[
                ("Toward", 0.5, &walk(View::Front, [0, 0])),
                ("Stop", 0.6, &|p, u| {
                    farmer(
                        p,
                        &Farmer {
                            view: View::Side,
                            still: u * 0.6,
                            ..Farmer::STILL
                        },
                    )
                }),
                ("Idle", 9.0, &|p, u| {
                    farmer(
                        p,
                        &Farmer {
                            idle: 3.0 + u * 9.0,
                            ..Farmer::STILL
                        },
                    )
                }),
                ("Tip", 0.65, &|p, u| {
                    let basket = if u * 1.3 < 0.35 { [3, 2] } else { [0, 0] };
                    act(View::Side, Act::Tip, basket)(p, u)
                }),
                ("Fill", 0.65, &act(View::Front, Act::Fill, [0, 0])),
            ],
        ),
        "robots" => rows(
            d,
            0.95,
            12,
            &[
                ("Walk", 0.57, &going(Kind::Waterer, None)),
                ("Water", 0.55, &work(Kind::Waterer, false, None)),
                ("Fill", 0.55, &work(Kind::Waterer, true, None)),
                (
                    "Pick",
                    0.55,
                    &work(Kind::Picker, false, Some((Crop::Berry, 3))),
                ),
                (
                    "Tip",
                    0.55,
                    &work(Kind::Picker, true, Some((Crop::Melon, 6))),
                ),
                ("Hop", 0.6, &going(Kind::Planter, None)),
            ],
        ),
        "robots2" => rows(
            d,
            0.95,
            12,
            &[
                ("Lift", 0.55, &work(Kind::Hauler, true, None)),
                ("Fly", 2.4, &going(Kind::Hauler, Some((Crop::Melon, 6)))),
                ("Order!", 0.95, &glad(Kind::Waterer)),
                ("Oiled", 0.9, &oiled(Kind::Picker)),
                (
                    "Asleep",
                    2.6,
                    &state(
                        Kind::Planter,
                        Pose {
                            asleep: true,
                            ..Pose::STILL
                        },
                    ),
                ),
                (
                    "Worn",
                    0.9,
                    &state(
                        Kind::Picker,
                        Pose {
                            wear: 1.0,
                            ..Pose::STILL
                        },
                    ),
                ),
            ],
        ),
        "crops" => {
            let grows = |kind, stage| {
                move |p: &mut Pen, u: f32| {
                    let since = u * 0.8;
                    crop_art::crop(
                        p,
                        &Plant {
                            kind,
                            stage,
                            into: 0.1,
                            since,
                            ..Plant::ripe(kind, 4)
                        },
                    )
                }
            };
            rows(
                d,
                1.25,
                12,
                &[
                    ("Sown", 0.8, &grows(Crop::Melon, 0)),
                    ("Sprouts", 0.8, &grows(Crop::Berry, 1)),
                    ("Leaves", 0.8, &grows(Crop::Melon, 2)),
                    ("Fruits", 0.8, &grows(Crop::Berry, 3)),
                    ("Ripe", 0.8, &grows(Crop::Melon, RIPE)),
                    ("Ripe", 0.8, &grows(Crop::Berry, RIPE)),
                ],
            );
        }
        "machines" => {
            let base = tractor_art::Pose {
                broken: false,
                welded: true,
                roll: 0.0,
                run: 0.0,
                nose: 0.0,
                glad: 5.0,
                down: false,
            };
            rows(
                d,
                0.8,
                6,
                &[
                    ("Broken", 1.2, &|p, _| {
                        tractor_art::tractor(
                            p,
                            &tractor_art::Pose {
                                broken: true,
                                welded: false,
                                ..base
                            },
                            |_| {},
                        )
                    }),
                    ("Mended", 1.0, &|p, u| {
                        tractor_art::tractor(p, &tractor_art::Pose { glad: u, ..base }, |_| {})
                    }),
                    ("Plows", 0.6, &|p, u| {
                        p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| {
                            tractor_art::plow(p, true, u * 2.8, 1.0)
                        });
                        tractor_art::tractor(
                            p,
                            &tractor_art::Pose {
                                roll: u * 2.8,
                                run: 1.0,
                                down: true,
                                ..base
                            },
                            |p| {
                                farmer(
                                    p,
                                    &Farmer {
                                        view: View::Side,
                                        act: Act::Drive,
                                        ..Farmer::STILL
                                    },
                                )
                            },
                        )
                    }),
                    ("Swallows", 0.66, &|p, u| {
                        p.at(0.0, 14.0, 0.0, 0.8, 0.8, |p| {
                            place_art::rocket(
                                p,
                                &Rocket {
                                    gulp: 1.0 - u,
                                    aboard: Some(Crop::Berry),
                                    ..Rocket::STILL
                                },
                            )
                        })
                    }),
                ],
            );
        }
        "later" => later(d),
        "mines" => {
            let act = |act| {
                move |p: &mut Pen, u: f32| {
                    p.at(0.0, 0.0, 0.0, 0.86, 0.86, |p| later_art::brute(p, act, u))
                }
            };
            rows(
                d,
                1.0,
                6,
                &[
                    ("Stomps", 1.0, &act(Brutal::Stomp)),
                    ("Swipes", 1.0, &act(Brutal::Swipe)),
                    ("Roars", 1.0, &act(Brutal::Roar)),
                    ("Works", 0.62, &|p, u| {
                        later_art::extractor(
                            p,
                            &Extractor {
                                on: true,
                                full: 0.1 + u * 0.8,
                            },
                        )
                    }),
                ],
            );
        }
        "ahead" => ahead(world, d),
        "walk" => stroll(world, d),
        _ => cast(world, d),
    }
}

/// Everything at once, each at its own loop, to watch rather than to read.
fn cast(world: &World, d: &mut DrawList) {
    let t = (world.clock as f32 / 60.0 * 24.0).floor() / 24.0;
    let slow = (world.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, slow);
    // a chore, then a rest
    let loops = |lasts: f32, rest: f32| (t % (lasts + rest)) / lasts;
    let acts = [
        ("Plant", View::Side, Act::Plant, [0, 0]),
        ("Water", View::Side, Act::Water, [0, 0]),
        ("Pick", View::Side, Act::Pick, [0, 0]),
        ("Fill", View::Side, Act::Fill, [0, 0]),
        ("Tip", View::Side, Act::Tip, [3, 2]),
        ("Oil", View::Side, Act::Oil, [0, 0]),
    ];
    for (i, (_, view, act, basket)) in acts.into_iter().enumerate() {
        let u = loops(act.lasts(), 0.5);
        let basket = if act == Act::Tip && u > 0.35 {
            [0, 0]
        } else {
            basket
        };
        let o = Farmer {
            view,
            act: if u < 1.3 { act } else { Act::None },
            u,
            basket,
            ..Farmer::STILL
        };
        p.at(110.0 + i as f32 * 150.0, 230.0, 0.0, 1.3, 1.3, |p| {
            farmer(p, &o)
        });
    }
    let o = Farmer {
        view: View::Side,
        phase: world.clock as f32 / 60.0 * 12.5,
        moving: 1.0,
        ..Farmer::STILL
    };
    p.at(1010.0, 230.0, 0.0, 1.3, 1.3, |p| farmer(p, &o));
    p.at(1160.0, 230.0, 0.0, 1.3, 1.3, |p| {
        farmer(
            p,
            &Farmer {
                basket: [3, 2],
                ..o
            },
        )
    });
    let u = loops(0.55, 0.5);
    let work = if u < 1.0 { u.max(0.001) } else { 0.0 };
    let load = Some((Crop::Berry, if u < 0.5 { 2 } else { 3 }));
    let glad = loops(0.95, 0.7);
    let robots = [
        (
            Kind::Waterer,
            Pose {
                work,
                ..Pose::STILL
            },
        ),
        (
            Kind::Waterer,
            Pose {
                phase: t * 11.0,
                moving: 1.0,
                seed: 1,
                ..Pose::STILL
            },
        ),
        (
            Kind::Picker,
            Pose {
                work,
                load,
                seed: 2,
                ..Pose::STILL
            },
        ),
        (
            Kind::Picker,
            Pose {
                work,
                away_job: true,
                load,
                seed: 3,
                ..Pose::STILL
            },
        ),
        (
            Kind::Planter,
            Pose {
                phase: t * 1.6,
                moving: 1.0,
                seed: 4,
                ..Pose::STILL
            },
        ),
        (
            Kind::Planter,
            Pose {
                glad,
                seed: 5,
                ..Pose::STILL
            },
        ),
        (
            Kind::Hauler,
            Pose {
                work,
                away_job: true,
                seed: 6,
                ..Pose::STILL
            },
        ),
        (
            Kind::Hauler,
            Pose {
                asleep: true,
                seed: 7,
                ..Pose::STILL
            },
        ),
    ];
    for (i, (kind, pose)) in robots.into_iter().enumerate() {
        p.at(95.0 + i as f32 * 155.0, 450.0, 0.0, 1.35, 1.35, |p| {
            robot(p, kind, &pose)
        });
    }
    for (i, kind) in [Crop::Melon, Crop::Berry].into_iter().enumerate() {
        for k in 0..2 {
            // through all its stages, then again
            let life = (t + (i * 2 + k) as f32 * 1.3) % 6.0;
            let stage = (life / 1.1).min(RIPE as f32).floor();
            let plant = Plant {
                stage: stage as u8,
                into: ((life / 1.1).fract()).min(0.99),
                since: life - stage * 1.1,
                ..Plant::ripe(kind, 9)
            };
            p.at(
                90.0 + (i * 2 + k) as f32 * 105.0,
                660.0,
                0.0,
                1.6,
                1.6,
                |p| crop_art::crop(p, &plant),
            );
        }
    }
    let base = tractor_art::Pose {
        broken: false,
        welded: true,
        roll: t * 4.0,
        run: 1.0,
        nose: 0.0,
        glad: 5.0,
        down: true,
    };
    p.at(660.0, 660.0, 0.0, 1.05, 1.05, |p| {
        p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| {
            tractor_art::plow(p, true, t * 4.0, 1.0)
        });
        tractor_art::tractor(p, &base, |p| {
            farmer(
                p,
                &Farmer {
                    view: View::Side,
                    act: Act::Drive,
                    ..Farmer::STILL
                },
            )
        });
    });
    p.at(875.0, 660.0, 0.0, 0.9, 0.9, |p| {
        tractor_art::tractor(
            p,
            &tractor_art::Pose {
                broken: true,
                run: 0.0,
                down: false,
                ..base
            },
            |_| {},
        )
    });
    let gulp = 1.0 - (t % 2.0) * 1.5;
    p.at(1100.0, 670.0, 0.0, 0.95, 0.95, |p| {
        place_art::rocket(
            p,
            &Rocket {
                gulp: gulp.max(0.0),
                aboard: Some(Crop::Melon),
                ..Rocket::STILL
            },
        )
    });
}

/// The crops drawn for later planets, a row each, from seed to ripe.
fn later(d: &mut DrawList) {
    for (i, kind) in Later::ALL.into_iter().enumerate() {
        let (x, y) = (
            16.0 + (i % 2) as f32 * 628.0,
            165.0 + (i / 2) as f32 * 172.0,
        );
        letters::text(d, Face::Plain, x, y - 60.0, 19.0, INK, kind.name());
        for stage in 0..=RIPE {
            let mut p = Pen::new(d, 0.3);
            let plant = Plant {
                stage,
                into: 0.4,
                ..later_art::ripe(4)
            };
            p.at(x + 158.0 + stage as f32 * 101.0, y, 0.0, 1.7, 1.7, |p| {
                p.fill(SOIL, &ell(0.0, 3.0, 27.0, 9.0));
                later_art::crop(p, kind, &plant)
            });
        }
    }
}

/// Everything drawn ahead, moving.
fn ahead(world: &World, d: &mut DrawList) {
    let t = (world.clock as f32 / 60.0 * 24.0).floor() / 24.0;
    let mut p = Pen::new(d, (world.clock / 5) as f32 / 12.0);
    for (i, kind) in Later::ALL.into_iter().enumerate() {
        let life = (t + i as f32 * 0.35) % 7.0;
        let stage = (life / 0.9).min(RIPE as f32).floor();
        let plant = Plant {
            stage: stage as u8,
            into: (life / 0.9).fract(),
            since: life - stage * 0.9,
            ..later_art::ripe(i as u32 * 11)
        };
        p.at(85.0 + i as f32 * 158.0, 200.0, 0.0, 1.9, 1.9, |p| {
            p.fill(SOIL, &ell(0.0, 3.0, 27.0, 9.0));
            later_art::crop(p, kind, &plant)
        });
    }
    // the cave: the brute goes through all it does, and an extractor fills
    p.fill(NIGHT, &rr(0.0, 262.0, 1280.0, 458.0, 0.0));
    p.fill(NIGHT_2, &rr(0.0, 560.0, 1280.0, 160.0, 0.0));
    p.fill(ROCK_S, &rr(0.0, 600.0, 1280.0, 120.0, 0.0));
    let acts = [
        (Brutal::Idle, 1.4),
        (Brutal::Stomp, 0.8),
        (Brutal::Stomp, 0.8),
        (Brutal::Roar, 1.1),
        (Brutal::Swipe, 1.0),
        (Brutal::Idle, 0.6),
        (Brutal::Swipe, 1.0),
        (Brutal::Reel, 0.7),
        (Brutal::Reel, 0.7),
        (Brutal::Beaten, 1.9),
    ];
    let mut at = t % 10.0;
    for (act, lasts) in acts {
        if at < lasts {
            p.at(400.0, 655.0, 0.0, 1.9, 1.9, |p| {
                later_art::brute(p, act, at / lasts)
            });
            break;
        }
        at -= lasts;
    }
    let full = ((t % 10.0) / 7.0).min(1.0);
    p.at(930.0, 655.0, 0.0, 1.9, 1.9, |p| {
        later_art::extractor(p, &Extractor { on: true, full })
    });
}

/// The farmer alone and large, walking right, left, toward you and away, two and a half
/// seconds each, over ground that goes by at the speed of the walk: a foot that skids shows.
fn stroll(world: &World, d: &mut DrawList) {
    const BIG: f32 = 3.6;
    let clock = world.clock % 600;
    let ways = [
        (vec2(1.0, 0.0), View::Side, 1.0, "Right"),
        (vec2(-1.0, 0.0), View::Side, -1.0, "Left"),
        (vec2(0.0, 1.0), View::Front, 1.0, "Toward you"),
        (vec2(0.0, -1.0), View::Back, 1.0, "Away"),
    ];
    let (way, view, face, name) = ways[(clock / 150) as usize];
    let seconds = (clock % 150) as f32 / 60.0;
    let speed = world.tuning.walk_speed;
    let gone = way * (seconds * speed * BIG);
    let mut p = Pen::new(d, (world.clock / 5) as f32 / 12.0);
    // stones and tufts in a grid, each a little off it
    let gap = vec2(160.0, 90.0);
    for i in -1i32..10 {
        for j in -1i32..10 {
            let k = (i * 7 + j * 13).rem_euclid(5) as f32;
            let at =
                |v: f32, n: i32, gap: f32, all: f32| (n as f32 * gap - v).rem_euclid(all) - gap;
            let (x, y) = (
                at(gone.x, i + 1, gap.x, gap.x * 10.0) + k * 9.0,
                at(gone.y, j + 1, gap.y, gap.y * 10.0) + k * 7.0,
            );
            if k < 2.0 {
                p.sh1(ROCK, 2.4, ell(x, y, 13.0 + k * 5.0, 8.0 + k * 2.0));
            } else if k < 4.0 {
                for e in [-9.0f32, 0.0, 9.0] {
                    p.path(
                        &[vec2(x + e * 0.4, y), vec2(x + e, y - 17.0 + e.abs() * 0.5)],
                        5.0,
                        Color::hex(0xa9a468),
                    );
                }
            } else {
                p.fill(PATH, &ell(x, y, 22.0, 11.0));
            }
        }
    }
    let stride = speed / 12.5;
    let o = Farmer {
        view,
        phase: seconds * 12.5,
        moving: 1.0,
        stride: vec2(way.x * face * stride, way.y * stride),
        ..Farmer::STILL
    };
    p.at(640.0, 560.0, 0.0, BIG * face, BIG, |p| farmer(p, &o));
    letters::text(d, Face::Loud, 34.0, 60.0, 34.0, INK, name);
}
