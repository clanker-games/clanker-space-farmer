//! What the townsfolk ask of the farmer: each ask, its words, what it needs and what it pays.
//! An ask is a test on the state of the farm, so one done before it was asked is done at once,
//! and none can be missed for good.

use crate::World;
use crate::decor::Use;
use crate::folk_art::Who;
use crate::lab::Quirk;
use crate::orders::EVERY;
use crate::planet::YOURS;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    MailRound,
    FirstPie,
    Jam,
    StreetPie,
    Seam,
    Furrow,
    EveryField,
    Oil,
    FeetUp,
    Marbles,
    Friend,
    Soup,
    Postcards,
    Bells,
    Seat,
    Light,
    Weird,
    // what one planet wants of another
    OldSoup,
    Doorbell,
    NightLight,
    Glue,
    LimePie,
    Chimes,
    // the dry planet, and what others want of it
    Hose,
    Bottles,
    Mast,
    Biscuits,
    Washers,
    // the dark planet, and what others want of it
    Lamp,
    Bulbs,
    Stroll,
    Bedlight,
    MoonSoup,
    Mustache,
}

/// How many asks there are.
pub const ASKS: usize = 34;

/// What an ask waits for.
pub enum Need {
    /// Crops: how many of each of the two of `Card::pair`. What grows here comes out of the
    /// basket, a basketful at a time, and what only grows elsewhere out of the store by the
    /// rocket, as many as there are.
    Crops([u32; 2]),
    /// A letter to everybody who stayed in the old street.
    Letters,
    /// This many things lost somewhere on the planet.
    Finds(u32),
    /// Something that is so.
    So(fn(&World) -> bool),
    /// This many more of what is counted than when it was asked.
    More(fn(&World) -> u32, u32),
    /// So many crops from the basket with any quirk at all.
    Quirky(u32),
}

/// Another way through an ask, for whoever uses the biology table: quirky crops from the
/// basket in place of all it needs, or something that `Card::need` counts already.
pub struct Instead {
    pub quirk: Quirk,
    /// One of the planet's two crops, or either.
    pub crop: Option<usize>,
    /// How many, 0 if nothing is handed over.
    pub n: u32,
    /// Cogs on top of the pay.
    pub more: u32,
    /// What the notebook adds, and what they say of it.
    pub todo: &'static str,
    pub hint: &'static str,
    pub thanks: &'static [&'static str],
}

/// An ask as it is written.
pub struct Card {
    pub who: Who,
    /// Where it is asked, and which planet's crops it wants if it wants any.
    pub planet: u32,
    pub pair: u32,
    /// The ask of the same one's that comes before it.
    pub after: Option<Ask>,
    /// Whether it can be asked yet.
    pub opens: fn(&World) -> bool,
    pub need: Need,
    /// Cogs.
    pub pay: u32,
    /// Its name in the notebook, and what is written there until it is done.
    pub title: &'static str,
    pub todo: &'static str,
    /// A few words for the corner of the screen.
    pub short: &'static str,
    pub offer: &'static [&'static str],
    pub remind: &'static str,
    pub thanks: &'static [&'static str],
}

fn always(_: &World) -> bool {
    true
}

impl Ask {
    pub const ALL: [Ask; ASKS] = [
        Ask::MailRound,
        Ask::FirstPie,
        Ask::Jam,
        Ask::StreetPie,
        Ask::Seam,
        Ask::Furrow,
        Ask::EveryField,
        Ask::Oil,
        Ask::FeetUp,
        Ask::Marbles,
        Ask::Friend,
        Ask::Soup,
        Ask::Postcards,
        Ask::Bells,
        Ask::Seat,
        Ask::Light,
        Ask::Weird,
        Ask::OldSoup,
        Ask::Doorbell,
        Ask::NightLight,
        Ask::Glue,
        Ask::LimePie,
        Ask::Chimes,
        Ask::Hose,
        Ask::Bottles,
        Ask::Mast,
        Ask::Biscuits,
        Ask::Washers,
        Ask::Lamp,
        Ask::Bulbs,
        Ask::Stroll,
        Ask::Bedlight,
        Ask::MoonSoup,
        Ask::Mustache,
    ];

