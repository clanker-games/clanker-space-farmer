//! Model sheets: every pose laid out like the frames of a film, to judge motion by.
//! `start` in tuning.toml names one, such as "sheet:farmer". No player comes here.

use crate::cave::{self, Beast, DEN, HALL, Rig};
use crate::cave_art::{self, Ore, WayIn};
use crate::crop_art::{self, Crop, Plant};
use crate::crops::Crops;
use crate::farmer_art::{Act, Farmer, View, farmer};
use crate::folk_art::{Act as FolkAct, Folk, Mood, Who, folk};
use crate::later_art::{self, Brutal, Extractor, Later};
use crate::letters::{self, Face};
use crate::pen::{pal::*, *};
use crate::pest_art::{self, Antic, Critter, Vermin};
use crate::place_art::{self, Rocket};
use crate::robot_art::{Kind, Pose, robot};
use crate::town_art::{self, House, Prop, Stand};
use crate::tractor_art;
use crate::{RIPE, World};
use engine::prelude::*;
use std::f32::consts::{PI, TAU};

pub const SHEETS: [&str; 59] = [
    "fields",
    "diggers",
    "hoppers",
    "mole",
    "toad",
    "cart",
    "wet",
    "bouts",
    "bouts2",
    "rollers",
    "deep",
    "built",
    "builtwork",
    "gaits",
    "gaits2",
    "torches",
    "welds",
    "quirks",
    "pests",
    "strolls",
    "darkcrop",
    "lamps",
    "lands",
    "decor",
    "every",
    "sit",
    "plays",
    "wrench",
    "stomp",
    "folk",
    "folk2",
    "town",
    "marks",
    "globes",
    "hall",
    "cave",
    "cleared",
    "caves",
    "mine",
    "walk",
    "later",
    "mines",
    "ahead",
    "acts",
    "acts2",
    "finds",
    "farmer",
    "farmer2",
    "robots",
    "robots2",
    "crops",
    "machines",
    "cast",
    "moths",
    "fluffs",
    "aunt",
    "lampworks",
    "irons",
    "bean",
];

