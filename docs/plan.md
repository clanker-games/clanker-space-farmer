# The first playable

One tiny planet, about fifteen minutes, one question: is it fun to watch the robots take over?

## What is in it

- Two fields of eighteen tiles, and a long row of 32 that the tractor plows round the planet.
- Two crops, after two old pixel crops of the owner's own: gold melons and droopberries.
- One button does the chore at hand: plant, water, pick, fill the can, tip the basket. The other swaps the seed.
- A waterer, a picker, a planter and a hauler wake as the rocket fills. Each has one order.
- The word "then", on the second planet: one more blank in each order, for where a robot goes on when its first place wants nothing.
- A big can, once 140 crops are in the rocket: it waters twelve tiles, not six. The owner, playing, wanted one by the end.
- The weld: a clean one plows more tiles before the tractor cracks again.
- The rocket takes 120 of each crop. Launching it lets you open another planet (see "Opening the planets").

## Choices that were left open, and what was taken

Each is easy to change.

| Question | Taken here | Where |
|---|---|---|
| How the planet wraps | as hexagons: over the top you come out half the map to the side | `wrap` in tuning.toml |
| What you work toward | filling the rocket | `goal` |
| Whether robots wear out | slowly: they get slower and never stop, and a press of A beside one oils it | `robot_life`, `wear_slows` |
| Fighting | in the cave only, by hand with a wrench, by a crew of robots you built, or both | `# The cave` in tuning.toml, `src/den.rs`, `src/hands.rs` |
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

It takes 160 of each. The robot bench opens here at 40 crops, and at 200 the robots learn the word "then".

## Five planets

The owner asked for larger planets later in the game, so that it takes longer to go round and the town is farther away, with a couple of neighbors on each planet and a main one that has more of the town, and for a home on each planet to decorate. He said that certain plants should grow only on certain planets, and that he wants to go back and forth. The names, sizes, crops of the large one, who lives where and every number are proposals.

| | Pebble | Cushion | Roundabout, the main one | Biscuit, the dry one | Nightcap, the dark one |
|---|---|---|---|---|---|
| Size in tiles | 32 by 28, as before | 48 by 42 | 80 by 70 | 64 by 56 | 56 by 49 |
| Once round sideways, on foot | 8.3 s | 12.6 s | 20.9 s | 16.8 s | 14.7 s |
| Crops that grow only there | gold melons, droopberries | bellvines, pinkroots | limestalks, cloudberries | tealbulbs, rusttips | bluetips, moonleeks |
| Who lives there | Burr with his shop, Gasket | Dash's mail stop | Crumb, Blip, Dash and the post, the market, the notice board | Gasket's second boiler, Dash's mail stop | Burr, who keeps the lighthouse, Dash's mail stop |

- From the rocket on Roundabout to the town is 11 seconds on foot along a road, and 5.4 on the tractor, which is quick on it.
- Filling a rocket the first time opens the star map, where the planets are seen from space and turn slowly, each farm a green patch that grows with what is planted. From then on the rocket flies to every planet that is open, back too, as often as you like, and nothing has to be full.
- A flight takes 40 crops along, and 20 more for each further rocket filled. What another planet wants shows on the map.
- A farm goes on while you are away, with the robots who stay on it (see "Farms that keep running").
- Tools, cogs, the biology table, the bench and the box of decorations fly along, and so does every robot that is not told to stay. Fields, stores, what stands on the farm and the home stay. Robots remember the orders they had on each planet.
- Limestalks bear two at a time and drink for two. Cloudberries grow twice as fast after dark.
- Several favors want a crop from elsewhere, and the market buys four of one for 8 cogs. A bot does all 34 favors in an hour and a quarter with eighteen flights.
- On the way there is something to find: a windmill, a sleeping robot, a lake with ducks, a kettle as large as a house, a wrecked rocket, stones that sing, and a ring of toadstools on Cushion.
- The home is a house under a hat with a bed and a chest. It is for decorating only: any piece can stand in it, with six papers and five floors to choose from, and each home keeps what is put there.
- Saves from before open with their farm as it was.

### Water by pipe

The owner asked for lots of automation and picked the dry planet as the next piece. It has no pond, so the thing to build there is the water. Everything else here is a proposal; the numbers are `hose`, `tower_holds`, `pump`, `wheels`, `bulb_keeps`, `tip_reseed` and `dry_goal` in `tuning.toml`.

- A pump over the one well fills a tower by itself. At the head of every row stands a tap, and one for each eight tiles of the long row.
- Take a hose off the reel by the tower, walk it to a tap and press the button: the hose snaps into a tidy pipe, and that row waters itself from then on. A pipe costs nothing but the walk.
- A hose is 15 tiles long. The far rows are reached from any tap that has water already, so the pipes grow row by row across the farm.
- The tower holds 80 waterings, and a full farm drinks more than the first pump lifts. Three larger wheels for 12, 24 and 40 cogs make it quicker, and the last keeps up with everything.
- Robots leave a piped row alone, so a waterer has the rest to see to, or can be given another job. Until there are pipes it fetches water at the well or the tower.
- Tealbulbs keep one watering two and a half times as long. Rusttips dry twice as fast, but creep along their row by themselves, which is what pipes are for.
- To see there: a stone arch, a dry lake with a boat that hopes, cactuses with faces, tumbleweeds. The Thirstday picnic is by the lake all the same.
- Five favors: a first row on the pipes, letters washed up round the lake, a mast of limestalks for the boat (it gets its sail), rusttips for Crumb's biscuits and tealbulbs for Burr's street pump.

### Farming by lamplight

The owner said that some plants should grow only on some planets, had the dark planet drawn early, and picked it to be played next. His are the dark and the two crops. The rest is a proposal, the name too; the numbers begin at `lamps` in `tuning.toml`.

- It is always night, and a crop grows only while light is on it. In the dark it sleeps: it doesn't grow, doesn't dry and is not lost, so a farm without lamps is slow and never punished.
- Four lamps hang in a rack by the rocket. Take one, carry it to a row, and either stand it there or send it strolling: it hops up and down along the row on its three legs, and lights less of it at a time but all of it in turn. A ring on the ground shows how far it would shine and stroll before you let go. Ten more lamps cost 4 to 10 cogs each.
- A lighthouse stands between the rocket and the street, and its light goes round every eleven seconds, over the second field. Three larger lenses, for 14, 26 and 42 cogs, light more at once.
- Bluetips grow only while they are lit, and nearly twice as fast under two lamps: lamps stood close together are for them. Moonleeks soak light up and grow on by it for twelve seconds, so the lighthouse alone or a strolling lamp keeps a whole row of them awake.
- Lit pieces of your own light crops too, so a garden of lanterns works, and a glowing crop off the biology table grows by its own light at half the pace. The farmer's hat has a lamp, which wakes whatever they stand by.
- Robots need nothing new. With the four lamps out they bring in 100 crops in five minutes, and 57 with none. A farm left behind keeps its lamps and its lighthouse going.
- Warm light is light to grow by. What glows teal, violet or orange is only pretty: mushrooms as tall as trees, crystals, small bell flowers.
- To see there: a pond with the moon in it, a lighthouse with a face, and a hill that went to sleep with its cap on.
- Six favors: a first lamp by a row, five bulbs that rolled off in the dark, a lamp sent for a stroll, cloudberries to light Dash's bag, moonleeks for a soup that puts Burr to sleep, and a mustache of bluetips for Blip.
- It draws in 31 ms at its fullest at 1920x1080 on a machine where Biscuit takes 26, and in 25 elsewhere on it. Drawn ahead, with less on it, it took 32 to 37. What costs is the height of each shape, so each light has two rings and not three, a leek two leaves to a stalk, and nothing has a rim of light.

