//! Space Farmer: a farm on a tiny planet that wraps round, and small robots that take it over.
//!
//! `tuning.toml` holds the numbers. `docs/plan.md` says what this first playable is for.

mod afar;
mod asks;
mod bean;
mod bean_art;
mod bean_page;
mod biscuit;
mod board;
mod boss_art;
mod bosses;
mod brood_art;
mod build_art;
mod cart;
mod cave;
mod cave_art;
mod chips;
mod clear;
mod crew;
mod crew_page;
mod crop_art;
mod crops;
mod decor;
mod decor_art;
mod decor_sets;
mod decorate;
mod deep_art;
mod den;
mod den_view;
mod digs;
mod farm;
mod farmer_art;
mod fields_art;
mod fight_art;
mod flight;
mod folk_art;
mod forge;
mod forge_art;
mod glyphs;
mod ground;
mod hands;
mod home;
mod hud;
mod irons;
mod irons_art;
mod kept;
mod lab;
mod lab_art;
mod lamps;
mod lamps_art;
mod lands;
mod lands_art;
mod later_art;
mod launch;
mod lens;
mod lessons;
mod letters;
mod life;
mod life_art;
mod looks;
mod mark_art;
mod mender;
mod mender_art;
mod menu;
mod moth;
mod moth_art;
mod moths;
mod nightcap;
mod opens;
mod opens_art;
mod orders;
mod panel;
mod parts;
mod pen;
mod pest_art;
mod pests;
mod pit_art;
mod place_art;
mod planet;
mod plots;
mod pup_art;
mod pups;
mod pups_page;
mod quilt;
mod quilt_art;
mod quilt_starts;
mod rig_page;
mod robot_art;
mod robots;
mod room_art;
mod rooms;
mod roundabout;
mod scenarios;
mod seeds_page;
mod sew_page;
mod sheet;
mod space_art;
mod spouts;
mod stall;
mod stars_art;
mod stay;
mod talk;
mod town;
mod town_art;
mod tractor_art;
mod trunk;
mod view;
mod water;
mod water_art;
mod weld;
mod weld_art;
mod wicks;

pub use afar::{Fares, Lacks, Left};
pub use asks::Ask;
pub use bean::{Bean, GROWTHS, KEEPERS, Lend, PLOT_AT as BEAN_AT};
pub use board::{BOARD, Board, OddJob};
pub use bosses::{Boss, LANDS, LIFTS, boss};
pub use cart::{BIN, Cart, Rails, rails};
pub use cave::{FLOORS, floor as floor_plan, floors, hole, lairs, toward};
pub use cave_art::Ore;
pub use chips::{Chip, Chips};
pub use crew::{Crew, CrewPlan, EVERYWHERE, Errand, Leg, Refusal, Report, SEATS, Trip, Until};
pub use crop_art::{CROPS, Crop, RIPE};
pub use crops::Crops;
pub use decor::{
    Body, CARDS, CELL, CROWD, Card, Cost, Decor, HEFT, MOST, No, PAINTS, Piece, Placed, Set, Use,
    cell_at, cell_for,
};
pub use decorate::{Hands, Held};
pub use den::{BOLTS, Den, Floor, Foe, Job, Mine, ORES, Way, Work, ores, plan};
pub use digs::{Balloon, Blank as DigBlank, Dig, Load, Seam, offers};
pub use farm::{Chore, Facing, Farmer, Stuck, Tile, Tractor};
pub use flight::{CROSSING, LANDING, Stars};
pub use folk_art::Who;
pub use forge::{
    CREW, Draft, Forge, MILL, MILLS, MOST as MOST_BUILT, SMITH, Told as BenchSays, WELD as WELD_IT,
    WHO as WHO_WELDS,
};
pub use forge_art::place as forge_place;
pub use hands::{Doing, Hand, Pick, Stand, Ways};
pub use home::{Home, INDOORS};
pub use irons::{Iron, Smith, WHOSE, fits, worth};
pub use lab::{
    Bench, EARSHOT, FINDS, JARS, Lab, Odd, Odds, PLACES, Quirk, Quirks, Said, Stroller, germ_in,
};
pub use lamps::{HOP, LENSES, Lamp, Lights, MORE_LAMPS, Night, Pool};
pub use later_art::Brutal;
pub use lens::{Germ, Lens};
pub use lessons::LESSONS;
pub use life::words::{On, Quiz, voice};
pub use life::{
    Bond, Deed, Find, Hearing, LEVELS, Letter, Life, Memo, Part, Spot, Taste, Thing, Weekday,
    Where, evenings::CUSHION, evenings::UNVEILED, rounds::MAILBOX, rounds::SECRET,
};
pub use mender::{Fix, Knack, Pans, TRAYS, Tray};
pub use menu::Packet;
pub use moths::Moth;
pub use opens::{PlanetsAsk, SPRINGS, Shut};
pub use orders::{Blank, Mend, Order, Rule, Then, Trade, What, When};
pub use parts::{Body as RobotBody, COATS, Make, Mover, PARTS, Part as RobotPart};
pub use pest_art::{Antic, Vermin};
pub use pests::{Pest, WAVES, lot, waves};
pub use planet::*;
pub use plots::{Bar, FLAGS, OWN, Plot};
pub use pups::{At, Doing as PupDoes, Freight, LOADS, PUPS, Pup, Route, Routes, Waits};
pub use quilt::{ACROSS, NAMES, PATCHES, Patch, Quilt, patch_at};
pub use rig_page::tab as rig_tab;
pub use robot_art::Kind;
pub use robots::{Nap, Robot};
pub use rooms::{Inside, MAT, ROOMS, doorstep};
pub use sew_page::Sewing;
pub use sheet::SHEETS;
pub use spouts::{Spout, spout, spouts};
pub use stall::{Deal, STALL};
pub use stars_art::{ball as star_ball, go_button as stars_go};
pub use stay::{Split, Staying, stay_go, stay_place, stay_split};
pub use talk::{Beat, Talk};
pub use town::*;
pub use town_art::House;
pub use trunk::Overalls;
pub use water::{Hose, Pipe, REEL, TOWER, Tap, WHEEL, Water, Works};
pub use weld::{JOINT, SEAM, Weld};
pub use wicks::{Wick, wicks};

use engine::prelude::*;
use serde::{Deserialize, Serialize};

