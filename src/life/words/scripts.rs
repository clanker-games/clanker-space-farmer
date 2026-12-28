//! What they say to each other, for whoever is near enough to hear. A line is one bubble wide.

use super::super::bonds::Deed;
use super::super::clock::{Part, Weekday};
use super::super::rounds::Spot;
use crate::decor::Piece;
use crate::folk_art::Who::{self, Blip, Burr, Crumb, Dash, Gasket};
use When::*;

/// When something is said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Any,
    In(Part),
    On(Weekday),
    /// While everybody is together.
    Evening(Weekday),
    /// At this one's birthday party.
    Birthday(Who),
    /// Somebody alone, at one of these.
    At(Spot),
    Beside(Piece),
    /// On the second planet.
    Moss,
    /// On the dry planet, and at the picnic there.
    Dry,
    DryPicnic,
    /// On the dark planet.
    Dark,
    /// Burr's secret is this far along.
    Secret(u32, u32),
    /// It is a Weldsday evening, and the secret is out.
    After,
    /// Story time, once the farmer has been here a week.
    StoryOfYou,
    /// The farmer did it yesterday or today.
    Did(Deed),
}

pub struct Script {
    pub when: When,
    pub lines: &'static [(Who, &'static str)],
}

impl Script {
    /// Everybody who has a line.
    pub fn who(&self) -> Vec<Who> {
        let mut out: Vec<Who> = Vec::new();
        for &(who, _) in self.lines {
            if !out.contains(&who) {
                out.push(who);
            }
        }
        out
    }
}

const fn say(when: When, lines: &'static [(Who, &'static str)]) -> Script {
    Script { when, lines }
}