### Fields of your own

The owner asked for larger farms on some planets, "like 200+ plants", with more robots, and for a tractor that is not held to one row. He agreed to the sizes, to a limit of robots for each farm and to plowing anywhere on the farm's own ground. The rest is a proposal: where the ground is, how it is marked, the flags, the prices and every number.

| | Pebble | Cushion | Biscuit | Nightcap | Roundabout |
|---|---|---|---|---|---|
| Plants before | 68 | 84 | 100 | 92 | 116 |
| Plants at most now | 68 | 84 | 200 | 200 | 300 |
| Robots at most | 12 | 12 | 18 | 18 | 24 |

- The ground that is yours is staked out with string round the two beds. Drive on it and hold A, and the plow turns over whatever grass you cross. A ghost of the tile shows what would be turned, or a cross with the reason: a path, a pond, a lamp, a piece you set down.
- Tiles lie in rows, a little apart, so that a farmer and robots can walk between them and no crop hides another. Whatever touches is one field. A field that touches nothing gets a flag of its own, in one of six colors, and robots know it by that.
- Soil that is empty can be raked back to grass, so nothing is laid out for good.
- Turning over all 184 tiles that Roundabout adds takes about 42 seconds of driving and five welds, or none with metal wheels.
- Robots count for the farm they work on. Before this twelve were shared by all five. The larger farms get more light out of each windmill, so nobody has to fly robots about to fill a field.
- The skybean's four lights shine on every farm, so with it grown each has room for four more robots than the table says.
- On Biscuit a field has a tap at its head and is watered by one pipe. On Nightcap the rack sells up to 14 lamps, 18 in all.
- With every tile planted and all the robots told, and the farmer idle, ten minutes bring in 96 crops a minute on Roundabout where it was 51, 59 on Biscuit where it was 32, and 77 on Nightcap where it was 28. Goals and prices are as they were, so a full farm fills its rocket in half the time. Whether that is too fast is for somebody to play.
- A farm that plows nothing plays as it did, to the step, and older saves open as they were.

### Farms that keep running

The owner picked this as the next piece, so that rocket routes always have something to carry: robots and pipes keep working on a farm you flew away from. Everything else here is a proposal.

- Every farm takes the same steps, near or far. A farm whose robots look after all of it brings in exactly as much with you gone as with you standing idle on it, to the crop, which a test holds on all five planets.
- Before the first flight from a farm a page asks who stays: up to come along, down to stay, or everybody at once in one press. It says which of the four jobs nobody sees to and what comes of that. After that the choice holds, and is changed from the star map.
- There are no new robots: the four that wake with a rocket and the built ones are shared out among the farms, and each built one takes a light of the farm it works on. Biscuit with its pipes needs the fewest.
- A robot who stays belongs to its farm. It is there when you come back, and stays again until you take it along.
- With nobody there to change orders, a robot sees to fields that nobody of its trade was told to, once its own want nothing. Otherwise four robots with a field each would stop within two minutes.
- They wear out while you are gone, so an oil can pays off, but they have oiled each other by the time you land. Nothing else waits for you but ripe crops, if nobody picks.
- A farm where nobody stayed still ripens, and drops its own seeds. Extractors fill their glasses.
- What wants the farmer waits: a full rocket is told of and is yours to launch, robots wake and boxes open when you are there, and a crew farms until you are back.
- Nobody is stranded: once a rocket has flown it flies from every planet, before the one there is full. Before this it did so only from a planet whose rocket had been filled.
- How each farm does shows over its planet on the star map and in a sign in the corner: what came in since you left, or in red what stops it. As you land the robots say what they brought in.

### Rockets on a route

The owner asked for "a simple automation system for the rocket ship so you can auto transfer between them", and picked it as the next piece. Everything else here is a proposal; the numbers are `pup_load`, `pup_flight` and `pup_until` in `tuning.toml`.

- The rocket has pups: small rockets of their own, so the big one is always there to fly, and nobody is ever stranded because it is out on an errand.
- One comes for each rocket filled, three in all, for nothing. The first is there after the first flight. They need no oil and no power.
- Each has one sentence with blanks, as the robots do: "Carry bellvines from Cushion to Roundabout, a full load at a time, until 80 are there." What it carries is either crop of the planet it loads on, both, or whatever the neighbors at the other end ask for.
- It is told what to do at the landing rings by the rocket, or from the star map, and stopped by one press. A pup that is stopped lands what it carries first.
- 20 crops a trip, 15 seconds a flight: about 37 crops a minute, a little more than four robots bring in.
- It loads from the store by the rocket and unloads into the store by the other. Without enough for a load it waits there, and with enough at the other end it stops until there is room.
- A route from a farm where robots stayed goes on for good, since they keep filling its store.
- Where each load is shows on the farm, in a sign in its corner, on the star map and on the page.

## The town

This is how the street began, on the first planet. Since there are more planets, Crumb, Blip and Dash live on Roundabout.

The owner asked for people to meet, quests, and houses and shops for them. He has not said who they are: the people, their names, their words, the favors, the pay and the prices are all proposals, and each is one line to change in `src/asks.rs`, `src/town.rs` or `tuning.toml`.

- It stands in the strip past the long row, which is a straight way round the planet over the top edge: he wanted towns in those ways.
- Dash, the mail snail, comes to the rocket when the first robot wakes, with four letters that lead you to town. Whoever goes there sooner can.
- A favor never blocks the rocket and never fails. What it asks for is a test on the farm, so one done before it was asked is thanked for at once.
- They lean on what the farm does already: crops from the basket, the weld, the furrow, a robot told to look after every field, oil, and a walk round the planet for what is lost.
- Pay is cogs, spent on five things at Burr's shop, which come along to the next planet. The street's flags go up for good once everyone has had pie, and Blip's berry grows in its pot.
- On Cushion there is only a mail stop, with Dash, three favors, and Burr's shelf to order from. Favors left open elsewhere stay open: the star map says what they want.
- The pump fills your can.

### Inside, the stall and the board

He asked to go inside the houses and for the stall and the board to work. What each is for is a proposal too, and its numbers are in `tuning.toml`. None is needed to fill the rocket, and the farm goes on while you are in.

