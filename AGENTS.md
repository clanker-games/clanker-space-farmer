# Space Farmer

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. You farm a tiny planet that wraps round, by hand at first, and wake four small robots that take orders written as sentences. `docs/plan.md` says what this first playable is for and what is still open.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine`, `serde` and, for a game with rigid bodies, the engine's `physics`, which the guide's "Rigid bodies" adds.

## The project

- The canvas is 1280×720 and fills the window, which draws it at up to 1920×1080 (`WINDOW_DRAW_MAX`). For that every draw command must be one that scales: `clear`, `rect`, `polygon`, `stroke`, `ellipse`, `round_rect`, `shape`, `text`. One sprite, layer or light drops the window back to 1280×720.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `tuning.toml` holds every number, each with a comment. `start` names the moment the game starts at (`src/scenarios.rs`): `title`, `farm`, `growing`, `robots`, `orders`, `tractor`, `weld`, `full`, `launch`, `end`, in town `town`, `talk`, `shop`, `notes`, `mail`, `flags`, `stall` and `board`, inside its houses `pies`, `tools`, `pan`, `post`, `boiler`, `melon` and `trunk`, at the cave `mouth` (outside it), `cave` (just in, the brute asleep) and `works` (cleared, its extractors half full), and on the second planet `landing`, `meadow`, `moss`, `hall` and `works2`. `sheet:NAME` draws a model sheet instead (`src/sheet.rs`).
- `src/lib.rs`: `World`, `Tuning`, `Event`, the scenes and which sound an event plays.
- `src/planet.rs`: the wrap (`Wrap::delta`, `norm`, `copies`), and where the fields, ponds, crates, rocks and trees are, one `Places` for each planet: ask `World::map()`. Never subtract two places by hand: the shortest way may lie over an edge.
- `src/farm.rs`: the tiles, the farmer's chores (`World::chore` is what A would do here), the tractor and the plow. `src/robots.rs`: how each robot reads its order. `src/orders.rs`: the orders as sentences with blanks. `src/panel.rs`: the page where they are filled in. `src/weld.rs`: the weld.
- `src/kept.rs`: what a save keeps. A new field of the farm that a player would miss goes in `Kept` too, with `#[serde(default)]` once a release is out.
- A crop's place in its planet's pair, `Crop::index`, is its place in the cargo, a basket and a crate. Loop over `World::crops()`, and ask `World::goal`, `can_room` and `basket_room`, not the tuning.
- The town, on the strip past the long row, over the top edge of the planet:
  - `src/asks.rs`: every favor as one `Card` in `CARDS`: who asks, their words, what it needs, what it pays. To add one, add a name to `Ask` at the end, to `Ask::ALL` and a card in the same place. A need is a test on the state (`Need`), so a favor done early counts, and none can be missed for good: keep it so. Hellos and small talk are there too. The player reads "favor", the code says `Ask`.
  - `src/town.rs`: who lives where (`homes`), the houses and what stands in the street (`HOUSES`, `PROPS`), what lies lost (`lost`), what the shop sells (`Good`), and the state of it all, `World::town`. Nobody in town draws from `World::rng`, so the farm grows the same with or without them.
  - `src/talk.rs`: the scenes `Talk`, `Shop` and `Notes`. Tests hold every line to the two lines its box has.
  - `src/rooms.rs`: the insides, one `Room` for each house in `ROOMS`, laid out in pixels of their own. `World::inside` is where the farmer is in one, while `farmer.pos` stays on the doorstep and the farm goes on. `World::room_chore` is what A does there. A page or a talk ends with `World::back`, which leads back into the room or out on the farm: never `go(Scene::Farm)`. `src/room_art.rs` draws them, some of what hangs there only once its favor is done.
  - `src/stall.rs`: the market stall's deals, and `World::choose`, which moves the choice on any page of places by arrows or mouse. `src/board.rs`: the odd jobs, one `Notice` for each `OddJob`; to add one, add both and what it counts in `count_job`. A job counts events and pays at once. `src/trunk.rs`: the overalls.
  - `src/folk_art.rs` and `src/town_art.rs` draw them: `sheet:folk` in motion, `sheet:folk2` the walks frame by frame, `sheet:town` the buildings.
  - The notebook opens with the game's one action, `{notes}`: Q, or Y on a gamepad.