pub static SCRIPTS: &[Script] = &[
    // Crumb and Burr
    say(
        Any,
        &[
            (Crumb, "You've soot on your nose."),
            (Burr, "That's the nose."),
            (Crumb, "All of it?"),
            (Burr, "Most of it."),
        ],
    ),
    say(
        Any,
        &[
            (Burr, "Your oven door's fixed."),
            (Crumb, "It wasn't broken!"),
            (Burr, "It isn't now."),
        ],
    ),
    say(
        Any,
        &[
            (Crumb, "Try this one."),
            (Burr, "Hm."),
            (Crumb, "Good hm or bad hm?"),
            (Burr, "Give me another. I'll check."),
        ],
    ),
    say(
        Any,
        &[
            (Crumb, "One day I'll get a whole sentence from you."),
            (Burr, "Unlikely."),
        ],
    ),
    // Crumb and Dash
    say(
        Any,
        &[
            (Dash, "I raced your bun smell here!"),
            (Crumb, "Who won?"),
            (Dash, "It's still coming. It took the hill."),
        ],
    ),
    say(
        Any,
        &[
            (Crumb, "Any word from my sister?"),
            (Dash, "She burned the buns again!"),
            (Crumb, "You READ it?"),
            (Dash, "I smelled the envelope!"),
        ],
    ),
    say(
        Any,
        &[
            (Dash, "Is it true salt's bad for me?"),
            (Crumb, "For you? Dear, stay by the jam."),
        ],
    ),
    // Crumb and Gasket
    say(
        Any,
        &[
            (Gasket, "Something smells good."),
            (Crumb, "You can't smell."),
            (Gasket, "I can read a sign."),
        ],
    ),
    say(
        Any,
        &[
            (Crumb, "You're thin."),
            (Gasket, "I'm a boiler."),
            (Crumb, "You're a thin boiler. Sit."),
        ],
    ),
    say(
        Any,
        &[
            (Gasket, "What do I owe you for the soup?"),
            (Crumb, "The bowl back, for once."),
            (Gasket, "Ah. Which one?"),
            (Crumb, "All eleven."),
        ],
    ),
    // Crumb and Blip
    say(
        Any,
        &[
            (Blip, "Can I have a cookie?"),
            (Crumb, "After lunch."),
            (Blip, "I had lunch! I had it INSIDE a cookie!"),
        ],
    ),
    say(
        Any,
        &[
            (Blip, "Why's bread got holes?"),
            (Crumb, "So the butter has somewhere to live."),
            (Blip, "...I'm going to tell EVERYBODY."),
        ],
    ),
    say(
        Any,
        &[
            (Crumb, "Have you washed your hands?"),
            (Blip, "Which ones?"),
            (Crumb, "The two you have."),
            (Blip, "Oh. No."),
        ],
    ),
    // Burr and Dash
    say(
        Any,
        &[
            (Dash, "Parcel for you! It rattles!"),
            (Burr, "Did it rattle when you got it?"),
            (Dash, "...It's a very good rattle!"),
        ],
    ),
    say(
        Any,
        &[
            (Dash, "Could you make my shell faster?"),
            (Burr, "Wheels."),
            (Dash, "Would it still be ME?"),
            (Burr, "You, downhill."),
        ],
    ),
    say(
        Any,
        &[
            (Burr, "You're late."),
            (Dash, "For what?"),
            (Burr, "Nothing. I'd made tea."),
        ],
    ),
    // Burr and Gasket
    say(
        Any,
        &[
            (Burr, "Hold still."),
            (Gasket, "I am holding still."),
            (Burr, "Then what's that noise?"),
            (Gasket, "Dignity."),
        ],
    ),
    say(
        Any,
        &[
            (Gasket, "I could do with a new knee."),
            (Burr, "I gave you a new knee."),
            (Gasket, "I miss the old one."),
            (Burr, "Kept it. It's in the jar."),
        ],
    ),
    say(
        Any,
        &[
            (Gasket, "They don't make them like me now."),
            (Burr, "There's a rule against it."),
        ],
    ),
    // Burr and Blip
    say(
        Any,
        &[
            (Blip, "What's this do?"),
            (Burr, "Nothing."),
            (Blip, "What's THIS do?"),
            (Burr, "Put that down."),
            (Blip, "It goes down!"),
        ],
    ),
    say(
        Any,
        &[
            (Blip, "Can you make me a robot?"),
            (Burr, "What for?"),
            (Blip, "To play with when you're busy."),
            (Burr, "...I'm not busy."),
        ],
    ),
    // Dash and Gasket
    say(
        Any,
        &[
            (Dash, "Race you to the pump!"),
            (Gasket, "All right."),
            (Dash, "..."),
            (Gasket, "..."),
            (Dash, "It's neck and neck!"),
        ],
    ),
    say(
        Any,
        &[
            (Gasket, "Any post for me?"),
            (Dash, "A bill, a card and a leaf!"),
            (Gasket, "Who's the leaf from?"),
            (Dash, "It didn't say!"),
        ],
    ),
    // Dash and Blip
    say(
        Any,
        &[
            (Blip, "Can I ride on your shell?"),
            (Dash, "Hold tight! Here we GO!"),
            (Blip, "Are we going?"),
            (Dash, "We've BEEN going!"),
        ],
    ),
    say(
        Any,
        &[
            (Dash, "What does your letter say?"),
            (Blip, "It says BLIP. I wrote it to me."),
            (Dash, "Shall I deliver it?"),
            (Blip, "YES! I'll wait over THERE!"),
        ],
    ),
    // Gasket and Blip
    say(
        Any,
        &[
            (Blip, "Were you ever little?"),
            (Gasket, "I was a kettle."),
            (Blip, "WOW."),
        ],
    ),
    say(
        Any,
        &[
            (Blip, "Tell me about the olden days!"),
            (Gasket, "It was heavy."),
            (Blip, "Tell me MORE!"),
            (Gasket, "It was VERY heavy."),
        ],
    ),
    say(
        Any,
        &[
            (Blip, "Are you asleep?"),
            (Gasket, "Yes."),
            (Blip, "Okay! I'll wait!"),
        ],
    ),
    // about the farmer
    say(
        Did(Deed::Cleared),
        &[
            (Burr, "Heard about the cave?"),
            (Crumb, "I heard he had claws!"),
            (Burr, "Farmer had a wrench."),
            (Crumb, "I'm sending a pie."),
        ],
    ),
    say(
        Did(Deed::Round),
        &[
            (Dash, "Have you SEEN that furrow?"),
            (Gasket, "Goes all the way round, does it?"),
            (Dash, "I'm halfway! I'll let you know!"),
        ],
    ),
    say(
        Did(Deed::Woke),
        &[
            (Blip, "The farmer's got a ROBOT!"),
            (Gasket, "I'm a robot."),
            (Blip, "A NEW one!"),
            (Gasket, "...I've been polished."),
        ],
    ),
    say(
        Did(Deed::Full),
        &[
            (Crumb, "The rocket's full, they say."),
            (Gasket, "They'll be off, then."),
            (Crumb, "They'll be back. I've their dish."),
        ],
    ),
    say(
        Did(Deed::Gave(Who::Burr)),
        &[
            (Dash, "What did the farmer give you?"),
            (Burr, "Can't say."),
            (Dash, "Is it a secret?"),
            (Burr, "No. I just can't say it."),
        ],
    ),
    say(
        Did(Deed::Gave(Who::Blip)),
        &[
            (Blip, "Look what the farmer gave me!"),
            (Crumb, "Isn't that splendid!"),
            (Blip, "You looked with your EYES. Look HARDER."),
        ],
    ),
    say(
        Did(Deed::Gave(Who::Gasket)),
        &[
            (Gasket, "The farmer gave me this."),
            (Burr, "Nice."),
            (Gasket, "I'm not showing off."),
            (Burr, "You've shown me four times."),
        ],
    ),
    say(
        Did(Deed::Joined(Weekday::Tunesday)),
        &[
            (Dash, "The farmer can really dance!"),
            (Crumb, "Is that what it was?"),
            (Dash, "It was MOVING!"),
        ],
    ),
    // parts of the day
    say(
        In(Part::Morning),
        &[
            (Crumb, "Morning, Burr. Sleep well?"),
            (Burr, "Underground."),
            (Crumb, "...Good?"),
            (Burr, "Best place for it."),
        ],
    ),
    say(
        In(Part::Morning),
        &[
            (Blip, "I woke up FIRST!"),
            (Dash, "I haven't been to bed!"),
            (Blip, "You WIN!"),
        ],
    ),
    say(
        In(Part::Noon),
        &[
            (Gasket, "Warm today."),
            (Burr, "You've a kettle on."),
            (Gasket, "So I have."),
        ],
    ),
    say(
        In(Part::Evening),
        &[
            (Crumb, "Look at that light."),
            (Gasket, "I'm looking."),
            (Crumb, "Your eyes are shut."),
            (Gasket, "I can hear it."),
        ],
    ),
    // days of the week
    say(
        On(Weekday::Bunday),
        &[
            (Dash, "One bun each today!"),
            (Burr, "I've had mine."),
            (Dash, "I'm delivering yours NOW!"),
            (Burr, "That'll be the second one, then."),
        ],
    ),
    say(
        On(Weekday::Tunesday),
        &[
            (Gasket, "Do you know the one that goes la, la?"),
            (Crumb, "They all go la, la."),
            (Gasket, "That's the one."),
        ],
    ),
    say(
        On(Weekday::Weldsday),
        &[
            (Blip, "Is it a dinosaur?"),
            (Burr, "No."),
            (Blip, "Is it a SHORT dinosaur?"),
            (Burr, "..."),
            (Blip, "HE DIDN'T SAY NO!"),
        ],
    ),
    say(
        On(Weekday::Thirstday),
        &[
            (Crumb, "Who's bringing the blanket?"),
            (Dash, "I set off with it on Tunesday!"),
        ],
    ),
    say(
        On(Weekday::Fryday),
        &[
            (Crumb, "No tools at the table tonight."),
            (Burr, "It's a fork."),
            (Crumb, "It's got a motor."),
        ],
    ),
    say(
        On(Weekday::Starday),
        &[
            (Blip, "What do stars taste like?"),
            (Gasket, "Batteries."),
            (Blip, "What do batteries taste like?"),
            (Gasket, "Tunesday."),
        ],
    ),
    say(
        On(Weekday::Snoozeday),
        &[
            (Gasket, "Zzz."),
            (Burr, "You're not asleep."),
            (Gasket, "I'm rehearsing."),
        ],
    ),
    // the secret on the square
    say(
        Secret(1, 1),
        &[
            (Crumb, "It's a pair of boots."),
            (Dash, "Who'd build BOOTS?"),
            (Crumb, "Somebody with cold feet."),
        ],
    ),
    say(
        Secret(2, 3),
        &[
            (Gasket, "It's coming along, your goose."),
            (Burr, "It's not a goose."),
            (Gasket, "Give it time."),
        ],
    ),
    say(
        Secret(5, 5),
        &[
            (Blip, "There's a SHEET on it!"),
            (Burr, "That's so you can't see."),
            (Blip, "I CAN see! I can see a SHEET!"),
        ],
    ),
    say(
        Secret(6, 6),
        &[
            (Dash, "You got the hat just right!"),
            (Burr, "Took four goes."),
            (Dash, "What are the other three?"),
            (Burr, "Buckets, now."),
        ],
    ),
    // Bunday: Gasket's stories, one a week
    say(
        Evening(Weekday::Bunday),
        &[
            (
                Gasket,
                "So there we were. Me, the winch and a crate marked THIS WAY UP.",
            ),
            (Blip, "Which way was up?"),
            (Gasket, "It was space. There wasn't one."),
            (Crumb, "Oh dear."),
            (
                Gasket,
                "So I turned the arrow round. And everything was fine for a week.",
            ),
            (Burr, "And after a week?"),
            (Gasket, "Somebody opened it. It was ducks."),
            (Dash, "It's ALWAYS ducks!"),
        ],
    ),
    say(
        Evening(Weekday::Bunday),
        &[
            (Gasket, "Tonight: the Moon That Wouldn't Hold Still."),
            (Blip, "Do the VOICE!"),
            (
                Gasket,
                "\"I shan't,\" said the moon. \"I shan't, and you can't make me.\"",
            ),
            (Crumb, "It's a good voice."),
            (Gasket, "So I asked it to dance. It had never been asked."),
            (Gasket, "And that's why it goes round. It's still our turn."),
            (Burr, "...Dust in here."),
            (Dash, "We're OUTSIDE."),
        ],
    ),
    say(
        Evening(Weekday::Bunday),
        &[
            (
                Gasket,
                "I'll tell you of the smallest thing I ever carried.",
            ),
            (Dash, "A feather!"),
            (Gasket, "Smaller."),
            (Blip, "HALF a feather!"),
            (Gasket, "A promise. Said I'd come back for a fellow's hat."),
            (Burr, "Did you?"),
            (
                Gasket,
                "You're looking at it. Suits me, doesn't it? He said keep it.",
            ),
        ],
    ),
    say(
        Evening(Weekday::Bunday),
        &[
            (Gasket, "There was a farmer who came down in a rocket."),
            (Blip, "I know this one! I know this one!"),
            (Gasket, "Had a can, a hat and not one friend on the planet."),
            (Crumb, "And then?"),
            (
                Gasket,
                "And then nothing. I'm still in the middle of it. Pass the buns.",
            ),
        ],
    ),
    // Tunesday
    say(
        Evening(Weekday::Tunesday),
        &[
            (Crumb, "Again! From the la!"),
            (Gasket, "Which la?"),
            (Crumb, "The big one!"),
        ],
    ),
    say(
        Evening(Weekday::Tunesday),
        &[
            (Dash, "Is it my solo?"),
            (Burr, "You don't have one."),
            (Dash, "I'm DOING it!"),
        ],
    ),
    say(
        Evening(Weekday::Tunesday),
        &[
            (Blip, "Faster!"),
            (Burr, "One, two."),
            (Blip, "FASTER!"),
            (Burr, "One. Two."),
        ],
    ),
    // the story, a week on: it is about you
    say(
        StoryOfYou,
        &[
            (Gasket, "Tonight's is a new one."),
            (Blip, "Is there a monster in it?"),
            (Gasket, "There's a farmer in it."),
            (Blip, "Is it OUR farmer?"),
            (Gasket, "You'll have to wait and see."),
        ],
    ),
    say(
        StoryOfYou,
        &[
            (Gasket, "One night, something fell out of the sky."),
            (Blip, "A star?"),
            (Gasket, "Bigger. It had a door."),
            (Blip, "And then?"),
            (Gasket, "And then somebody opened it."),
            (Crumb, "...Oh, I like this one."),
        ],
    ),
    say(
        StoryOfYou,
        &[
            (Gasket, "And the farmer planted one seed."),
            (Burr, "Two."),
            (Gasket, "Who's telling it?"),
            (Burr, "It was two."),
        ],
    ),
    say(
        StoryOfYou,
        &[
            (Dash, "Am I in it?"),
            (Gasket, "You arrive near the end."),
            (Dash, "That's EXACTLY what I'd do!"),
        ],
    ),
    // and once the secret is out
    say(
        After,
        &[
            (Gasket, "You missed a bit."),
            (Burr, "Where?"),
            (Gasket, "The beak."),
            (Burr, "There's no beak."),
        ],
    ),
    say(
        After,
        &[
            (Blip, "Do ME next!"),
            (Burr, "Hold still, then."),
            (Blip, "For how long?"),
            (Burr, "A week."),
            (Blip, "Do DASH next!"),
        ],
    ),
    say(
        After,
        &[
            (Crumb, "He's got the boots just so."),
            (Burr, "They were the hard part."),
            (Crumb, "And the basket!"),
            (Burr, "That was the other hard part."),
        ],
    ),
    say(
        After,
        &[
            (Dash, "It's pointing at the farm!"),
            (Burr, "It's carrying melons."),
            (Dash, "TO the farm?"),
        ],
    ),
    // Weldsday
    say(
        Evening(Weekday::Weldsday),
        &[
            (Dash, "It's a mailbox!"),
            (Crumb, "It's an oven!"),
            (Gasket, "It's a goose."),
            (Blip, "It's a DINOSAUR!"),
            (Burr, "...Pass me the small hammer."),
        ],
    ),
    say(
        Evening(Weekday::Weldsday),
        &[
            (Crumb, "Is it meant to lean?"),
            (Burr, "It's walking."),
            (Crumb, "WHERE to?"),
            (Burr, "Here."),
        ],
    ),
    // Thirstday
    say(
        Evening(Weekday::Thirstday),
        &[
            (Blip, "Look! LOOK! Are you looking?"),
            (Crumb, "We're looking, dear."),
            (Blip, "...I forgot what I was going to do!"),
        ],
    ),
    say(
        Evening(Weekday::Thirstday),
        &[
            (Gasket, "Is it cold?"),
            (Burr, "Wet."),
            (Gasket, "I'll stay here, then."),
        ],
    ),
    say(
        Evening(Weekday::Thirstday),
        &[
            (Dash, "There are stars in this pond!"),
            (Crumb, "It's a reflection."),
            (Dash, "It's day!"),
            (Crumb, "...Eat your sandwich."),
        ],
    ),
    // Fryday
    say(
        Evening(Weekday::Fryday),
        &[
            (Crumb, "Who wants the last one?"),
            (Burr, "Not me."),
            (Gasket, "Not me."),
            (Dash, "Not me!"),
            (Blip, "It's GONE. Don't ask me how."),
        ],
    ),
    say(
        Evening(Weekday::Fryday),
        &[
            (Gasket, "A toast. To pans."),
            (Burr, "To pans."),
            (Crumb, "And whoever mends them."),
            (Dash, "And whoever DELIVERS them!"),
        ],
    ),
    say(
        Evening(Weekday::Fryday),
        &[
            (Crumb, "Peas, Blip."),
            (Blip, "I ate them."),
            (Crumb, "They're in your hat."),
            (Blip, "I ate them with my HAT."),
        ],
    ),
    // Starday
    say(
        Evening(Weekday::Starday),
        &[
            (Blip, "How many are there?"),
            (Dash, "I'll count! One!"),
            (Blip, "...And?"),
            (Dash, "I'm enjoying it first."),
        ],
    ),
    say(
        Evening(Weekday::Starday),
        &[
            (Crumb, "Did you wish?"),
            (Burr, "Yes."),
            (Crumb, "What for?"),
            (Burr, "Same as last week. You lot."),
        ],
    ),
    say(
        Evening(Weekday::Starday),
        &[
            (Gasket, "Quiet, isn't it."),
            (Crumb, "Mm."),
            (Gasket, "Good quiet."),
            (Blip, "I'M BEING SO QUIET!"),
        ],
    ),
    // on the second planet
    say(
        Moss,
        &[
            (Blip, "The ground's SQUISHY!"),
            (Dash, "It's like walking on me!"),
            (Blip, "Can I walk on you?"),
            (Dash, "...Let's say no!"),
        ],
    ),
    say(
        Moss,
        &[
            (Dash, "Two planets, one bag!"),
            (Blip, "Which one's got my tooth?"),
            (Dash, "You HAVE your tooth!"),
            (Blip, "Phew."),
        ],
    ),
    say(
        Moss,
        &[
            (Crumb, "Are you two eating properly?"),
            (Blip, "Moss!"),
            (Crumb, "Dash!"),
            (Dash, "It was only a LITTLE moss!"),
        ],
    ),
    say(
        Moss,
        &[
            (Burr, "Built a stand for the parcels."),
            (Dash, "It's beautiful! Which is the stand?"),
            (Burr, "You're on it."),
        ],
    ),
    say(
        Moss,
        &[
            (Gasket, "So this is the frontier."),
            (Blip, "It's Moss Planet!"),
            (Gasket, "We'd have called it Site Two."),
        ],
    ),
    // on the dry planet
    say(
        Dry,
        &[
            (Dash, "Is it always this dry?"),
            (Gasket, "It drizzled once."),
            (Dash, "What was it like?"),
            (Gasket, "Brief."),
        ],
    ),
    say(
        Dry,
        &[
            (Blip, "Does the pump get TIRED?"),
            (Gasket, "Now and then it nods off."),
            (Blip, "And then it nods ON!"),
        ],
    ),
    say(
        Dry,
        &[
            (Crumb, "Are you drinking enough?"),
            (Dash, "I'm mostly puddle!"),
            (Crumb, "That's not a yes, dear."),
        ],
    ),
    say(
        Dry,
        &[
            (Burr, "Walked into a cactus."),
            (Gasket, "How was it?"),
            (Burr, "Pointed."),
        ],
    ),
    say(
        DryPicnic,
        &[
            (Blip, "SPLASH!"),
            (Gasket, "There's no water, Blip."),
            (Blip, "I KNOW! I'm helping!"),
        ],
    ),
    say(
        DryPicnic,
        &[
            (Dash, "Is the tide out?"),
            (Burr, "Sixty years now."),
            (Dash, "It's even later than ME!"),
        ],
    ),
    say(
        DryPicnic,
        &[
            (Crumb, "Who left the boat there?"),
            (Gasket, "The lake did."),
            (Crumb, "...Have a sandwich."),
        ],
    ),
    // on the dark planet
    say(
        Dark,
        &[
            (Dash, "Good morning!"),
            (Burr, "It's night."),
            (Dash, "Good night, then!"),
            (Burr, "It's ten in the morning."),
        ],
    ),
    say(
        Dark,
        &[
            (Blip, "Is the hill REALLY asleep?"),
            (Burr, "Sixty years."),
            (Blip, "HELLO, HILL!"),
            (Burr, "...Sixty-one."),
        ],
    ),
    say(
        Dark,
        &[
            (Gasket, "Wonderful napping here."),
            (Crumb, "How long were you at it?"),
            (Gasket, "What day is it?"),
        ],
    ),
    say(
        Dark,
        &[
            (Dash, "Your light keeps going round!"),
            (Burr, "That's what it does."),
            (Dash, "I thought it was following ME!"),
        ],
    ),
    say(
        Dark,
        &[
            (Crumb, "Can one eat these mushrooms?"),
            (Burr, "They glow."),
            (Crumb, "So does my jam, dear."),
        ],
    ),
    // about the farmer's own things, and at them
    say(
        Did(Deed::Decorated),
        &[
            (Crumb, "Have you seen what's out at the farm?"),
            (Burr, "Measured it."),
            (Crumb, "And?"),
            (Burr, "It's nice."),
        ],
    ),
    say(
        Did(Deed::Decorated),
        &[
            (Dash, "There's a new thing at the farm!"),
            (Gasket, "What does it do?"),
            (Dash, "It stands there!"),
            (Gasket, "Ah. The best kind."),
        ],
    ),
    say(
        Did(Deed::Decorated),
        &[
            (Blip, "I want a lamp like the Farmer's!"),
            (Crumb, "What would you do with a lamp, dear?"),
            (Blip, "TURN IT ON!"),
        ],
    ),
    say(
        Did(Deed::Decorated),
        &[
            (Burr, "Farmer's got an eye."),
            (Blip, "ONE? Like ME?"),
            (Burr, "For where things go."),
            (Blip, "Mine's for LOOKING!"),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Crumb, "I've brought a little something."),
            (Burr, "That's four pies."),
            (Crumb, "It was going to be five."),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Gasket, "Lovely place, this."),
            (Dash, "I could stay for ever!"),
            (Gasket, "You'd have to leave now to be home by then."),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Blip, "Can I touch it?"),
            (Crumb, "Ask the Farmer, dear."),
            (Blip, "I already touched it!"),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Burr, "Good chairs."),
            (Gasket, "Very good chairs."),
            (Burr, "Hm."),
            (Gasket, "Best talk I've had all week."),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Dash, "Whose turn is it to host next week?"),
            (Crumb, "Not mine, I've the oven."),
            (Burr, "Not mine. I've the walls."),
            (Dash, "HERE, then!"),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Gasket, "In my day we had one lamp."),
            (Blip, "For ALL of you?"),
            (Gasket, "It was Harold. He got very tired."),
        ],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[(Crumb, "Isn't it quiet."), (Burr, "It was.")],
    ),
    say(
        Evening(Weekday::Snoozeday),
        &[
            (Blip, "Let's all sleep HERE!"),
            (Dash, "I brought my house!"),
            (Blip, "You ALWAYS bring your house!"),
        ],
    ),
    // to themselves, or to whatever they stand by
    say(
        At(Spot::Tractor),
        &[
            (Burr, "Who did this to you."),
            (Burr, "... It was a rock. I see. I see."),
        ],
    ),
    say(
        At(Spot::Tractor),
        &[
            (Burr, "You're all right."),
            (Burr, "You're all right. Good tractor."),
        ],
    ),
    say(
        At(Spot::Cave),
        &[
            (Burr, "Good hole."),
            (Burr, "Somebody took their time with that."),
        ],
    ),
    say(
        At(Spot::Rocket),
        &[
            (Burr, "Hm. Rivets."),
            (Burr, "One, two, three... all there."),
        ],
    ),
    say(
        At(Spot::Field(0)),
        &[
            (Crumb, "Look at you, all grown!"),
            (Crumb, "Don't tell the pies I said so."),
        ],
    ),
    say(
        At(Spot::Field(0)),
        &[
            (Crumb, "Straight backs, everybody!"),
            (Crumb, "Somebody important may want to eat you."),
        ],
    ),
    say(
        At(Spot::Crates),
        &[
            (Crumb, "Is that dust on this crate?"),
            (Crumb, "There. Now it's dust on my apron."),
        ],
    ),
    say(
        At(Spot::Rocket),
        &[
            (Crumb, "I hope it's warm enough up there."),
            (Crumb, "I'll knit it something."),
        ],
    ),
    say(
        At(Spot::Mailbox),
        &[
            (Dash, "One for you! And one for you!"),
            (Dash, "It's all for the SAME person! Efficient!"),
        ],
    ),
    say(
        At(Spot::Crates),
        &[
            (Dash, "These haven't got ADDRESSES on!"),
            (Dash, "Where do they think they're GOING?"),
        ],
    ),
    say(
        At(Spot::Field(0)),
        &[
            (Dash, "Good morning! Good morning!"),
            (Dash, "There are so MANY of them!"),
        ],
    ),
    say(
        At(Spot::Robots),
        &[
            (Gasket, "Stand up straight, lads."),
            (Gasket, "... Oh, you are. Well done."),
        ],
    ),
    say(
        At(Spot::Robots),
        &[
            (Gasket, "When I was your size, I was this size."),
            (Gasket, "It was all one size then."),
        ],
    ),
    say(
        At(Spot::Field(0)),
        &[
            (Gasket, "I'll just rest my eyes on this row."),
            (Gasket, "Lovely row."),
        ],
    ),
    say(
        At(Spot::Crates),
        &[
            (Gasket, "Mind if I sit on you?"),
            (Gasket, "He doesn't mind."),
        ],
    ),
    say(
        At(Spot::Pond(0)),
        &[
            (Blip, "SPLISH! That was a small one."),
            (Blip, "SPLASH! That was ME!"),
        ],
    ),
    say(
        At(Spot::Rocket),
        &[(Blip, "Ten! Nine! Six! Six! Six!"), (Blip, "I like six.")],
    ),
    say(
        At(Spot::Field(0)),
        &[
            (Blip, "Grow! ... Grow! ... GROW!"),
            (Blip, "I think that one did!"),
        ],
    ),
    say(
        At(Spot::Field(0)),
        &[
            (Blip, "You're my favorite. No, YOU are."),
            (Blip, "I can't pick! I'm not ALLOWED to pick!"),
        ],
    ),
    say(
        At(Spot::Bench),
        &[
            (Gasket, "Hm hm hmm, hm hm..."),
            (Gasket, "... How did the rest of it go?"),
        ],
    ),
    say(
        At(Spot::Secret),
        &[
            (Burr, "A bit more here."),
            (Burr, "A bit less there. Hm. Ha."),
        ],
    ),
    say(
        At(Spot::Pump),
        &[
            (Blip, "Hello, pump! It's me!"),
            (Blip, "It said DRIP! That's my NAME in pump!"),
        ],
    ),
    say(
        Beside(Piece::Gramophone),
        &[
            (Gasket, "Ah! Now this is a tune."),
            (Gasket, "One, two, and mind the knee..."),
        ],
    ),
    say(
        Beside(Piece::Gramophone),
        &[
            (Crumb, "Ooh, I know this one!"),
            (Crumb, "It's the one Mr. Crumb couldn't dance to."),
        ],
    ),
    say(
        Beside(Piece::Gong),
        &[(Burr, "Just the once."), (Burr, "... Twice.")],
    ),
    say(
        Beside(Piece::Stove),
        &[
            (Crumb, "Hello, handsome."),
            (Crumb, "What do they feed you?"),
        ],
    ),
    say(
        Beside(Piece::Carousel),
        &[(Dash, "FASTER!"), (Dash, "That was TOO fast! AGAIN!")],
    ),
    say(
        Beside(Piece::Balloons),
        &[
            (Blip, "Up! Up! Up! ... Up!"),
            (Blip, "My feet are STILL HERE!"),
        ],
    ),
    say(
        Beside(Piece::StrawFriend),
        &[
            (Gasket, "Nice weather for standing."),
            (Gasket, "He agrees."),
        ],
    ),
    say(
        Beside(Piece::StrawFriend),
        &[
            (Dash, "Does the mail come for you too?"),
            (Dash, "No? I'll write you something!"),
        ],
    ),
    say(
        Beside(Piece::GardenBot),
        &[(Burr, "Beep, you say."), (Burr, "Hm. Beep.")],
    ),
    say(
        Beside(Piece::GardenBot),
        &[(Blip, "BEEP!"), (Blip, "He started it!")],
    ),
    say(
        Beside(Piece::Fountain),
        &[
            (Blip, "I'm WASHING! It's an EMERGENCY!"),
            (Blip, "I'm only washing the one bit!"),
        ],
    ),
    say(
        Beside(Piece::Telescope),
        &[
            (Blip, "I can see MORE Blips up there!"),
            (Blip, "Wait. It's a mirror. No! It's MORE BLIPS!"),
        ],
    ),
    say(
        Beside(Piece::Telescope),
        &[
            (Gasket, "There's the old factory."),
            (Gasket, "Somebody's left a light on. Good."),
        ],
    ),
    say(
        Beside(Piece::Popcorn),
        &[
            (Dash, "Just the one bag!"),
            (Dash, "And one for the shell!"),
        ],
    ),
    say(
        Beside(Piece::Orrery),
        &[
            (Gasket, "Round and round."),
            (Gasket, "I had a job like that."),
        ],
    ),
    say(
        Beside(Piece::FlowerBox),
        &[
            (Crumb, "Don't get up, dears."),
            (Crumb, "I'm only passing."),
        ],
    ),
    say(
        Beside(Piece::Striker),
        &[(Burr, "Light tap."), (Burr, "... Fixed the bell.")],
    ),
    say(
        Beside(Piece::Kite),
        &[
            (Blip, "Hi, kite! Is it cold up there?"),
            (Blip, "It says it can see my HOUSE!"),
        ],
    ),
    say(
        Beside(Piece::Bench),
        &[
            (Gasket, "Ahhh."),
            (Gasket, "That's the noise you make. It's free."),
        ],
    ),
    say(
        Beside(Piece::StoneGrump),
        &[
            (Crumb, "Would it hurt you to smile?"),
            (Crumb, "There. I'm sure that was one."),
        ],
    ),
    say(
        Beside(Piece::CurlSpring),
        &[(Blip, "Boing."), (Blip, "BOING! ... boing.")],
    ),
    say(
        Beside(Piece::LittleRocket),
        &[
            (Dash, "All aboard! Oh, it's just me!"),
            (Dash, "All aboard! That's EVERYBODY!"),
        ],
    ),
    say(
        Beside(Piece::Parasol),
        &[
            (Crumb, "Well, I can't stop long."),
            (Crumb, "I'll just sit till it's dark."),
        ],
    ),
    say(
        At(Spot::Mailbox),
        &[
            (Dash, "In you go! Mind the step!"),
            (Dash, "There's no step! I just like saying it!"),
        ],
    ),
    say(
        At(Spot::Mailbox),
        &[
            (Dash, "Knock knock! It's the mail!"),
            (Dash, "Come in, mail! ... Thank you!"),
        ],
    ),
    say(
        At(Spot::Mailbox),
        &[
            (Dash, "Is it dark in there?"),
            (Dash, "I'll leave the flag up, so you know somebody came!"),
        ],
    ),
    say(
        At(Spot::Tractor),
        &[
            (Burr, "Sounds a bit tight."),
            (Burr, "No. That's me. That's my knee."),
        ],
    ),
    say(
        At(Spot::Tractor),
        &[
            (Burr, "Morning."),
            (Burr, "You don't have to answer. I like that about you."),
        ],
    ),
    say(
        At(Spot::Rocket),
        &[
            (Crumb, "All that way, and not a kitchen in it."),
            (Crumb, "I'll have a word with somebody."),
        ],
    ),
    say(
        At(Spot::Rocket),
        &[
            (Crumb, "You'll want a cushion in there."),
            (Crumb, "And a second cushion, for visitors."),
        ],
    ),
    say(
        At(Spot::Crates),
        &[
            (Dash, "Up you go! ... Up you GO!"),
            (Dash, "I'll come back with a RAMP!"),
        ],
    ),
    say(
        At(Spot::Robots),
        &[
            (Gasket, "Look at that. Knows just what it's for."),
            (Gasket, "It took me ninety years."),
        ],
    ),
    say(
        At(Spot::Pond(0)),
        &[
            (Blip, "There's a Blip in the pond!"),
            (Blip, "He does EVERYTHING I do! He's so NICE!"),
        ],
    ),
    say(
        At(Spot::Rocket),
        &[
            (Blip, "Knock knock! Is anybody SPACE?"),
            (Blip, "It says not YET!"),
        ],
    ),
    // birthdays
    say(
        Birthday(Blip),
        &[
            (Blip, "How OLD am I?"),
            (Gasket, "How old were you last time?"),
            (Blip, "LESS!"),
        ],
    ),
    say(
        Birthday(Blip),
        &[
            (Crumb, "Blow, dear!"),
            (Blip, "I blew ALREADY!"),
            (Burr, "That was my hat."),
        ],
    ),
    say(
        Birthday(Blip),
        &[
            (Dash, "What did you wish for?"),
            (Blip, "A PARTY!"),
            (Dash, "It WORKED!"),
        ],
    ),
    say(
        Birthday(Gasket),
        &[
            (Blip, "Are you a HUNDRED?"),
            (Gasket, "Parts of me."),
            (Blip, "Which PARTS?"),
            (Gasket, "The good ones."),
        ],
    ),
    say(
        Birthday(Gasket),
        &[
            (Crumb, "We couldn't fit all the candles."),
            (Gasket, "One will do. I'll look at it for longer."),
        ],
    ),
    say(
        Birthday(Gasket),
        &[(Burr, "Oiled your chair."), (Gasket, "You old romantic.")],
    ),
    say(
        Birthday(Crumb),
        &[
            (Crumb, "Who baked this?"),
            (Burr, "Me."),
            (Crumb, "...It's very square."),
        ],
    ),
    say(
        Birthday(Crumb),
        &[
            (Dash, "You didn't have to bake today!"),
            (Crumb, "I know! I've been shaking since noon!"),
        ],
    ),
    say(
        Birthday(Crumb),
        &[
            (Blip, "Is there a cake for the cake lady?"),
            (Gasket, "She's a mushroom, son."),
            (Blip, "Is there a cake for the MUSHROOM?"),
        ],
    ),
    say(
        Birthday(Dash),
        &[
            (Crumb, "Your card's in the post, dear."),
            (Dash, "I KNOW! I was carrying it! I didn't LOOK!"),
        ],
    ),
    say(
        Birthday(Dash),
        &[
            (Dash, "I got here in time for my OWN PARTY!"),
            (Gasket, "When did you set off?"),
            (Dash, "My LAST one!"),
        ],
    ),
    say(
        Birthday(Dash),
        &[
            (Blip, "I drew you FAST!"),
            (Dash, "Is that ME? In the BLUR?"),
            (Blip, "YES!"),
        ],
    ),
    say(
        Birthday(Burr),
        &[
            (Crumb, "Happy birthday, Burr!"),
            (Burr, "Hm."),
            (Crumb, "He's thrilled."),
        ],
    ),
    say(
        Birthday(Burr),
        &[
            (Blip, "SURPRISE!"),
            (Burr, "I saw you behind the pump."),
            (Blip, "I was SURPRISED to be there!"),
        ],
    ),
    say(
        Birthday(Burr),
        &[
            (Dash, "Speech! Speech!"),
            (Burr, "Thank you."),
            (Dash, "LONGEST ONE YET!"),
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters::{self, Face};

    #[test]
    fn a_bubble_fits_the_picture() {
        for script in SCRIPTS {
            assert!(script.lines.len() > 1);
            for (who, words) in script.lines {
                let lines = crate::talk::wrapped(words, 20.0, 330.0);
                assert!(lines.len() <= 2, "{who:?} says {words}");
                let wide = letters::width(Face::Plain, words, 20.0);
                assert!(wide < 700.0, "{wide}: {words}");
            }
        }
    }

    /// Any two of them have something to say to each other.
    #[test]
    fn every_two_can_talk() {
        for a in Who::ALL {
            for b in Who::ALL {
                if a >= b {
                    continue;
                }
                let theirs = |s: &&Script| {
                    let who = s.who();
                    s.when == Any && who.len() == 2 && who.contains(&a) && who.contains(&b)
                };
                assert!(SCRIPTS.iter().any(|s| theirs(&s)), "{a:?} and {b:?}");
            }
        }
    }
}