| Where | What it does | What it costs |
|---|---|---|
| The pie shop | A pie, eaten warm: chores by hand are 1.6 times as quick for two minutes | two of each crop |
| Burr's workshop | A cracked pan to weld, for up to five cogs by how clean it is; his shelf is here too | a minute and a half until the next |
| The post office | Everything in your basket and both crates goes straight to the rocket | 1 cog |
| Gasket's boiler | A dial for every robot, and a lever that oils them all | 4 cogs |
| Blip's melon | Overalls in six colors, for looks | 8 cogs the first time |
| The market stall | Sells four of a crop for two cogs, or three for the crop wanted just now; swaps three of one for two of the other; a crate of two and two | 7 cogs for the crate |
| The notice board | Three of ten odd jobs at a time, one taken on at once, three to seven cogs each | |

The rooms remember: pies and jam stand on Auntie Crumb's shelves once she could bake them, Burr pins up the drawing he was mailed, and the marbles are back in their jar.

A bot that does every favor has nine of the eleven at home done in about six minutes. The last two wait for robots to wear and to haul, so it launches after about fourteen, where one that does none launches after nine and a half.

### The days

He asked for living neighbors, after asking what people like about Animal Crossing: neighbors who change over time, visit the farm and remember. How it is done is a proposal, words and names and all.

- A day is 200 seconds (`day` in `tuning.toml`) on the farm's own clock, and stands still while nobody plays. A clock tied to the real one was the other way: it would have made evenings something to miss, and a planet is filled in a quarter of an hour.
- Nothing is lost by staying away. Friendship only rises, letters and finds wait, and every evening comes round again.
- The week, each with an evening and a place kept for you:

| Day | The evening | What joining in brings |
|---|---|---|
| Bunday | Gasket tells a story; from the second week it is about you | a bun, which is half a warm pie |
| Tunesday | The band: a squeezebox and a barrel | |
| Weldsday | Burr builds his secret, a statue of the farmer, in six steps as the town gets to know you | |
| Thirstday | A picnic at the dark pond, or a birthday with cake: each has one, a week apart | a full can |
| Fryday | One long supper | a warm pie |
| Starday | Stars fall, and lie where they fell | star crumbs |
| Snoozeday | Nothing, on purpose. Once eight pieces worth a look stand on the farm, everybody comes over to it | a decoration or two, another each week |

- Friendship has four steps, at 4, 12, 24 and 38 points: the first talk of a day is 2, an evening 2, a present 1 to 5, a favor 3. Somebody who does it all has old friends in about six days, twenty minutes; the owner wants it far quicker than Stardew Valley. A neighbor visits the farm, a friend gives you something, a good friend helps when they drop by (a warm pie, a tighter weld, crates to the rocket, oil, water), and an old friend writes.
- Presents are eight odd finds, two or three of a morning, or a crop. Each neighbor loves two finds. What they were given stands on a shelf in their house.
- Whoever drops by looks at a decoration or two, of the set they like best, tries it and sits on it. Crumb likes the farmyard, Burr the cavern, Dash the fairground, Gasket the tinworks and Blip the stars. Good friends each send a piece by post, and somebody who only ever flies over writes about the lights.
- Two favors ask for a seat and for a lamp at the farm. The first box has both.
- They speak of what you did for three days after, each in their own way, and of each other. Over two weeks of talking to everybody daily, about one line in ten comes twice.
- Dash is wherever you are, the others visit by turns, and all of them come for the evening. Burr brings his secret along.

## The cave

The owner's plan for the mines: nothing is mined by hand. You clear out a cave, fighting the big clawed creature of the first prototype, then set up extractors. He asked for the walk in, a fight with a wrench, and the extractors, with the fight kept simple. How it plays, what losing costs and what the ore is for were not said: those below are proposals.

- The way in is the mouth of a sleeping rock north of the rocket. It shuts its teeth until the farmer has a wrench, which is kept from the first weld of the tractor.
- The farm goes on above, and its news waits until the brute is gone.
- Small ones come first, which the owner asked for after the cave was built. They come out of the holes in the walls, where eyes always were, in two lots: three crabs under pebbles, then two crabs and two bats. The second planet has four and five.
- A crab hunches down, snaps its claws and runs at you. Step aside and it lands on its back, where one hit is enough, against two on its feet. A bat rises, swoops through where you stood, and is dizzy after. One goes for you at a time.
- The brute sleeps through all of it. With the last of them gone your hearts come back, and the quiet wakes him. A lot that is gone stays gone, also when you are thrown out, so the way back to him is short.
- He follows, lifts an arm, and swipes at where you stood. Step back in time and his claws stick in the ground: for a moment every hit counts for two. Past half his hits he roars and is faster.
- The farmer takes five blows. After the last he throws you out of the cave. Nothing is lost, and he has all his strength again when you come back.
- Beaten, he sulks off down the passage, unhurt, and the lamps come on. He does not come back.
- Each heap of ore takes one extractor, three turns of the wrench to set up, for nothing. It fills a glass of ten and stops: come back and empty it by hand, or tell it something else (see "Orders for the extractors").
- What is carried out makes the robots better, once each: twelve shards and crops stay wet half as long again, twelve embers and robots walk a quarter faster, eight curls and they do their chores faster. That comes along to the second planet.
- The second planet has a smaller cave of its own, with three heaps of ore and a brute who takes a few more hits.

A careful bot is through with the small ones in about twenty seconds, and beats him in twenty more without a scratch. One that stands and swings loses just before he does. A whole visit, fight and extractors, takes about a minute and a half. With all three gifts, four robots alone bring in about 138 crops in five minutes, where they bring in 98 without.

## Orders for the extractors

The plan's own last open piece, which the owner picked. That they take a sentence as the robots do was in the plan. What can be told is a proposal, and so are the numbers, `slow_glass`, `slow_pull`, `aside_pull`, `balloon_load` and `balloon_flight` in `tuning.toml`.

- Press B beside an extractor, or turn to the second tab of the page with the robots' orders. The sentence begins as "Dig for what lies there, quickly, ten to a glass, and keep it for you", which is what they always did. One press tells all of them the same.
- It has three blanks:

| Blank | Choices | What for |
|---|---|---|
| what | what lies there; another ore that lies under this planet; whatever you're short of | An ore that doesn't lie there comes half as fast. Metal is still only under Nightcap. |
| how | quickly, ten to a glass; slowly, thirty to a glass | Slowly is half as fast, and goes on six times as long before it stops |
| who carries it | keep it for you (under Roundabout: leave it to the cart); send half up by balloon | A balloon takes ten from one glass at a time, once a minute for the whole cave. Five fall out on the way. |

- A machine shows what it was told: the tall glass, the balloon tied to it, and the color of what is in the glass. The balloon comes up over the rock on the farm.
- What is in a glass stays what it is. It begins with something else once the glass is empty.
- It all goes on while you are on another planet. What the balloon brought up waits by the rock, up to 60.