    pub fn card(self) -> &'static Card {
        &CARDS[self as usize]
    }

    /// Whether it can be asked yet: what is to be flown in from elsewhere waits until the planet it
    /// grows on is open.
    pub(crate) fn is_due(self, w: &World) -> bool {
        let card = self.card();
        (card.opens)(w) && (card.pair == card.planet || w.is_open(card.pair))
    }

    /// The other way through it, if there is one.
    pub fn instead(self) -> Option<&'static Instead> {
        INSTEAD.iter().find(|i| i.0 == self).map(|i| &i.1)
    }

    /// Which crop that has to be, by its place in `Crop`: one of the two where who asks lives.
    pub(crate) fn instead_of(self) -> Option<usize> {
        let one = self.instead()?.crop?;
        Some(crate::Crop::pair(self.card().planet)[one] as usize)
    }

    /// How many of each of the planet's crops it wants, if it wants crops.
    pub fn wants(self) -> Option<[u32; 2]> {
        match self.card().need {
            Need::Crops(want) => Some(want),
            _ => None,
        }
    }
}

/// In the order of `Ask::ALL`.
static CARDS: [Card; ASKS] = [
    Card {
        who: Who::Dash,
        planet: 0,
        pair: 0,
        after: None,
        opens: |w| !w.robots.is_empty(),
        need: Need::Letters,
        pay: 15,
        title: "The mail round",
        todo: "Bring Burr and Gasket their letters.",
        short: "Letters for town",
        offer: &[
            "Two letters today, and town is SO far for somebody with one foot.",
            "One for Burr, one for Gasket. Could you? It's just past the long row.",
        ],
        remind: "Town is straight down, past the long row. Look for the giant toolbox!",
        thanks: &["Both already? I was still putting my cap on!"],
    },
    Card {
        who: Who::Crumb,
        planet: 2,
        pair: 0,
        after: None,
        opens: always,
        need: Need::Crops([4, 0]),
        pay: 10,
        title: "A first pie",
        todo: "Fly four gold melons over from Pebble.",
        short: "Melons for Crumb",
        offer: &[
            "My oven's hot and my shelf is bare, and not a gold melon grows on this planet!",
            "They only take to the sand on Pebble. Could you bring me four in that rocket?",
        ],
        remind: "Four gold melons off Pebble, dear. Fly them over, and I'll do the rest.",
        thanks: &["Oh, they're looking right at me! Well. In they go."],
    },
    Card {
        who: Who::Crumb,
        planet: 2,
        pair: 0,
        after: Some(Ask::FirstPie),
        opens: always,
        need: Need::Crops([0, 8]),
        pay: 12,
        title: "Droopberry jam",
        todo: "Fly eight droopberries over from Pebble.",
        short: "Berries for Crumb",
        offer: &["That pie was gone by noon! Next is droopberry jam. Eight berries fill the pot."],
        remind: "Eight droopberries off Pebble. Don't let them talk you out of it.",
        thanks: &["They do pout so. It makes the jam sweeter."],
    },
    Card {
        who: Who::Crumb,
        planet: 2,
        pair: 0,
        after: Some(Ask::Jam),
        opens: always,
        need: Need::Crops([8, 8]),
        pay: 20,
        title: "The street pie",
        todo: "Fly over eight melons and eight droopberries.",
        short: "The street pie",
        offer: &[
            "I've had an idea the size of a planet. One pie for the whole street!",
            "It takes eight melons and eight droopberries. Two flights are fine, dear.",
        ],
        remind: "Eight melons and eight droopberries off Pebble, for the street pie.",
        thanks: &[
            "Would you look at that! It barely fits through the door.",
            "Flags up, everyone! There's pie!",
        ],
    },
    Card {
        who: Who::Burr,
        planet: 0,
        pair: 0,
        after: None,
        opens: always,
        need: Need::So(|w| w.tractor.welds > 0),
        pay: 10,
        title: "A good strong seam",
        todo: "Weld the cracked tractor.",
        short: "Weld the tractor",
        offer: &[
            "That tractor by your rocket is cracked clean through. It hurts to look at.",
            "Weld it shut, and I'll pay you for the practice.",
        ],
        remind: "Go steady on that crack. Too quick leaves gaps, too slow burns through.",
        thanks: &["I heard that weld from here. Good strong seam."],
    },
    Card {
        who: Who::Burr,
        planet: 0,
        pair: 0,
        after: Some(Ask::Seam),
        opens: always,
        need: Need::So(|w| w.round > 0),
        pay: 12,
        title: "The long way round",
        todo: "Plow the long row until it meets itself.",
        short: "Plow all round",
        offer: &[
            "This planet's so small that a straight furrow meets its own tail.",
            "Plow one all the way round for me. I want to see it close.",
        ],
        remind: "Keep to the dashed line and don't turn. It comes back to you.",
        thanks: &["Round and shut, like a good ring. You earned this."],
    },
    Card {
        who: Who::Gasket,
        planet: 0,
        pair: 0,
        after: None,
        opens: |w| {
            w.robots
                .iter()
                .any(|r| r.kind != crate::robot_art::Kind::Hauler)
        },
        need: Need::So(|w| {
            w.robots.iter().any(|r| {
                r.kind != crate::robot_art::Kind::Hauler
                    && r.ordered
                    && r.orders().any(|o| o.field == EVERY)
            })
        }),
        pay: 10,
        title: "An old robot's trick",
        todo: "Tell one robot to look after every field.",
        short: "A robot for every field",
        offer: &[
            "Here's an old robot's trick. A robot with one small field gets bored.",
            "Tell one of yours to look after every field, and watch it perk up.",
        ],
        remind: "Open the orders, and give one robot every field.",
        thanks: &["See it go! I was that quick once. Downhill."],
    },
    Card {
        who: Who::Gasket,
        planet: 0,
        pair: 0,
        after: Some(Ask::EveryField),
        opens: |w| !w.robots.is_empty(),
        need: Need::More(|w| w.town.oiled, 2),
        pay: 10,
        title: "Quiet as soup",
        todo: "Oil two worn robots.",
        short: "Oil worn robots",
        offer: &[
            "Your robots have a squeak in them. I can hear it through the floor.",
            "Oil two of them, once they start to puff.",
        ],
        remind: "Stand by a robot that puffs, and oil it. Two will do.",
        thanks: &["Quiet as soup. They'll remember you for that."],
    },
    Card {
        who: Who::Gasket,
        planet: 0,
        pair: 0,
        after: Some(Ask::Oil),
        opens: |w| !w.robots.is_empty() && w.everybody().count() >= 4,
        // whoever walks in by themselves saves everybody the trouble, three times over
        need: Need::More(|w| w.by_robots + w.lab.strolled * 3, 40),
        pay: 14,
        title: "Put your feet up",
        todo: "Let the robots bring forty crops to the rocket.",
        short: "Robots bring crops",
        offer: &[
            "Now for the hard part. Put your feet up.",
            "Let your robots bring forty crops to the rocket. You just watch.",
        ],
        remind: "No helping! Well. A little helping.",
        thanks: &["Forty! And you only fidgeted the whole time. You're learning."],
    },
    Card {
        who: Who::Blip,
        planet: 2,
        pair: 2,
        after: None,
        opens: always,
        need: Need::Finds(5),
        pay: 12,
        title: "Lost marbles",
        todo: "Find Blip's five marbles, by the big things to see.",
        short: "Blip's marbles",
        offer: &[
            "I was rolling my marbles, and they rolled ALL over the planet!",
            "There were five. They like BIG things! Look by the BIG things!",
        ],
        remind: "By the windmill, and the sleeping robot, and the kettle, and TWO MORE!",
        thanks: &["My marbles! One of them has been to SPACE! We're all in space!"],
    },
    Card {
        who: Who::Blip,
        planet: 2,
        pair: 0,
        after: Some(Ask::Marbles),
        opens: always,
        need: Need::Crops([0, 1]),
        pay: 8,
        title: "A friend with eyes",
        todo: "Fly one droopberry over, for Blip to keep.",
        short: "A berry for Blip",
        offer: &["I want a friend with eyes. Can I have one droopberry? To keep?"],
        remind: "Just one droopberry, from Pebble. A nice one. With a good face.",
        thanks: &[
            "I'm calling it Professor Plum. It's going in my pot,",
            "and NOBODY is allowed to eat it.",
        ],
    },
    Card {
        who: Who::Dash,
        planet: 1,
        pair: 1,
        after: None,
        opens: always,
        need: Need::Crops([0, 6]),
        pay: 14,
        title: "Soup by mail",
        todo: "Bring Dash six pinkroots.",
        short: "Roots for Dash",
        offer: &[
            "Auntie Crumb wrote! She wants pinkroots, for a soup nobody has tried.",
            "Six of them. I'll carry them home myself, so she'll have them by winter.",
        ],
        remind: "Six pinkroots for Auntie Crumb, please.",
        thanks: &["Six, and they're heavy! The soup is on its way. Slowly."],
    },
    Card {
        who: Who::Dash,
        planet: 1,
        pair: 1,
        after: Some(Ask::Soup),
        opens: always,
        need: Need::Finds(4),
        pay: 12,
        title: "Four postcards",
        todo: "Find the four postcards that blew away.",
        short: "Lost postcards",
        offer: &[
            "My bag came open on the way down, and four postcards went over the side.",
            "They'll be lying about in the moss. Could you look?",
        ],
        remind: "Four postcards, somewhere in the moss. They look like letters, but happier.",
        thanks: &["Every one! This one is of your farm. You're the small dot."],
    },
    Card {
        who: Who::Blip,
        planet: 1,
        pair: 1,
        after: None,
        opens: always,
        need: Need::Crops([6, 0]),
        pay: 10,
        title: "Ding ding ding",
        todo: "Bring Blip six bellvines.",
        short: "Bells for Blip",
        offer: &["These flowers go DING if you have enough of them! I need six bellvines."],
        remind: "Six bellvines! For the dinging!",
        thanks: &["Ding! Ding ding! Okay, it's mostly me saying ding."],
    },
    Card {
        who: Who::Gasket,
        planet: 0,
        pair: 0,
        after: None,
        opens: |w| w.decor.begun,
        need: Need::So(|w| has_out(w, Use::Seat)),
        pay: 12,
        title: "Somewhere to sit",
        todo: "Set out something to sit on at your farm.",
        short: "A seat at the farm",
        offer: &[
            "I'd walk out to your farm oftener, if there were something to sit on at the end of it.",
            "It needn't be much. I've sat on a bucket. I was very happy with that bucket.",
        ],
        remind: "Anything with a flat bit. There may be a bench in that box of yours.",
        thanks: &["A seat! With a view! Don't wait up for me."],
    },
    Card {
        who: Who::Blip,
        planet: 2,
        pair: 2,
        after: None,
        opens: |w| w.decor.begun,
        need: Need::So(|w| has_out(w, Use::Light) || glows(w)),
        pay: 12,
        title: "A light for Blip",
        todo: "Set out a lamp at your farm, and leave it lit.",
        short: "A lamp at the farm",
        offer: &[
            "At night I look out of my melon, and I can't see your farm! It goes AWAY!",
            "Can you put a LIGHT on it? Then I'll know it's still THERE!",
        ],
        remind: "Any light! A little one! I've got REALLY good eye!",
        thanks: &["I SAW it! From my BED! I said good night to it, and it SHONE!"],
    },
    Card {
        who: Who::Blip,
        planet: 2,
        pair: 2,
        after: None,
        opens: |w| w.lab.open,
        need: Need::Quirky(1),
        pay: 15,
        title: "Something weird",
        todo: "Bring Blip a quirky crop, any kind.",
        short: "A quirky crop",
        offer: &[
            "Is it TRUE you have a table that makes crops WEIRD? With a MICROSCOPE?",
            "Can I have a weird one? Any weird! You pick the weird!",
        ],
        remind: "One weird one, please! From the table! It can be a LITTLE weird!",
        thanks: &[
            "It's SO weird! It's PERFECT! I'm going to show EVERYBODY!",
            "Auntie Crumb says it's just different. I said THAT'S WHAT I SAID.",
        ],
    },
    Card {
        who: Who::Gasket,
        planet: 0,
        pair: 1,
        after: None,
        opens: |w| w.flown != 0,
        need: Need::Crops([0, 5]),
        pay: 18,
        title: "Soup like it was",
        todo: "Fly five pinkroots over from Cushion.",
        short: "Pinkroots for Gasket",
        offer: &[
            "When I was new, the crew cooked pinkroot soup. I only ever got the smell.",
            "They grow on Cushion, in the moss. Five would make a pot. I'd like the smell again.",
        ],
        remind: "Five pinkroots off Cushion. No hurry. I've waited sixty years.",
        thanks: &["There it is. That's the smell. I'll just sit here with it a while."],
    },
    Card {
        who: Who::Burr,
        planet: 0,
        pair: 1,
        after: None,
        opens: |w| w.flown != 0,
        need: Need::Crops([4, 0]),
        pay: 16,
        title: "A bell for the shop",
        todo: "Fly four bellvines over from Cushion.",
        short: "Bellvines for Burr",
        offer: &[
            "Street's quiet now. Half of it moved up. I never hear a customer come in.",
            "Those bellvines on Cushion ring, don't they? Four over the door would do it.",
        ],
        remind: "Four bellvines, off Cushion. For over the door.",
        thanks: &["Ding. Hm. Good and loud. Go out and come in again."],
    },
    Card {
        who: Who::Blip,
        planet: 1,
        pair: 2,
        after: None,
        opens: |w| w.flown != 0,
        need: Need::Crops([0, 4]),
        pay: 16,
        title: "A light under the bed",
        todo: "Fly four cloudberries over from Roundabout.",
        short: "Cloudberries for Blip",
        offer: &[
            "It's SO dark in the moss! I need something that GLOWS under my bed!",
            "Cloudberries glow! They grow at HOME, on Roundabout! Can I have four?",
        ],
        remind: "Four cloudberries, from Roundabout! So the dark can see ME!",
        thanks: &["They GLOW! Now the dark is scared of ME! Good night! It's not night yet!"],
    },
    Card {
        who: Who::Dash,
        planet: 1,
        pair: 0,
        after: Some(Ask::Postcards),
        opens: |w| w.flown != 0,
        need: Need::Crops([0, 6]),
        pay: 16,
        title: "Stamps that stick",
        todo: "Fly six droopberries over from Pebble.",
        short: "Droopberries for Dash",
        offer: &[
            "The moss gets into the glue, and every stamp falls off by noon!",
            "Droopberry juice holds anything. Could you fly six over from Pebble?",
        ],
        remind: "Six droopberries from Pebble. I'm holding this one on with my foot.",
        thanks: &["It sticks! It really sticks! It's stuck to me! Never mind!"],
    },
    Card {
        who: Who::Crumb,
        planet: 2,
        pair: 2,
        after: Some(Ask::FirstPie),
        opens: always,
        need: Need::Crops([8, 0]),
        pay: 14,
        title: "Something sharp",
        todo: "Bring Auntie Crumb eight limestalks.",
        short: "Limes for Crumb",
        offer: &["Sweet, sweet, sweet! This town needs something sharp. Eight limestalks, dear?"],
        remind: "Eight limestalks out of your own field, dear. The sharper the better.",
        thanks: &["Oh! My whole face went in! Burr will ask for seconds, you'll see."],
    },
    Card {
        who: Who::Dash,
        planet: 2,
        pair: 1,
        after: None,
        opens: always,
        need: Need::Crops([5, 0]),
        pay: 16,
        title: "Bells for the post",
        todo: "Fly five bellvines over from Cushion.",
        short: "Bellvines for Dash",
        offer: &[
            "It's a big town now, and nobody hears me coming! By design, but still.",
            "Bellvines ring, over on Cushion. Five on my bag, and they'd know it's the mail!",
        ],
        remind: "Five bellvines from Cushion. Then I'll be the LOUDEST snail on the route.",
        thanks: &["Ding ding! Mail! Oh, that's GRAND. I've startled myself twice."],
    },
    Card {
        who: Who::Gasket,
        planet: 3,
        pair: 3,
        after: None,
        opens: always,
        need: Need::So(|w| !w.water.works.laid.is_empty()),
        pay: 12,
        title: "A row that drinks",
        todo: "Walk the hose from the tower to a row's tap.",
        short: "Hose to a row",
        offer: &[
            "I carried water for sixty years. Look at these knees. Don't, actually.",
            "There's a hose on the reel by the tower. Walk it to a row, and that row drinks by itself.",
        ],
        remind: "Hose off the reel, end on the tap by the row. Then never again.",
        thanks: &["Hear it gurgle? Best sound there is. After quiet."],
    },
    Card {
        who: Who::Dash,
        planet: 3,
        pair: 3,
        after: None,
        opens: always,
        need: Need::Finds(4),
        pay: 14,
        title: "Letters by lake",
        todo: "Find four letters that washed up round the lake.",
        short: "Washed up letters",
        offer: &[
            "Four letters came in by lake, once! Then the lake went, and they didn't.",
            "They're sixty years late. That's not me! That's before me! Could you look for them?",
        ],
        remind: "Four letters, round the lake. One of them got as far as the street!",
        thanks: &["This one says \"send water\". I'll put it right at the top of the bag!"],
    },
    Card {
        who: Who::Gasket,
        planet: 3,
        pair: 2,
        after: Some(Ask::Hose),
        opens: |w| w.flown != 0,
        need: Need::Crops([4, 0]),
        pay: 16,
        title: "A mast for the boat",
        todo: "Fly four limestalks over from Roundabout.",
        short: "Limestalks for Gasket",
        offer: &[
            "That boat in the lake lost its mast. A boat likes to have something to look up at.",
            "Limestalks grow tall and straight, over on Roundabout. Four tied together would do it.",
        ],
        remind: "Four limestalks off Roundabout. The boat's in no hurry. Nor am I.",
        thanks: &["There. Ready to sail. It isn't going anywhere. But look at its face."],
    },
    Card {
        who: Who::Crumb,
        planet: 2,
        pair: 3,
        after: Some(Ask::FirstPie),
        opens: |w| w.flown != 0,
        need: Need::Crops([0, 6]),
        pay: 18,
        title: "A proper biscuit",
        todo: "Fly six rusttips over from Biscuit.",
        short: "Rusttips for Crumb",
        offer: &[
            "There's a planet called Biscuit, and not one biscuit on it. I can't sleep, dear.",
            "Rusttips grind into lovely flour. Fly me six, and I'll put it right.",
        ],
        remind: "Six rusttips off Biscuit. They creep, so mind your ankles.",
        thanks: &["There. Biscuits. The first one goes to the planet. It's only fair."],
    },
    Card {
        who: Who::Burr,
        planet: 0,
        pair: 3,
        after: Some(Ask::Doorbell),
        opens: |w| w.flown != 0,
        need: Need::Crops([4, 0]),
        pay: 16,
        title: "The street pump",
        todo: "Fly four tealbulbs over from Biscuit.",
        short: "Tealbulbs for Burr",
        offer: &[
            "Street pump squeaks. Oil's no good in it. Folk drink from that.",
            "Tealbulbs stay wet for weeks. Four off Biscuit, cut thin, would keep it quiet.",
        ],
        remind: "Four tealbulbs, off Biscuit. For the pump.",
        thanks: &["Quiet. Hm. Drips teal. I'll allow it."],
    },
    Card {
        who: Who::Burr,
        planet: 4,
        pair: 4,
        after: None,
        opens: always,
        need: Need::So(|w| w.by_lamplight() >= 4),
        pay: 12,
        title: "Something to grow by",
        todo: "Stand a lamp so that four crops are in its light.",
        short: "Lamp by a row",
        offer: &[
            "Lamps on that rack are mine. Made four. Nobody's got a use for them.",
            "Stand one by a row that's planted. I want to see a crop get up.",
        ],
        remind: "Lamp off the rack. Stand it by a row with something in it.",
        thanks: &["Look at that. Got up and stretched. Hm. Good lamp."],
    },
    Card {
        who: Who::Burr,
        planet: 4,
        pair: 4,
        after: Some(Ask::Lamp),
        opens: always,
        need: Need::Finds(5),
        pay: 14,
        title: "Five spare bulbs",
        todo: "Find the five bulbs that rolled off in the dark.",
        short: "Burr's bulbs",
        offer: &[
            "Dropped a box of bulbs. In the dark. Heard five of them roll.",
            "They blink now and then. That's how you'll know.",
        ],
        remind: "Five bulbs. They blink. One went a good long way.",
        thanks: &["Five. Not a scratch. I'd been walking very carefully."],
    },
    Card {
        who: Who::Burr,
        planet: 4,
        pair: 4,
        after: Some(Ask::Lamp),
        opens: always,
        need: Need::So(|w| w.night.works.lamps.iter().any(|l| l.strolls)),
        pay: 12,
        title: "A lamp with legs",
        todo: "Take a lamp, and send it strolling along a row.",
        short: "A strolling lamp",
        offer: &[
            "Gave those lamps three legs each. Know why? So they'd stand.",
            "Turns out they walk. Send one along a row. Let's see how far it gets.",
        ],
        remind: "Take a lamp and send it off. It comes back. They all come back.",
        thanks: &["Up and down. Up and down. Better worker than most."],
    },
    Card {
        who: Who::Dash,
        planet: 4,
        pair: 2,
        after: None,
        opens: |w| w.flown != 0,
        need: Need::Crops([0, 4]),
        pay: 18,
        title: "A light for the bag",
        todo: "Fly four cloudberries over from Roundabout.",
        short: "Cloudberries for Dash",
        offer: &[
            "I can't read one address in here! I've been delivering by SMELL!",
            "Cloudberries glow, over on Roundabout. Four in my bag, and I'm a lantern!",
        ],
        remind: "Four cloudberries from Roundabout! Somebody just got Gasket's catalog!",
        thanks: &["I can SEE! Oh. Oh no. I've been past this mushroom nine times."],
    },
    Card {
        who: Who::Crumb,
        planet: 2,
        pair: 4,
        after: Some(Ask::FirstPie),
        opens: |w| w.flown != 0,
        need: Need::Crops([0, 6]),
        pay: 20,
        title: "Moon soup",
        todo: "Fly six moonleeks over from Nightcap.",
        short: "Moonleeks for Crumb",
        offer: &[
            "Half this town can't sleep, dear, and the other half can't get up.",
            "Moonleeks off Nightcap would see to the first half. Six make a proper soup.",
        ],
        remind: "Six moonleeks off Nightcap. They only grow where a lamp goes by.",
        thanks: &["One spoonful, and Burr sat down. BURR. I shall make it again on Snoozeday."],
    },
    Card {
        who: Who::Blip,
        planet: 2,
        pair: 4,
        after: Some(Ask::Marbles),
        opens: |w| w.flown != 0,
        need: Need::Crops([4, 0]),
        pay: 18,
        title: "A mustache for Blip",
        todo: "Fly four bluetips over from Nightcap.",
        short: "Bluetips for Blip",
        offer: &[
            "I'm growing a MUSTACHE! It's not going WELL! I need a BLUE one!",
            "Bluetips are the RIGHT SHAPE! They're on the SLEEPY planet! I need FOUR!",
        ],
        remind: "Four bluetips! From Nightcap! Two for me and two for SPARE!",
        thanks: &["How do I LOOK? I look like a CAPTAIN! Hello! I'm CAPTAIN GOOD MORNING!"],
    },
];

