//! The menu Esc opens, a packet of seeds (the engine's A201).

mod common;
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

/// The packet inside its teeth, and the card beside it.
const PACKET: Rect = Rect::new(214.0, 66.0, 760.0, 594.0);
const CARD: Rect = Rect::new(1012.0, 150.0, 236.0, 356.0);

/// The box round each piece of a letter in the menu, of its own color and not of its ink.
fn letters(world: &World, view: &MenuView) -> Vec<Rect> {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d.check_vectors().unwrap();
    d.tagged("text")
        .map(|command| {
            let Op::Polygon { points, .. } = &command.op else {
                panic!("a letter is a polygon")
            };
            let (mut least, mut most) = (points[0], points[0]);
            for q in points {
                least = vec2(least.x.min(q.x), least.y.min(q.y));
                most = vec2(most.x.max(q.x), most.y.max(q.y));
            }
            Rect::new(least.x, least.y, most.x - least.x, most.y - least.y)
        })
        .collect()
}

#[test]
fn every_word_is_on_the_packet_or_its_card_with_any_number_of_rows() {
    let world = at("quilt");
    let rows = World::MENU.rows.unwrap();
    for many in 1..=8 {
        for title in ["Paused", "Waiting for Bartholomew, who may have left"] {
            let view = |words: &str, value: Option<&str>, note: Option<(&str, bool)>| {
                let all = (0..many).map(|_| (words.to_string(), value.map(str::to_string)));
                let note = note.map(|(note, warns)| (note.to_string(), warns));
                menu_view(&rows, title, all.collect(), many - 1, note)
            };
            let bare = letters(&world, &view("", None, None));
            let full = view("Quit to title", None, Some(("Unsaved play is lost", true)));
            let turned = view("Effects", Some("100%"), None);
            for view in [&full, &turned] {
                let seen = letters(&world, view);
                assert!(seen.len() > bare.len() + many * 8, "{many} rows");
                for letter in &seen {
                    let on = PACKET.contains_rect(*letter) || CARD.contains_rect(*letter);
                    assert!(on, "{many} rows, `{title}`: a letter is off at {letter:?}");
                }
                // what the rows say lies in the rows, and nothing else does
                let inside = |letter: &&Rect| {
                    view.rows.iter().any(|row| {
                        let [x, y, w, h] = row.at;
                        Rect::new(x, y, w, h).contains_rect(**letter)
                    })
                };
                let touches = |letter: &&Rect| {
                    view.rows.iter().any(|row| {
                        let [x, y, w, h] = row.at;
                        Rect::new(x, y, w, h).overlaps(**letter)
                    })
                };
                let within = seen.iter().filter(inside).count();
                assert_eq!(within, seen.iter().filter(touches).count(), "{many} rows");
                assert_eq!(within % many, 0, "{many} rows say the same");
            }
        }
    }
}

#[test]
fn the_packet_tells_the_seed_in_hand_and_the_rocket_of_this_planet() {
    let mut world = at("meadow");
    let [vine, root] = world.pair();
    world.farmer.seed = root;
    world.town.cogs = 312;
    world.cargo[vine] = 41;
    world.cargo[root] = world.goal() + 5;
    let goal = world.goal();
    let told = world.packet();
    assert_eq!((told.seed, told.planet, told.cogs), (root, "Cushion", 312));
    // no more than fill it are told, as in the corner of the farm
    assert_eq!(told.crops, [(vine, 41, Some(goal)), (root, goal, Some(goal))]);
}

/// A rocket that has flown has nothing left to fill: what lies in store is told.
#[test]
fn once_the_rocket_has_flown_it_is_the_store() {
    let world = at("routes");
    assert!(world.has_flown());
    let told = world.packet();
    let stored = world.pair().map(|crop| (crop, world.stored(crop), None));
    assert_eq!(told.crops, stored);

    // on the planet where all of them grow, the two there are most of
    let own = at("quilt");
    let [first, second] = own.packet().crops;
    let most = own.crops().iter().map(|&crop| own.stored(crop)).max();
    assert_eq!(Some(first.1), most);
    assert!(first.1 >= second.1 && first.0 != second.0);
}
