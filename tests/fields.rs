//! A busy field can be read: nothing that stands about hides a ripe crop, a robot wades behind
//! one, and a ripe crop does not look like one that is still growing.

use engine::Op;
use engine::prelude::*;
use space_farmer::*;

fn at(start: &str) -> World {
    World::new(
        1,
        Tuning {
            start: start.into(),
            ..Tuning::default()
        },
    )
}

const FARMS: [&str; PLANETS] = ["busy", "busy_moss", "busy_main", "busy_dry", "busy_dark"];

/// One filled outline of a picture, with what it is part of.
struct Shape {
    points: Vec<Vec2>,
    lo: Vec2,
    hi: Vec2,
    color: Color,
    kind: &'static str,
    id: u32,
}

impl Shape {
    fn holds(&self, q: Vec2) -> bool {
        if q.x < self.lo.x || q.y < self.lo.y || q.x > self.hi.x || q.y > self.hi.y {
            return false;
        }
        let next = self.points.iter().cycle().skip(1);
        let crossed = self.points.iter().zip(next).filter(|(a, b)| {
            (a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x
        });
        crossed.count() % 2 == 1
    }
    fn is(&self, kind: &str, id: usize) -> bool {
        self.kind == kind && self.id as usize == id
    }
}

/// What is drawn with the camera at a place, in order, without what can be seen through.
fn seen(world: &World, cam: Vec2) -> Vec<Shape> {
    let mut world = world.clone();
    world.cam = cam;
    let mut d = DrawList::new();
    world.draw(&mut d);
    let shapes = d.commands().iter().filter_map(|c| {
        let (Op::Polygon { points, color }, Some(tag)) = (&c.op, c.tag) else {
            return None;
        };
        let far = vec2(1e9, 1e9);
        let lo = points
            .iter()
            .fold(far, |m, q| vec2(m.x.min(q.x), m.y.min(q.y)));
        let hi = points
            .iter()
            .fold(-far, |m, q| vec2(m.x.max(q.x), m.y.max(q.y)));
        (color.a == 255).then(|| Shape {
            points: points.to_vec(),
            lo,
            hi,
            color: *color,
            kind: tag.kind,
            id: tag.id,
        })
    });
    shapes.collect()
}

/// The places on a grid that something covers.
fn covered(shapes: &[Shape], kind: &str, id: usize) -> Vec<Vec2> {
    let own: Vec<&Shape> = shapes.iter().filter(|s| s.is(kind, id)).collect();
    let far = vec2(1e9, 1e9);
    let lo = own
        .iter()
        .fold(far, |m, s| vec2(m.x.min(s.lo.x), m.y.min(s.lo.y)));
    let hi = own
        .iter()
        .fold(-far, |m, s| vec2(m.x.max(s.hi.x), m.y.max(s.hi.y)));
    let mut out = Vec::new();
    let mut q = lo;
    while q.y < hi.y {
        q.x = lo.x;
        while q.x < hi.x {
            if own.iter().any(|s| s.holds(q)) {
                out.push(q);
            }
            q.x += 2.0;
        }
        q.y += 2.0;
    }
    out
}

/// A farm with nobody about, and the same on every tile.
fn planted(start: &str, crop: Crop, stage: u8) -> World {
    plant_all(at(start), crop, stage)
}

fn plant_all(mut world: World, crop: Crop, stage: u8) -> World {
    // as tall as it gets, where it stands
    (world.bean.came, world.bean.planted, world.bean.seen) = (true, true, true);
    (world.bean.grown, world.bean.hoops) = (GROWTHS as u32, [0.9; GROWTHS]);
    world.robots.clear();
    world.pups.clear();
    world.strollers.clear();
    for v in &mut world.town.folk {
        v.place = Where::Away;
    }
    world.tractor.pos = world.globe().norm(TRACTOR);
    world.farmer.pos = HOME + vec2(0.0, 60.0);
    for tile in &mut world.tiles {
        tile.clear();
        tile.tilled = true;
        tile.plant(crop);
        tile.stage = stage;
        tile.since = 5.0;
        tile.wet = 9.0;
    }
    world
}

/// What of a planted farm's ripe crops is behind something that stands about.
fn hidden(start: &str, crop: Crop, world: &World, tiles: std::ops::Range<usize>) -> Vec<String> {
    let mut hidden = Vec::new();
    for i in tiles {
        let shapes = seen(world, world.tile_at(i));
        let last = shapes.iter().rposition(|s| s.is("crop", i)).expect("drawn");
        let own = covered(&shapes, "crop", i);
        let still = [
            "tree", "rock", "cave", "lamp", "bell", "house", "prop", "forge", "bean",
        ];
        let over: Vec<&Shape> = shapes[last..]
            .iter()
            .filter(|s| still.contains(&s.kind))
            .collect();
        let hid: Vec<&&Shape> = own
            .iter()
            .filter_map(|&q| over.iter().rev().find(|s| s.holds(q)))
            .collect();
        let share = hid.len() as f32 / own.len() as f32;
        if share >= 0.3 {
            hidden.push(format!(
                "{start}: {:.0}% of the {} on tile {i} at {:?} is behind {} {}",
                share * 100.0,
                crop.one(),
                world.plot(i).map(|plot| plot.cell),
                hid[0].kind,
                hid[0].id
            ));
        }
    }
    hidden
}

#[test]
fn nothing_that_stands_about_hides_a_ripe_crop() {
    let mut all = Vec::new();
    for start in FARMS {
        for crop in at(start).crops() {
            let world = planted(start, crop, RIPE);
            all.extend(hidden(start, crop, &world, 0..world.tiles.len()));
        }
    }
    assert!(all.is_empty(), "{all:#?}");
}

/// Nor would it if the farmer plowed all the ground there is to plow.
fn nothing_hides_what_grows_on(start: &str) {
    let mut world = at(start);
    let first = world.first_own();
    for cell in world.map().open_cells() {
        world.plots.push(Plot { cell, field: OWN });
        world.tiles.push(Tile::bare());
    }
    let crops = world.crops();
    let mut all = Vec::new();
    for crop in crops {
        let world = plant_all(world.clone(), crop, RIPE);
        all.extend(hidden(start, crop, &world, first..world.tiles.len()));
    }
    assert!(all.is_empty(), "{} {all:#?}", all.len());
}

#[test]
fn nothing_hides_what_the_farmer_may_plow_on_roundabout() {
    nothing_hides_what_grows_on("busy_main");
}

#[test]
fn nothing_hides_what_the_farmer_may_plow_on_biscuit() {
    nothing_hides_what_grows_on("busy_dry");
}

#[test]
fn nothing_hides_what_the_farmer_may_plow_on_nightcap() {
    nothing_hides_what_grows_on("busy_dark");
}

#[test]
fn a_robot_wades_behind_a_ripe_crop_and_before_a_young_one() {
    for start in FARMS {
        for (stage, behind) in [(RIPE, true), (1, false)] {
            let mut world = planted(start, at(start).crops()[0], stage);
            world.robots = at(start).robots;
            world
                .robots
                .retain(|r| r.made.is_none() && r.kind == Kind::Waterer);
            let robot = world.robots[0].id as usize;
            for (tile, down) in [(8, 3.0), (8, 20.0), (PLOT * 2 + 9, 12.0)] {
                let foot = world.map().tile_at(tile);
                world.robots[0].pos = world.globe().norm(foot + vec2(4.0, down));
                let shapes = seen(&world, foot);
                let first = |kind, id| shapes.iter().position(|s| s.is(kind, id));
                let (crop, robot) = (first("crop", tile), first("robot", robot));
                assert!(crop.is_some() && robot.is_some());
                assert_eq!(robot < crop, behind, "{start}, {down} down, stage {stage}");
            }
        }
    }
}

/// How much of a ripe crop is of colors that it did not have just before.
fn new_colors(start: &str, crop: Crop) -> f32 {
    let look = |stage| {
        let mut world = planted(start, crop, stage);
        world.night.works.lamps.clear();
        for i in 0..world.tiles.len() {
            if i != 8 {
                world.tiles[i].clear();
            }
        }
        // by the light of the helmet, or by night all colors are others
        world.farmer.pos = world.map().tile_at(8) + vec2(20.0, 20.0);
        let shapes = seen(&world, world.map().tile_at(8));
        let own: Vec<Shape> = shapes.into_iter().filter(|s| s.is("crop", 8)).collect();
        let top = |q: &Vec2| own.iter().rev().find(|s| s.holds(*q)).expect("on it").color;
        let places = covered(&own, "crop", 8);
        places.iter().map(top).collect::<Vec<Color>>()
    };
    let (before, ripe) = (look(RIPE - 1), look(RIPE));
    let new = ripe.iter().filter(|c| !before.contains(c)).count();
    new as f32 / ripe.len() as f32
}

#[test]
fn a_ripe_crop_has_a_color_of_its_own() {
    let mut alike = Vec::new();
    for start in FARMS {
        for crop in at(start).crops() {
            let new = new_colors(start, crop);
            println!("{:12} {:.0}% new", crop.one(), new * 100.0);
            if new < 0.2 {
                alike.push(crop.one());
            }
        }
    }
    assert!(alike.is_empty(), "ripe, but like a young one: {alike:?}");
}