/// Asks that quirky crops are another way through. None needs them.
static INSTEAD: [(Ask, Instead); 7] = [
    (
        Ask::Jam,
        Instead {
            quirk: Quirk::Big,
            crop: Some(1),
            n: 4,
            more: 0,
            todo: "Or four big cloudberries.",
            hint: "Or big cloudberries, off that table of yours. Four of those would fill the pot.",
            thanks: &["Four, and the pot's full to the brim! What ARE you feeding them?"],
        },
    ),
    (
        Ask::StreetPie,
        Instead {
            quirk: Quirk::Glowing,
            crop: None,
            n: 6,
            more: 4,
            todo: "Or six glowing ones from here.",
            hint: "Or six of anything that glows, out of your own field! A pie to see from the moon.",
            thanks: &[
                "Oh, look at it shine! We shan't need candles. We shan't need the SUN.",
                "Flags up, everyone! Follow the pie!",
            ],
        },
    ),
    (
        Ask::Friend,
        Instead {
            quirk: Quirk::Strolling,
            crop: Some(1),
            n: 1,
            more: 6,
            todo: "A strolling cloudberry is even better.",
            hint: "Does your table do LEGS? A friend with eyes AND LEGS?",
            thanks: &[
                "It's got LEGS! We can go for WALKS! I'm calling it Sir Strolls-a-Lot,",
                "and it lives in my pot, but it can go out whenever it likes.",
            ],
        },
    ),
    (
        Ask::FeetUp,
        Instead {
            quirk: Quirk::Strolling,
            crop: None,
            n: 0,
            more: 0,
            todo: "Strolling ones count three.",
            hint: "And a crop that walks to its crate counts for three. Now THAT is feet up.",
            thanks: &[],
        },
    ),
    (
        Ask::Light,
        Instead {
            quirk: Quirk::Glowing,
            crop: None,
            n: 0,
            more: 0,
            todo: "Or grow something that glows.",
            hint: "Or a lime that GLOWS! Do you have one that glows? Grow one that GLOWS!",
            thanks: &[],
        },
    ),
    (
        Ask::Soup,
        Instead {
            quirk: Quirk::Big,
            crop: Some(1),
            n: 3,
            more: 0,
            todo: "Or three big ones.",
            hint: "Or three big ones. Fewer to carry, and I do like fewer.",
            thanks: &["Three of THOSE? One of them is wearing my bag. The soup is on its way."],
        },
    ),
    (
        Ask::Bells,
        Instead {
            quirk: Quirk::Singing,
            crop: Some(0),
            n: 2,
            more: 6,
            todo: "Or two that sing.",
            hint: "Or ones that REALLY sing! Your table can do singing! I heard it! I'd need two!",
            thanks: &["Ding! It really goes DING! And the other one goes DONG! It's a SONG!"],
        },
    ),
];

