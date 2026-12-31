//! How loud the farm is, by the numbers `cargo sim sound` prints: nothing shouts, what is heard
//! over and over is quieter than what is news, and the tractor's engine follows the tractor.

#![allow(clippy::disallowed_methods)] // decibels, which no state has

use engine::assets::Assets;
use engine::prelude::*;
use space_farmer::*;

/// What is heard many times a minute.
const CHORES: [&str; 7] = ["step", "water", "plant", "pick", "fill", "crate", "plow"];

/// How loud a sound is heard, in decibels.
fn loud(assets: &Assets, name: &str) -> f32 {
    let sound = assets.sound(name).unwrap_or_else(|| panic!("no {name}"));
    sound.sound().loud_db().expect("it is no silence")
}

fn at(start: &str) -> World {
    let start = start.into();
    World::new(
        1,
        Tuning {
            start,
            ..Tuning::default()
        },
    )
}

/// The level and the pitch of the tractor's engine now.
fn engine(world: &World) -> Option<(f32, f32)> {
    let mut voices = Voices::new();
    world.voices(0, &mut voices);
    let voice = voices.list().iter().find(|v| v.sound == "engine")?;
    Some((voice.level, voice.pitch))
}

fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step(&input, &mut events);
    }
    events
}

#[test]
fn nothing_shouts_and_nothing_is_lost() {
    let assets = Assets::of::<World>().unwrap();
    let mut wrong = Vec::new();
    for sound in assets.sounds() {
        let name = sound.name.as_str();
        let much = loud(assets, name);
        if !(-53.0..=-29.0).contains(&much) {
            wrong.push(format!("{name} is heard at {much:.1} dB"));
        }
        for sound in sound.variants() {
            if sound.peak() > 0.65 {
                wrong.push(format!("{name} has a peak of {:.2}", sound.peak()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn chores_are_quieter_than_news() {
    let assets = Assets::of::<World>().unwrap();
    let news = loud(assets, "news");
    for name in CHORES {
        let much = loud(assets, name);
        assert!(much < news - 3.0, "{name} {much:.1} dB, news {news:.1}");
    }
    let step = loud(assets, "step");
    assert!(step < loud(assets, "water") - 8.0, "a step is {step:.1} dB");
    // and what a farmer in a cave has to notice is heard over their own blows
    for warning in ["growl", "hurt"] {
        assert!(loud(assets, warning) > loud(assets, "bonk") + 1.0);
    }
}

#[test]
fn the_engine_putters_and_picks_up() {
    let assets = Assets::of::<World>().unwrap();
    let mut world = at("tractor");
    assert!(world.farmer.driving);
    hold(&mut world, Input::NONE, 60);
    let (level, pitch) = engine(&world).expect("it runs where it stands");
    let drive = Input {
        right: true,
        ..Input::NONE
    };
    hold(&mut world, drive, 60);
    let (loader, higher) = engine(&world).unwrap();
    assert!(loader > level * 1.3 && higher > pitch * 1.15);
    // not at once, but as its nose comes down
    hold(&mut world, Input::NONE, 3);
    let (_, falling) = engine(&world).unwrap();
    assert!(falling < higher * 1.07 && falling > pitch * 1.05);
    hold(&mut world, Input::NONE, 60);
    assert!((engine(&world).unwrap().1 - pitch).abs() < 0.01);
    // it goes on for as long as somebody drives, so it stays under every chore but a step
    let much = loud(assets, "engine") + 20.0 * loader.log10();
    assert!(much < loud(assets, "water"), "the engine is {much:.1} dB");
}

#[test]
fn no_engine_without_a_driver() {
    assert_eq!(engine(&at("farm")), None);
    assert_eq!(World::sound(&Event::Engine), Some("engine_start"));
}

/// A sound that no event and no voice names is one nobody hears.
#[test]
fn every_sound_is_played_by_something() {
    let assets = Assets::of::<World>().unwrap();
    let source = include_str!("../src/lib.rs");
    for sound in assets.sounds() {
        let name = &sound.name;
        assert!(source.contains(&format!("\"{name}\"")), "{name}");
    }
}