/// The numbers a person tunes while watching: `tuning.toml` says what each is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub start: String,
    pub wrap: Wrap,
    pub goal: u32,
    pub next_goal: u32,
    pub main_goal: u32,
    pub dry_goal: u32,
    pub dark_goal: u32,
    pub planets_ask: PlanetsAsk,
    pub planet_prices: [u32; WILD - 1],
    pub crops_a_cog: u32,
    pub hold: [u32; 2],
    pub pup_load: u32,
    pub pup_flight: f32,
    pub pup_until: [u32; 3],
    pub bean: [[u32; WILD]; bean::GROWTHS],
    pub bean_lights: [u32; 2],
    pub bean_pods: u32,
    pub flower: f32,
    pub patch_picks: u32,
    pub own_ground: f32,
    pub wakes: [u32; 4],
    pub then_at: [u32; 2],
    pub walk_speed: f32,
    pub chore: f32,
    pub can: u32,
    pub big_can: u32,
    pub big_can_at: [u32; 2],
    pub basket: u32,
    pub big_basket: u32,
    pub big_basket_at: [u32; 2],
    pub stage: f32,
    pub wet: f32,
    pub reseed: f32,
    pub vine_picks: u32,
    pub root_stage: f32,
    pub bulb_keeps: f32,
    pub tip_reseed: f32,
    pub hose: f32,
    pub tower_holds: f32,
    pub pump: [f32; water::WHEELS],
    pub wheels: [u32; water::WHEELS - 1],
    pub lamps: u32,
    pub lamp_reach: [f32; 2],
    pub lamp_prices: [u32; lamps::MORE_LAMPS],
    pub lamp_stroll: f32,
    pub lamp_speed: f32,
    pub beam_round: f32,
    pub beams: [f32; lamps::LENSES],
    pub lenses: [u32; lamps::LENSES - 1],
    pub leek_keeps: f32,
    pub tip_two: f32,
    pub own_light: f32,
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
    pub own: [usize; PLANETS],
    pub road_speed: f32,
    pub weld_tiles: f32,
    pub box_at: u32,
    pub torch_speed: f32,
    pub folk_speed: f32,
    pub day: f32,
    pub night: f32,
    pub prices: [u32; 5],
    pub boots: f32,
    pub grease: f32,
    pub rods: f32,
    pub boards: u32,
    pub pie_crops: u32,
    pub pie_lasts: f32,
    pub pie_quick: f32,
    pub pan_every: f32,
    pub pan_pay: u32,
    pub postage: u32,
    pub oil_all: u32,
    pub overalls: u32,
    pub wish: f32,
    pub stall_sells: u32,
    pub stall_pays: [u32; 2],
    pub stall_swaps: [u32; 2],
    pub stall_crate: u32,
    pub stall_quirky: [u32; 2],
    pub stall_far: [u32; 2],
    pub hearts: u32,
    pub nipper_hits: u32,
    pub flapper_hits: u32,
    pub roller_hits: u32,
    pub hopper_hits: u32,
    pub pest_speed: f32,
    pub moth_hits: u32,
    pub pest_rest: [f32; WILD],
    pub brute_hits: [u32; WILD],
    pub mole_speed: f32,
    pub ram: u32,
    pub ram_holds: f32,
    pub cart_speed: f32,
    pub cart_calm: f32,
    pub cart_room: u32,
    pub cart_pile: u32,
    pub spring: f32,
    pub lake_fills: f32,
    pub moth_speed: f32,
    pub wick_light: [f32; 2],
    pub wick_burns: f32,
    pub wick_cools: f32,
    pub moths: u32,
    pub moth_light: [f32; 2],
    pub moth_flies: f32,
    pub iron_prices: [u32; 2],
    pub iron_room: f32,
    pub iron_hearts: u32,
    pub iron_pace: f32,
    pub iron_hands: f32,
    pub iron_drive: f32,
    pub brute_speed: f32,
    pub brute_hears: f32,
    pub pull: f32,
    pub glass: u32,
    pub slow_glass: u32,
    pub slow_pull: f32,
    pub aside_pull: f32,
    pub balloon_load: u32,
    pub balloon_flight: f32,
    pub boons: [u32; 3],
    pub shard_wet: f32,
    pub ember_pace: f32,
    pub curl_pace: f32,
    pub bed_hits: [u32; 2],
    pub deep_cogs: [u32; 2],
    pub deep_boons: [u32; 3],
    pub deep_wet: f32,
    pub deep_pace: f32,
    pub deep_hands: f32,
    pub ore_a_cog: u32,
    pub body_hearts: [u32; 3],
    pub cave_pace: [f32; 4],
    pub cave_hands: [f32; 4],
    pub hook_holds: f32,
    pub pockets: u32,
    pub bench_at: [u32; 2],
    pub power: [u32; PLANETS],
    pub mill_lights: [u32; PLANETS],
    pub mills: Vec<u32>,
    pub part_prices: [u32; parts::PARTS],
    pub built_speed: f32,
    pub body_carries: [u32; 3],
    pub body_sows: [u32; 3],
    pub body_oils: [u32; 3],
    pub body_rods: [u32; 3],
    pub body_pace: [f32; 3],
    pub body_hands: [f32; 3],
    pub legs_last: f32,
    pub wheel_open: f32,
    pub wheel_beds: f32,
    pub spring_pace: f32,
    pub spring_chore: f32,
    pub balloon_pace: f32,
    pub balloon_chore: f32,
    pub weld_lasts: [f32; 2],
    pub mend_learns: f32,
    pub mend_takes: [f32; 4],
    pub pan_post: f32,
    pub pan_heap: u32,
    pub post_pay: u32,
    pub pan_jar: u32,
    pub chips_at: [u32; 2],
    pub chips: [u32; 2],
    pub chip_prices: [u32; 2],
    pub lab_at: [u32; 2],
    pub dropper_speed: f32,
    pub big_slow: f32,
    pub hasty: f32,
    pub thrifty: f32,
    pub sung: f32,
    pub stroll_after: f32,
    pub stroll_speed: f32,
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
    BigBasket,
    /// The robots know the word "then".
    Learned,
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
    /// A weld that whoever has a torch can go by from now on.
    Shown {
        knack: Knack,
    },
    /// The farmer left a weld at the bench to somebody with a torch.
    LeftToWeld,
    /// And it has done one.
    MendedBy {
        knack: Knack,
        tractor: bool,
        x: f32,
        y: f32,
    },
    /// Or one of Burr's pans.
    PanDone {
        pay: u32,
        x: f32,
        y: f32,
    },
    Engine,
    Plowed {
        x: f32,
        y: f32,
    },
    /// Soil of the farmer's own is grass again.
    Raked {
        x: f32,
        y: f32,
    },
    /// The first tile of a field of the farmer's own.
    NewField {
        field: u8,
    },
    Cracked {
        x: f32,
        y: f32,
    },
    /// The furrow met its own start.
    Round,
    Full,
    /// The rocket of a farm the farmer is not on has all it needs.
    FullAfar {
        planet: u32,
    },
    Launched,
    Away,
    Ended,
    /// A planet is open from now on, for so many cogs or for a filled rocket.
    PlanetOpened {
        planet: u32,
        cogs: u32,
    },
    /// Crops in the rocket brought cogs.
    CropsPaid {
        cogs: u32,
    },
    /// The rocket came down on the next planet.
    Landed,
    /// The rocket has a pup, the `n`th.
    PupCame {
        n: u32,
    },
    /// One lifts off, on the planet the farmer is on or elsewhere.
    PupOff {
        here: bool,
    },
    /// And comes down, with so many crops.
    PupDown {
        n: u32,
        here: bool,
    },
    /// The first box of decorations has come.
    FirstBox,
    /// Pieces came as a gift or for something done.
    GotPiece {
        piece: Piece,
        n: u32,
    },
    BoughtPiece {
        piece: Piece,
    },
    SetDown {
        piece: Piece,
        x: f32,
        y: f32,
    },
    TakenUp {
        piece: Piece,
        x: f32,
        y: f32,
    },
    /// What was in the hand goes back into the box.
    PutAway,
    Painted,
    /// The hands are done decorating.
    Decorated,
    /// The farmer touched a piece that does something.
    Touched {
        piece: Piece,
        /// It is lit.
        on: bool,
        x: f32,
        y: f32,
    },
    Talked {
        who: Who,
    },
    /// A few letters of somebody's words.
    Said {
        who: Who,
    },
    AskTaken {
        ask: Ask,
    },
    AskDone {
        ask: Ask,
    },
    LetterGiven {
        who: Who,
    },
    /// Something lost, the `n`th of so many.
    Found {
        n: u32,
        of: u32,
        x: f32,
        y: f32,
    },
    Bought {
        good: Good,
    },
    /// Too few cogs, or it is yours already.
    Refused,
    /// Dash has set out for the rocket.
    MailOut,
    /// Into a house, and out of it again.
    WentIn {
        house: House,
    },
    WentOut,
    /// A pie out of the oven, eaten on the spot.
    Baked,
    PanMended {
        pay: u32,
    },
    /// Everything picked went to the rocket by mail.
    Sent {
        n: u32,
    },
    OiledAll,
    Dressed {
        kind: Overalls,
    },
    Traded {
        deal: Deal,
    },
    JobTaken {
        job: OddJob,
    },
    JobDone {
        job: OddJob,
    },
    /// The first weld is done, and the farmer keeps the wrench.
    Wrench,
    /// In at the mouth of the cave. The places of what follows are places in it.
    Entered,
    Swung {
        x: f32,
        y: f32,
    },
    /// The wrench hits the brute, twice as hard while his claws stick.
    Bonked {
        hard: bool,
        x: f32,
        y: f32,
    },
    Roared {
        x: f32,
        y: f32,
    },
    /// The mole blows his whistle.
    Whistled {
        x: f32,
        y: f32,
    },
    /// The toad has something to say.
    Croaked {
        x: f32,
        y: f32,
    },
    /// Mothilda has been woken, and yawns about it.
    Yawned {
        x: f32,
        y: f32,
    },
    /// One of the small ones comes out of the wall.
    Crept {
        x: f32,
        y: f32,
    },
    /// It draws itself in, to go for the farmer.
    Bristled {
        x: f32,
        y: f32,
    },
    Dashed {
        x: f32,
        y: f32,
    },
    /// It missed, and lands on its back.
    Tumbled {
        x: f32,
        y: f32,
    },
    /// The wrench sends one off for good.
    Swatted {
        x: f32,
        y: f32,
    },
    /// The last of them is gone.
    Quiet,
    /// A heart comes back.
    Mended,
    Stomped {
        x: f32,
        y: f32,
    },
    /// He lifts his arm.
    Wound {
        x: f32,
        y: f32,
    },
    Swiped {
        x: f32,
        y: f32,
    },
    Hurt {
        x: f32,
        y: f32,
    },
    Fell {
        x: f32,
        y: f32,
    },
    ThrownOut,
    Beaten {
        x: f32,
        y: f32,
    },
    /// The cart under Roundabout goes over a joint of its rails, and rings its bell.
    Clacked {
        x: f32,
        y: f32,
    },
    Tolled {
        x: f32,
        y: f32,
    },
    /// And runs into somebody.
    Rammed {
        x: f32,
        y: f32,
    },
    /// The mole comes up.
    Burst {
        x: f32,
        y: f32,
    },
    /// He is on his way under the ground.
    Dug {
        x: f32,
        y: f32,
    },
    /// The toad's tongue is out, or all of her comes down.
    Lashed {
        x: f32,
        y: f32,
    },
    Flopped {
        x: f32,
        y: f32,
    },
    /// A spout under Biscuit is about to blow, blows, and tosses somebody.
    Bubbled {
        x: f32,
        y: f32,
    },
    Spouted {
        x: f32,
        y: f32,
    },
    Tossed {
        x: f32,
        y: f32,
    },
    /// So much ore, up out of the cave by the cart.
    Carted {
        n: u32,
    },
    /// It brought up so much while the farmer was on another planet, or the balloon did.
    Hauled {
        n: u32,
    },
    /// So much ore, up out of the cave by balloon.
    Floated {
        ore: Ore,
        n: u32,
    },
    /// A lamp of the works under Nightcap is wound up, or goes out.
    WickLit {
        x: f32,
        y: f32,
    },
    WickOut {
        x: f32,
        y: f32,
    },
    /// Somebody who can't stay away from a lamp flew into it.
    Dazzled {
        x: f32,
        y: f32,
    },
    /// Mothilda sets off for one, and her wings push everybody away.
    Fluttered {
        x: f32,
        y: f32,
    },
    Gusted {
        x: f32,
        y: f32,
    },
    /// A dust bunny comes apart, and is soon together again.
    Puffed {
        x: f32,
        y: f32,
    },
    /// The first metal is out of the cave.
    FirstMetal,
    /// A piece is cut out of the sheet, and then it holds on what it was made for.
    CutOut {
        clean: f32,
    },
    IronOn {
        iron: Iron,
    },
    /// The lake on Biscuit is as full as it ever was.
    LakeFull,
    Cleared,
    /// A turn of the wrench on an extractor.
    Bolted {
        x: f32,
        y: f32,
    },
    /// The `n`th extractor of so many runs.
    SetUp {
        n: u32,
        of: u32,
    },
    Emptied {
        ore: Ore,
        n: u32,
        x: f32,
        y: f32,
    },
    /// There is enough of an ore for what it does.
    Boon {
        ore: Ore,
    },
    /// Down the hole where the brute slept.
    ClimbedDown,
    /// The last of them on a floor below the cave is gone, and what lay about there is yours.
    FloorCleared {
        floor: u32,
        cogs: u32,
    },
    /// The wrench or a glove on a shell.
    Clanged {
        x: f32,
        y: f32,
    },
    /// A robot's tool: water, the drill, a hook round a claw, and the oil on one of its own.
    Squirted {
        x: f32,
        y: f32,
    },
    Drilled {
        x: f32,
        y: f32,
    },
    Hooked {
        x: f32,
        y: f32,
    },
    Patched {
        x: f32,
        y: f32,
    },
    /// A robot takes a blow, and one too many.
    Dented {
        x: f32,
        y: f32,
    },
    Conked {
        x: f32,
        y: f32,
    },
    /// A robot takes the ore out of a glass.
    Scooped {
        x: f32,
        y: f32,
    },
    /// The bell rang, and so many robots set off.
    CrewSent {
        n: u32,
    },
    CrewCalled,
    /// They have had enough, and turn round.
    CrewTurns,
    /// All of them are home again.
    CrewHome {
        floor: u32,
        cleared: bool,
        ore: u32,
        downs: u32,
    },
    /// A day of the town's begins, the `day`th from 0.
    NewDay {
        day: u32,
    },
    /// Everybody sets off for the evening.
    Evening {
        day: Weekday,
    },
    /// The farmer joined in.
    Joined {
        day: Weekday,
    },
    /// Something small found of a morning, for the pocket.
    Kept {
        find: Find,
        x: f32,
        y: f32,
    },
    Gave {
        who: Who,
        taste: Taste,
    },
    /// You are a neighbor now, or a friend, by how close: 1 to 4.
    Closer {
        who: Who,
        level: u32,
    },
    /// So many letters in the mailbox.
    Post {
        n: u32,
    },
    LetterRead {
        new: bool,
    },
    /// A good friend did something for the farm.
    LentAHand {
        who: Who,
    },
    /// The sheet is off Burr's secret.
    Unveiled,
    StarFell {
        x: f32,
        y: f32,
    },
    /// The band: a note, so many steps up the scale, and its drum.
    Note {
        note: u8,
        x: f32,
        y: f32,
    },
    Drum {
        high: bool,
        x: f32,
        y: f32,
    },
    Hammer {
        x: f32,
        y: f32,
    },
    /// The robot bench is out of its box.
    ForgeOpened,
    /// A robot of the farmer's own, by the number of its name.
    Built {
        name: u8,
    },
    /// One more windmill turns on the bench's roof.
    MillUp,
    /// A robot is parts again.
    TookApart,
    /// The box of chips is there.
    ChipsCame,
    Fitted {
        chip: Chip,
    },
    /// A robot was oiled by another.
    Greased {
        x: f32,
        y: f32,
    },
    /// The biology table is out of its box.
    LabOpened,
    /// What an odd thing from the pocket had in it.
    FoundOut {
        quirk: Quirk,
    },
    LensOpened,
    /// The `n`th germ is up the dropper.
    Caught {
        n: u32,
    },
    /// A wrong one, and out it comes again.
    Spat,
    /// A crop takes a quirk for the first time.
    Spliced {
        crop: Crop,
        quirk: Quirk,
    },
    /// The mix of a crop's quirky seed changed.
    Mixed {
        crop: Crop,
    },
    /// A ripe crop gets up and goes, and is in its crate.
    SetOff {
        crop: Crop,
        x: f32,
        y: f32,
    },
    Strolled {
        crop: Crop,
        x: f32,
        y: f32,
    },
    /// A hose in hand, and let go of.
    HoseTaken {
        x: f32,
        y: f32,
    },
    HoseDropped {
        x: f32,
        y: f32,
    },
    /// A row is on the pipes.
    PipeLaid {
        tap: u32,
        x: f32,
        y: f32,
    },
    /// The last of them.
    AllPiped,
    /// The pump's `n`th larger wheel.
    Wheeled {
        n: u32,
    },
    /// A lamp in hand, hung up again, and stood on the ground or sent strolling from there.
    LampTaken {
        x: f32,
        y: f32,
    },
    LampHung {
        x: f32,
        y: f32,
    },
    LampStood {
        strolls: bool,
        x: f32,
        y: f32,
    },
    /// The `n`th lamp more, and the lighthouse's `n`th larger lens.
    LampBought {
        n: u32,
    },
    Lensed {
        n: u32,
    },
    /// A farm full of crops, and none of them sleeps.
    AllAwake,
    /// A parcel for the farm, with one bean in it, and into the ground with that.
    BeanCame,
    BeanPlanted {
        x: f32,
        y: f32,
    },
    /// So many crops for it, and then all it wanted.
    BeanFed {
        n: u32,
        by_hand: bool,
        x: f32,
        y: f32,
    },
    BeanFull,
    /// It shoots up, for the `n`th time.
    BeanGrew {
        n: u32,
    },
    FlowerOpened,
    /// A patch of the farmer's own planet has another ground, `new` if there was none like it.
    Sewn {
        patch: u32,
        ground: u32,
        new: bool,
    },
    /// And every one of them has one.
    QuiltWhole,
    /// A crop sings its note.
    Sang {
        note: u8,
        x: f32,
        y: f32,
    },
}