/// Whether something with a light of its own is grown up on the farm.
fn glows(w: &World) -> bool {
    let shines = |t: &crate::Tile| t.quirks.has(Quirk::Glowing) && t.stage + 1 >= crate::RIPE;
    w.tiles.iter().any(shines)
}

/// Whether something of the farmer's that does this stands about, lit if it is a lamp.
fn has_out(w: &World, what: Use) -> bool {
    w.pieces()
        .any(|(it, _)| it.piece.card().touch == Some(what) && (it.on || what != Use::Light))
}

/// What somebody says the first time you meet.
pub fn hello(who: Who, planet: u32) -> &'static [&'static str] {
    match (who, planet) {
        (Who::Crumb, 1) => &["I came up to see how you're eating. I brought a pie. I brought two."],
        (Who::Burr, 1) => &["Came to look at the ground here. Soft. Hm. I like it anyway."],
        (Who::Gasket, 1) => {
            &["They let me ride up for the day. I sat by the window. There's one window."]
        }
        (Who::Burr, 2) => &["Hm. Big place. Somebody has to look at how it's screwed together."],
        (Who::Dash, 2) => {
            &["Welcome to Roundabout! My post office has a DOOR. And a clock across the way!"]
        }
        (Who::Gasket, 2) => &["I came for the day. I like the bench here. I like all the benches."],
        (Who::Blip, 2) => &["You CAME! We live HERE now! There's a kettle as big as a HOUSE!"],
        (Who::Crumb, 2) => {
            &["There you are, dear! We moved up, oven and all. The town wanted room, and so did I."]
        }
        (Who::Crumb, 3) => {
            &["I came over with the mail, dear. My mouth's dry as flour already. How are you?"]
        }
        (Who::Burr, 3) => &["Hm. Hard ground. At last."],
        (Who::Dash, 3) => {
            &["Welcome to Biscuit! I came right across the lake! It's empty, but I CROSSED it!"]
        }
        (Who::Gasket, 3) => {
            &["I keep a boiler here, for the dry air. It's good for the joints. Mind the cactus."]
        }
        (Who::Blip, 3) => &["It's a BISCUIT! A whole one! And NOBODY'S bitten it!"],
        (Who::Crumb, 4) => {
            &["I can hardly see you, dear! Come here into the light. There. You look thin."]
        }
        (Who::Burr, 4) => &["Hm. You found it. I mind the light here. Quiet work. Mostly up."],
        (Who::Dash, 4) => {
            &["Is that you? It's me! I've got mail for you! I think! It might be a leaf!"]
        }
        (Who::Gasket, 4) => &["Night all day long. I've waited sixty years for a place like this."],
        (Who::Blip, 4) => &["It's ALWAYS past my bedtime here! And I'm still UP!"],
        (Who::Crumb, YOURS) => {
            &["So it's all yours, dear. Well! I've never seen anybody plant a bean and get a ROOM."]
        }
        (Who::Burr, YOURS) => &["Hm. Nothing on it. Good. Nothing to mend."],
        (Who::Dash, YOURS) => {
            &["A whole new address! That's one more door! I'll have to start EARLIER!"]
        }
        (Who::Gasket, YOURS) => {
            &["No beds, no rows, no road. In my day you had to ask where to stand."]
        }
        (Who::Blip, YOURS) => &["It's made of BLANKET! Can I jump on it? I'm ALREADY jumping!"],
        (Who::Crumb, _) => &["You must be the farmer from the rocket! I'm Auntie Crumb. I bake."],
        (Who::Burr, _) => &["Name's Burr. I mend what's cracked, and I sell what isn't."],
        (Who::Dash, 0) => {
            &["Mail's here! I'm Dash, the fastest snail on the route. Also the only one."]
        }
        (Who::Dash, _) => &["I rode over in the nose cone! The mail goes where the farmer goes."],
        (Who::Gasket, _) => {
            &["Mind the porch, it's older than me. I'm Gasket. I used to haul crates."]
        }
        (Who::Blip, 0) => &["Are you a REAL farmer? I'm Blip! I'm this many."],
        (Who::Blip, _) => {
            &["I hid in the rocket! Don't tell Auntie Crumb. I already told her, in a letter."]
        }
    }
}

