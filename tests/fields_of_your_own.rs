//! Fields the farmer plows: where they can lie, and what holds of them.

use engine::prelude::*;
use space_farmer::*;

/// The net of a planet as letters: `cargo test --test fields_of_your_own the_net -- --ignored --nocapture`.
#[test]
#[ignore = "prints"]
fn the_net() {
    for planet in [MAIN, DRY, DARK] {
        let mut w = World::new(1, Tuning { start: ["main", "dry", "dark"][planet as usize - 2].into(), ..Tuning::default() });
        w.decor.placed.clear();
        w.night.works.lamps.clear();
        let size = w.map().size;
        println!("{} {size:?}", planet_name(planet));
        let mut open = 0;
        for r in 0..60u8 {
            let mut line = String::new();
            for c in 0..size.0 as u8 {
                if w.map().cell_of(w.map().cell_at((c, r))) != Some((c, r)) { break; }
                line.push(match w.may_plow((c, r)) {
                    Ok(()) => { open += 1; '.' }
                    Err(Bar::Outside) => ' ',
                    Err(Bar::Plowed) => 'o',
                    Err(Bar::Taken) => '#',
                    Err(_) => '?',
                });
            }
            if !line.trim().is_empty() { println!("{r:2} {line}"); }
        }
        println!("{open} open");
    }
}