impl Event {
    /// What is told on the farm of a crew that is below by itself.
    fn is_the_crews(&self) -> bool {
        matches!(
            self,
            Event::Cleared
                | Event::FloorCleared { .. }
                | Event::SetUp { .. }
                | Event::CrewSent { .. }
                | Event::CrewTurns
                | Event::CrewHome { .. }
                | Event::Boon { .. }
                | Event::Carted { .. }
                | Event::Floated { .. }
        )
    }

    /// Where in the cave it happened.
    fn below(&self) -> Option<(f32, f32)> {
        match *self {
            Event::Swung { x, y }
            | Event::Bonked { x, y, .. }
            | Event::Roared { x, y }
            | Event::Whistled { x, y }
            | Event::Croaked { x, y }
            | Event::Yawned { x, y }
            | Event::WickLit { x, y }
            | Event::WickOut { x, y }
            | Event::Dazzled { x, y }
            | Event::Fluttered { x, y }
            | Event::Gusted { x, y }
            | Event::Puffed { x, y }
            | Event::Crept { x, y }
            | Event::Bristled { x, y }
            | Event::Dashed { x, y }
            | Event::Tumbled { x, y }
            | Event::Swatted { x, y }
            | Event::Stomped { x, y }
            | Event::Wound { x, y }
            | Event::Swiped { x, y }
            | Event::Hurt { x, y }
            | Event::Fell { x, y }
            | Event::Beaten { x, y }
            | Event::Clacked { x, y }
            | Event::Tolled { x, y }
            | Event::Rammed { x, y }
            | Event::Burst { x, y }
            | Event::Dug { x, y }
            | Event::Lashed { x, y }
            | Event::Flopped { x, y }
            | Event::Bubbled { x, y }
            | Event::Spouted { x, y }
            | Event::Tossed { x, y }
            | Event::Bolted { x, y }
            | Event::Clanged { x, y }
            | Event::Squirted { x, y }
            | Event::Drilled { x, y }
            | Event::Hooked { x, y }
            | Event::Patched { x, y }
            | Event::Dented { x, y }
            | Event::Conked { x, y }
            | Event::Scooped { x, y }
            | Event::Emptied { x, y, .. } => Some((x, y)),
            _ => None,
        }
    }

