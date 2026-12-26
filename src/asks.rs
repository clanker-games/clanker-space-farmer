//! What the townsfolk ask of the farmer: each ask, its words, what it needs and what it pays.
//! An ask is a test on the state of the farm, so one done before it was asked is done at once,
//! and none can be missed for good.

use crate::World;
use crate::decor::Use;
use crate::folk_art::Who;
use crate::orders::EVERY;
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
}

/// What an ask waits for.
pub enum Need {
    /// Crops from the basket, a basketful at a time: how many of each of the planet's two.
    Crops([u32; 2]),
    /// A letter to everyone else in town.
    Letters,
    /// This many things lost somewhere on the planet.
    Finds(u32),
    /// Something that is so.
    So(fn(&World) -> bool),
    /// This many more of what is counted than when it was asked.
    More(fn(&World) -> u32, u32),
}

/// An ask as it is written.
pub struct Card {
    pub who: Who,
    pub planet: u32,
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
    pub const ALL: [Ask; 16] = [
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
    ];

    pub fn card(self) -> &'static Card {
        &CARDS[self as usize]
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
static CARDS: [Card; 16] = [
    Card {
        who: Who::Dash,
        planet: 0,
        after: None,
        opens: |w| !w.robots.is_empty(),
        need: Need::Letters,
        pay: 15,
        title: "The mail round",
        todo: "Bring everyone in town their letter.",
        short: "Letters for town",
        offer: &[
            "Four letters today, and town is SO far for somebody with one foot.",
            "Could you drop them off for me? It's just past the long row.",
        ],
        remind: "Town is straight down, past the long row. Look for the giant pie!",
        thanks: &["All four already? I was still putting my cap on!"],
    },
    Card {
        who: Who::Crumb,
        planet: 0,
        after: None,
        opens: always,
        need: Need::Crops([4, 0]),
        pay: 10,
        title: "A pie for the shelf",
        todo: "Bring Auntie Crumb four gold melons.",
        short: "Melons for Crumb",
        offer: &["My oven's hot and my shelf is bare. Could you bring me four gold melons?"],
        remind: "Four gold melons, dear, and I'll do the rest.",
        thanks: &["Oh, they're looking right at me! Well. In they go."],
    },
    Card {
        who: Who::Crumb,
        planet: 0,
        after: Some(Ask::FirstPie),
        opens: always,
        need: Need::Crops([0, 8]),
        pay: 12,
        title: "Droopberry jam",
        todo: "Bring Auntie Crumb eight droopberries.",
        short: "Berries for Crumb",
        offer: &["That pie was gone by noon! Next is droopberry jam. Eight berries fill the pot."],
        remind: "Eight droopberries. Don't let them talk you out of it.",
        thanks: &["They do pout so. It makes the jam sweeter."],
    },
    Card {
        who: Who::Crumb,
        planet: 0,
        after: Some(Ask::Jam),
        opens: always,
        need: Need::Crops([8, 8]),
        pay: 20,
        title: "The street pie",
        todo: "Bring Auntie Crumb eight of each crop.",
        short: "The street pie",
        offer: &[
            "I've had an idea the size of a planet. One pie for the whole street!",
            "It takes eight melons and eight droopberries. A basket at a time is fine.",
        ],
        remind: "Eight of each for the street pie. Bring what you can carry.",
        thanks: &[
            "Would you look at that! It barely fits through the door.",
            "Flags up, everyone! There's pie!",
        ],
    },
    Card {
        who: Who::Burr,
        planet: 0,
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
        after: None,
        opens: |w| {
            w.robots
                .iter()
                .any(|r| r.kind != crate::robot_art::Kind::Hauler)
        },
        need: Need::So(|w| {
            w.robots.iter().any(|r| {
                r.kind != crate::robot_art::Kind::Hauler && r.ordered && r.order.field == EVERY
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
        after: Some(Ask::Oil),
        opens: |w| w.robots.len() >= 4,
        need: Need::More(|w| w.by_robots, 40),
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
        planet: 0,
        after: None,
        opens: always,
        need: Need::Finds(5),
        pay: 12,
        title: "Lost marbles",
        todo: "Find Blip's five marbles, all round the planet.",
        short: "Blip's marbles",
        offer: &[
            "I was rolling my marbles, and they rolled ALL the way round the planet!",
            "There were five. Can you find them?",
        ],
        remind: "They're really shiny! They could be anywhere. It's a small anywhere.",
        thanks: &["My marbles! One of them has been to SPACE! We're all in space!"],
    },
    Card {
        who: Who::Blip,
        planet: 0,
        after: Some(Ask::Marbles),
        opens: always,
        need: Need::Crops([0, 1]),
        pay: 8,
        title: "A friend with eyes",
        todo: "Bring Blip one droopberry, to keep.",
        short: "A berry for Blip",
        offer: &["I want a friend with eyes. Can I have one droopberry? To keep?"],
        remind: "Just one droopberry. A nice one. With a good face.",
        thanks: &[
            "I'm calling it Professor Plum. It's going in my pot,",
            "and NOBODY is allowed to eat it.",
        ],
    },
    Card {
        who: Who::Dash,
        planet: 1,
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
        planet: 0,
        after: None,
        opens: |w| w.decor.begun,
        need: Need::So(|w| has_out(w, Use::Light)),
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
];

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
        _ => "Ooh! More, please!",
    }
}
