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
| A town | a street of five houses past the long row, whose people ask for favors | `src/asks.rs`, `src/town.rs` |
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

## The town

The owner asked for people to meet, quests, and houses and shops for them. He has not said who they are: the people, their names, their words, the favors, the pay and the prices are all proposals, and each is one line to change in `src/asks.rs`, `src/town.rs` or `tuning.toml`.

- It stands in the strip past the long row, which is a straight way round the planet over the top edge: he wanted towns in those ways.
- Dash, the mail snail, comes to the rocket when the first robot wakes, with four letters that lead you to town. Whoever goes there sooner can.
- A favor never blocks the rocket and never fails. What it asks for is a test on the farm, so one done before it was asked is thanked for at once.
- They lean on what the farm does already: crops from the basket, the weld, the furrow, a robot told to look after every field, oil, and a walk round the planet for what is lost.
- Pay is cogs, spent on five things at Burr's shop, which come along to the next planet. The street's flags go up for good once everyone has had pie, and Blip's berry grows in its pot.
- On the second planet there is only a mail stop, with Dash and Blip, three favors, and Burr's shelf to order from. Favors left open at home stay there: the launch says how many are open.
- Four houses are only to look at: nobody can go in. The market stall, the board and the pump do nothing either.

A bot that does every favor has nine of the eleven at home done in about six minutes. The last two wait for robots to wear and to haul, so it launches after about fourteen, where one that does none launches after nine and a half.

## Not in it

Building robots from parts, an "only when" on an order.

## How long it takes

A bot that never hesitates fills the rocket in about ten minutes, one that rests a quarter of the time in about eleven, and by hand alone, without robots or tractor, in about fifteen. Once all four robots are awake they can fill it alone. No person's time is known yet.

## For later

- The mines, the owner's plan: not mined by hand. You clear out a cave, fighting yourself and with robots you have built, then set up extractors. The big clawed creature of the first prototype is an enemy there.
- The first prototype's tractor has a long swept hood and handlebars, and its farmer a yellow helmet with a dark visor: a second tractor and a second suit, perhaps.
- A dry planet and a dark one, which the owner asked to have drawn. They are drawn in `src/lands.rs` and nobody can fly there yet. Everything about them but the dry, the dark and his crops is a proposal:

  | | Dry | Dark |
  |---|---|---|
  | Crops, three to a planet | tealbulb, rusttip, limestalk | cloudberry, bluetip, moonleek |
  | The rule it changes | no pond: a pump over one well, pipes to the head of each row, and a tower that stores | bluetips and moonleeks grow only by lamplight; cloudberries light themselves |
  | Its landmarks | a boat aground on a dried lake, a stone arch to walk under | a lighthouse whose light goes round, a pond with the moon in it |
  | What grows wild | cactuses, tumbleweeds | mushrooms as tall as trees, crystals |

  Before they are played on they want a pair of crops or room for three in the cargo (`Crop::PAIRS`), and a cheaper frame: at 1920x1080 the dry one draws in about 32 ms and the dark one in 37 on a machine where the farm takes 22.
- Crops for other planets, the owner's other old ones, two of which now grow on the second planet, and the other six drawn on the two above: a purple berry cluster, blue-tipped grass in green and in rust, a red stalk with lime fruit, a teal bulb with yellow shoots, and a pale leek with dark leaves.