/// What is said as a letter is opened.
pub fn letter(who: Who) -> &'static [&'static str] {
    match who {
        Who::Crumb => &["A letter! It's my sister, on the big moon. She burned the buns again."],
        Who::Burr => &["Hm. A bill. No, wait, it's a drawing of a wrench. That's lovely."],
        Who::Gasket => &["Read it to me, would you? Ah! A coupon for oil!"],
        Who::Blip => &["It's for ME? It says... I can't read yet. But it's for ME!"],
        Who::Dash => &["I wrote myself a letter once. It came back."],
    }
}

/// The answer to a no.
pub fn declined(who: Who) -> &'static str {
    match who {
        Who::Crumb => "Another time, dear. The oven will wait.",
        Who::Burr => "Fair enough. It'll still be here.",
        Who::Dash => "No hurry! I never am.",
        Who::Gasket => "I've got nothing but time. And a chair.",
        Who::Blip => "Okay! I'll ask you again in ONE second.",
    }
}

/// What is said when part of a load comes.
pub fn partly(who: Who) -> &'static str {
    match who {
        Who::Crumb => "Lovely! That's a start. Keep them coming, dear.",
        Who::Dash => "Into the bag with them! A few more, please.",
        Who::Burr => "Good ones. A few more, when you can.",
        Who::Gasket => "That's a start. I can wait. I'm good at it.",
        _ => "Ooh! More, please!",
    }
}