/// Every tool at somebody, what a blow does and who has had enough, on bodies and movers that
/// change from row to row.
fn bouts(d: &mut DrawList, seed: usize) {
    use crate::fight_art::{Bout, Brawl};
    use crate::parts::{Body, Make, Mover};
    let row = |i: usize| -> (&'static str, Bout, Kind) {
        [
            ("Jab", Bout::Strike, Kind::Picker),
            ("Squirt", Bout::Strike, Kind::Waterer),
            ("Drill", Bout::Strike, Kind::Planter),
            ("Hook", Bout::Strike, Kind::Hauler),
            ("Bonk", Bout::Strike, Kind::Oiler),
            ("Hurt", Bout::Hurt, Kind::ALL[seed]),
            ("Down", Bout::Down, Kind::ALL[seed + 3]),
        ][i]
    };
    let made = |i: usize| Make {
        body: Body::ALL[(i + seed * 2) % 3],
        mover: Mover::ALL[(i + seed) % 4],
        coat: i as u8,
        name: 0,
        clean: 1.0,
        irons: [0.0; 3],
    };
    let frame = |i: usize| {
        move |p: &mut Pen, u: f32| {
            let (_, bout, kind) = row(i);
            let brawl = Brawl {
                bout,
                u,
                aim: vec2(if kind == Kind::Waterer { 96.0 } else { 58.0 }, 0.0),
                dizzy: bout == Bout::Down,
                ..Brawl::NONE
            };
            crate::build_art::built(
                p,
                &made(i),
                kind,
                &Pose {
                    brawl,
                    ..Pose::STILL
                },
            );
        }
    };
    let frames: Vec<_> = (0..7).map(frame).collect();
    let all: Vec<Row> = (0..7)
        .map(|i| (row(i).0, 0.7, &frames[i] as &dyn Fn(&mut Pen, f32)))
        .collect();
    rows(d, 0.92, 9, &all);
}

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
    match SHEETS[world.choice.0 as usize % SHEETS.len()] {
        "built" => return crate::forge_art::sheet(d, world.clock, false),
        "builtwork" => return crate::forge_art::sheet(d, world.clock, true),
        "bouts" => return bouts(d, 0),
        "bouts2" => return bouts(d, 1),
        "gaits" => return crate::forge_art::frames(d, 0),
        "gaits2" => return crate::forge_art::frames(d, 2),
        "bean" => return crate::bean_art::sheet(d, world.clock),
        "torches" => return crate::forge_art::torches(d, false),
        "welds" => return crate::forge_art::torches(d, true),
        _ => {}
    }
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
                    basket: Crops::pair(0, basket),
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
        "quirks" => crate::lab_art::sheet(d, (world.clock / 5) as f32 / 12.0),
        "strolls" => crate::lab_art::strolls(d),
        "decor" => pieces(world, d),
        "every" => every(world, d),
        "sit" => seats(world, d),
        "plays" => plays(world, d),
        "wrench" => rows(
            d,
            0.95,
            12,
            &[
                ("Swing", 0.5, &act(View::Side, Act::Swing, [0, 0])),
                ("Toward", 0.5, &act(View::Front, Act::Swing, [0, 0])),
                ("Away", 0.5, &act(View::Back, Act::Swing, [0, 0])),
                ("Hurt", 0.6, &act(View::Side, Act::Hurt, [0, 0])),
                ("Down", 2.6, &|p, u| {
                    p.at(34.0, 0.0, 0.0, 0.75, 0.75, |p| {
                        act(View::Side, Act::Down, [0, 0])(p, u / 1.3)
                    })
                }),
            ],
        ),
        "pests" => {
            let one = |kind, act, high: f32, way: Vec2| {
                move |p: &mut Pen, u: f32| {
                    let high = match act {
                        Antic::Off => 24.0 * 4.0 * u * (1.0 - u),
                        Antic::Dash if kind == Vermin::Flapper => 42.0 - 34.0 * trig::sin(u * PI),
                        _ => high,
                    };
                    let stride = if act == Antic::Roam {
                        way * 34.0
                    } else {
                        Vec2::ZERO
                    };
                    if act == Antic::Roam && kind == Vermin::Nipper {
                        // at a mark on the ground that it passes
                        p.sh1(RED, 1.4, ell(-way.x * (u * 34.0 - 17.0), 5.0, 3.0, 2.0));
                    }
                    pest_art::critter(
                        p,
                        &Critter {
                            kind,
                            act,
                            u,
                            high,
                            way,
                            walked: u,
                            stride,
                            seed: 0,
                        },
                    );
                }
            };
            let (n, f) = (Vermin::Nipper, Vermin::Flapper);
            let right = vec2(1.0, 0.0);
            rows(
                d,
                0.86,
                9,
                &[
                    ("Roam", 0.4, &one(n, Antic::Roam, 0.0, right)),
                    ("Crouch", 0.55, &one(n, Antic::Crouch, 0.0, right)),
                    ("Dash", 0.4, &one(n, Antic::Dash, 0.0, right)),
                    ("Flat", 1.7, &one(n, Antic::Flat, 0.0, right)),
                    ("Off", 0.7, &one(n, Antic::Off, 0.0, right)),
                    ("Hover", 0.3, &one(f, Antic::Roam, 22.0, right)),
                    ("Swoop", 0.8, &one(f, Antic::Dash, 0.0, right)),
                    ("Dizzy", 1.0, &one(f, Antic::Flat, 18.0, right)),
                    ("Asleep", 3.6, &|p, _| {
                        p.at(0.0, 0.0, 0.0, 0.52, 0.52, |p| {
                            later_art::brute(p, Brutal::Doze, 0.0)
                        })
                    }),
                ],
            )
        }
        "diggers" | "hoppers" => {
            let kind = if world.choice.0 == 0 {
                Vermin::Digger
            } else {
                Vermin::Hopper
            };
            let one = |act| {
                move |p: &mut Pen, u: f32| {
                    // the share of a hop it is off the ground for
                    let hop = trig::sin((u / 0.55).min(1.0) * PI);
                    let roams = act == Antic::Roam;
                    pest_art::critter(
                        p,
                        &Critter {
                            kind,
                            act,
                            u,
                            high: match (kind, act) {
                                (_, Antic::Off) => 96.0 * u * (1.0 - u),
                                (_, Antic::Out) => 50.0 * trig::sin(u * PI),
                                (Vermin::Hopper, Antic::Dash) => 62.0 * trig::sin(u * PI),
                                (Vermin::Hopper, Antic::Roam) => 26.0 * hop,
                                _ => 0.0,
                            },
                            way: vec2(1.0, 0.0),
                            walked: u,
                            stride: if roams { vec2(34.0, 0.0) } else { Vec2::ZERO },
                            seed: 0,
                        },
                    );
                }
            };
            rows(
                d,
                1.1,
                9,
                &[
                    ("Out", 0.8, &one(Antic::Out)),
                    ("Roam", 0.6, &one(Antic::Roam)),
                    ("Crouch", 0.7, &one(Antic::Crouch)),
                    ("Dash", 0.5, &one(Antic::Dash)),
                    ("Flat", 1.7, &one(Antic::Flat)),
                    ("Off", 0.7, &one(Antic::Off)),
                ],
            )
        }
        "moths" | "fluffs" => {
            let kind = if SHEETS[world.choice.0 as usize] == "moths" {
                Vermin::Moth
            } else {
                Vermin::Fluff
            };
            let one = |act| {
                move |p: &mut Pen, u: f32| {
                    let flies = kind == Vermin::Moth;
                    pest_art::critter(
                        p,
                        &Critter {
                            kind,
                            act,
                            u,
                            high: match (flies, act) {
                                (_, Antic::Off) => 30.0 + 96.0 * u * (1.0 - u),
                                (true, Antic::Flat) => 0.0,
                                (true, Antic::Dash) => 44.0 - 30.0 * trig::sin(u * PI),
                                (true, _) => 44.0,
                                (false, Antic::Dash) => 30.0 * trig::sin(u * PI),
                                _ => 0.0,
                            },
                            way: vec2(1.0, 0.0),
                            walked: u,
                            stride: if act == Antic::Roam {
                                vec2(34.0, 0.0)
                            } else {
                                Vec2::ZERO
                            },
                            seed: 0,
                        },
                    );
                }
            };
            rows(
                d,
                1.1,
                9,
                &[
                    ("Out", 0.8, &one(Antic::Out)),
                    ("Roam", 0.6, &one(Antic::Roam)),
                    ("Crouch", 0.7, &one(Antic::Crouch)),
                    ("Dash", 0.5, &one(Antic::Dash)),
                    ("Flat", 1.7, &one(Antic::Flat)),
                    ("Off", 0.7, &one(Antic::Off)),
                ],
            )
        }
        "aunt" => {
            use crate::bosses::{LANDS, LIFTS};
            use crate::moth_art::{Aunt, aunt};
            let one = |act: Brutal, gusts: bool| {
                move |p: &mut Pen, u: f32| {
                    let k = ((u - LIFTS) / (LANDS - LIFTS)).clamp(0.0, 1.0);
                    let o = Aunt {
                        act,
                        u,
                        gusts,
                        high: match act {
                            Brutal::Swipe if !gusts => 90.0 * (1.0 - k * k),
                            Brutal::Swipe | Brutal::Stomp | Brutal::Sulk => 46.0,
                            _ => 0.0,
                        },
                        way: 1.0,
                        drift: if act == Brutal::Stomp { 170.0 } else { 0.0 },
                    };
                    aunt(p, &o);
                }
            };
            rows(
                d,
                0.42,
                9,
                &[
                    ("Doze", 3.0, &one(Brutal::Doze, false)),
                    ("Yawn", 1.5, &one(Brutal::Roar, false)),
                    ("Flies", 0.42, &one(Brutal::Stomp, false)),
                    ("Dive", 1.2, &one(Brutal::Swipe, false)),
                    ("Lies", 1.25, &one(Brutal::Winded, false)),
                    ("Wings", 1.35, &one(Brutal::Swipe, true)),
                    ("Reel", 0.5, &one(Brutal::Reel, false)),
                    ("Beaten", 2.0, &one(Brutal::Beaten, false)),
                ],
            )
        }
        "irons" => {
            use crate::parts::{Body, Make, Mover};
            let one = |body: Body, mover: Mover, kind: Kind, work: bool| {
                move |p: &mut Pen, u: f32| {
                    let make = Make {
                        body,
                        mover,
                        coat: mover as u8 + 1,
                        name: 0,
                        clean: 1.0,
                        irons: [1.0; 3],
                    };
                    let speed = world.speed_on(&make, false) / crate::view::SMALL;
                    let rate = crate::robots::beat(make, speed * crate::view::SMALL, 1.0);
                    // once through its steps, and a pebble that goes by as fast as the ground
                    let turn = if mover == Mover::Spring { 1.0 } else { TAU };
                    let pose = Pose {
                        phase: u * turn,
                        moving: if work { 0.0 } else { 1.0 },
                        stride: vec2(speed / rate, 0.0),
                        work: if work { u.max(0.01) } else { 0.0 },
                        ..Pose::STILL
                    };
                    if !work {
                        let gone = u * turn / rate * speed;
                        p.sh1(RED, 1.4, ell(26.0 - gone, 5.0, 3.0, 2.0));
                    }
                    crate::build_art::built(p, &make, kind, &pose);
                }
            };
            rows(
                d,
                1.5,
                9,
                &[
                    (
                        "Shoes",
                        0.5,
                        &one(Body::Tin, Mover::Legs, Kind::Waterer, false),
                    ),
                    (
                        "Barrel",
                        0.5,
                        &one(Body::Barrel, Mover::Legs, Kind::Hauler, false),
                    ),
                    (
                        "Rim",
                        0.5,
                        &one(Body::Thimble, Mover::Wheel, Kind::Oiler, false),
                    ),
                    (
                        "Foot",
                        0.5,
                        &one(Body::Tin, Mover::Spring, Kind::Picker, false),
                    ),
                    (
                        "Work",
                        0.6,
                        &one(Body::Barrel, Mover::Legs, Kind::Planter, true),
                    ),
                ],
            )
        }
        "lampworks" => {
            use crate::moth_art;
            let lamp = |left: f32, since: f32| {
                move |p: &mut Pen, u: f32| {
                    let w = crate::Wick {
                        at: Vec2::ZERO,
                        left: if left > 0.0 {
                            (left - u * 1.6).max(0.01)
                        } else {
                            0.0
                        },
                        cool: 1.0,
                        since: since + u * 0.8,
                    };
                    moth_art::wick(p, &w, 1);
                }
            };
            rows(
                d,
                0.9,
                9,
                &[
                    ("Wound up", 0.8, &lamp(9.0, 0.0)),
                    ("Burns", 1.0, &lamp(6.0, 5.0)),
                    ("Runs low", 1.6, &lamp(1.6, 9.0)),
                    ("Goes out", 0.8, &lamp(0.0, 0.0)),
                    ("Up there", 1.2, &|p, u| {
                        let to = if u < 0.5 { vec2(60.0, 0.0) } else { Vec2::ZERO };
                        moth_art::lamplighter(p, (u * 9.0) as u32, to)
                    }),
                ],
            )
        }
        "mole" => {
            let one = |act, stride: Vec2| {
                move |p: &mut Pen, u: f32| {
                    crate::boss_art::mole(p, act, u, stride);
                }
            };
            let still = Vec2::ZERO;
            rows(
                d,
                0.56,
                9,
                &[
                    ("Doze", 3.0, &one(Brutal::Doze, still)),
                    ("Whistle", 1.5, &one(Brutal::Roar, still)),
                    ("Under", 0.5, &one(Brutal::Stomp, vec2(160.0, 30.0))),
                    ("Up", 1.2, &one(Brutal::Swipe, still)),
                    ("Winded", 1.25, &one(Brutal::Winded, still)),
                    ("Reel", 0.5, &one(Brutal::Reel, still)),
                    ("Beaten", 2.0, &one(Brutal::Beaten, still)),
                    ("Off home", 0.6, &one(Brutal::Sulk, vec2(-160.0, 60.0))),
                ],
            )
        }
        "cart" => {
            use crate::pit_art::{self, Trolley};
            let one = |way: Vec2, wild, load| {
                move |p: &mut Pen, u: f32| {
                    let cart = Trolley {
                        at: Vec2::ZERO,
                        way,
                        s: u * 68.0,
                        pace: 200.0,
                        wild,
                        load,
                        since: if wild { u * 1.4 } else { 9.0 },
                    };
                    pit_art::cart(p, &cart);
                }
            };
            let (over, down, up) = (vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0));
            rows(
                d,
                0.86,
                9,
                &[
                    ("Wild", 0.4, &one(over, true, [0; 3])),
                    ("Loaded", 0.4, &one(over, false, [4, 3, 2])),
                    ("Toward", 0.4, &one(down, true, [0; 3])),
                    ("Away", 0.4, &one(up, false, [0, 3, 0])),
                    ("Luggage", 1.0, &|p: &mut Pen, u| {
                        pit_art::luggage(p, (u * 9.0) as u32);
                    }),
                    ("Frame", 1.0, &|p: &mut Pen, _| pit_art::frame(p, 80.0, 1)),
                    ("Bin", 0.5, &|p: &mut Pen, u| {
                        pit_art::bin(p, u > 0.3, u - 0.3)
                    }),
                ],
            )
        }
        "wet" => {
            use crate::pit_art;
            use crate::spouts::Spout;
            rows(
                d,
                0.7,
                9,
                &[
                    ("Bubbles", 1.3, &|p: &mut Pen, u| {
                        pit_art::spout(p, Spout::Bubbles(u), false);
                    }),
                    ("Blows", 0.9, &|p: &mut Pen, u| {
                        pit_art::spout(p, Spout::Blows(u), false);
                    }),
                    ("Calm", 2.0, &|p: &mut Pen, _| {
                        pit_art::spout(p, Spout::Still(0.0), true);
                    }),
                    ("Pool", 2.0, &|p: &mut Pen, u| {
                        pit_art::pool(p, (u * 9.0) as u32)
                    }),
                    ("Fern", 2.0, &|p: &mut Pen, u| {
                        pit_art::fern(p, (u * 9.0) as u32)
                    }),
                    ("Spring", 9.0, &|p: &mut Pen, u| {
                        p.at(0.0, 0.0, 0.0, 0.55, 0.55, |p| {
                            pit_art::basin(p);
                            pit_art::spring(p, u * 1.4);
                        });
                    }),
                ],
            )
        }
        "toad" => {
            use crate::boss_art::{Toad, toad};
            use crate::bosses::{LANDS, LIFTS};
            let one = |act: Brutal, lash: bool| {
                move |p: &mut Pen, u: f32| {
                    let k = ((u - LIFTS) / (LANDS - LIFTS)).clamp(0.0, 1.0);
                    let high = match act {
                        Brutal::Swipe if !lash => trig::sin(k * PI) * 60.0,
                        Brutal::Sulk => trig::sin((u / 0.6).min(1.0) * PI) * 46.0,
                        _ => 0.0,
                    };
                    let o = Toad {
                        act,
                        u,
                        lash,
                        reach: vec2(120.0, 26.0),
                        high,
                        way: 1.0,
                    };
                    toad(p, &o);
                }
            };
            rows(
                d,
                0.5,
                9,
                &[
                    ("Doze", 3.0, &one(Brutal::Doze, false)),
                    ("Croak", 1.5, &one(Brutal::Roar, false)),
                    ("Leap", 1.35, &one(Brutal::Swipe, false)),
                    ("Flat out", 1.25, &one(Brutal::Winded, false)),
                    ("Tongue", 1.35, &one(Brutal::Swipe, true)),
                    ("Stuck", 1.25, &one(Brutal::Winded, true)),
                    ("Reel", 0.5, &one(Brutal::Reel, false)),
                    ("Beaten", 2.0, &one(Brutal::Beaten, false)),
                    ("Off home", 0.6, &one(Brutal::Sulk, false)),
                ],
            )
        }
        "rollers" => {
            let one = |act| {
                move |p: &mut Pen, u: f32| {
                    if act == Antic::Roam {
                        p.sh1(RED, 1.4, ell(-(u * 22.0 - 11.0), 5.0, 3.0, 2.0));
                    }
                    pest_art::critter(
                        p,
                        &Critter {
                            kind: Vermin::Roller,
                            act,
                            u,
                            high: if act == Antic::Off {
                                96.0 * u * (1.0 - u)
                            } else {
                                0.0
                            },
                            way: vec2(1.0, 0.0),
                            walked: u,
                            stride: vec2(22.0, 0.0),
                            seed: 0,
                        },
                    );
                }
            };
            rows(
                d,
                1.3,
                9,
                &[
                    ("Roam", 0.7, &one(Antic::Roam)),
                    ("Crouch", 0.6, &one(Antic::Crouch)),
                    ("Dash", 0.7, &one(Antic::Dash)),
                    ("Flat", 1.7, &one(Antic::Flat)),
                    ("Off", 0.7, &one(Antic::Off)),
                ],
            )
        }
        "deep" => rows(
            d,
            1.15,
            4,
            &[
                ("Bell", 2.0, &|p, u| crate::deep_art::bell(p, u * 3.0)),
                ("Hole", 1.0, &|p, u| crate::deep_art::hole(p, u * 1.4)),
                ("Bed", 4.0, &|p, _| crate::deep_art::bed(p)),
            ],
        ),
        "stomp" => rows(
            d,
            0.62,
            8,
            &[
                // to the right, at a mark on the ground that he passes
                ("Stomp", 1.0, &|p, u| {
                    p.sh1(RED, 1.6, ell(-u * 57.0 + 28.0, 2.0, 5.0, 3.0));
                    later_art::walking(p, Brutal::Stomp, u, vec2(57.0, 0.0));
                }),
                ("Swipe", 1.2, &|p, u| later_art::brute(p, Brutal::Swipe, u)),
                ("Winded", 1.2, &|p, u| {
                    later_art::brute(p, Brutal::Winded, u)
                }),
                ("Reel", 0.5, &|p, u| later_art::brute(p, Brutal::Reel, u)),
                ("Sulk", 1.0, &|p, u| {
                    later_art::walking(p, Brutal::Sulk, u, vec2(-57.0, 0.0))
                }),
            ],
        ),
        "folk" => townsfolk(world, d),
        "folk2" => frames(d),
        // what they do of a day, one of them a row, and then the livelier ones frame by frame
        "acts" => {
            for (r, who) in Who::ALL.into_iter().enumerate() {
                for (c, act) in FolkAct::ALL.into_iter().enumerate() {
                    let mut p = Pen::new(d, 0.4 + c as f32 * 0.3);
                    let at = vec2(64.0 + c as f32 * 104.0, 136.0 + r as f32 * 140.0);
                    p.at(at.x, at.y, 0.0, 0.86, 0.86, |p| {
                        folk(
                            p,
                            &Folk {
                                act,
                                ..Folk::still(who)
                            },
                        )
                    });
                }
            }
        }
        "acts2" => {
            let does = |who, act| {
                move |p: &mut Pen, _: f32| {
                    folk(
                        p,
                        &Folk {
                            act,
                            ..Folk::still(who)
                        },
                    )
                }
            };
            rows(
                d,
                0.8,
                12,
                &[
                    ("Dance", 1.0, &does(Who::Crumb, FolkAct::Dance)),
                    ("Dance", 1.0, &does(Who::Dash, FolkAct::Dance)),
                    ("Play", 1.0, &does(Who::Gasket, FolkAct::Play)),
                    ("Play", 1.0, &does(Who::Burr, FolkAct::Play)),
                    ("Work", 1.0, &does(Who::Burr, FolkAct::Work)),
                    ("Eat", 2.0, &does(Who::Blip, FolkAct::Eat)),
                ],
            );
        }
        "finds" => {
            let mut p = Pen::new(d, 0.4);
            for (i, find) in crate::Find::ALL.into_iter().enumerate() {
                p.at(100.0 + i as f32 * 150.0, 150.0, 0.0, 3.2, 3.2, |p| {
                    crate::life_art::find(p, find)
                });
            }
            p.at(420.0, 400.0, 0.0, 2.0, 2.0, crate::life_art::supper);
            for stage in 0..7 {
                p.at(110.0 + stage as f32 * 170.0, 660.0, 0.0, 1.3, 1.3, |p| {
                    town_art::prop(p, Prop::Secret, 0, 0, stage)
                });
            }
            for n in 0..2 {
                p.at(960.0 + n as f32 * 130.0, 400.0, 0.0, 1.9, 1.9, |p| {
                    town_art::prop(p, Prop::Mailbox, 0, 0, n)
                });
            }
        }
        "town" => buildings(world, d),
        "marks" => marks(world, d),
        "globes" => globes(world, d),
        "farmer" => rows(
            d,
            0.95,
            12,
            &[
                ("Walk", 0.5, &walk(View::Side, Crops::pair(0, [0, 0]))),
                ("Carry", 0.5, &walk(View::Side, Crops::pair(0, [2, 2]))),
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
                ("Toward", 0.5, &walk(View::Front, Crops::pair(0, [0, 0]))),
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
                metal: false,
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
                            tractor_art::plow(p, true, u * 2.8, 1.0, false)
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
        "fields" => fields(d),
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
                                ore: later_art::GOO,
                            },
                            later_art::Told::default(),
                        )
                    }),
                ],
            );
        }
        "ahead" => ahead(world, d),
        "cave" => den(world, d, false),
        "cleared" => den(world, d, true),
        "caves" => caves(world, d),
        "mine" => mine(world, d),
        "hall" => hall(world, d),
        "walk" => stroll(world, d),
        name @ ("lamps" | "darkcrop" | "lands") => crate::lands::sheet(name, world.clock, d),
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
            basket: Crops::pair(0, basket),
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
                basket: Crops::pair(0, [3, 2]),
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
        metal: false,
    };
    p.at(660.0, 660.0, 0.0, 1.05, 1.05, |p| {
        p.at(-92.0, 0.0, 0.0, 1.0, 1.0, |p| {
            tractor_art::plow(p, true, t * 4.0, 1.0, false)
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

/// Every crop at every age in the soil of its own planet, a planet to a row: what a field has to
/// be read by. Nightcap has a second row, with no lamp near.
fn fields(d: &mut DrawList) {
    let mut p = Pen::new(d, 0.3);
    for row in 0..6u32 {
        let planet = row.min(4);
        let y = 92.0 + row as f32 * 118.0;
        let [edge, bed, _, light] = crate::view::land_of(planet).soil;
        let night = crate::lamps_art::gloom((INK, 0.0), 0.0, 0.5);
        if row == 5 {
            p.gloom = night;
        }
        p.fill(edge, &rr(20.0, y - 50.0, 1240.0, 104.0, 30.0));
        p.fill(bed, &rr(26.0, y - 44.0, 1228.0, 88.0, 26.0));
        for i in 0..10 {
            if row == 5 {
                p.gloom.1 = if i % 5 == 4 { 0.24 } else { 0.5 };
            }
            let x = 88.0 + i as f32 * 123.0;
            p.path(
                &[vec2(x - 24.0, y + 22.0), vec2(x + 24.0, y + 21.0)],
                4.0,
                light,
            );
            let kind = Crop::PAIRS[planet as usize][i / 5];
            let plant = Plant {
                stage: (i % 5) as u8,
                into: 0.4,
                asleep: row == 5,
                ..Plant::ripe(kind, 4)
            };
            p.at(x, y + 8.0, 0.0, 1.9, 1.9, |p| crop_art::crop(p, &plant));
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
        later_art::extractor(
            p,
            &Extractor {
                on: true,
                full,
                ore: later_art::GOO,
            },
            later_art::Told::default(),
        )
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

/// The den at play size, as you find it or with its lamps lit.
fn den(world: &World, d: &mut DrawList, cleared: bool) {
    let t = (world.clock / 5) as f32 / 12.0;
    let slow = (t * 0.14).fract();
    let lamps = [1.0; 5];
    let works = [0.86, 0.45, 1.0, 0.3 + slow * 0.6, 0.62].map(Rig::at_work);
    let o = Farmer {
        lamp: true,
        ..Farmer::STILL
    };
    let scene = cave::Scene {
        plan: &DEN,
        lamps: if cleared { &lamps } else { &[] },
        works: if cleared { &works } else { &[] },
        brute: (!cleared).then(|| Beast::new(lair(), Brutal::Idle, 0.0)),
        pests: &[],
        crew: &[],
        hole: None,
        farmer: Some(if cleared {
            (
                lair() + vec2(20.0, 60.0),
                vec2(0.0, 1.0),
                Farmer {
                    act: Act::Wave,
                    ..o
                },
            )
        } else {
            (
                vec2(414.0, 428.0),
                vec2(1.0, 0.0),
                Farmer {
                    view: View::Side,
                    ..o
                },
            )
        }),
        sore: false,
        cam: vec2(16.0 * 48.0, 8.6 * 48.0),
        cleared: if cleared { 1.0 } else { 0.0 },
        cart: None,
        tide: 0.0,
        wicks: &[],
        wick: Vec2::ZERO,
    };
    cave::draw(d, t, &scene);
}

/// Where the brute waits.
fn lair() -> Vec2 {
    cave::spots(&DEN, "B")[0].1
}

/// The hall: another plan, another cave.
fn hall(world: &World, d: &mut DrawList) {
    let t = (world.clock / 5) as f32 / 12.0;
    let scene = cave::Scene {
        plan: &HALL,
        lamps: &[],
        works: &[],
        brute: None,
        pests: &[],
        crew: &[],
        hole: None,
        farmer: Some((
            vec2(330.0, 340.0),
            vec2(1.0, 0.0),
            Farmer {
                view: View::Side,
                lamp: true,
                ..Farmer::STILL
            },
        )),
        sore: false,
        cam: vec2(480.0, 330.0),
        cleared: 0.0,
        cart: None,
        tide: 0.0,
        wicks: &[],
        wick: Vec2::ZERO,
    };
    cave::draw(d, t, &scene);
}

/// A visit to a cave, 24 seconds of it: in, who is there, and what it is like once they have
/// had enough. What happens between is for the game.
fn mine(world: &World, d: &mut DrawList) {
    const PACE: f32 = 185.0;
    let now = world.clock as f32 / 60.0;
    // drawn on twos, but for what travels, or feet would skid
    let t = (world.clock / 5) as f32 / 12.0;
    let middle = crate::view::VIEW * 0.5;
    let walks = |on: bool, side: bool| Farmer {
        view: if side { View::Side } else { View::Front },
        phase: if on { now * 12.5 } else { 0.0 },
        moving: if on { 1.0 } else { 0.0 },
        lamp: true,
        still: 0.4,
        ..Farmer::STILL
    };
    let open = |u: f32| ease(u) * 1100.0;
    let mut hole = (middle, 900.0);
    if now < 4.3 {
        d.clear(GROUND);
        let mut p = Pen::new(d, t);
        for i in 0..16u32 {
            let k = |n| crate::view::hash(i, n);
            let color = [GROUND_2, GROUND_3][i as usize % 2];
            let (x, y, r) = (k(1) * 1280.0, k(2) * 720.0, 60.0 + k(3) * 80.0);
            p.fill(color, &ell(x, y, r * 1.6, r * 0.7));
        }
        for i in 40..90u32 {
            let k = |n| crate::view::hash(i, n);
            let q = vec2(k(1) * 1280.0, k(2) * 720.0);
            for x in [-4.0f32, 0.0, 4.0] {
                p.path(
                    &[q + vec2(x * 0.5, 0.0), q + vec2(x, -7.0 + x.abs() * 0.4)],
                    2.0,
                    Color::hex(0xa9a468),
                );
            }
        }
        let door = vec2(840.0, 400.0);
        let from = 260.0;
        let there = 0.3 + (door.x - from) / PACE;
        let along = ((now - 0.3) * PACE).clamp(0.0, door.x - from);
        let up = ((now - there) * PACE).clamp(0.0, 78.0);
        p.path(
            &spline(&[
                vec2(-20.0, 520.0),
                vec2(300.0, 500.0),
                vec2(620.0, 506.0),
                vec2(820.0, 480.0),
                door,
            ]),
            34.0,
            PATH,
        );
        let look = (vec2(from + along, 400.0) - door).normalized();
        let gulp = ((now - there - 0.35) * 1.8).clamp(0.0, 1.0);
        p.at(
            door.x,
            door.y,
            0.0,
            cave_art::WAY_IN,
            cave_art::WAY_IN,
            |p| {
                cave_art::way_in(
                    p,
                    &WayIn {
                        cleared: false,
                        look: (look.x, 0.3),
                        gulp,
                        sign: -1.0,
                    },
                )
            },
        );
        let on = now > 0.3;
        let f = Farmer {
            view: if up > 0.0 { View::Back } else { View::Side },
            stride: if up > 0.0 {
                vec2(0.0, -14.8)
            } else {
                vec2(14.8, 0.0)
            },
            ..walks(on, true)
        };
        p.at(from + along, 488.0 - up, 0.0, 1.0, 1.0, |p| farmer(p, &f));
        hole = (
            door - vec2(0.0, 56.0),
            1100.0 * (1.0 - ease((now - 3.6) / 0.65)),
        );
    } else if now < 12.4 {
        let s = now - 4.3;
        let go = (s * PACE).min(620.0);
        let flee = ((s - 6.2) * PACE).max(0.0);
        let at = vec2(230.0 + go - flee, 550.0);
        let runs = flee > 0.0;
        let on = go < 620.0 || runs;
        let (act, u) = match s {
            ..4.0 => (Brutal::Idle, 0.0),
            ..5.25 => (Brutal::Stomp, (s - 4.0) * 1.6),
            ..7.25 => (Brutal::Roar, (s - 5.25) / 2.0),
            _ => (Brutal::Idle, 0.0),
        };
        let cam = vec2(
            (at.x + 200.0 + ease((s - 2.6) / 1.4) * 60.0 + flee).clamp(640.0, 896.0),
            392.0,
        );
        // the ground jumps when he puts a foot down
        let thud = if act == Brutal::Stomp {
            (1.0 - (u * 2.0).fract()) * 5.0
        } else {
            0.0
        };
        let scene = cave::Scene {
            plan: &DEN,
            lamps: &[],
            works: &[],
            brute: Some(Beast::new(lair(), act, u)),
            pests: &[],
            crew: &[],
            hole: None,
            farmer: Some((
                at,
                vec2(if runs { -1.0 } else { 1.0 }, 0.0),
                walks(on, true),
            )),
            sore: false,
            cam: cam + vec2(0.0, thud),
            cleared: 0.0,
            cart: None,
            tide: 0.0,
            wicks: &[],
            wick: Vec2::ZERO,
        };
        cave::draw(d, t, &scene);
        let on_screen = |q: Vec2| q - cam + middle;
        hole = if s < 4.0 {
            (on_screen(at - vec2(0.0, 50.0)), 60.0 + open(s / 0.9) * 1.2)
        } else {
            (
                on_screen(lair() - vec2(0.0, 116.0)),
                1300.0 * (1.0 - ease((s - 7.3) / 0.7)),
            )
        };
    } else if now < 18.0 {
        let s = now - 12.4;
        let lit = [0, 1, 2, 3, 4].map(|i: i32| {
            let u = (s - 1.7 - i as f32 * 0.4) / 0.3;
            if u <= 0.0 {
                0.001
            } else {
                ease(u) + pop((u - 0.6) * 0.8) * 0.12
            }
        });
        let scene = cave::Scene {
            plan: &DEN,
            lamps: &lit,
            works: &[],
            brute: Some(Beast::new(lair() + vec2(0.0, 30.0), Brutal::Beaten, 0.0)),
            pests: &[],
            crew: &[],
            hole: None,
            farmer: Some((
                lair() + vec2(-140.0, 146.0),
                vec2(0.0, 1.0),
                Farmer {
                    act: if s > 1.0 { Act::Wave } else { Act::None },
                    ..walks(false, false)
                },
            )),
            sore: false,
            cam: vec2(896.0, 392.0),
            cleared: ease((s - 1.7) / 1.9),
            cart: None,
            tide: 0.0,
            wicks: &[],
            wick: Vec2::ZERO,
        };
        cave::draw(d, t, &scene);
        let at = lair() - vec2(256.0, 80.0) - vec2(0.0, 32.0);
        hole = (
            at,
            if s < 4.0 {
                open(s / 0.7) * 1.2
            } else {
                1300.0 * (1.0 - ease((s - 4.9) / 0.65))
            },
        );
    } else {
        let s = now - 18.0;
        let go = (s * PACE).min(560.0);
        let full = |a: f32| (a + s * 0.09).min(1.0);
        let on = go < 560.0;
        let scene = cave::Scene {
            plan: &DEN,
            lamps: &[1.0; 5],
            works: &[0.72, 0.2, 0.62, 0.4, 0.1].map(|a| Rig::at_work(full(a))),
            brute: None,
            pests: &[],
            crew: &[],
            hole: None,
            farmer: Some((
                vec2(300.0 + go, 550.0),
                if on { vec2(1.0, 0.0) } else { vec2(0.0, 1.0) },
                Farmer {
                    act: if s > 3.4 { Act::Wave } else { Act::None },
                    lamp: true,
                    ..walks(on, on)
                },
            )),
            sore: false,
            cam: vec2(768.0, 392.0),
            cleared: 1.0,
            cart: None,
            tide: 0.0,
            wicks: &[],
            wick: Vec2::ZERO,
        };
        cave::draw(d, t, &scene);
        if s < 1.0 {
            hole = (vec2(400.0, 420.0), open(s / 0.8) * 1.4);
        }
    }
    if hole.1 < 1200.0 {
        cave::iris(&mut Pen::new(d, t), hole.0, hole.1);
    }
}

/// Everything in a cave by itself, the way in, and who stands how tall beside whom.
fn caves(world: &World, d: &mut DrawList) {
    let t = (world.clock / 5) as f32 / 12.0;
    let mut p = Pen::new(d, t);
    let p = &mut p;
    for (x, cleared) in [(262.0, false), (668.0, true)] {
        p.at(x, 296.0, 0.0, cave_art::WAY_IN, cave_art::WAY_IN, |p| {
            cave_art::way_in(
                p,
                &WayIn {
                    cleared,
                    look: (0.8, 0.2),
                    gulp: 0.0,
                    sign: -1.0,
                },
            )
        });
    }
    // side by side, at play size
    p.at(890.0, 316.0, 0.0, 1.0, 1.0, |p| {
        farmer(
            p,
            &Farmer {
                lamp: true,
                ..Farmer::STILL
            },
        )
    });
    p.at(1060.0, 290.0, 0.0, cave::BRUTE, cave::BRUTE, |p| {
        later_art::brute(p, Brutal::Idle, 0.0)
    });
    p.at(1222.0, 316.0, 0.0, 0.86, 0.86, |p| {
        later_art::extractor(
            p,
            &Extractor {
                on: true,
                full: 0.6,
                ore: later_art::GOO,
            },
            later_art::Told::default(),
        )
    });
    p.fill(NIGHT, &rr(0.0, 360.0, 1280.0, 360.0, 0.0));
    for (i, kind) in Ore::ALL.into_iter().enumerate() {
        let x = 130.0 + i as f32 * 200.0;
        p.at(x, 520.0, 0.0, 2.0, 2.0, |p| {
            cave_art::ore(p, kind, i as u32)
        });
        letters::centered(p.d, Face::Plain, x, 590.0, 22.0, CREAM, kind.name());
        // and with an extractor at work on it
        p.at(x, 690.0, 0.0, 0.6, 0.6, |p| {
            later_art::extractor(
                p,
                &Extractor {
                    on: true,
                    full: 0.7,
                    ore: kind.colors()[0],
                },
                later_art::Told::default(),
            )
        });
    }
    for i in 0..2 {
        let k = i as f32;
        p.at(700.0 + k * 130.0, 520.0, 0.0, 1.9, 1.9, |p| {
            cave_art::mushrooms(p, i)
        });
        p.at(700.0 + k * 130.0, 690.0, 0.0, 1.6, 1.6, |p| {
            cave_art::stalagmite(p, i, 44.0 + k * 18.0)
        });
        p.at(930.0 + k * 80.0, 376.0, 0.0, 1.7, 1.7, |p| {
            cave_art::stalactite(p, i * 3 + 1, 30.0 + k * 14.0, 86.0)
        });
        p.at(1110.0 + k * 90.0, 540.0, 0.0, 1.6, 1.6, |p| {
            cave_art::lamp(p, k, i)
        });
    }
    p.at(1090.0, 366.0, 0.0, 1.0, 1.0, |p| cave_art::spider(p, 2));
    for i in 0..3 {
        p.at(960.0 + i as f32 * 110.0, 650.0, 0.0, 2.2, 2.2, |p| {
            let was = p.t;
            p.t = 1.4 - i as f32 * 1.7 + (was % 2.0);
            cave_art::peepers(p, i, (-0.7, 0.3), false);
            p.t = was;
        });
    }
}

/// Everyone in town, large and in motion: at ease, walking, talking, waving and glad.
fn townsfolk(world: &World, d: &mut DrawList) {
    let now = world.clock as f32 / 60.0;
    let mut p = Pen::new(d, (world.clock / 5) as f32 / 12.0);
    let clip = (now % 2.4, now % 3.2);
    for (i, who) in Who::ALL.into_iter().enumerate() {
        let x = 170.0 + i as f32 * 240.0;
        let big = if who == Who::Blip { 2.3 } else { 1.95 };
        p.tag("folk", i as u32).at(x, 268.0, 0.0, big, big, |p| {
            folk(
                p,
                &Folk {
                    talks: clip.1 > 2.0,
                    ..Folk::still(who)
                },
            )
        });
        letters::centered(p.d, Face::Loud, x, 306.0, 24.0, INK, who.name());
        // the walk stays under the name, its ground going by
        let walk = Folk {
            side: true,
            phase: now * 7.6,
            moving: 1.0,
            stride: vec2(6.0, 0.0),
            ..Folk::still(who)
        };
        // a snail is long
        let k = if who == Who::Dash { 0.92 } else { 1.2 };
        p.at(x - 58.0, 500.0, 0.0, k, k, |p| folk(p, &walk));
        let mood = if clip.0 < 1.2 { Mood::Wave } else { Mood::Glad };
        let o = Folk {
            mood,
            spent: if mood == Mood::Glad {
                clip.0 - 1.2
            } else {
                clip.0
            },
            ..Folk::still(who)
        };
        p.at(x + 62.0, 500.0, 0.0, k, k, |p| folk(p, &o));
        // as large as in the game, one after the other
        const PACE: f32 = 46.0;
        let u = (now * PACE / 1380.0 + i as f32 * 0.2 + 0.08).fract();
        p.at(1380.0 * u - 60.0, 670.0, 0.0, 1.0, 1.0, |p| {
            folk(
                p,
                &Folk {
                    phase: now * PACE / 6.0,
                    ..walk
                },
            )
        });
    }
}

/// The walks of the town, frame by frame.
fn frames(d: &mut DrawList) {
    let walk = |who: Who| {
        move |p: &mut Pen, u: f32| {
            folk(
                p,
                &Folk {
                    side: true,
                    phase: u * TAU,
                    moving: 1.0,
                    ..Folk::still(who)
                },
            )
        }
    };
    rows(
        d,
        1.12,
        8,
        &[
            ("Crumb", 0.8, &walk(Who::Crumb)),
            ("Burr", 0.8, &walk(Who::Burr)),
            ("Dash", 0.8, &walk(Who::Dash)),
            ("Gasket", 0.8, &walk(Who::Gasket)),
            ("Blip", 0.8, &walk(Who::Blip)),
        ],
    );
}

/// What there is to steer by on the larger planets, the farmer's house, and the middle of town.
/// What stands on the dry planet is on a sheet of its own.
fn marks(world: &World, d: &mut DrawList) {
    let mut p = Pen::new(d, (world.clock / 5) as f32 / 12.0);
    let up = Stand {
        flag: 1.0,
        potted: true,
        seed: 3,
    };
    p.at(150.0, 330.0, 0.0, 1.0, 1.0, |p| {
        town_art::house(p, House::Home, &up)
    });
    for (i, what) in Prop::ALL.into_iter().skip(11).take(9).enumerate() {
        let (x, y) = [
            (330.0, 330.0),
            (510.0, 330.0),
            (690.0, 330.0),
            (880.0, 330.0),
            (1120.0, 330.0),
            (160.0, 660.0),
            (480.0, 660.0),
            (800.0, 660.0),
            (1100.0, 660.0),
        ][i];
        p.at(x, y, 0.0, 1.0, 1.0, |p| town_art::prop(p, what, 0, 0, 6));
    }
}

/// The houses and shops, and below them what stands in a street, as large as in the game.
fn buildings(world: &World, d: &mut DrawList) {
    let mut p = Pen::new(d, (world.clock / 5) as f32 / 12.0);
    let up = |i: usize| Stand {
        flag: 1.0,
        potted: true,
        seed: i as u32,
    };
    for (i, what) in House::ALL.into_iter().take(6).enumerate() {
        let x = [118.0, 336.0, 548.0, 770.0, 1000.0, 1186.0][i];
        p.at(x, 260.0, 0.0, 1.12, 1.12, |p| {
            town_art::house(p, what, &up(i))
        });
    }
    for (i, what) in Prop::ALL.into_iter().take(11).enumerate() {
        let x = [
            70.0, 175.0, 300.0, 440.0, 600.0, 740.0, 850.0, 950.0, 1060.0, 1240.0, 1165.0,
        ][i];
        p.at(x, 440.0, 0.0, 1.2, 1.2, |p| {
            town_art::prop(p, what, 0, 0, 6)
        });
    }
    town_art::bunting(&mut p, vec2(1080.0, 340.0), vec2(1260.0, 350.0), 7);
    let goods: [&dyn Fn(&mut Pen); 5] = [
        &town_art::boot,
        &town_art::grease,
        &town_art::rods,
        &town_art::boards,
        &|p: &mut Pen| town_art::ribbon(p, BLUE),
    ];
    for (i, good) in goods.into_iter().enumerate() {
        p.at(1090.0 + i as f32 * 42.0, 440.0, 0.0, 1.1, 1.1, |p| good(p));
    }
    // the farmer and a neighbor by a door, to see the size of things
    for (i, what) in [House::Pies, House::Tools, House::Melon]
        .into_iter()
        .enumerate()
    {
        let x = 220.0 + i as f32 * 420.0;
        p.at(x, 670.0, 0.0, 1.0, 1.0, |p| {
            town_art::house(p, what, &up(i))
        });
        p.at(x - 120.0, 690.0, 0.0, 1.0, 1.0, |p| {
            farmer(p, &Farmer::STILL)
        });
        let who = [Who::Crumb, Who::Burr, Who::Blip][i];
        p.at(x + 120.0, 690.0, 0.0, 1.0, 1.0, |p| {
            folk(p, &Folk::still(who))
        });
    }
}

/// Every decoration of a set, `goal` in tuning.toml choosing which, as it stands and turned,
/// painted, dark or near.
fn pieces(world: &World, d: &mut DrawList) {
    use crate::decor_art::{About, Joins, piece};
    use crate::{Placed, Set};
    let t = (world.clock / 5) as f32 / 12.0;
    let set = Set::ALL[world.tuning.goal as usize % Set::ALL.len()];
    let mut p = Pen::new(d, t);
    for (i, kind) in set.pieces().enumerate() {
        let card = kind.card();
        let (x, y) = (
            84.0 + (i % 4) as f32 * 318.0,
            190.0 + (i / 4) as f32 * 350.0,
        );
        letters::text(p.d, Face::Plain, x - 60.0, y - 160.0, 20.0, INK, card.name);
        for k in 0..6u8 {
            let at = vec2(x + (k % 3) as f32 * 100.0, y + (k / 3) as f32 * 130.0);
            let it = Placed {
                piece: kind,
                cell: (k, 0),
                turn: k % card.turns,
                paint: if card.paints { k } else { 0 },
                on: k != 1,
                since: 9.0,
                touched: if k == 2 { t % 2.0 } else { 9.0 },
            };
            let about = About {
                joins: if card.joins && k == 3 {
                    Joins {
                        right: 48.0,
                        ..Joins::NONE
                    }
                } else {
                    Joins::NONE
                },
                near: if k == 4 { 1.0 } else { 0.0 },
                look: (0.6, 0.2),
                seed: u32::from(k),
                ..About::default()
            };
            p.tag("decor", u32::from(k))
                .at(at.x, at.y, 0.0, 1.25, 1.25, |p| piece(p, &it, &about));
        }
    }
}

/// The farmer on every seat, one row for each moment.
fn seats(world: &World, d: &mut DrawList) {
    use crate::decor_art::{About, piece};
    use crate::{Facing, Piece, Placed};
    let mut p = Pen::new(d, 0.0);
    let bench = (0..4).map(|turn| (Piece::Bench, turn));
    let more = [
        (Piece::MoonSeat, 0),
        (Piece::Stool, 0),
        (Piece::GeodeSeat, 0),
    ];
    for (i, (kind, turn)) in bench.chain(more).enumerate() {
        for (k, since) in [0.05, 1.2, 1.9, 6.2].into_iter().enumerate() {
            p.t = since + (world.clock / 5) as f32 / 12.0;
            let at = vec2(100.0 + i as f32 * 180.0, 150.0 + k as f32 * 175.0);
            let it = Placed {
                piece: kind,
                cell: (0, 0),
                turn,
                paint: 0,
                on: true,
                since: 9.0,
                touched: since,
            };
            let wrap = world.globe();
            let Some((_, facing, high)) = it.seat(wrap, it.at(wrap)) else {
                continue;
            };
            let pose = Farmer {
                view: facing.view(),
                act: Act::Sit,
                u: since,
                ..Farmer::STILL
            };
            let flip = if facing == Facing::Left { -1.0 } else { 1.0 };
            let sitter = |p: &mut Pen| {
                p.at(
                    at.x,
                    at.y - (high - crate::farmer_art::SEAT) * 1.25,
                    0.0,
                    1.25 * flip,
                    1.25,
                    |p| farmer(p, &pose),
                );
            };
            if facing == Facing::Up {
                sitter(&mut p);
            }
            p.at(at.x, at.y, 0.0, 1.25, 1.25, |p| {
                piece(p, &it, &About::default())
            });
            if facing != Facing::Up {
                sitter(&mut p);
            }
        }
    }
}

/// What each piece does after a touch, a row for each: `goal` turns the page.
fn plays(world: &World, d: &mut DrawList) {
    use crate::decor_art::{About, piece};
    use crate::{Piece, Placed, Use};
    let plays: Vec<Piece> = Piece::ALL
        .into_iter()
        .filter(|p| matches!(p.card().touch, Some(Use::Play(_) | Use::Light)) && !p.flat())
        .collect();
    let mut p = Pen::new(d, 0.0);
    for (r, &kind) in plays
        .iter()
        .skip(world.tuning.goal as usize * 5)
        .take(5)
        .enumerate()
    {
        for k in 0..14 {
            let since = k as f32 * 0.12;
            p.t = 3.0 + since;
            let at = vec2(50.0 + k as f32 * 90.0, 136.0 + r as f32 * 140.0);
            let it = Placed {
                piece: kind,
                cell: (0, 0),
                turn: 0,
                paint: 0,
                on: true,
                since: 9.0,
                touched: since,
            };
            p.at(at.x, at.y, 0.0, 1.0, 1.0, |p| {
                piece(p, &it, &About::default())
            });
        }
    }
}

/// The planets from space, as they turn: a row for each, an eighth of a turn at a time, each with
/// more planted than the one before.
fn globes(world: &World, d: &mut DrawList) {
    let mut p = Pen::new(d, 0.0);
    p.d.clear(NIGHT);
    for planet in 0..3 {
        for k in 0..8 {
            let c = vec2(84.0 + k as f32 * 159.0, 120.0 + planet as f32 * 240.0);
            let t =
                world.clock as f32 / 60.0 + k as f32 * crate::space_art::DAY[planet as usize] / 8.0;
            let r = [44.0, 56.0, 72.0][planet as usize];
            let farm = (k > 0).then(|| (k - 1) as f32 / 6.0);
            crate::space_art::globe(&mut p, planet, c, r, t, farm, false, &[]);
        }
    }
}

/// Every decoration once, by its name, a row for each set.
fn every(world: &World, d: &mut DrawList) {
    use crate::decor_art::{About, flat_top, flat_under, piece};
    use crate::{CELL, Placed, Set};
    let mut p = Pen::new(d, 2.0 + (world.clock / 5) as f32 / 12.0);
    for (r, set) in Set::ALL.into_iter().enumerate() {
        for (k, kind) in set.pieces().enumerate() {
            let card = kind.card();
            let at = vec2(84.0 + k as f32 * 158.0, 98.0 + r as f32 * 118.0);
            let it = Placed {
                piece: kind,
                cell: (0, 0),
                turn: 0,
                paint: 0,
                on: true,
                since: 9.0,
                touched: 9.0,
            };
            let about = About {
                seed: k as u32,
                on_card: true,
                ..About::default()
            };
            let size = (84.0 / card.tall.max(1.0)).min(120.0 / (card.foot.0 as f32 * CELL + 14.0));
            let size = size.min(1.1);
            p.tag("decor", (r * 8 + k) as u32);
            if kind.flat() {
                p.at(at.x, at.y - 26.0, 0.0, size, size, |p| {
                    for pass in 0..2 {
                        flat_under(p, &it, &about.joins, pass);
                    }
                    flat_top(p, &it, &about.joins);
                });
            } else {
                // a deep one comes down past its middle
                let deep = (card.foot.1 as f32 - 1.0) * CELL / 2.0 * size;
                p.at(at.x, at.y - 6.0 - deep, 0.0, size, size, |p| {
                    piece(p, &it, &about)
                });
            }
            letters::centered(p.d, Face::Plain, at.x, at.y + 16.0, 15.0, INK, card.name);
        }
    }
}