What it changes, over twenty minutes with every extractor of a cave told the same:

| | Told nothing | Told otherwise |
|---|---|---|
| Pebble, the farmer comes every five minutes | 600 ore | slowly: 1800 |
| Pebble, the farmer comes every minute | 3000 ore | slowly: 1785 |
| Pebble, nobody ever comes | none | by balloon: 95, and each ore's first gift after nine minutes |
| Nightcap, every five minutes | 200 metal | all of them dig metal: 320; slowly as well: 780 |
| Biscuit, every five minutes, until each ore has done all it does | 20 minutes | whatever you're short of: 15; slowly: 10 |
| Roundabout, only the cart | shards 150, embers 5, curls 233 | slowly: 115, 132 and 116, and all of it is done after a little over seven minutes |

- Quick or slow is the choice that matters most, and it goes by how often somebody comes.
- What to dig for hardly matters under Pebble and Cushion, where three floors have enough of everything. It does where an ore has a single heap, and for metal.
- A crew that fetches again and again brings home 72 ore in ten minutes and the farm 527 crops. With the balloon in its place it is 45 ore and 582 crops, since everybody farms. Sent by balloon, quick or slow makes no difference.
- Tall glasses bring in more cogs as well, since ore past what the gifts take is five to a cog: under Pebble, for a farmer who comes every five minutes, about three times as many. `slow_glass` is the number to turn down if that is too many.
- There is no "only when" here, and no chips: digging costs nothing, so an extractor that waits never brings in more.
- An extractor that was told nothing works as it did, to the step, and an old save opens as it was.

## Robots in the cave

The owner said caves are to be cleared both ways, by fighting himself and by sending in robots he built, and chose this as the next piece. Everything below is a proposal: the two deeper floors, the bell, what each part does there and every number (`# The floors below the cave` in tuning.toml).

- There is more to clear. Where the brute slept is a hole with a ladder: under each cave lies a cellar, and under that his bedroom. In the cellar live bats and shells, in three lots, each in a corner of its own. In the bedroom two lots of crabs come first, and then the brute, in front of his bed, with more hits in him. A floor stays clear, and so does every lot, whoever cleared it.
- A shell rolls at you, and no wrench gets through it. Step aside, and hit it while it lies there kicking.
- A bell by the mouth of the rock opens the crew's page. Up to four built robots go: the four that woke with the rocket stay on the farm. The crew has a sentence ("Clear out the cellar and come home once two of them are down"), and so has each robot: where it stands (goes in front, stays with the others, hangs back) and whom it sees to first, three choices for each tool.
- They walk there, wait for each other, fight, set up the extractors and walk home. It is all played out whether you go in after them, fight beside them or farm on, and a sign in the corner says how each is doing. Meanwhile their work on the farm waits: that is what a trip costs.
- What the parts are for down there:

  | Part | In the cave |
  |---|---|
  | Thimble, tin, barrel | 3, 4 and 6 hearts; a thimble is quick, and no blow stops a barrel at what it does |
  | Legs, wheel, spring, balloon | shake off blows; fast; over whatever runs at it and quick with its tool; out of reach of crabs and shells, and bats like it |
  | Spout | from far off: bats drop, a crab on the run slips, shells don't mind |
  | Gloves | the quickest, no use on a shell that is shut |
  | Seed drill | straight through shells, four hits for one while the brute's claws stick, and an extractor is up in no time |
  | Crate hooks | turn anybody over, hold his claws in the ground a while longer, and carry the most ore |
  | Oil can | gives hearts back, to you as well, and gets up whoever is down |

- When it goes badly nothing is lost. A robot out of hearts sits there seeing stars, and walks home with the rest when they have had enough. It wants oil. Call them home at any time by the bell. A crew that can do nothing to whoever is left turns round by itself.
- Once every floor is clear the same crew fetches ore, once or again and again: they farm in between and go when the glasses are worth the walk.
- Ore goes on being worth something: 40 shards, 40 embers or 30 curls do what the first dozen did, only more, and past that every five make a cog.
- By yourself you can still do all of it. More of them go for somebody at a time when there are more of you.

Played by the bot: a careful farmer alone clears each floor in under a minute and a half without being thrown out. One that only stands and swings never gets past the cellar alone, and does with a crew along. Out of 180 crews of four dealt at random, nine in ten clear a given floor by themselves; four waterers in balloons never do, and one robot alone seldom gets past him. No part is in all the best crews. A trip takes a minute to a minute and a half.

## The caves of Roundabout and Biscuit

The owner chose more caves as a next piece. What is in them was not said: everything here is a proposal, names and numbers too. Each is one large floor in place of three, and in each the place itself is the best weapon.

- **The old mine**, under Roundabout. A railway goes round a great rock in the middle, and the last cart on it never learned to stop. Its bell rings as it comes. Whoever is on the rails is bowled over: you, a robot, a crab.
- Diggers live there beside crabs, bats and shells: a pot for a helmet, a candle on it, and a heap of earth that goes where you go. Nothing gets at one under the floor. It comes up where you stood, and is stuck there for a moment.
- At the end of the platform sleeps the night porter, a mole in a cap, glasses and a waistcoat. He blows his whistle, goes under, and comes up below you. Step aside and he gropes for his glasses, where every hit counts for two. If he comes up on the rails, the cart does eight hits at once, and he lies there longer.
- Once it is cleared the cart is calm. It stops by each extractor, takes ten at a time and tips them into a bin by the rock, so nobody has to go down for the ore. It goes on while the farmer is on another planet, up to 60.
- **The wet cave**, under Biscuit. Seven spouts in its floor bubble for a second and then blow, each on a beat of its own. They toss you and robots about and do no harm. A robot with a spout has a full can after. Whoever lives there lands on the back.
- Young toads hop, crouch and jump at where you stood. Water is nothing to them.
- Madam Toad sits on the spring, in a bath cap and pearls. Her tongue comes for you, and sticks to the floor if you stepped aside. Every other time she leaps to where you stand, and lies there flat. Have her land on a spout as it bubbles, and that is eight hits.
- With her gone the spring runs free: Biscuit's tower gets two and a half waterings a second more, and within a minute the dry lake is full. The boat floats, and the can can be filled there.
- Each has a bell, so crews go in as they do elsewhere. The ore is the same three kinds and does the same.

Played by the bot: a careful farmer alone clears the mine in 58 seconds and the wet cave in 63 without being thrown out, a mixed crew of four alone in about 45. Of 180 crews dealt at random 97 in a hundred clear either. One who only stands and swings clears neither alone.

## The lamp works and metal

The owner said yes to a cave on Nightcap, "the last planet without one, with metal as a new ore for building robots and welding". What is in it and what metal does was not said: everything here is a proposal, names and numbers too.

