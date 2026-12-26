//! Every letter that can come: who writes, when they do, the words, and what is in the envelope.
//! The first that has a reason and was never sent goes first.

use super::super::bonds::{Deed, Find};
use super::super::clock::Weekday;
use super::super::post::{From, With};
use super::super::yard::is_a_sight;
use super::Quiz;
use crate::decor::{Piece, Set, Use};
use crate::folk_art::Who;
use crate::{Ask, Stage, World};

pub struct Note {
    /// What a save calls it: never change one.
    pub name: &'static str,
    pub from: From,
    pub when: fn(&World) -> bool,
    pub words: &'static [&'static str],
    pub with: With,
}

fn level(w: &World, who: Who, at: u32) -> bool {
    w.town.life.bond(who).level >= at
}

fn day(w: &World, at: u32) -> bool {
    w.town.life.day >= at
}

fn did(w: &World, deed: Deed) -> bool {
    w.town.life.memos.iter().any(|m| m.deed == deed)
}

/// How many pieces worth a look stand about.
fn sights(w: &World) -> usize {
    w.pieces().filter(|(it, _)| is_a_sight(it.piece)).count()
}

fn done(w: &World, ask: Ask) -> bool {
    w.town.told(ask).stage == Stage::Done
}

fn said(w: &World, quiz: Quiz, answer: bool) -> bool {
    w.town.life.answers.contains(&(quiz, answer))
}

const fn note(
    name: &'static str,
    from: From,
    with: With,
    when: fn(&World) -> bool,
    words: &'static [&'static str],
) -> Note {
    Note {
        name,
        from,
        when,
        words,
        with,
    }
}

const CRUMB: From = From::Folk(Who::Crumb);
const BURR: From = From::Folk(Who::Burr);
const DASH: From = From::Folk(Who::Dash);
const GASKET: From = From::Folk(Who::Gasket);
const BLIP: From = From::Folk(Who::Blip);