    /// Where it happened, if it has a place.
    fn place(&mut self) -> Option<(&mut f32, &mut f32)> {
        match self {
            Event::Planted { x, y, .. }
            | Event::Watered { x, y, .. }
            | Event::Filled { x, y, .. }
            | Event::Ripened { x, y, .. }
            | Event::Reseeded { x, y, .. }
            | Event::Picked { x, y, .. }
            | Event::Found { x, y, .. }
            | Event::Crated { x, y }
            | Event::Lifted { x, y }
            | Event::Oiled { x, y, .. }
            | Event::Greased { x, y }
            | Event::Kept { x, y, .. }
            | Event::StarFell { x, y }
            | Event::Note { x, y, .. }
            | Event::Drum { x, y, .. }
            | Event::Hammer { x, y }
            | Event::SetOff { x, y, .. }
            | Event::Strolled { x, y, .. }
            | Event::Sang { x, y, .. }
            | Event::HoseTaken { x, y }
            | Event::HoseDropped { x, y }
            | Event::BeanPlanted { x, y }
            | Event::BeanFed { x, y, .. }
            | Event::LampTaken { x, y }
            | Event::LampHung { x, y }
            | Event::LampStood { x, y, .. }
            | Event::PipeLaid { x, y, .. }
            | Event::Plowed { x, y }
            | Event::Raked { x, y }
            | Event::SetDown { x, y, .. }
            | Event::TakenUp { x, y, .. }
            | Event::Touched { x, y, .. }
            | Event::MendedBy { x, y, .. }
            | Event::PanDone { x, y, .. }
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
    /// Somebody in town speaks.
    Talk,
    /// A letter from the mailbox.
    Letter,
    /// Burr's shelf.
    Shop,
    /// The notebook of what was asked.
    Notes,
    /// In one of the town's houses.
    Inside,
    /// The market stall's deals.
    Stall,
    /// The jobs on the notice board.
    Board,
    /// The dressing-up trunk.
    Trunk,
    /// The hand that places decorations.
    Decorate,
    /// A visit to the cave, from its mouth and back to it.
    Cave,
    /// The biology table's page.
    Lab,
    /// A drop under its lens.
    Lens,
    /// The robot bench's page.
    Forge,
    /// Its page of what is made of metal.
    Smith,
    /// The page a crew is sent from.
    Crew,
    /// The star map: where to fly, and what with.
    Stars,
    /// The page where the pups get their routes.
    Routes,
    /// The page that asks who stays on the farm, before a flight.
    Stay,
    /// The skybean's page, and the picture of it in flower.
    Bean,
    Flower,
    /// The sewing machine's page, and the seed tray, on the farmer's own planet.
    Sew,
    Seeds,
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
    Folk(Who),
    /// One of the rocket's pups, by its ring.
    Pup(u32),
    /// The skybean.
    Bean,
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
        #[serde(default)]
        quirks: Quirks,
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
    /// So many cogs that came in.
    Cogs {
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
            Mote::Plus { .. } | Mote::Cogs { .. } => 1.1,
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
    /// 0 the first planet, 1 the second.
    pub planet: u32,
    /// Steps since the scene began.
    pub scene_age: u32,
    /// Steps on the farm, which the end card tells as the time.
    pub steps: u32,
    /// Steps since the start, whatever the scene: the clock of every pose.
    pub clock: u32,
    pub cam: Vec2,
    pub farmer: Farmer,
    pub tiles: Vec<Tile>,
    /// Where those of them lie that the farmer plowed: the last of `tiles`, one for each.
    #[serde(default)]
    pub plots: Vec<Plot>,
    /// Melons and droopberries in the red crate and the blue one.
    pub crates: [Crops; 2],
    /// Which of them are quirky.
    pub crate_odds: [Odds; 2],
    pub cargo: Crops,
    /// Times the farmer has filled the can.
    pub fills: u32,
    pub by_hand: u32,
    pub by_robots: u32,
    pub robots: Vec<Robot>,
    /// The robots know the word "then".
    pub knows_then: bool,
    pub ids: Ids,
    pub tractor: Tractor,
    pub weld: Option<Weld>,
    /// The robot and the blank chosen in the orders.
    pub choice: (u32, u32),
    /// The same on the page of the extractors, while that is the one that is open.
    pub rig_choice: Option<(u32, u32)>,
    pub fx: Vec<Fx>,
    /// The rocket's swallow, 1 to 0.
    pub gulp: f32,
    /// Seconds since something landed in each crate.
    pub thuds: [f32; 2],
    pub told_full: bool,
    /// The step the rocket was full at, 0 until it is.
    pub filled: u32,
    /// Steps since the furrow met its start, 0 before.
    pub round: u32,
    /// The news across the screen: what it is of, and steps since.
    pub news: Option<(News, u32)>,
    /// Something smaller, to be told after it.
    small_news: Option<News>,
    pub town: Town,
    pub talk: Option<Talk>,
    /// The letter that is open.
    pub letter: Option<Letter>,
    /// What is chosen on Burr's shelf, the stall, the board or in the trunk.
    pub pick: u32,
    /// The house the farmer is in.
    pub inside: Option<Inside>,
    /// Steps since the farmer last went through a door: the picture opens as an iris.
    pub iris: u32,
    pub decor: Decor,
    pub hands: Option<Hands>,
    /// The farmer sits on something, or gets up from it.
    pub rest: Option<decor::Rest>,
    pub mine: Mine,
    /// Whoever is in the cave.
    pub den: Option<Den>,
    /// The floor the crew is on without the farmer.
    pub below: Option<Den>,
    pub crew: Crew,
    /// The biology table, its page, and the drop under its lens.
    pub lab: Lab,
    pub bench: Bench,
    pub lens: Option<Lens>,
    /// The robot bench, its drawers and its windmills.
    pub forge: Forge,
    /// Ripe crops on their way to a crate by themselves.
    pub strollers: Vec<Stroller>,
    pub lessons: Lessons,
    /// The farmer's room on this planet.
    pub home: Home,
    /// What lies by the rocket here, of every crop there is.
    pub store: [u32; CROPS],
    /// The planets a rocket was filled on, a bit for each.
    pub flown: u32,
    /// The planets that are open, a bit for each: see `opens.rs`.
    #[serde(default)]
    pub opened: u32,
    /// The one that opened last, until the farmer has seen it on the star map, and the steps its
    /// lock has been off there.
    #[serde(default)]
    pub sprung: Option<(u32, u32)>,
    /// Crops in the rocket since they last brought a cog.
    #[serde(default)]
    pub toward: u32,
    /// The farms the farmer is not on, which go on by themselves, and whether one of them has its
    /// step just now.
    pub away: Vec<Left>,
    #[serde(default)]
    pub(crate) afar: bool,
    /// The page that asks who stays, and the planets it has asked on, a bit for each.
    #[serde(default)]
    pub staying: Option<Staying>,
    #[serde(default)]
    pub asked: u32,
    pub stars: Option<Stars>,
    /// Steps the star map or the page of routes has been open: how far the planets have turned.
    #[serde(default)]
    pub map_open: u32,
    /// The small rockets that fly by themselves, and the page of their routes.
    pub pups: Vec<Pup>,
    pub routes: Routes,
    /// Steps until the rocket is down.
    pub landing: u32,
    /// The pump, the tower, the pipes and the hose, where there is no pond.
    #[serde(default)]
    pub water: Water,
    /// The lamps and the lighthouse, where it is always night.
    #[serde(default)]
    pub night: Night,
    /// Burr's cracked pans by the bench, for whoever has a torch.
    #[serde(default)]
    pub pans: Pans,
    /// The skybean. For the eye alone: seconds since it last shot up, and its swallow, 1 to 0.
    #[serde(default)]
    pub bean: Bean,
    #[serde(default)]
    pub bean_since: f32,
    #[serde(default)]
    pub bean_gulp: f32,
    /// The planet that is all the farmer's own, and for the eye alone, seconds since each of its
    /// patches had another ground.
    #[serde(default)]
    pub quilt: Quilt,
    #[serde(default = "quilt::long_ago")]
    pub(crate) sewn: Vec<f32>,
    #[serde(default)]
    pub sewing: Sewing,
}

/// Steps the news stays on the screen.
pub(crate) const NEWS: u32 = 210;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum News {
    FirstBox,
    GotPiece {
        piece: Piece,
        n: u32,
    },
    Woke(Kind),
    BigCan,
    BigBasket,
    /// Every row waters itself.
    AllPiped,
    LakeFull,
    /// The first metal is out of the cave.
    FirstMetal,
    /// The cart of the old mine worked on while the farmer was on another planet.
    Hauled {
        n: u32,
    },
    /// The pump's `n`th larger wheel.
    Wheeled(u32),
    /// The lighthouse's `n`th larger lens, and nothing here asleep.
    Lensed(u32),
    AllAwake,
    Learned,
    /// The farmer began a field of their own.
    NewField(u8),
    Round,
    Cracked,
    /// A robot closed the crack in the tractor, or was shown how such a thing is done.
    TractorMended,
    Shown(Knack),
    Full,
    MailOut,
    Found {
        n: u32,
        of: u32,
    },
    AskTaken(Ask),
    AskDone(Ask),
    Baked,
    Sent {
        n: u32,
    },
    OiledAll,
    JobTaken(OddJob),
    JobDone(OddJob),
    Wrench,
    Cleared,
    ThrownOut,
    Boon(Ore),
    Day(u32),
    Evening(Weekday),
    Joined(Weekday),
    Kept(Find),
    Post(u32),
    LentAHand(Who),
    Closer(Who),
    Unveiled,
    LabOpened,
    ForgeOpened,
    ChipsCame,
    Built(u8),
    FloorCleared {
        floor: u32,
        cogs: u32,
    },
    CrewHome(Report),
    /// Down on a planet.
    At(u32),
    /// Back on a farm that went on by itself: what came in meanwhile, and how many had stayed.
    Back {
        planet: u32,
        came: Crops,
        /// And for Burr's pans.
        #[serde(default)]
        cogs: u32,
        robots: u32,
    },
    /// The rocket of a farm the farmer is not on.
    FullAfar(u32),
    /// The rocket's `n`th pup.
    Pup(u32),
    BeanCame,
    BeanPlanted,
    BeanFull,
    BeanGrew(u32),
    /// A ground the farmer never had to lay, and all patches with one.
    NewGround(u32),
    QuiltWhole,
}

impl News {
    /// What comes every day is told in smaller letters, and after what does not.
    pub(crate) fn is_small(self) -> bool {
        matches!(
            self,
            News::Day(_) | News::Post(_) | News::LentAHand(_) | News::Kept(_)
        ) || matches!(self, News::CrewHome(report) if !report.cleared)
    }
}

impl World {
    fn blank(seed: u64, tuning: Tuning) -> World {
        let farmer = Farmer::new(tuning.can);
        World {
            rng: Rng::new(seed),
            prev: Input::NONE,
            scene: Scene::Title,
            planet: 0,
            scene_age: 0,
            steps: 0,
            clock: 0,
            cam: farmer.pos + vec2(0.0, -30.0),
            farmer,
            tiles: farm::field(planet::map(0), false),
            plots: Vec::new(),
            crates: [Crops::NONE; 2],
            crate_odds: Default::default(),
            cargo: Crops::NONE,
            fills: 0,
            by_hand: 0,
            by_robots: 0,
            robots: Vec::new(),
            knows_then: false,
            ids: Ids::default(),
            tractor: Tractor {
                pos: TRACTOR,
                face: 1.0,
                roll: 0.0,
                moving: false,
                down: false,
                tool: farm::Tool::Up,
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
            rig_choice: None,
            fx: Vec::new(),
            gulp: 0.0,
            thuds: [looks::LONG; 2],
            told_full: false,
            filled: 0,
            round: 0,
            news: None,
            small_news: None,
            town: Town::new(0),
            talk: None,
            letter: None,
            pick: 0,
            inside: None,
            iris: 1000,
            decor: Decor::default(),
            hands: None,
            rest: None,
            mine: Mine::new(0),
            den: None,
            below: None,
            crew: Crew::default(),
            lab: Lab::default(),
            bench: Bench::default(),
            lens: None,
            forge: Forge::default(),
            strollers: Vec::new(),
            lessons: Lessons::default(),
            home: Home::default(),
            store: [0; CROPS],
            flown: 0,
            opened: 0,
            sprung: None,
            toward: 0,
            away: Vec::new(),
            afar: false,
            staying: None,
            asked: 0,
            stars: None,
            map_open: 0,
            pups: Vec::new(),
            routes: Routes::default(),
            landing: 0,
            water: Water::default(),
            night: Night::default(),
            pans: Pans::default(),
            bean: Bean::default(),
            bean_since: looks::LONG,
            bean_gulp: 0.0,
            quilt: Quilt::default(),
            sewn: quilt::long_ago(),
            sewing: Sewing::default(),
            tuning,
        }
    }

    /// The rocket has all it needs for the first time: from then on it is never empty.
    pub fn full(&self) -> bool {
        !self.has_flown() && self.cargo.of(self.planet).iter().all(|&n| n >= self.goal())
    }

    /// How many of each crop fill the rocket here.
    pub fn goal(&self) -> u32 {
        self.goal_of(self.planet)
    }

    pub fn goal_of(&self, planet: u32) -> u32 {
        match planet {
            0 => self.tuning.goal,
            1 => self.tuning.next_goal,
            DRY => self.tuning.dry_goal,
            DARK => self.tuning.dark_goal,
            _ => self.tuning.main_goal,
        }
    }

    /// What stands where here.
    pub fn map(&self) -> &'static Places {
        planet::map(self.planet)
    }

    /// How large it is here, and how the edges meet: ask this for every way and distance.
    pub fn globe(&self) -> Globe {
        self.map().globe(self.tuning.wrap)
    }

    /// The crops that grow here: two, or on the farmer's own planet all there are.
    pub fn crops(&self) -> &'static [Crop] {
        Crop::of(self.planet)
    }

    /// The two that this planet is known for.
    pub fn pair(&self) -> [Crop; 2] {
        Crop::pair(self.planet)
    }

    /// Back on the farm the rocket left, as a save of it would be: a new game is begun from the
    /// menu, which writes over no farm without asking.
    pub(crate) fn stay(&mut self) {
        self.go(Scene::Farm);
        self.crew_goes_on();
        self.lessons = lessons::before_launch(&self.lessons);
        self.farmer.pos = DOOR + vec2(74.0, 40.0);
        self.cam = self.farmer.pos + vec2(0.0, -30.0);
        self.farmer.facing = Facing::Down;
        self.farmer.moving = 0.0;
        self.news = None;
        self.small_news = None;
        // the press that chose this does no chore
        self.farmer.busy = 0.3;
        self.farmer.wave = 1.1;
    }

    pub(crate) fn wake(&mut self, kind: Kind) {
        let id = self.ids.next_id();
        self.robots.push(Robot::new(id, kind));
        if self.knows_then {
            self.learn_then();
        }
        self.steam(DOOR + vec2(0.0, -14.0), 5, 0.0);
        self.stars(DOOR + vec2(0.0, -30.0), 5, 0.12);
    }

    /// Every robot's order gets the word, with nowhere to go on to yet.
    pub(crate) fn learn_then(&mut self) {
        self.knows_then = true;
        for r in &mut self.robots {
            for order in std::iter::once(&mut r.order).chain(&mut r.also) {
                order.then = order.then.or(Some(Then::Rest));
            }
        }
    }

    pub(crate) fn fly(&mut self, crop: Crop, from: Vec2, to: Fly, n: u32) {
        for i in 0..n.min(6) {
            self.fx.push(Fx {
                mote: Mote::Crop {
                    crop,
                    to,
                    late: i as f32 * 0.07,
                    rooted: false,
                    quirks: Quirks::NONE,
                },
                at: from,
                age: 0.0,
            });
        }
        if to == Fly::Rocket {
            let dy = if crop.index() == 0 { -70.0 } else { -96.0 };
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

    pub(crate) fn go(&mut self, scene: Scene) {
        let maps = [Scene::Stars, Scene::Routes, Scene::Stay];
        if maps.contains(&scene) && !maps.contains(&self.scene) {
            // the farms face whoever opens it
            self.map_open = 0;
        }
        self.scene = scene;
        self.scene_age = 0;
    }

    fn step_farm(&mut self, input: &Input, events: &mut Vec<Event>) {
        let blocks = self.map().blocks();
        self.steps += 1;
        if self.round > 0 {
            self.round = self.round.saturating_add(1);
        }
        self.tick_looks();
        self.step_lights();
        self.grow(events);
        if self.inside.is_some() {
            self.step_inside(input, events);
        } else {
            self.step_farmer(input, blocks, events);
        }
        self.park();
        robots::step(self, blocks, events);
        self.step_menders();
        self.step_water(events);
        self.step_quirks(blocks, events);
        self.step_awake(events);
        // before the day goes on, so it is as late there as it is here
        self.step_afar(events);
        self.step_town(blocks, events);
        self.step_decor(events);
        self.step_rest();
        self.extract(events);
        self.step_crew(events);
        self.meet_pups(events);
        self.step_pups(events);
        self.step_bean(events);
        self.step_quilt();
        self.follow();
        self.tick_news();
        let pressed = input.newly_pressed(&self.prev);
        let anybody = !self.robots.is_empty() || !self.told_rigs().is_empty();
        if self.scene == Scene::Farm && anybody && !self.farmer.driving {
            if pressed.start {
                self.open_orders(None, events);
            } else if pressed.mouse_left
                && let Some(i) = self.robot_under(input.pointer)
            {
                self.open_orders(Some(i), events);
            }
        }
        let about = matches!(self.scene, Scene::Farm | Scene::Inside);
        if about && pressed.held(NOTES) && !self.farmer.driving {
            self.farmer.moving = 0.0;
            self.pick = 0;
            self.go(Scene::Notes);
            events.push(Event::PanelOpened);
        }
        let home = self.scene == Scene::Inside && self.at_home();
        if (self.scene == Scene::Farm || home)
            && pressed.held(DECORATE)
            && self.can_decorate()
            && !self.farmer.driving
        {
            self.begin_decorating(events);
        }
        Lessons::step_in(self, LESSONS, |w| &mut w.lessons);
    }

    /// The camera goes after the farmer.
    pub(crate) fn follow(&mut self) {
        let e = self.globe().delta(
            self.cam,
            self.farmer.pos + vec2(0.0, -30.0 - self.looks_up()),
        );
        self.cam = self.globe().norm(self.cam + e * 0.11);
    }

    pub(crate) fn tick_news(&mut self) {
        if let Some((_, age)) = &mut self.news {
            *age += 1;
            if *age > NEWS {
                self.news = self.small_news.take().map(|news| (news, 0));
            }
        }
    }

    /// The robot under the pointer, by its place in the list.
    fn robot_under(&self, pointer: Option<(i32, i32)>) -> Option<usize> {
        let (x, y) = pointer?;
        let at = vec2(x as f32, y as f32) + self.cam - view::VIEW * 0.5;
        self.robots.iter().position(|r| {
            if !r.here() {
                return false;
            }
            let lift = if r.flies() { 70.0 } else { 26.0 };
            self.globe().distance(at, r.pos + vec2(0.0, -lift)) < 34.0
        })
    }

    fn step_weld(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let Some(weld) = &mut self.weld else {
            self.back();
            return;
        };
        let was = weld.done;
        weld.step(input, &mut self.rng, self.tuning.torch_speed);
        let clean = weld.clean();
        let (pan, robot, piece) = (weld.pan, weld.robot.is_some(), weld.piece.clone());
        let hoop = weld.hoop;
        if weld.cutting() {
            if was == 0 && weld.done > 0 {
                events.push(Event::CutOut { clean });
            }
            let goes = weld.done > 25 && (pressed.a || pressed.mouse_left);
            if weld.done > 80 || goes {
                weld.join();
                events.push(Event::WeldBegan);
            } else if weld.done == 0 && pressed.b {
                self.weld = None;
                self.go(Scene::Smith);
            }
            return;
        }
        if hoop {
            // the crops it had are paid, so a hoop can be left and come back to
            if was == 0 && weld.done > 0 {
                events.push(Event::Welded { clean });
                self.show_weld(Knack::Crack, clean, events);
            }
            let done = self.weld.as_ref().map_or(0, |weld| weld.done);
            let on = pressed.a || pressed.start || pressed.mouse_left;
            if done > 130 || done > 30 && on {
                self.weld = None;
                self.back();
                self.farmer.busy = self.farmer.busy.max(0.3);
                self.hoop_on(clean, events);
            } else if done == 0 && pressed.b {
                self.weld = None;
                self.back();
            }
            return;
        }
        if was == 0
            && weld.done > 0
            && let Some(piece) = &piece
        {
            self.finish_iron(piece, clean, events);
        } else if was == 0 && weld.done > 0 && robot {
            events.push(Event::Welded { clean });
            self.finish_robot(clean, events);
        } else if was == 0 && weld.done > 0 && pan {
            self.show_weld(Knack::Crack, clean, events);
            self.pay_pan(clean, events);
        } else if was == 0 && weld.done > 0 {
            events.push(Event::Welded { clean });
            self.show_weld(Knack::Crack, clean, events);
            self.weld_tractor(clean);
        }
        let done = self.weld.as_ref().map_or(0, |weld| weld.done);
        let leave = if done > 0 {
            done > 130 || done > 30 && (pressed.a || pressed.start || pressed.mouse_left)
        } else {
            pressed.b
        };
        if leave {
            self.weld = None;
            if piece.is_some() {
                // the sheet still lies there, and nothing is paid
                self.go(Scene::Smith);
                return;
            }
            if robot && done == 0 {
                // the parts still lie there
                self.go(Scene::Forge);
                return;
            }
            self.back();
            if robot {
                let at = self.forge_front();
                self.steam(at + vec2(0.0, -14.0), 5, 0.0);
                self.stars(at + vec2(0.0, -30.0), 6, 0.1);
                self.farmer.busy = self.farmer.busy.max(0.3);
                return;
            }
            if !pan && self.tractor.welds == 1 && self.planet == 0 && self.mine.visits == 0 {
                events.push(Event::Wrench);
            }
            if !pan && self.tractor.strength > 0 {
                self.tractor.glad = 0.0;
                self.stars(self.tractor.pos + vec2(14.0, -40.0), 7, 0.1);
                self.steam(self.tractor.pos + vec2(18.0, -40.0), 4, 0.0);
            }
        }
    }
}

/// The notebook's own button.
pub(crate) const NOTES: Act = Act::of(World::ACTIONS, "notes");
/// To decorate, and what the hand does with a piece.
pub(crate) const DECORATE: Act = Act::of(World::ACTIONS, "decorate");
pub(crate) const TURN: Act = Act::of(World::ACTIONS, "turn");
pub(crate) const PAINT: Act = Act::of(World::ACTIONS, "paint");

/// How loud the tractor's engine is, standing and driving, as shares of its recording.
const ENGINE: (f32, f32) = (0.3, 0.5);

impl Game for World {
    const NAME: &'static str = "space-farmer";
    const TITLE: &'static str = "Space Farmer";
    const MENU: MenuLook = menu::LOOK;
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "engine.wav",
            bytes: include_bytes!("../assets/engine.wav"),
        },
        AssetFile {
            name: "engine_start.wav",
            bytes: include_bytes!("../assets/engine_start.wav"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
    ];

    const CANVAS_SIZE: (u32, u32) = (1280, 720);
    const FILL_WINDOW: bool = true;
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const POINTER: bool = true;
    const SLOTS: u32 = 3;
    const SAVE_ANYWHERE: bool = true;
    const ACTIONS: &'static [Action] = &[
        Action::new("notes", "Notebook")
            .key(Bind::Q)
            .pad(Bind::PadNorth),
        Action::new("decorate", "Decorate")
            .key(Bind::E)
            .pad(Bind::PadRB),
        Action::new("turn", "Turn a piece, or rake soil to grass")
            .key(Bind::R)
            .pad(Bind::PadWest),
        Action::new("paint", "Paint a piece")
            .key(Bind::F)
            .pad(Bind::PadLB),
    ];
    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let start = tuning.start.clone();
        let mut world = World::blank(seed, tuning);
        scenarios::build(&mut world, &start);
        if start != "end" && !start.starts_with("closed") {
            // these are about just that
            world.open_as_flown();
        }
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.clock = self.clock.wrapping_add(1);
        self.scene_age = self.scene_age.saturating_add(1);
        self.map_open = self.map_open.saturating_add(1);
        self.iris = self.iris.saturating_add(1);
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
            Scene::Farm if self.landing > 0 => self.come_down(events),
            Scene::Farm => self.step_farm(input, events),
            Scene::Orders => self.step_orders(input, events),
            Scene::Weld => self.step_weld(input, events),
            Scene::Launch => self.step_launch(events),
            Scene::Talk => self.step_talk(input, events),
            Scene::Letter => self.step_letter(input, events),
            Scene::Shop => self.step_shop(input, events),
            Scene::Notes => self.step_notes(input, events),
            Scene::Inside => self.step_farm(input, events),
            Scene::Stall => self.step_stall(input, events),
            Scene::Board => self.step_board(input, events),
            Scene::Trunk => self.step_trunk(input, events),
            Scene::Decorate => self.step_decorate(input, events),
            Scene::Cave => self.step_cave(input, events),
            Scene::Lab => self.step_bench(input, events),
            Scene::Lens => self.step_lens(input, events),
            Scene::Forge => self.step_forge(input, events),
            Scene::Smith => self.step_smith(input, events),
            Scene::Crew => self.step_crew_page(input, events),
            Scene::Sheet => {}
            Scene::Stars => self.step_stars(input, events),
            Scene::Routes => self.step_routes(input, events),
            Scene::Stay => self.step_stay(input, events),
            Scene::Bean => self.step_bean_page(input, events),
            Scene::Flower => self.step_flower(input),
            Scene::Sew => self.step_sew(input, events),
            Scene::Seeds => self.step_seeds(input, events),
            Scene::End => {
                if self.scene_age > 90 && !pressed.b && (pressed.a || pressed.start) {
                    self.open_stars(true, events);
                } else if self.scene_age > 90 && pressed.b {
                    self.stay();
                }
            }
        }
        self.trim_odds();
        self.count_job(events, from);
        self.notice(&events[from..]);
        for event in &mut events[from..] {
            // told from where the camera is, so what is over an edge is heard as near as it is
            if let Some((x, y)) = event.place() {
                let near = self.cam + self.globe().delta(self.cam, vec2(*x, *y));
                (*x, *y) = (near.x, near.y);
            }
            let news = match *event {
                Event::Woke { kind } => News::Woke(kind),
                Event::FirstBox => News::FirstBox,
                Event::GotPiece { piece, n } => News::GotPiece { piece, n },
                Event::BigCan => News::BigCan,
                Event::AllPiped => News::AllPiped,
                Event::LakeFull => News::LakeFull,
                Event::FirstMetal => News::FirstMetal,
                Event::Hauled { n } => News::Hauled { n },
                Event::Wheeled { n } => News::Wheeled(n),
                Event::Lensed { n } => News::Lensed(n),
                Event::Sewn {
                    ground, new: true, ..
                } => News::NewGround(ground),
                Event::QuiltWhole => News::QuiltWhole,
                Event::AllAwake => News::AllAwake,
                Event::BigBasket => News::BigBasket,
                Event::Learned => News::Learned,
                Event::Round => News::Round,
                Event::NewField { field } => News::NewField(field),
                Event::Cracked { .. } => News::Cracked,
                Event::MendedBy { tractor: true, .. } => News::TractorMended,
                Event::Shown { knack } => News::Shown(knack),
                Event::Full => News::Full,
                Event::FullAfar { planet } => News::FullAfar(planet),
                Event::MailOut => News::MailOut,
                Event::Found { n, of, .. } => News::Found { n, of },
                Event::AskTaken { ask } => News::AskTaken(ask),
                Event::AskDone { ask } => News::AskDone(ask),
                Event::Baked => News::Baked,
                Event::Sent { n } => News::Sent { n },
                Event::OiledAll => News::OiledAll,
                Event::JobTaken { job } => News::JobTaken(job),
                Event::JobDone { job } => News::JobDone(job),
                Event::Wrench => News::Wrench,
                Event::Cleared => News::Cleared,
                Event::ThrownOut => News::ThrownOut,
                Event::Boon { ore } => News::Boon(ore),
                Event::NewDay { day } => News::Day(day),
                Event::Evening { day } => News::Evening(day),
                Event::Joined { day } => News::Joined(day),
                Event::Kept { find, .. } => News::Kept(find),
                Event::Post { n } => News::Post(n),
                Event::LentAHand { who } => News::LentAHand(who),
                Event::Closer { who, .. } => News::Closer(who),
                Event::Unveiled => News::Unveiled,
                Event::PupCame { n } => News::Pup(n),
                Event::BeanCame => News::BeanCame,
                Event::BeanPlanted { .. } => News::BeanPlanted,
                Event::BeanFull => News::BeanFull,
                Event::BeanGrew { n } => News::BeanGrew(n),
                Event::LabOpened => News::LabOpened,
                Event::ForgeOpened => News::ForgeOpened,
                Event::ChipsCame => News::ChipsCame,
                Event::Built { name } => News::Built(name),
                Event::FloorCleared { floor, cogs } => News::FloorCleared { floor, cogs },
                // the report itself says how it went
                Event::CrewHome { .. } => News::CrewHome(self.crew.last.unwrap_or_default()),
                _ => continue,
            };
            // the day's small news waits for whatever is being told
            if news.is_small() && self.news.is_some_and(|(now, _)| !now.is_small()) {
                self.small_news = Some(news);
            } else {
                self.news = Some((news, 0));
            }
        }
        self.prev = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        match self.scene {
            Scene::Title => view::title(self, d),
            Scene::Farm | Scene::Inside => {
                view::backdrop(self, d);
                hud::draw(self, d);
            }
            Scene::Orders => {
                if self.den.is_some() {
                    den_view::draw(self, d);
                } else {
                    view::farm(self, d);
                }
                panel::draw(self, d);
            }
            Scene::Talk => {
                view::backdrop(self, d);
                talk::draw_talk(self, d);
            }
            Scene::Letter => {
                view::dim_farm(self, d);
                talk::draw_letter(self, d);
            }
            Scene::Shop => {
                view::backdrop(self, d);
                talk::draw_shop(self, d);
            }
            Scene::Notes => {
                view::backdrop(self, d);
                talk::draw_notes(self, d);
            }
            Scene::Stall => {
                view::dim_farm(self, d);
                stall::draw(self, d);
            }
            Scene::Board => {
                view::dim_farm(self, d);
                board::draw(self, d);
            }
            Scene::Trunk => {
                view::backdrop(self, d);
                trunk::draw(self, d);
            }
            Scene::Cave => den_view::draw(self, d),
            Scene::Weld => weld_art::draw(self, d),
            Scene::Lab => {
                view::dim_farm(self, d);
                lab_art::draw(self, d);
            }
            Scene::Lens => lab_art::draw_lens(self, d),
            Scene::Forge => {
                view::dim_farm(self, d);
                forge_art::draw(self, d);
            }
            Scene::Smith => {
                view::dim_farm(self, d);
                irons_art::draw(self, d);
            }
            Scene::Crew => {
                view::dim_farm(self, d);
                crew_page::draw(self, d);
            }
            Scene::Decorate => decorate::draw(self, d),
            Scene::Sheet => sheet::draw(self, d),
            Scene::Launch | Scene::End => launch::draw(self, d),
            Scene::Stars => stars_art::draw(self, d),
            Scene::Routes => pups_page::draw(self, d),
            Scene::Stay => stay::draw(self, d),
            Scene::Bean => {
                view::dim_farm(self, d);
                bean_page::draw(self, d);
            }
            Scene::Flower => bean_art::flower(self, d),
            Scene::Sew => {
                view::dim_farm(self, d);
                sew_page::draw(self, d);
            }
            Scene::Seeds => {
                view::farm(self, d);
                seeds_page::draw(self, d);
            }
        }
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, menu, d);
    }