- **The old lamp works**, one large floor. The lamps on every farm up there were made in it, until the furnace went out. Seven clockwork lamps still stand about. A swing of the wrench winds one up, robots do it too, and it burns for nine seconds.
- Young moths in pajamas swoop at you, but a lit lamp is more to them than anybody: they fly into the glass and lie there. Dust bunnies are blown apart by a wrench and come together again, unless lamplight falls on them or they missed you and lie flat.
- Mothilda, their aunt, sleeps by the cold furnace in her sleep mask and slippers, with her patchwork wings for a blanket. She comes down where you stand and lies open there for a moment. Every third time she beats her wings, which hurts nobody and blows the lamps out. A lamp lit near her draws her as well: that is eight hits at once.
- Cleared, the furnace burns and every lamp is lit. Three young moths move up to the farm with lights of their own and see to whichever crops one more light would help. On a farm with a crew at work that is about a third more in the store.
- **Metal**, five veins of it there and none elsewhere. It is not for the rocket and no favor asks for it, so nobody has to have it. The extractors go on digging, so there is always more.
- **Metal work**, at the robot bench. The second welding game is from the farmerViking notes, "cutting metal and joining it back": follow a chalk line all the way round with the flame, then weld the piece on along its foot. Beside the chalk or too slow counts against it. How clean both were is how well it fits, and a poor piece still does half.
- Robots take a belly (up to half as much again in it, and two more hearts in a cave), feet for their way to move (up to 30% faster) and a grip (up to 35% quicker at the job), eight metal each. Eight robots with all of it bring in a quarter more.
- The tractor takes wheels (up to 40% faster, and plowing never cracks it) and a seed hopper (the plow sows the seed in your hand along the long row), sixteen metal each.

Played by the bot: a careful farmer alone clears the works in about a minute without being thrown out, a mixed crew of four in under two. All of 180 crews dealt at random clear it, against 97 in a hundred for the caves of Roundabout and Biscuit. One who only stands and swings does not clear it alone.

## The skybean

The game's one big project, for whoever has been on all five planets. There was nothing after the fifth but more of the same, so this asks for all that the farmer has by then at once: crops of all five farms, robots, pups on their routes, a torch and the neighbors. Nothing else in the game waits for it, and a farm that never starts it plays as it did, to the step.

- Dash leaves a parcel with one bean, as big as a melon, on a plot on Roundabout. Planted, it grows five times. Each growth wants both crops of every farm: 200, 430, 480, 530 and 550 of them, 2190 in all. That is one table, `bean` in tuning.toml. It was 1710 until the farms grew, and a growth somebody had begun by then keeps its old numbers (`Bean::asks`).
- The farmer gives it all there is with one press. Robots with nothing to do carry armfuls from the store on their heads, also while the farmer is on another planet. A pup told to carry "whatever is asked for" brings Roundabout what the bean lacks. What a neighbor there wants for a favor is left in the store.
- Full, it needs an iron hoop to grow in, welded by the farmer or by a repair robot. A poor weld holds as well, with a plaster on it. Then it shoots up.
- Each growth has one of the neighbors to look after it, who stands by it, talks about it and has a present: Dash a fourth rocket pup, Gasket two lanterns that are light for two more robots, Burr pods so that every pup carries ten more, Blip two lanterns more, and Crumb the last one before it flowers.
- At the end it flowers up in space with everybody on its leaves, and every crop on every farm grows a quarter faster in its light. One seed flies off among the stars. It comes to rest, and swells up into the last planet, the next section.

How long it takes: about nine minutes for a player with large farms and many robots, nineteen for one who does only what is asked, and half an hour for a slow one with five robots, all of them code (see "The pace of it"). No person has played it.

## The last planet

The owner's idea: "we could add a final planet that you own the whole thing too then you can do whatevr you want anywhere". He agreed to the skybean opening it. The rest here is a proposal.

- It is a ball of plain cloth stitched together out of 56 patches, with pins for trees, lost buttons for ponds, and reels, shears, a thimble and a pincushion as large as houses. From space a needle goes round it on its thread. It has a home, a forge, the biology table, a market cart and a mailbox, and no cave, no neighbor's house and no favor that waits there. Whoever knows the farmer well drops by, as elsewhere.
- Nothing is staked out and no bed is made. The plow goes nearly anywhere: about three times as much open ground as the farm holds, on every patch. It holds 480 plants, in up to twelve fields with a flag each, and 28 robots, as many as Roundabout. With all five windmills and the skybean's lights there is light for 24 of parts, beside the four that wake by themselves. The crates, the landing ring and the like stand where they stand.
- All ten crops grow there, any of them on any patch. The seed button opens a tray with all of them in it.
- What it looks like is the farmer's doing, and that is the reason to be there. When ten more of one planet's crops than of the others' have been picked on a patch, it takes on that planet's ground, with what stands and grows on it. The first time, that ground is the farmer's to keep, and the sewing machine lays it on any patch, or plain cloth. What was laid by hand stays, and any patch can be told to stay as it is.
- A crop grows 1.15 times as fast on its own planet's ground. That is little on purpose, so nobody has to sort their fields by it. Nothing there is asked for, runs out or goes wrong, and a mixed patch simply stays as it is.
- The farmer names it: one of sixteen names, by the machine.
- The light of the flower still makes crops grow a quarter faster on every farm, this one too, so it is a present and not the price of the planet. A save in which the skybean flowered before there was a planet sees the flower open once more and gets it.

Frames, as `sim --time` has them on a cloud machine with four cores at 1920x1080. "Bands" is the engine's branch that draws on all cores.

| Farm | plain engine | with bands |
|---|---|---|
| Roundabout, 300 plants and 24 robots | 37 to 43 ms | 14 to 15 ms |
| The last planet after some weeks, 152 plants | 39 to 40 ms | 15 to 17 ms |
| The last planet full, 480 plants laid as close about the rocket as they go, 28 robots, 23 decorations | 63 to 66 ms | 23 to 24 ms |

Between 240 and 480 plants it is the same to a millisecond or two, since no more fit on a screen: how close they lie decides, not how many there are. So 480 is what the ground and 28 robots are good for, and not where drawing stops it.

## Opening the planets

The owner wanted the planets to open one by one, with "a price to opening them on top of requirements so you can go "out of order" but you might have to save up longer", and of two ways to read that picked "Price every planet". The numbers and what brings the cogs are a proposal; they are `planets_ask`, `planet_prices` and `crops_a_cog` in `tuning.toml`.

- Each rocket filled lets the farmer open one planet, whichever they like, and it costs cogs: 35 for the next one on the star map (Cushion, Roundabout, Biscuit, Nightcap), 55 for the one after it, then 75 and 95. A far one comes nearer, and gets cheaper, as those before it open.
- Farming brings the cogs. As long as a planet is closed, every ten crops that go into the rocket where the farmer is bring one, by hand or by robot. Filling a rocket is worth 24 to 40 that way, about what the next planet costs, and favors, the market and the caves bring more. Once every planet is open the crops bring none, for there is nothing left to save up for.
- What is open stays open, and flying back and forth costs nothing.
- Nobody can get stuck: either an open planet has a rocket that was never filled, or one was filled and any farm brings the cogs that are missing.
- On the star map a closed planet lies in the dark with a sleeping padlock on it and its price over it. Its card says what grows there, whether there is a full rocket for it, how many cogs are missing and what brings them. The card on the farm says the same in a line. Opening a planet never sends the rocket off by the same press.
- A neighbor asks for a crop from another planet only once that planet is open.
- A save from before this keeps every planet it could fly to.