pub static LETTERS: &[Note] = &[
    note(
        "welcome",
        DASH,
        With::Cogs(3),
        |_| true,
        &[
            "Dear Farmer,",
            "This is a test of your mailbox. If you can read this, it works! If you can't, please write and tell me.",
            "There are three cogs in here. They were rattling about in my bag, and they sounded lonely.",
        ],
    ),
    // what was done
    note(
        "cave_won",
        BURR,
        With::Cogs(6),
        |w| w.mine.cleared,
        &[
            "Farmer.",
            "Cave's quiet. Slept through for the first time in years. Woke up and didn't know what to do with it.",
            "Enclosed: what a night's sleep is worth. I worked it out.",
        ],
    ),
    // the day after a birthday
    note(
        "party_blip",
        BLIP,
        With::A(Find::Button),
        |w| did(w, Deed::Party(Who::Blip)),
        &[
            "THANK YOU FOR COMING TO MY BIRTHDAY!",
            "I SAVED YOU SOME CAKE, AND THEN I ATE IT, SO YOU DIDN'T HAVE TO WORRY ABOUT IT.",
            "HERE IS THE BUTTON FROM INSIDE THE CAKE. I DON'T KNOW WHOSE CAKE HAS BUTTONS.",
        ],
    ),
    note(
        "party_gasket",
        GASKET,
        With::Cogs(6),
        |w| did(w, Deed::Party(Who::Gasket)),
        &[
            "Dear friend,",
            "Thank you for coming to the pond. I've had a good many birthdays, and I don't recall better company at any of them.",
            "I don't recall most of them. But I'd stand by it.",
        ],
    ),
    note(
        "party_crumb",
        CRUMB,
        With::Pieces(Piece::FlowerBox, 2),
        |w| did(w, Deed::Party(Who::Crumb)),
        &[
            "Dear Farmer,",
            "Thank you for a lovely party. I had two pieces of Burr's cake, so that he'd see me have two pieces.",
            "These are from my own window. They're used to being talked to, so do.",
        ],
    ),
    note(
        "party_dash",
        DASH,
        With::A(Find::Ticket),
        |w| did(w, Deed::Party(Who::Dash)),
        &[
            "Dear Friend,",
            "Thank you for coming to my party! You came all that way, and you were EARLY! I've told everyone! I said, some people just have it.",
            "This was in my hat. My other hat. The party one.",
        ],
    ),
    note(
        "party_burr",
        BURR,
        With::Pieces(Piece::Brazier, 1),
        |w| did(w, Deed::Party(Who::Burr)),
        &[
            "Farmer.",
            "You came to the birthday. You didn't make a fuss. That was the best of the lot.",
            "Made you a fire to sit by. Don't thank me. It's how I say it.",
        ],
    ),
    // parcels, and who they are from
    note(
        "parcel_burr",
        BURR,
        With::Pieces(Piece::GardenBot, 1),
        |w| w.decor.begun && level(w, Who::Burr, 3),
        &[
            "Farmer.",
            "Made a small robot out of what was left over. It doesn't work. I mean it doesn't do any work. It says hello.",
            "Thought of your place. It's too cheerful for mine.",
        ],
    ),
    note(
        "parcel_crumb",
        CRUMB,
        With::Pieces(Piece::Parasol, 1),
        |w| w.decor.begun && level(w, Who::Crumb, 3),
        &[
            "Dear Farmer,",
            "I've sent you a table. A person who works that hard ought to have somewhere to put a cup down.",
            "The cloth is my second best. The best one has gravy on it, and a long story.",
        ],
    ),
    note(
        "parcel_dash",
        DASH,
        With::Pieces(Piece::Balloons, 1),
        |w| w.decor.begun && level(w, Who::Dash, 3),
        &[
            "Dear Friend,",
            "I'm sending you some balloons! They weigh LESS than nothing, so the stamp was FREE! They owed ME a stamp!",
            "Tie them to something. I tied them to the letter, and I had to chase it.",
        ],
    ),
    note(
        "parcel_gasket",
        GASKET,
        With::Pieces(Piece::Gramophone, 1),
        |w| w.decor.begun && level(w, Who::Gasket, 3),
        &[
            "Dear friend,",
            "This stood in the canteen at the works. When they shut the gates I carried it home, and I've never dared play it.",
            "You play it. I'll hear it from here.",
        ],
    ),
    note(
        "parcel_blip",
        BLIP,
        With::Pieces(Piece::GlowCaps, 2),
        |w| w.decor.begun && level(w, Who::Blip, 3),
        &[
            "HI!",
            "THESE GREW IN MY SHOE. I DON'T HAVE SHOES. SO I DON'T KNOW WHOSE SHOE. BUT THEY LAUGH IF YOU POKE THEM.",
            "NOW THEY'RE YOURS. SAY HI TO THEM FROM ME. I ALREADY MISS THEM. IT'S FINE.",
        ],
    ),
    // somebody who only ever sees the farm from above
    note(
        "passer_1",
        From::Far("somebody passing over"),
        With::Pieces(Piece::Lantern, 2),
        |w| {
            w.pieces()
                .filter(|(it, _)| it.piece.card().touch == Some(Use::Light))
                .count()
                >= 2
        },
        &[
            "To whoever lives on the small green planet:",
            "I fly by your side of the sky on the night run. It has always been dark there. Last night there was a light on.",
            "You don't know me. I just wanted to say that I saw it. Here are two more, if you have the room.",
        ],
    ),
    note(
        "passer_2",
        From::Far("somebody passing over"),
        With::Pieces(Piece::StarPath, 8),
        |w| w.town.life.post.kept.iter().any(|n| n == "passer_1") && sights(w) >= 16,
        &[
            "To the small green planet, again:",
            "I set my watch by you now. Left at the big rock, on past the comet, and then there you are, all lit up.",
            "My relief pilot asked what I was smiling at. I said, neighbors.",
        ],
    ),
    note(
        "passer_3",
        From::Far("somebody passing over"),
        With::Pieces(Piece::StarBowl, 1),
        |w| w.town.life.post.kept.iter().any(|n| n == "passer_2") && sights(w) >= 30,
        &[
            "Dear green planet,",
            "They've changed my route. It's quicker, they say. It goes round the other side, and there's nothing there.",
            "I asked for the old one back. I said there was somebody I had to wave to. They looked at my face, and they said yes.",
        ],
    ),
    note(
        "cave_garden",
        From::Far("the cave"),
        With::Pieces(Piece::ToothFence, 6),
        |w| w.mine.cleared && w.pieces().any(|(it, _)| it.piece.card().set == Set::Cavern),
        &[
            "TO WRENCH PERSON.",
            "I HEAR YOU PUT CAVE THINGS IN YOUR GARDEN. GOOD TASTE. I HAVE THE SAME LAMP.",
            "HERE ARE SOME TEETH. THEY ARE NOT MINE. DO NOT ASK WHOSE. NEVER ASK A CAVE THAT.",
        ],
    ),
    note(
        "brute",
        From::Far("the cave"),
        With::A(Find::Stone),
        |w| w.mine.cleared && day(w, 3),
        &[
            "TO WRENCH PERSON.",
            "I HAVE NEW CAVE. IT IS BIGGER. IT HAS A VIEW. I SHOULD HAVE MOVED YEARS AGO.",
            "THIS IS A ROCK FROM IT. NO HARD FEELINGS. ROCK IS HARD THOUGH.",
        ],
    ),
    note(
        "furrow",
        GASKET,
        With::Nothing,
        |w| w.round > 0 && level(w, Who::Gasket, 1),
        &[
            "Dear young person,",
            "I walked your long furrow today, all the way round. I met myself coming back. He looked well.",
            "It's good straight work. I wanted somebody to have told you so in writing.",
        ],
    ),
    note(
        "full",
        CRUMB,
        With::Nothing,
        |w| w.planet == 0 && did(w, Deed::Full),
        &[
            "Dear one,",
            "So the rocket is full. I'm not one to fuss. Have you packed a scarf? I know it's space. Pack a scarf.",
            "Wherever you come down, there will be a letter from me by the second morning. I've already posted it.",
        ],
    ),
    // friendship
    note(
        "crumb_friend",
        CRUMB,
        With::Cogs(4),
        |w| level(w, Who::Crumb, 2),
        &[
            "Dear Farmer,",
            "I have written down my plain bun for you. Flour, water, a pinch of salt, and then you go and do something else for an hour, and that's the secret.",
            "Buy yourself something silly with the enclosed.",
        ],
    ),
    note(
        "burr_friend",
        BURR,
        With::A(Find::Spring),
        |w| level(w, Who::Burr, 2),
        &[
            "Farmer.",
            "Not much for letters. Good bench weather. Thought of you when I found this. It hums.",
            "B.",
        ],
    ),
    note(
        "dash_friend",
        DASH,
        With::A(Find::Ticket),
        |w| level(w, Who::Dash, 2),
        &[
            "Dear Friend (I'm allowed to write that now!),",
            "I wrote this at the post office, and then I put it in my bag, and then I carried it to you, and the whole way I was thinking: that's MY letter in there!",
            "Here's a ticket. I don't know where it goes. We could find out!",
        ],
    ),
    note(
        "gasket_friend",
        GASKET,
        With::A(Find::Button),
        |w| level(w, Who::Gasket, 2),
        &[
            "Dear friend,",
            "I found my old service book. Under \"Remarks\" somebody has written \"satisfactory\". Eleven years I've been proud of that.",
            "Under it I've written \"has a friend with a farm\". I think that tops it.",
        ],
    ),
    note(
        "blip_friend",
        BLIP,
        With::A(Find::Stone),
        |w| level(w, Who::Blip, 2),
        &[
            "DEAR FARMR",
            "THIS IS A LETER. GASKET IS HELPING ME SPEL. HE IS ASLEEP.",
            "I LIKE YOU MORE THAN PEAS. THIS IS MY ROCK. HER NAME IS ROCK. BE NICE TO HER.",
        ],
    ),
    note(
        "crumb_old",
        CRUMB,
        With::Nothing,
        |w| level(w, Who::Crumb, 4),
        &[
            "My dear,",
            "I've put your name on a hook by the oven. There's an apron on it. You don't have to do anything about that.",
            "I just like how it looks, five hooks and all of them full.",
        ],
    ),
    note(
        "burr_old",
        BURR,
        With::Cogs(10),
        |w| level(w, Who::Burr, 4),
        &[
            "Farmer.",
            "I've gone through the books. Boots, grease, rods and so on. I find I overcharge everybody, by habit. What's in this envelope is your share of it.",
            "Don't check my sums.",
        ],
    ),
    note(
        "dash_old",
        DASH,
        With::Nothing,
        |w| level(w, Who::Dash, 4),
        &[
            "Dear, dear Friend,",
            "I worked out how far I've carried your letters. It's four times round the planet! If you put all my hellos to you end to end, they'd reach your door.",
            "They do, actually. That's where I left them.",
        ],
    ),
    note(
        "gasket_old",
        GASKET,
        With::Nothing,
        |w| level(w, Who::Gasket, 4),
        &[
            "Dear friend,",
            "The bench has two ends. For a long time I thought that was a waste of a bench.",
            "Yours, sitting on the left,",
        ],
    ),
    note(
        "blip_old",
        BLIP,
        With::A(Find::Crumb),
        |w| level(w, Who::Blip, 4),
        &[
            "Dear Farmer",
            "I can spell now. I did this one by myself. When I'm big I'm still going to be your friend, only with longer arms.",
            "This fell off a star. I was saving it for when I was sad, but I'm not.",
        ],
    ),
    // the week
    note(
        "tunesday",
        GASKET,
        With::Nothing,
        |w| w.weekday() == Weekday::Weldsday && !did(w, Deed::Joined(Weekday::Tunesday)),
        &[
            "Dear neighbor,",
            "We had the band out on Tunesday. There was a gap in the dancing about the size of a farmer.",
            "No matter! It comes round every week. So do I, if I'm wound.",
        ],
    ),
    note(
        "danced",
        CRUMB,
        With::Nothing,
        |w| did(w, Deed::Joined(Weekday::Tunesday)),
        &[
            "Dear Farmer,",
            "About your dancing. My sister used to say there are two kinds: the kind you do for looking at, and the kind you do because the floor's there.",
            "Yours is the second kind. Don't ever let anybody teach you.",
        ],
    ),
    note(
        "star",
        BLIP,
        With::A(Find::Crumb),
        |w| day(w, 6),
        &[
            "DEAR FARMR",
            "A STAR FELL IN MY SOUP. I GOT IT OUT WITH A SPOON. YOU CAN HAVE SOME.",
            "THE SOUP IS ALSO GOOD NOW.",
        ],
    ),
    // answers they were given
    note(
        "glue",
        BURR,
        With::Nothing,
        |w| said(w, Quiz::Hammer, false),
        &[
            "Farmer.",
            "Tried glue. As you said. On a chair.",
            "I am writing this from the chair. Come by when you can. Bring a hammer.",
        ],
    ),
    note(
        "hammer",
        BURR,
        With::Nothing,
        |w| said(w, Quiz::Hammer, true),
        &[
            "Farmer.",
            "You said hammer. I've made one with your name on. It's upside down, so that you can read it when it's hanging up.",
            "It took me a while to see why it looked wrong. It doesn't, now.",
        ],
    ),
    note(
        "dog",
        BLIP,
        With::Nothing,
        |w| said(w, Quiz::Pet, true),
        &[
            "DEAR FARMR",
            "I AM GETTING READY FOR THE DOG. I HAVE A BOWL AND A STICK AND I PRACTIST BEING LICKED. DASH HELPT.",
            "WHEN DOES IT COME",
        ],
    ),
    note(
        "snail",
        DASH,
        With::Nothing,
        |w| said(w, Quiz::Pet, false),
        &[
            "Dear Friend,",
            "Blip has asked me if I would like to be a pet. The terms are very good! There's a bowl.",
            "I said I'd think about it. I've thought about it. May I be a pet AND do the mail? Please advise.",
        ],
    ),
    // from a long way off
    note(
        "sister",
        From::Far("Auntie Crumb's sister"),
        With::Nothing,
        |w| level(w, Who::Crumb, 1),
        &[
            "To the Farmer,",
            "We have not met. My sister writes about you a good deal, mostly about whether you've eaten. HAVE you? I have to tell her something.",
            "It is raining cheese here on the big moon. It does that.",
        ],
    ),
    note(
        "sister_buns",
        From::Far("Auntie Crumb's sister"),
        With::A(Find::Shell),
        |w| level(w, Who::Crumb, 3),
        &[
            "To the Farmer, again,",
            "I burned the buns. I burn them every time, and I tell her every time, because then she writes back.",
            "They are not really burned. I am an excellent baker. This stays between us and the shell.",
        ],
    ),
    note(
        "seeds",
        From::Far("Hop & Daughter, Seeds"),
        With::Cogs(5),
        |w| day(w, 2),
        &[
            "Valued Customer,",
            "Our records show that you have planted several of our seeds, and that they have opened their eyes and looked at you. This is normal.",
            "Please accept these cogs and do not mention it to the other customers.",
        ],
    ),
    note(
        "rockets",
        From::Far("the Rocket People"),
        With::Nothing,
        |w| w.cargo[0] + w.cargo[1] > w.goal(),
        &[
            "Dear Owner,",
            "Your rocket is now more than half full of fruit. We built it for science. We've had a meeting about it.",
            "We have decided that it is science. Carry on.",
        ],
    ),
    note(
        "wrong",
        From::Far("somebody else"),
        With::A(Find::Feather),
        |w| day(w, 4),
        &[
            "Dear Harold,",
            "The parrot is much better, and has forgiven you. He says so all day. I have put in one of his feathers, so you'll know he means it.",
            "Come home soon. Bring the ladder.",
        ],
    ),
    note(
        "harold",
        From::Far("Harold"),
        With::Nothing,
        |w| day(w, 7) && w.town.life.post.kept.iter().any(|n| n == "wrong"),
        &[
            "Dear Stranger,",
            "I believe you may have had a letter of mine. If it was from the parrot, please tell him yes. If it was about the ladder, I never got it.",
            "Many thanks, Harold (up here)",
        ],
    ),
    note(
        "sock",
        From::Far("the Laundry"),
        With::A(Find::Sock),
        |w| day(w, 5),
        &[
            "To Whom It May Fit,",
            "We have your sock. We have had it for some time. It has been very well behaved.",
            "The other one says it is happy where it is.",
        ],
    ),
    note(
        "moon",
        From::Far("the Moon"),
        With::Nothing,
        |w| day(w, 9),
        &[
            "Hello,",
            "I see you, most nights. You wave at the robots when you think that nobody's looking.",
            "I just wanted you to know that somebody thinks it's nice.",
        ],
    ),
    note(
        "survey",
        From::Far("the Planet Office"),
        With::Cogs(4),
        |w| day(w, 11),
        &[
            "Dear Resident,",
            "Please confirm that your planet is: (a) round, (b) yours, (c) still there. If any of these have changed, use the green form.",
            "There is no green form. Here is a refund for it.",
        ],
    ),
    // favors remembered
    note(
        "plum",
        BLIP,
        With::Nothing,
        |w| done(w, Ask::Friend) && day(w, 3),
        &[
            "DEAR FARMR",
            "PROFESSOR PLUM IS FINE. HE IS IN HIS POT. HE LOOKS SAD BUT THAT IS HIS FACE.",
            "HE SAYS HI. HE DID NOT SAY IT. I COULD TELL.",
        ],
    ),
    note(
        "street_pie",
        CRUMB,
        With::Cogs(5),
        |w| done(w, Ask::StreetPie),
        &[
            "Dear Farmer,",
            "They're still talking about that pie. Gasket had none and has told everybody how it tasted.",
            "I found these in the bottom of the dish. I think they're yours. I think everything in that dish was yours.",
        ],
    ),
    // on the second planet, from those who stayed
    note(
        "moss_crumb",
        CRUMB,
        With::Nothing,
        |w| w.planet > 0,
        &[
            "Dear one,",
            "I told you there'd be a letter! It's very quiet here. I keep making one bun too many, and then I send it to you, so if this envelope is flat, that was a bun.",
            "I'll come over with the mail, now and then. Leave a light on.",
        ],
    ),
    note(
        "moss_burr",
        BURR,
        With::Cogs(5),
        |w| w.planet > 0 && level(w, Who::Burr, 1),
        &[
            "Farmer.",
            "Your old farm's all right. I look in. The crates miss you. I didn't ask, they said.",
            "Hear it's soft over there. Put boards under anything heavy. Including yourself.",
        ],
    ),
    note(
        "moss_gasket",
        GASKET,
        With::Nothing,
        |w| w.planet > 0 && level(w, Who::Gasket, 1),
        &[
            "Dear friend,",
            "A new planet at your age! I went to new planets at my age. I'd get there, and it was always crates.",
            "Look up, now and then. That's us, the yellow one. I'm waving. Give it a minute, it's a long arm.",
        ],
    ),
    // any day at all, when there is nothing else
    note(
        "recipe",
        CRUMB,
        With::Nothing,
        |w| day(w, 8),
        &[
            "Dear Farmer,",
            "Droopberry fool: take twelve droopberries, and tell them they are doing very well. Now you are the fool.",
            "It's an old joke. It's nicer with cream.",
        ],
    ),
    note(
        "weather",
        DASH,
        With::Nothing,
        |w| day(w, 10),
        &[
            "Dear Friend,",
            "Nothing happened today! I thought you'd like to know. It was one of the nicest nothings I've ever been in.",
            "It'll be yesterday by the time you read this. It was a good one!",
        ],
    ),
    note(
        "list",
        GASKET,
        With::Nothing,
        |w| day(w, 12),
        &[
            "Things I have learned, by Gasket:",
            "One. Lift with the legs. Two. Sit when there's a chair. Three. There's nearly always a chair. Four. If somebody's carrying the other end, thank them.",
            "Thank you.",
        ],
    ),
];