    fn draw_cursor(&self, _seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        let Some((x, y)) = pointer else { return };
        if !matches!(self.scene, Scene::Weld | Scene::Lens) {
            hud::cursor(d, x as f32, y as f32);
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
        // a can made smaller holds no more than it can
        self.farmer.can = self.farmer.can.min(self.can_room());
    }

    // what a player would hate to do again
    fn saves(event: &Event) -> bool {
        matches!(
            event,
            Event::Delivered { .. }
                | Event::PanelClosed { .. }
                | Event::Welded { .. }
                | Event::MendedBy { .. }
                | Event::LeftToWeld
                | Event::IronOn { .. }
                | Event::Round
                | Event::Landed
                | Event::PlanetOpened { .. }
                | Event::FirstBox
                | Event::GotPiece { .. }
                | Event::BoughtPiece { .. }
                | Event::Decorated
                | Event::AskTaken { .. }
                | Event::AskDone { .. }
                | Event::LetterGiven { .. }
                | Event::Found { .. }
                | Event::Bought { .. }
                | Event::Baked
                | Event::PanMended { .. }
                | Event::OiledAll
                | Event::Dressed { .. }
                | Event::Traded { .. }
                | Event::JobTaken { .. }
                | Event::JobDone { .. }
                | Event::NewDay { .. }
                | Event::Joined { .. }
                | Event::Kept { .. }
                | Event::Gave { .. }
                | Event::Closer { .. }
                | Event::LetterRead { new: true }
                | Event::Cleared
                | Event::FloorCleared { .. }
                | Event::CrewSent { .. }
                | Event::CrewHome { .. }
                | Event::SetUp { .. }
                | Event::Emptied { .. }
                | Event::LabOpened
                | Event::ForgeOpened
                | Event::Built { .. }
                | Event::MillUp
                | Event::TookApart
                | Event::ChipsCame
                | Event::Fitted { .. }
                | Event::FoundOut { .. }
                | Event::Spliced { .. }
                | Event::Mixed { .. }
                | Event::PipeLaid { .. }
                | Event::Wheeled { .. }
                | Event::LampStood { .. }
                | Event::LampHung { .. }
                | Event::LampBought { .. }
                | Event::Lensed { .. }
                | Event::AllAwake
                | Event::BeanCame
                | Event::BeanPlanted { .. }
                | Event::BeanFed { by_hand: true, .. }
                | Event::BeanGrew { .. }
                | Event::FlowerOpened
                | Event::Sewn { new: true, .. }
                | Event::QuiltWhole
        )
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&self.kept()))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        World::from_kept(seed, tuning, save.read()?)
    }

    fn summary(&self) -> Option<String> {
        Some(self.told())
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.check_farm()?;
        self.check_town()?;
        self.check_decor()?;
        self.check_mine()?;
        self.check_lab()?;
        self.check_forge()?;
        self.check_away()?;
        self.check_opened()?;
        self.check_water()?;
        self.check_lights()?;
        self.check_pups()?;
        self.check_bean()?;
        self.quilt.check()?;
        if self.farmer.can > self.can_room() || self.farmer.carries() > self.basket_room() {
            return Err(format!(
                "the farmer holds {} water and {} crops",
                self.farmer.can,
                self.farmer.carries()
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
            Event::Woke { .. }
            | Event::BigCan
            | Event::BigBasket
            | Event::Learned
            | Event::Round
            | Event::FirstBox
            | Event::PupCame { .. }
            | Event::GotPiece { .. }
            | Event::AllPiped
            | Event::AllAwake
            | Event::Full
            | Event::FullAfar { .. } => "news",
            // what lands on another planet nobody hears
            Event::PupOff { here: false } | Event::PupDown { here: false, .. } => return None,
            Event::BeanCame | Event::BeanFull => "news",
            Event::BeanPlanted { .. } => "plant",
            Event::BeanFed { .. } => "deliver",
            Event::BeanGrew { .. } => "boing",
            Event::FlowerOpened | Event::QuiltWhole => "flower",
            Event::Sewn { new, .. } => {
                if *new {
                    "news"
                } else {
                    "boop"
                }
            }
            Event::PupOff { .. } => "pup_off",
            Event::PupDown { .. } => "pup_down",
            Event::BoughtPiece { .. } => "paid",
            Event::SetDown { .. } => "set_down",
            Event::TakenUp { .. } => "take_up",
            Event::PutAway => "put_away",
            Event::Painted => "dab",
            Event::Decorated => "work",
            Event::Touched { piece, on, .. } => match piece.card().touch {
                Some(Use::Light) => {
                    if *on {
                        "light_on"
                    } else {
                        "light_off"
                    }
                }
                Some(Use::Seat) => "sit",
                _ => match piece {
                    Piece::StrawFriend => "rustle",
                    Piece::Telescope => "twinkle",
                    Piece::Fountain => "splash",
                    Piece::Orrery => "planets",
                    Piece::Spinner | Piece::Weathervane => "spin",
                    Piece::Stove => "kettle",
                    Piece::Gramophone => "tune",
                    Piece::GardenBot => "hello",
                    Piece::GlowCaps => "giggle",
                    Piece::CurlSpring => "boing",
                    Piece::Gong => "gong",
                    Piece::Parasol => "pour",
                    Piece::Balloons => "boop",
                    Piece::Popcorn => "popcorn",
                    Piece::Striker => "striker",
                    Piece::Carousel => "organ",
                    Piece::PieStand => "yum",
                    Piece::StoneGrump => "grumble",
                    Piece::Kite => "tug",
                    Piece::LittleRocket => "count_down",
                    _ => "take_up",
                },
            },
            Event::PanelClosed { ordered } => {
                if *ordered {
                    "work"
                } else {
                    "tick"
                }
            }
            Event::Oiled { .. } => "oil",
            Event::WeldBegan => "clank",
            Event::Engine => "engine_start",
            Event::Welded { .. } => "welded",
            Event::MendedBy { .. } => "welded",
            Event::PanDone { .. } => "tink",
            Event::Shown { .. } => "closer",
            Event::LeftToWeld => "set_down",
            Event::Plowed { .. } | Event::Raked { .. } => "plow",
            Event::NewField { .. } => "work",
            Event::Cracked { .. } => "crack",
            Event::Launched => "launch",
            Event::Away | Event::Ended | Event::Landed | Event::MailOut => "news",
            Event::Talked { .. } => "open",
            Event::Said { who } => match who {
                Who::Crumb => "say_crumb",
                Who::Burr => "say_burr",
                Who::Dash => "say_dash",
                Who::Gasket => "say_gasket",
                Who::Blip => "say_blip",
            },
            Event::AskTaken { .. } => "work",
            Event::AskDone { .. } | Event::Bought { .. } => "paid",
            Event::LetterGiven { .. } => "letter",
            Event::Found { .. } => "found",
            Event::Refused => "refused",
            Event::WentIn { .. } | Event::WentOut => "door",
            Event::Baked => "baked",
            Event::Sent { .. } => "tube",
            Event::OiledAll => "oil",
            Event::Dressed { .. } => "letter",
            Event::Traded { .. } => "till",
            Event::JobTaken { .. } => "work",
            Event::JobDone { .. } | Event::PanMended { .. } => "paid",
            Event::Wrench | Event::Cleared | Event::Boon { .. } => "news",
            Event::Entered => "gulp",
            Event::Swung { .. } => "swing",
            Event::Bonked { hard, .. } => {
                if *hard {
                    "bonk_hard"
                } else {
                    "bonk"
                }
            }
            Event::Roared { .. } => "bellow",
            Event::Whistled { .. } => "whistle",
            Event::Croaked { .. } => "croak",
            Event::Yawned { .. } => "yawn",
            Event::WickLit { .. } => "wind_up",
            Event::WickOut { .. } => "ran_down",
            Event::Dazzled { .. } => "tink",
            Event::Fluttered { .. } => "flutter",
            Event::Gusted { .. } => "gust",
            Event::Puffed { .. } => "puffed",
            Event::FirstMetal => "news",
            Event::CutOut { .. } => "clang",
            Event::IronOn { .. } => "welded",
            Event::Crept { .. } => "skitter",
            Event::Bristled { .. } => "snap",
            Event::Dashed { .. } => "dart",
            Event::Tumbled { .. } => "tumble",
            Event::Swatted { .. } => "swat",
            Event::Quiet => "closer",
            Event::Mended => "mended",
            Event::Stomped { .. } => "stomp",
            Event::Wound { .. } => "growl",
            Event::Swiped { .. } => "swipe",
            Event::Hurt { .. } => "hurt",
            Event::Fell { .. } | Event::Beaten { .. } | Event::Flopped { .. } => "flop",
            Event::Clacked { .. } => "clack",
            Event::Tolled { .. } => "toll",
            Event::Rammed { .. } => "rammed",
            Event::Burst { .. } => "burst",
            Event::Dug { .. } => "dug",
            Event::Lashed { .. } => "lash",
            Event::Bubbled { .. } => "bubble",
            Event::Spouted { .. } => "spout",
            Event::Tossed { .. } => "dart",
            Event::Carted { .. } => "carted",
            Event::Floated { .. } => "plink",
            Event::Hauled { .. } => "news",
            Event::LakeFull => "news",
            Event::ThrownOut | Event::ClimbedDown => "gulp",
            Event::FloorCleared { .. } | Event::CrewHome { .. } => "news",
            Event::Clanged { .. } => "clang",
            Event::Squirted { .. } => "squirt",
            Event::Drilled { .. } => "drill",
            Event::Hooked { .. } => "set_down",
            Event::Patched { .. } => "oil",
            Event::Dented { .. } => "dent",
            Event::Conked { .. } => "conk",
            Event::Scooped { .. } => "found",
            Event::CrewSent { .. } | Event::CrewCalled => "crew_bell",
            Event::CrewTurns => "refused",
            Event::Bolted { .. } => "clank",
            Event::SetUp { .. } => "work",
            Event::Emptied { .. } => "found",
            Event::NewDay { .. } => "cockcrow",
            Event::Evening { .. } | Event::Post { .. } | Event::LentAHand { .. } => "news",
            Event::Joined { .. } | Event::Closer { .. } | Event::Unveiled => "closer",
            Event::Kept { .. } => "found",
            Event::Gave { taste, .. } => {
                if *taste == Taste::Loves {
                    "closer"
                } else {
                    "letter"
                }
            }
            Event::LetterRead { .. } => "letter",
            Event::StarFell { .. } => "star",
            Event::Hammer { .. } => "clank",
            Event::LabOpened | Event::ForgeOpened | Event::ChipsCame | Event::Built { .. } => {
                "news"
            }
            Event::MillUp | Event::Wheeled { .. } => "spin",
            Event::PlanetOpened { .. } => "closer",
            Event::CropsPaid { .. } => "plink",
            Event::HoseTaken { .. } => "take_up",
            Event::HoseDropped { .. } => "put_away",
            Event::PipeLaid { .. } => "squirt",
            Event::LampTaken { .. } => "take_up",
            Event::LampHung { .. } => "light_off",
            Event::LampStood { strolls: false, .. } => "light_on",
            Event::LampStood { strolls: true, .. } => "hup",
            Event::LampBought { .. } => "paid",
            Event::Lensed { .. } => "closer",
            Event::TookApart => "clank",
            Event::Fitted { .. } => "plink",
            Event::Greased { .. } => "oil",
            Event::FoundOut { .. } | Event::Spliced { .. } => "closer",
            Event::LensOpened => "gulp",
            Event::Caught { .. } => "slurp",
            Event::Spat => "ptoo",
            Event::Mixed { .. } => "plink",
            Event::SetOff { .. } => "hup",
            Event::Strolled { .. } => "crate",
            Event::Sang { note, .. } => match note {
                1 => "la_1",
                2 => "la_2",
                3 => "la_3",
                5 => "la_5",
                6 => "la_6",
                _ => "la_8",
            },
            Event::Drum { high, .. } => {
                if *high {
                    "drum_high"
                } else {
                    "drum_low"
                }
            }
            Event::Note { note, .. } => match note {
                1 => "note_1",
                2 => "note_2",
                3 => "note_3",
                4 => "note_4",
                5 => "note_5",
                6 => "note_6",
                7 => "note_7",
                _ => "note_8",
            },
        })
    }

    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        event
            .below()
            .or_else(|| event.clone().place().map(|(x, y)| (*x, *y)))
    }

    fn ear(&self, _seat: u32) -> Option<(f32, f32)> {
        let cam = match &self.den {
            Some(den) if !den.outside() => den.cam,
            _ => self.cam,
        };
        Some((cam.x, cam.y))
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        if self.scene == Scene::Farm && self.farmer.driving {
            // it putters where it stands, and picks up and slows down as its nose does; the plow in
            // the ground holds it back a little
            let run = self.tractor.run.clamp(0.0, 1.0);
            let load = if self.tractor.down { 0.94 } else { 1.0 };
            voices
                .play("engine")
                .level(ENGINE.0 + (ENGINE.1 - ENGINE.0) * run)
                .pitch((0.74 + 0.28 * run) * load);
        }
        if self.weld.as_ref().is_some_and(|w| w.on) {
            voices.play("torch").level(0.6);
        }
        if self.scene == Scene::Launch {
            let level = 1.0 - (self.scene_age as f32 / 600.0).min(0.9);
            voices.play("roar").level(level);
        }
    }

    /// The launcher's time played leaves out what only waits for a press: the title, the card
    /// after a launch, and the skybean's flower once it is open (A226 of the engine).
    fn in_play(&self, _seat: u32) -> bool {
        match self.scene {
            Scene::Title | Scene::End => false,
            Scene::Flower => self.scene_age <= bean::OPENS,
            _ => true,
        }
    }

    fn goals(&self, goals: &mut Goals) {
        self.lessons.goals(&lessons::every(), goals);
        goals.reach("cave_cleared", self.mine.cleared);
        goals.reach("cellar_cleared", self.mine.clear(1));
        goals.reach("bedroom_cleared", self.mine.clear(2));
        goals.reach("crew_sent", self.crew.trips > 0);
        goals.reach("cave_works_all", self.mine.works.iter().all(Work::runs));
        goals.reach("rocket_full", self.full());
        goals.reach("lab_open", self.lab.open);
        goals.reach("bench_open", self.forge.open);
        goals.reach("robot_built", self.forge.built > 0);
        goals.reach("quirk_caught", self.lab.caught.iter().any(|c| !c.is_none()));
        goals.reach("furrow_round", self.round > 0);
        goals.reach("bean_planted", self.bean.planted);
        goals.reach("bean_in_flower", self.in_flower());
        goals.reach("the_end", self.scene == Scene::End);
    }
}