What it does to the pace, as the players made of code have it (see "The pace of it"). The middle of five games each, in minutes: with all planets open after the first rocket, as it was; with a price on every planet and nothing for crops; and as it is now.

| Player | All open | Price only | Now | The skybean's parcel comes, before and now |
|---|---|---|---|---|
| straight | 71 | 85 | 73 | 51, 54 |
| curious | 83 | 109 | 88 | 74, 76 |
| slow | 106 | 128 | 113 | 78, 80 |
| hopper, flies on as soon as it can | 65 | | 82 | 16, 49 |
| skipper, does everything and saves up for the farthest planet each time | | | 100 | 82 |
| payer, does everything and buys nothing else until all are open | | | 94 | 76 |

- **A price alone was a drag.** Whoever only farms has 3 to 26 cogs in a whole game, so they stood at the market to sell crops, for up to a quarter of an hour at a stretch. With cogs for crops they hardly stop: the straight player needs 73 minutes and never stands still for longer than five and a half.
- **Going out of turn takes saving up, and is no shortcut.** The skipper has the 95 for Nightcap after 30 minutes where the curious player is off to Cushion after 21, and is done twelve minutes later than that player in the end.
- **Robots, lamps and wheels are not much cheaper for it.** Crops bring the curious player about 200 cogs in a game, and the four planets take 140 of them. It ends with 31 robots built where it was 23, but most of that comes from the longer game, in which it does more favors.
- The longest stretch with nothing new is 8, 7 and 14 minutes for the straight, the curious and the slow player, where it was 9, 8 and 12 with all planets open.
- Cogs for no more crops than fill the rocket were tried too, so that a large farm would not earn more. It made the slow player wait longer and changed nothing for the curious one.

The other way to read the owner's words is still there, as `planets_ask = "rocket_or_cogs"`: each rocket filled opens the next planet for nothing, and cogs open any of them without a rocket. With 40, 70, 100 and 130 cogs and nothing for crops the game is as long as it was (70, 83 and 106 minutes), and whoever skips ahead takes 80.

## The biology table

The owner asked for a "biology" table to modify crops, and that some quests could have it as an option. Everything else here is a proposal; the numbers are at the end of `tuning.toml`.

- A box stands by the rocket and opens on the third planet you farm, at 120 crops: by then the player knows what a plain crop does. The table comes along on every flight.
- A crop can have two quirks at a time out of six. Changing them is free, nothing planted is lost by it, and no crop is ever worse off. What grows keeps the quirks it was planted with, and so does what it seeds.

| Quirk | What it does in the field | What it does in a pie | Where it comes from |
|---|---|---|---|
| Big | a pick counts for two, each stage takes 1.4 times as long | lasts longer | there from the start |
| Hasty | grows 1.7 times as fast | quicker gloves still | there from the start |
| Thrifty | one watering lasts three times as long | the can does not run dry | a stone or a button |
| Glowing | a lamp at night, and grows dry then | the farmer glows | a crumb or a feather |
| Singing | robots within earshot work 1.35 times as fast | all robots do | a shell or a spring |
| Strolling | climbs out and walks to the nearest crate | a quicker step | a sock or a ticket |

- By hand: the first time a crop gets a quirk, a drop goes under the lens and three of the right germs have to be sucked up with a dropper. A wrong one is spat out, and it cannot fail. After that it is a press on the table's page. The four that are not there from the start are found by trying odd things from the pocket, two finds for each.
- The seed in hand goes plain melon, quirky melon, plain berry, quirky berry. A planter's order can name quirky seed, a picker's and a hauler's "only what is plain", so the quirky ones can be kept for whoever wants them.
- The rocket takes quirky crops as any other. The market stall has a row for three of the quirk everybody talks of, for 6 cogs.
- Another way through seven favors, never the only one: four big droopberries for the jam, six glowing crops for the street's pie, a strolling droopberry for Blip's friend, strolled crops count three for Gasket's feet, a glowing crop for the light Blip wants; on the second planet three big pinkroots for the soup and two singing bellvines for the bells. They stand in `INSTEAD` in `src/asks.rs`. One new favor, "Something weird", wants a single crop with any quirk.

Four robots alone, in eight minutes: 117 plain melons, 168 big ones, 171 hasty, 262 both. A farm that never opens the table plays exactly as it did.

## Robots from parts

The owner chose "robots from parts": pick a body, a way to move and a tool, and weld them together. Everything else here is a proposal; the numbers are under "Robots built from parts" in `tuning.toml`.

- A box stands past the tractor and opens on the second planet you farm, at 40 crops. In it are parts for three robots. After that a part costs 2 to 5 cogs, so cogs from favors, the stall and the board turn into robots.
- A robot is three parts, and each is good for something else:

| Part | What it changes |
|---|---|
| Thimble | small and quick; waters 4 tiles, carries 4 crops, sows 1 tile at a time |
| Tin | a bit of everything: 9, 9 and 2 |
| Barrel | big and slow: 20, 20 and 3 |
| Hose legs | the same pace everywhere, and 1.7 times as long between oilings |
| Wheel | fast on open ground, slow in the beds |
| Spring | slow on its way, quick at its job |
| Balloon | straight over everything and fast, slow at its job |
| Spout, gloves, seed drill, crate hooks | the four jobs there were |
| Oil can | a new one: it oils the other robots |
| Torch | the repair robot, below |

- No mix is the best everywhere. A barrel on a wheel hauls the most from the near crate, one on a balloon does as well from the far one, a thimble on a spring plants every field fastest, and a tin on legs waters best where the pond is a walk away. `tests/parts.rs` holds that, over fifteen places to work; `write_the_table` prints it.
- What keeps the farm from filling up with robots is power: each needs one light. A small planet has three, and up to five windmills on the bench's roof give one more each, for 10 cogs and up; the larger ones have more, see "Fields of your own". The four robots that wake with the rocket need none and are as they were.
- The weld is the tractor's, half as long. Nothing is paid before it holds, and whoever walks away has lost nothing. How clean it is says how long the robot goes between two oilings: half of what the first four do, or up to 1.6 times it. A poor weld wears a plaster.
- Taken apart, a robot's parts lie in the drawers again and its load goes to a crate. Color and name are for the eye alone.
- Its order is a sentence like everybody's. The page now shows four robots at a time. The oil can's reads "Oil whoever squeaks, the most worn first".
- Songs, embers, curls, grease, Gasket's lever and the odd jobs count for built robots as they do for the rest. The bench and all of them come along to the next planet.
- A farm that never builds one plays exactly as it did, and an older save opens with its robots and their orders as they were. A decoration that stood where the bench now is goes back in its box.

