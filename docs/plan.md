# The first playable

One tiny planet, about fifteen minutes, one question: is it fun to watch the robots take over?

## What is in it

- Two fields of eighteen tiles, and a long row of 32 that the tractor plows round the planet.
- Two crops, after two old pixel crops of the owner's own: gold melons and droopberries.
- One button does the chore at hand: plant, water, pick, fill the can, tip the basket. The other swaps the seed.
- A waterer, a picker, a planter and a hauler wake as the rocket fills. Each has one order.
- A big can, once a hundred crops are in the rocket: it waters twelve tiles, not six. The owner, playing, wanted one by the end.
- The weld: a clean one plows more tiles before the tractor cracks again.
- The rocket takes 120 of each crop. Launching it ends the game.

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

## Not in it

Saving (it is one sitting), building robots from parts, a second order or an "only when" on an order, a town, a second planet.

## How long it takes

A bot that never hesitates fills the rocket in about ten minutes, one that rests a quarter of the time in about eleven, and by hand alone, without robots or tractor, in about fifteen. Once all four robots are awake they can fill it alone. No person's time is known yet.

## For later

- The mines, the owner's plan: not mined by hand. You clear out a cave, fighting yourself and with robots you have built, then set up extractors. The big clawed creature of the first prototype is an enemy there.
- The first prototype's tractor has a long swept hood and handlebars, and its farmer a yellow helmet with a dark visor: a second tractor and a second suit, perhaps.
- Crops for other planets, the other eight of the owner's old ones: a blue-flowered vine on a pole, a leafy bush with a pink root, a purple berry cluster, blue-tipped grass in green and in rust, a red stalk with lime fruit, a teal bulb with yellow shoots, and a pale leek with dark leaves.
