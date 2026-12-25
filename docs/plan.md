# The first playable

One tiny planet, about fifteen minutes, one question: is it fun to watch the robots take over?

## What is in it

- Two fields of eighteen tiles, and a long row of 32 that the tractor plows round the planet.
- Two crops, after two old pixel crops of the owner's own: gold melons and droopberries.
- One button does the chore at hand: plant, water, pick, fill the can, tip the basket. The other swaps the seed.
- A waterer, a picker, a planter and a hauler wake as the rocket fills. Each has one order.
- The word "then", once 150 crops are in the rocket: one more blank in each order, for where a robot goes on when its first place wants nothing.
- A big can, once a hundred crops are in the rocket: it waters twelve tiles, not six. The owner, playing, wanted one by the end.
- The weld: a clean one plows more tiles before the tractor cracks again.
- The rocket takes 120 of each crop. Launching it flies on to a second planet, and there ends the game.

## Choices that were left open, and what was taken

Each is easy to change.

| Question | Taken here | Where |
|---|---|---|
| How the planet wraps | as hexagons: over the top you come out half the map to the side | `wrap` in tuning.toml |
| What you work toward | filling the rocket | `goal` |
| Whether robots wear out | slowly: they get slower and never stop, and a press of A beside one oils it | `robot_life`, `wear_slows` |
| Fighting | none here; it comes later, in the mines | |
| A town | not in the first playable | |
| Crops ripe and left | drop a seed on the empty tile beside them | `reseed` |

## The second planet

Added after the owner played the first and found it fun. A mossy planet with a map of its own: the two fields lie on opposite sides of the rocket, each with a crate beside it and a pond of its own to walk to. It comes with the robots, their word and the big can brought along, and has two crops that ask for different orders:

- Bellvines drink as any crop does and grow back half way after a picking. After three pickings the vine is spent, so vines never fill every tile for good and leave no room for the other crop.
- Pinkroots never need water, grow slowly, and are planted again each time.

The rocket is as full as its scarcer crop, and orders matter more here than on the first planet, where "everyone in every field" already did as well as the best of 1200 sets of orders tried at random. Here a bot that has the planter lead with pinkroots is done in about eight minutes, or nine and a half if it rests a quarter of the time. One that rests as much and keeps its old orders until the game says there are enough bellvines takes about fifteen, and one that never listens about twenty eight.

Bellvines drop no seeds, unlike the other crops: when they did, they crowded the pinkroots out.

A waterer told "then" waters its two fields in turns, a canful each: one robot never gets a whole growing field wet enough to be done with it, so "once the first wants nothing" would never come.

The end card never begins a new game, since that would save over the farm: it flies on or goes back to the farm, and the menu's New game takes a slot of its own.

It takes 160 of each, and a big basket comes at 80 crops.

## Not in it

Building robots from parts, an "only when" on an order, a town.

## How long it takes

A bot that never hesitates fills the rocket in about ten minutes, one that rests a quarter of the time in about eleven, and by hand alone, without robots or tractor, in about fifteen. Once all four robots are awake they can fill it alone. No person's time is known yet.

## For later

- The mines, the owner's plan: not mined by hand. You clear out a cave, fighting yourself and with robots you have built, then set up extractors. The big clawed creature of the first prototype is an enemy there.
- The first prototype's tractor has a long swept hood and handlebars, and its farmer a yellow helmet with a dark visor: a second tractor and a second suit, perhaps.
- Crops for other planets, the owner's other old ones, two of which now grow on the second planet: a purple berry cluster, blue-tipped grass in green and in rust, a red stalk with lime fruit, a teal bulb with yellow shoots, and a pale leek with dark leaves.