## The repair robot

The owner said "Build both" to "a repair robot: it takes over the kinds of weld you've already done well, so repairs get automated too". How is a proposal, and so are names, prices and numbers; they are under "The repair robot" in `tuning.toml`.

- Little breaks in this game. Only the tractor cracks, only when it plows, about once a planet, and never on metal wheels. A robot's seam, a piece of metal and Burr's pans are welded and then hold for good, well or badly. Nothing was made to break more often. The robot has work because it also betters what was welded badly, builds what you leave to it, and earns cogs.
- **A torch** is the thirteenth part at the robot bench, for 5 cogs. Any body and any way to move takes it, and it needs a light like every robot. On its back is a gas bottle, and its mask comes down when it welds.
- **It learns from you.** There are three kinds of weld: a crack or a pan, a robot's seam, and metal. It does a kind once you have done one at least 70 in a hundred clean, and then as cleanly as your best ever. Do a better one and it does better too. An older save goes by the best robot, tractor and metal piece on the farm.
- **What it does**, in this order: the tractor's crack; what you left to it at the bench; robots with a poorer seam than your best, and metal that fits worse; Burr's cracked pans. A robot holds still while it is welded.
- **You can leave it a weld.** The bench and the metal page say who welds, you or it by name. Pick it, and the parts lie in a tray until it has put them together. That is paid at once and comes back if the torch goes. Cutting metal is left to it as well.
- **Its order** is a sentence: "Weld whatever needs it, and the tractor once it cracks", or before it cracks, or only the tractor, the robots or the pans. Chips and second orders work as for everybody.
- **Pans.** With nothing else to weld it mends pans that the post brings from Burr, one every 75 seconds, for up to 2 cogs. His own at the workshop pays up to 5 and is still yours. On a farm you left, up to 30 cogs wait for you.
- In a cave it stands in front and singes. Of 180 crews dealt at random on nine floors, those with a torch do about as well as the rest.
- **What it is worth**, over fifteen minutes with nobody there: about 24 cogs on every farm. Where robots were welded poorly and nobody oils, 3 to 9 in a hundred more crops, since good seams last longer between two oilings; elsewhere no more crops than without. Another picker for the same light brings in more on some planets. So it is there for repairs and cogs, not for the harvest.
- The first welds stay yours, all of them: it does nothing it was not shown. You may always be quicker and weld the tractor yourself while it is on its way.
- A farm without one plays as it did, to the step, and an old save opens as it was.

## Smarter orders

The owner liked how Slime Rancher's drones are told what to do, asked for some choices that are shared and some that one machine has for itself, and picked this as the next piece: a second order, and rules such as "only when the crate is half empty". Everything else here is a proposal; the numbers are `chips_at`, `chips` and `chip_prices` in `tuning.toml`.

- Robots already knew the word "then": a second place for the same job. That stays as it was and is free.
- A chip goes into one robot. It is fitted on the page with the orders, in one of two sockets beside the robot's picture, in one press.
  - **A maybe chip** adds "only when" to its sentence.
  - **An also chip** adds a second sentence, "Otherwise, ...", for when the first wants nothing. A waterer is never done with a growing field, so its second begins "With the next can, ..." and it takes the two in turns.
- The box comes on the fourth planet you farm, with 140 crops in its rocket. Two maybe chips and one also chip lie in it. After that they cost 3 and 6 cogs. A robot taken apart gives its chips back, and they fly along with whoever has them.
- What a robot can be told to wait for:

| "Only when" | Who | What for |
|---|---|---|
| it is needed | everybody | no rule, as before |
| the red or the blue crate is half empty, or half full | all but the oiler | pick for a crate that is running low, or empty the one that is filling up |
| the rocket is short of a crop | all but the oiler | keep both crops level |
| it is dark, or light | everybody, but not on Nightcap | plant cloudberries for the night |
| you are away, or here | everybody | a robot that leaves the farm to you and takes over when you fly |
| the tower is half empty, or half full | the waterer, on Biscuit | leave the water to the pipes |
| the ground is bone dry | the waterer | fewer trips to the pond |
| ten are ripe | the picker | fewer walks, and time for ripe crops to seed |
| ten tiles are bare | the planter | sow a field in one go |
| somebody can hardly walk | the oiler | save the oil |

- The first order always goes first. A picker told pinkroots first and bellvines otherwise leaves the vines while a root is ripe, unless a rule holds it back.
- A rule holds back what a robot begins. A job begun is ended, and what it carries is delivered first. While it waits it says for what.
- What the old orders could not say: "Plant pinkroots in every field, only when the rocket is short of pinkroots. Otherwise, plant bellvines in every field." Four robots with nobody there, for sixteen minutes, with the planter told one crop and then told this:

| | One order | A rule and a second order |
|---|---|---|
| Pebble | 198 gold melons, 20 droopberries | 110 and 108 |
| Cushion | 261 bellvines, 28 pinkroots | 169 and 150 |
| Roundabout | 212 limestalks, 19 cloudberries | 112 and 117 |
| Biscuit | 355 tealbulbs, 13 rusttips | 162 and 174 |
| Nightcap | 170 bluetips, 27 moonleeks | 95 and 95 |

- A rocket is as full as its scarcer crop. By that, the one sentence did better than the best of 160 sets of old orders dealt at random on each planet. Out of a thousand on Cushion the best had 157 of its scarcer crop, against 150.
- A farm whose robots have no chip plays as it did, to the step, and an old save opens as it was.

## A field that can be read

The first art test left a list of four things that were hard to see. Two were about crops that are not in the game, and robots have kept apart and worn coats of their own for a while. What was still true, and what else was found with every crop on every tile of the five planets:

- A robot that crosses a bed right before a ripe crop, or naps there, is drawn behind it. Crops lean out past the head of one that stands a little farther down. Two that nap in one place are drawn a little apart.
- Fruit that is not ripe is duller than its own color: bellvines, pinkroots, tealbulbs and moonleeks had looked the same, ripe or not, but for a small pair of eyes. Eyes are larger, and both stalks of a moonleek have them. Pinkroots show a bit of root from the first leaf on.
- On Nightcap ripe crops are less dim where no lamp shines, lamps by a row bow under the leaves, and mushrooms before a row are small ones.
- The sign by Cushion's cave stands on its other side, and Roundabout's windmill behind the long row, where it had hidden four tiles.

But for the windmill's place all of it is only how the farm is drawn, in `src/clear.rs` and the crops' own drawings: farms bring in the same, to the step.

## Decorations

The owner asked for decorations. What they are, how they are earned and what they cost was left open: all of this is a proposal, and the numbers are on the cards in `src/decor.rs`.