- The cave, under the sleeping rock north of the rocket (`Places::cave`):
  - `src/den.rs`: the rules of a visit. `World::den` is the visit, gone once the farmer is out, and `World::mine` what lasts: cleared or not, each extractor's glass, the ore carried out. The brute's moves are one `match` in `step_foe`; every number is under `# The cave` in `tuning.toml`. Nothing here draws from `World::rng`, and the farm goes on above through `farm_goes_on`, so it grows the same with or without a visit.
  - `src/cave.rs`: a cave from a plan of letters, `DEN` and `HALL`, and its edge: `inside` and `keep_in` hold whoever walks in it. `src/den_view.rs` draws a visit, `src/cave_art.rs` its pieces.
  - The brute and the extractor are in `src/later_art.rs`: `sheet:mines`, `sheet:stomp` (his fight), `sheet:wrench` (the farmer's).
  - Robots do not fight yet, and extractors take no orders. `Den::foe` is one brute with one farmer to go for: robots in the cave would need a list of who is there.
- Decorations, what makes a farm the player's own:
  - `src/decor.rs`: every kind as one `Card` in `Piece::card`: its set, its pack and what that costs, the cells it covers, what it does. To add one, add a name to `Piece` at the end and to `Piece::ALL`, a card, and its drawing in `src/decor_art.rs`. `World::decor` holds what is put away (`store`), what stands about (`placed`) and how many there ever were (`got`): a check holds that the first two add up to the third, so nothing is ever lost. `World::fits` says where a piece may stand, and why not.
  - Pieces stand on cells of half a tile and none is solid: `World::hop` lifts whoever walks over a low one, only as it is drawn, and tall ones lean aside (`view::about`). No robot and no chore reads them, so a farm grows the same with or without them, which a test holds with random layouts. Keep it so.
  - `src/decorate.rs`: the scene `Decorate`, the glove and the tray. What the hand holds is still in the store until it is set down. The farm goes on meanwhile.
  - For the townsfolk: `World::pieces()` is every piece with the middle of its foot, `World::pieces_near(at, reach)` those about a place, the nearest first. `piece.card()` has its name, its set and in `touch` whether it is a `Use::Seat` or a `Use::Light`. `World::give_pieces(piece, n, events)` hands the farmer some as a gift, and the news tells of it.
  - `sheet:decor` draws a set, `goal` choosing which, and the starts `decorated` and `decorate` are a farm with a garden, without the hand and with it.
- `src/lessons.rs`: what the game asks of a new player, the engine's `Lessons`.
- Art, all code, no pictures: `src/pen.rs` is the rubber hose pen (ink round flat color, hoses, gloves, pie-cut eyes) and the palette; `farmer_art`, `robot_art`, `tractor_art`, `crop_art`, `place_art`, `weld_art` are the figures; `later_art` draws the second planet's bellvine and pinkroot, and what is ahead and not in the game yet: six more crops, which stand on the two planets of `lands.rs` (`sheet:later`, and `sheet:ahead` in motion); `cave.rs` draws the caves, in the dark or cleared with their lamps lit (`sheet:cave`, `sheet:cleared`, `sheet:hall`, the pieces in `sheet:caves`, the first sketch of a visit in `sheet:mine`); `lands.rs` and `lands_art.rs` are ahead: a dry planet and a dark one, each a whole map in its own `Plan` with a crop to a row, drawn but not in `MAPS` (`sheet:dry` and `sheet:dark` at play size, `sheet:dryfar` and `sheet:darkfar` their other side, `sheet:drylap` and `sheet:darklap` a walk right round, `sheet:drycrop` and `sheet:darkcrop` the crops up close, `sheet:lands` the pieces); `view.rs` puts the farm together, `hud.rs` what is over it, `launch.rs` the end. Idle poses change 12 times a second, as film did, and chores 24.
- `src/looks.rs` holds the timers that motion needs and the small things that fly (dust, clods, steam, stars). No rule reads them and they never draw from `World::rng`, so motion can change without changing how the game plays: after a change to motion, run a recorded script before and after and compare `events.jsonl`, which must be the same.
- A chore's motion is a few key poses given to `pen::keys`: a wind-up, the act, a follow-through. Judge it as frames side by side, with `cargo sim run --set start=sheet:farmer --frames 40 --shot end --window 1920x1080`; `sheet:cast` loops everything at once.
- `src/letters.rs` draws text as shapes from `src/glyphs.rs`, which `docs/glyphs.py` makes from two free fonts: never edit it by hand. `CREDITS.txt` has their license.
- `assets/sounds.toml`: every sound, with what it is of. No person has judged them yet.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. A game that turns its view with the mouse sets `Game::LOOK` instead, never both: the window holds the mouse, `input.look` is how far it moved in the step, there is no pointer, and scripts write a move as `~dx,dy`. The guide has the rest.
- A game in 3D, one whose `draw` opens a `d.scene(camera)`, sets `const GPU_SCENE: bool = true;` in its `impl Game` with its first scene, so the window draws it on the GPU, sharper and several times faster. A test in `tests/world.rs` fails without it. Put layers, lights and blends before the scene, since one after it sends the frame back to the CPU. `sim` and its screenshots are the CPU's either way, and F3 in the window says which drew. "Scenes" in the guide has the rest.
- Any other key, a letter say, and a gamepad's shoulders, triggers and right stick reach the game only as actions of its own, `Game::ACTIONS`: `Action::new("ult", "Ultimate").key(Bind::Q).pad(Bind::PadRB)`, read with `input.held(ULT)` and named in text as `{ult}`. The player rebinds them in the menu's `Controls`, so never write a key's name in the game's text where a mark names it. No mark names the arrows, the mouse or a gamepad's sticks: write those as words, `arrows` or `the left stick`. Scripts hold one by its name, `ult:10`. "Actions" in the guide has the rest.
- `tests/play.rs` plays the whole game with a bot (`tests/common/mod.rs`) and holds its length, and how much four robots bring in alone. `Bot::neighbor` does every favor too, in `tests/town.rs`, and `Bot::caves` clears each cave and works it, in `tests/cave.rs`. `RECORD=file cargo test --test insides a_day` writes a walk through every house, the stall and the board, for `--set start=town`. `RECORD=file cargo test --test play a_whole` writes the bot's buttons as a script for `cargo sim run --input`. `tests/world.rs` has one test for each rule.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it. While this repository is private its build minutes are paid for, so nothing builds on a push: only a `v*` tag or a run started by hand does.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture and `cargo sim sound --page` a page for the owner to hear and judge every sound on, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