- E, or the right shoulder of a gamepad, opens a tray of six sets and gives you a glove to place with, by keys or by mouse. Pieces can be turned, painted in one of five colors, moved and put away, and nothing placed is ever lost. Fences and paths join up, and are laid in a run with the button held. Flags are strung between two poles that stand near.
- The farm goes on while you decorate. No piece is solid: the farmer and the robots hop over low ones and tall ones lean out of the way, so nobody can be walled in, and the farm brings in the same with or without them.
- A piece can stand anywhere but in a bed or a pond, before a door, the rocket's hopper, a crate or the cave, or where the tractor waits.
- A first box comes free after 80 crops: six pickets, six pieces of paving, two flower boxes, a bench and a lantern.

| Set | Pieces | Paid with |
|---|---|---|
| Farmyard | pickets, gate, paving, flower box, bench, lantern, barrow, straw friend | 2 to 8 cogs |
| Stargazer | star fence, night path, moon lamp, moon seat, telescope, comet fountain, little planets, star bowl | 3 to 18 cogs |
| Tinworks | pipe fence, cog plates, lamp head, tin flower, kettle stove, gramophone, spring stool, garden bot | 3 to 12 cogs |
| Cavern | stone teeth, glowing path, shard lamp, ember bowl, glow caps, curly spring, geode seat, crystal gong | 3 to 8 bits of ore |
| Fairground | ribbon fence, dance floor, flag poles, tea table, balloons, popcorn cart, strong hammer, crop carousel | 3 to 20 cogs |
| Keepsakes | golden plow, the street's pie, Old Grump, robot vane, Blip's kite, little rocket | earned: the furrow round the planet, every favor on the street, a cleared cave, four robots at work, Blip's ask, the second planet |

Most of them do something when touched, each with its own sound, and one can sit on four of them. Ore spent on the cavern set is counted apart, so the robots keep what the ore gave them. When the rocket flies, what is in the box comes along and what stands on the farm stays.

One planet holds 300 pieces, and one screen as many as can be drawn in good time.

## How long it takes

A bot that never hesitates fills the rocket in about ten minutes, one that rests a quarter of the time in about eleven, and by hand alone, without robots or tractor, in about fifteen. Once all four robots are awake they can fill it alone. No person's time is known yet.

## The pace of it

What good looks like, written down before anything was changed. It is a proposal, and the owner's to change:

- An hour and a quarter to two hours from the first field to the last planet, for whoever does what the game asks next.
- Each planet is a chapter of ten to fifteen minutes, and brings something that was not there before.
- The first planet teaches the farm, the four robots, the tractor and the cave, and leaves the rest for later. Never more than two or three new things to learn at a time.
- No ten minutes on a planet without anything new.
- Each growth of the skybean takes longer than the one before, and all of it a quarter to half an hour.

Four players made of code (six by now, the other two are in "Opening the planets") go through the whole game by its buttons (`tests/common/whole.rs`), and `tests/pacing.rs` times them. None of them is a person. They know where everything is, take no wrong turn, plan their orders well and never get bored. What is slow about people is put in by hand: how much of the time their hands rest, how long they read a page the first time, how soon they look at their orders again. So the minutes are good for telling one stage from another and before from after, and a person will take longer.

| Player | What they do | Before | After |
|---|---|---|---|
| straight | what the game asks for next, half of the ground plowed, three robots built | 61 min | 71 min |
| curious | everything: favors, caves, the table, all the ground, robots as there is light | 89 min | 83 min |
| slow | hands that rest half of the time, orders looked at every four minutes, one robot built | 92 min | 106 min |
| hopper | flies on as soon as it can, and fills only the first rocket before the bean | 54 min | 65 min |

The middle of five games each. By stage, before and after, in minutes:

| | Pebble | Cushion | Roundabout | Biscuit | Nightcap | the skybean |
|---|---|---|---|---|---|---|
| straight | 9.3, 10.8 | 6.8, 8.2 | 10.0, 10.0 | 10.2, 10.7 | 12.1, 12.6 | 11.9, 19.3 |
| curious | 25.5, 21.6 | 14.1, 14.0 | 17.6, 13.5 | 10.5, 9.7 | 13.8, 12.7 | 6.6, 8.5 |
| slow | 15.0, 16.8 | 8.8, 11.4 | 14.8, 16.3 | 13.3, 15.2 | 18.2, 18.5 | 19.7, 26.1 |

What stood out, and what was done:

- **Pebble taught nearly everything.** Thirteen to sixteen new things came there, up to nine of them within three minutes; now it is nine or ten, and at most five. The robot bench and the word "then" now wait for the second planet, the biology table for the third, the chips for the fourth and the big basket for the fifth, and the four robots wake a little farther apart. What comes when is a pair of numbers in tuning.toml: on which planet of the farmer's, in the order they are found, and at how many crops in its rocket.
- **After that came long stretches with nothing new.** The longest was 12 minutes for the straight player, 13 for the curious one and 17 for the slow one; now it is 9, 8 and 12. The same change fills most of them, and the star map now points at the next planet nobody has been on, Cushion before Roundabout, so the largest farm, the town and fields of one's own no longer come at once.
- **The skybean was over before it had begun.** Its first three growths together took two to six minutes, since the stores of five filled rockets held nearly all of it. It asks for 2190 crops, not 1710, and more evenly. A busy farm is still done with it in under nine minutes, less than what good looks like. Raising it further hardly changed that, and made it a drag for the slow player, whose last growth went past twenty minutes.

What did not stand out: farms of 200 plants do not fill a rocket twice as fast for these players. With four to seven robots it is hands that are short, not ground, so the goals are as they were.

Left as they are, for the owner to choose:

- One full rocket opened all five planets, so whoever flew straight on had the skybean after a quarter of an hour. Since then they open one by one: see "Opening the planets".
- A slow player still has stretches of about ten minutes with nothing new on Biscuit and Nightcap, and one of about fourteen while the skybean grows for the last time.

## The time played

The owner, on 2026-12-30, of every game in the launcher: "can we show time played for each game? i don't want just how long it was opened, because if i pause a game or i am in the menu, it should not count that as play time", and "Do the rest". The engine counts it (its A226) and leaves out what it draws, the menu and its title screen. `Game::in_play` leaves out what here only waits for a press: this game's own title, the card after a launch, and the skybean's flower once it is open. Every page of the farm, the star map, a talk, a letter and the launch itself are play.

## The menu

The owner picked the packet of seeds from two mockups on 2026-12-31. `src/menu.rs` draws it with the game's own letters and crops. Not seen in a real window yet.

## For later

- More of the mines: deeper floors, or caves whose rock has a trick of its own.
- The first prototype's tractor has a long swept hood and handlebars, and its farmer a yellow helmet with a dark visor: a second tractor and a second suit, perhaps.
- Crops for other planets, the owner's other old ones, all of which now grow on Cushion, Roundabout, Biscuit and Nightcap: a purple berry cluster, blue-tipped grass in green and in rust, a red stalk with lime fruit, a teal bulb with yellow shoots, and a pale leek with dark leaves.
