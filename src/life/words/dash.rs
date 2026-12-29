//! Dash, who carries the mail: the fastest snail on the route, and glad of every step of it.

use super::*;

pub static VOICE: Voice = Voice {
    says: &[
        Say(
            On::Any,
            0,
            &["Can't stop! Well. I can. I'm actually very good at it."],
        ),
        Say(
            On::Any,
            0,
            &["I overtook a rock today! It was rolling the other way, but STILL."],
        ),
        Say(
            On::Any,
            0,
            &["People say \"snail mail\" as if it's a joke. It's a promise."],
        ),
        Say(
            On::Any,
            0,
            &["I know every stone on this planet. That one's Gerald."],
        ),
        Say(
            On::Any,
            0,
            &["The secret of a long road is to like the bit you're on."],
        ),
        Say(
            On::Any,
            0,
            &["I timed myself round the planet. I ran out of sand. Then I ran out of glass."],
        ),
        Say(
            On::Any,
            0,
            &["Whoever invented hills never had to iron one."],
        ),
        Say(
            On::Any,
            0,
            &[
                "If you see a shiny trail, that's me. It's so I can find my way back. And so can you!",
            ],
        ),
        Say(
            On::Any,
            1,
            &["I practiced waving all the way here. Watch. ... That was it. Did you see it?"],
        ),
        Say(
            On::Any,
            1,
            &[
                "Somebody sent an empty envelope. I delivered it very carefully. It might be a mood.",
            ],
        ),
        Say(
            On::Any,
            1,
            &[
                "I never read the postcards! I just know that the weather's nice and Mom sends love.",
            ],
        ),
        Say(
            On::Any,
            2,
            &["I save your letters for last, so I arrive at yours with nothing else to do."],
        ),
        Say(
            On::Any,
            2,
            &["Do you ever think how far a hello has to come? I do. I carry them."],
        ),
        Say(
            On::Any,
            2,
            &[
                "My shell's got a spare room. It's very small. It's where I keep nice things people said.",
            ],
        ),
        Say(
            On::Any,
            3,
            &[
                "I tried going faster, just once, to tell you something. I forgot what it was. It was hi!",
            ],
        ),
        Say(
            On::Any,
            3,
            &["You're on my map now. Not the post's map. Mine. It's got five places on it."],
        ),
        Say(
            On::Any,
            4,
            &[
                "If I ever get lost, I'll head for your farm. I've already worked out it's downhill.",
            ],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["Morning! I set off yesterday, to be on time."],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["The early snail gets... well, the late worm. But we have a lovely chat."],
        ),
        Say(
            On::In(Part::Morning),
            1,
            &["Good morning! There's dew. It's like a red carpet, but for me."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["Midday round! It's the same as the morning round. I'm still on it."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["Hot on the path today. I'm leaving more of a puddle than a trail."],
        ),
        Say(
            On::In(Part::Evening),
            0,
            &["Bag's empty! I love it empty. It means everybody's got theirs."],
        ),
        Say(
            On::In(Part::Evening),
            1,
            &["Evenings, I take the scenic route home. It's the same route. I look up."],
        ),
        Say(
            On::In(Part::Night),
            0,
            &["You're up late! I'm early. We've met in the middle!"],
        ),
        Say(
            On::In(Part::Night),
            1,
            &[
                "I sort by moonlight. Everything's addressed to somebody. Isn't that nice, at night?",
            ],
        ),
        Say(
            On::Day(Weekday::Bunday),
            0,
            &["Bunday! I deliver the buns. Some of them. Most of them. There were nine."],
        ),
        Say(
            On::Day(Weekday::Tunesday),
            0,
            &["The band's on tonight! I'm the dancing. Look for a sort of slow swoosh."],
        ),
        Say(
            On::Day(Weekday::Weldsday),
            0,
            &["Burr gets parcels marked \"secret, do not shake\". I shook ONE. It said clunk."],
        ),
        Say(
            On::Day(Weekday::Thirstday),
            0,
            &["Picnic by the big pond tonight! I should set off now. I'll set off now."],
        ),
        Say(
            On::Day(Weekday::Fryday),
            0,
            &[
                "Fryday supper! I'm bringing the salt. No, wait. I'm bringing the PEPPER. Salt and I don't mix.",
            ],
        ),
        Say(
            On::Day(Weekday::Starday),
            0,
            &["Stars come down tonight. That's just very old mail, if you think about it."],
        ),
        Say(
            On::Day(Weekday::Snoozeday),
            0,
            &[
                "No post on Snoozeday! I went out anyway. Force of habit. Force of one habit, very slowly.",
            ],
        ),
        Say(
            On::Evening(Weekday::Bunday),
            0,
            &["I've carried heavier things than that story, but none with more in them!"],
        ),
        Say(
            On::Evening(Weekday::Tunesday),
            0,
            &["This is me dancing! It's quite an old dance. I started it last Tunesday."],
        ),
        Say(
            On::After,
            0,
            &["I lap the statue every Weldsday! One lap! I'll be done by Thirstday!"],
        ),
        Say(
            On::After,
            0,
            &["Burr's polishing you! Does it tickle? It'd tickle me!"],
        ),
        Say(
            On::Evening(Weekday::Weldsday),
            0,
            &["I think it's a mailbox! A really, really tall one! For really tall news!"],
        ),
        Say(
            On::Evening(Weekday::Thirstday),
            0,
            &["I'm not allowed to dive. I'd be fine! It's the shell. I float upside down."],
        ),
        Say(
            On::Evening(Weekday::Fryday),
            0,
            &["Pass the peas? No rush. I'm still on the soup. It was soup last week, wasn't it."],
        ),
        Say(
            On::Evening(Weekday::Starday),
            0,
            &["That one's going to Crumb's sister! And that one's return to sender."],
        ),
        Say(
            On::Did(Deed::Woke),
            0,
            &["Your new robot waved at me! Then it waved at a crate. Friendly! I like it!"],
        ),
        Say(
            On::Did(Deed::BigCan),
            0,
            &["That's a big can! If it ever leaks near me, no hard feelings. Lovely, in fact."],
        ),
        Say(
            On::Did(Deed::Learned),
            0,
            &["Robots that know \"then\"! That's all a mail round is. Then, then, then, home!"],
        ),
        Say(
            On::Did(Deed::Welded),
            0,
            &["You fixed the tractor! Is it fast? Is it FASTER THAN ME? Don't answer."],
        ),
        Say(
            On::Did(Deed::Round),
            0,
            &["You plowed the whole way round! I could follow it! I'd never have to turn again!"],
        ),
        Say(
            On::Did(Deed::Full),
            0,
            &["Your rocket's full! Leave a forwarding address. Actually, I'll just come along."],
        ),
        Say(
            On::Did(Deed::Landed),
            0,
            &["We're HERE! I was in the nose cone! I've had the best view of a door for two days!"],
        ),
        Say(
            On::Did(Deed::Baked),
            0,
            &[
                "Was that a warm pie? Did it make you quick? Don't race me. Not today. I had a big lunch.",
            ],
        ),
        Say(
            On::Did(Deed::MendedPan),
            0,
            &[
                "You mended a pan! I delivered that pan. Then I delivered a thank-you for the pan. Then this.",
            ],
        ),
        Say(
            On::Did(Deed::Shopped),
            0,
            &[
                "Something from Burr's shelf! He gift-wraps, you know. It's all bolts, but he gift-wraps.",
            ],
        ),
        Say(
            On::Did(Deed::Dressed),
            0,
            &["New overalls! I nearly didn't know you. I'd have had to leave a card."],
        ),
        Say(
            On::Did(Deed::Traded),
            0,
            &["You've been trading! I swapped a stamp once. For a better stamp. What a day."],
        ),
        Say(
            On::Did(Deed::OddJob),
            0,
            &[
                "You did a job from the board! I pinned that one up! It took me all morning. It's a high pin.",
            ],
        ),
        Say(
            On::Did(Deed::Mailed),
            0,
            &[
                "WHOOSH! Did you see your crops go? That's express. I don't like to talk about express.",
            ],
        ),
        Say(
            On::Did(Deed::Oiled),
            0,
            &["Your robots glide now! Welcome to gliding, I told them! It's the only way!"],
        ),
        Say(
            On::Did(Deed::Harvest),
            0,
            &["All that picking! I counted from the path. I got to twelve, and you'd finished."],
        ),
        Say(
            On::Did(Deed::Cleared),
            0,
            &["The cave's clear! I had a letter for him, you know. I never dared. It was a bill."],
        ),
        Say(
            On::Did(Deed::ThrownOut),
            0,
            &[
                "You came out of that cave quicker than I've ever done ANYTHING. I was so impressed!",
            ],
        ),
        Say(
            On::Did(Deed::SetUp),
            0,
            &["An extractor! So the rock comes to YOU now? You've invented mail!"],
        ),
        Say(
            On::Did(Deed::Gave(Who::Crumb)),
            0,
            &["Auntie Crumb read me the label on your present. There was no label. She made one."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Burr)),
            0,
            &["Burr said four whole words about your present! In a ROW!"],
        ),
        Say(
            On::Did(Deed::Gave(Who::Gasket)),
            0,
            &[
                "Gasket's been polishing something you gave him. He's nearly through to the other side.",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Blip)),
            0,
            &[
                "Blip tried to post your present to Blip, so it could arrive again. I've got it here. Shh.",
            ],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Tunesday)),
            0,
            &["We danced! I'm still doing it a little. Can you tell? It's this side."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Starday)),
            0,
            &[
                "What did you wish for? Don't tell me! Unless it's a letter. Then tell me, I'll look into it.",
            ],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Thirstday)),
            0,
            &["That was my favorite picnic! I've only just finished walking home from it."],
        ),
        Say(
            On::Farm,
            0,
            &["Farm delivery! It's me. I'm the delivery. Hello!"],
        ),
        Say(
            On::Farm,
            1,
            &["I came by the long row. I came by it for most of the morning. Nice row!"],
        ),
        Say(
            On::Crew(2),
            1,
            &[
                "Your robots all have places to be! I love it here. It's like a sorting room, with sky.",
            ],
        ),
        Say(
            On::NoPost,
            2,
            &[
                "I don't have any mail for you. I just thought I'd come and not have any mail for you.",
            ],
        ),
        Say(
            On::Helped,
            3,
            &[
                "I took what was in your crates along to the rocket. It was on my way! Everything is.",
            ],
        ),
        Say(
            On::Ripe,
            0,
            &["Something's ripe! They all followed me with their eyes. I felt like a parade."],
        ),
        Say(
            On::Filling,
            0,
            &["Your rocket's over halfway! I know halfway well. I'm nearly always there."],
        ),
        Say(
            On::Robots(4),
            0,
            &[
                "Four robots! One each for the four corners of the planet. It's round? Then I've been had.",
            ],
        ),
        Say(
            On::Letters,
            0,
            &[
                "There's something in your mailbox, by the rocket! I put it there with my own two eyes!",
            ],
        ),
        Say(
            On::Ribbon,
            0,
            &[
                "Your ribbon flutters! I'd love to flutter. I've asked about it. It's a speed thing.",
            ],
        ),
        Say(
            On::Boots,
            0,
            &[
                "Are those springs? In your BOOTS? Is that allowed? Is that allowed for FEET, plural?",
            ],
        ),
        Say(
            On::Knows(Who::Burr),
            2,
            &["Burr asked me when you're next in town. He said \"no reason\". He said it twice!"],
        ),
        Say(
            On::Knows(Who::Crumb),
            2,
            &["Crumb's told her sister all about you. I know, because it took two stamps."],
        ),
        Say(
            On::Present,
            1,
            &["I keep <gift> from you right at the top of the bag. So it can see out."],
        ),
        Say(
            On::Secret(1, 5),
            0,
            &["I passed Burr's thing at night. I said good evening to it. It seemed only polite."],
        ),
        Say(
            On::Secret(6, 6),
            0,
            &["There's a you on the square! Now you can be in two places! That's my DREAM!"],
        ),
        Say(
            On::Dry,
            0,
            &["The lake dried up, so I can go straight across! It saves me a week!"],
        ),
        Say(
            On::Dry,
            0,
            &[
                "Snails like it damp, so I carry my own puddle. It's in the bag. It's under your mail.",
            ],
        ),
        Say(
            On::Dry,
            1,
            &["A pipe could take water all the way to a row! Could it take a letter? A thin one?"],
        ),
        Say(
            On::Dark,
            0,
            &["I put a letter in a mushroom today! It had a face! It looked like a mailbox!"],
        ),
        Say(
            On::Dark,
            0,
            &["Nobody can see how slow I am here! I could be going REALLY fast!"],
        ),
        Say(
            On::Dark,
            1,
            &["The light goes round once, and I've gone this far! Look! This far!"],
        ),
        Say(
            On::DryPicnic,
            0,
            &["I can swim here! I've been to the middle and back! On foot!"],
        ),
        Say(
            On::Main,
            0,
            &["There's a ROAD here! For my mail! I've very nearly been to the end of it!"],
        ),
        Say(
            On::Main,
            1,
            &["The clock and I set off together this morning. It won. It ALWAYS wins."],
        ),
        Say(
            On::Moss,
            0,
            &[
                "The moss is so springy! I did a whole meter before breakfast. Yesterday's breakfast.",
            ],
        ),
        Say(
            On::Moss,
            0,
            &["Every day somebody from home comes over with the parcels. I do the stamps myself."],
        ),
        Say(
            On::Moss,
            1,
            &[
                "Two planets on one route! They said it couldn't be done. They said it couldn't be done by ME.",
            ],
        ),
        Say(
            On::Said(Quiz::Slow, true),
            0,
            &["I told everyone you'd take the long way. They all said, \"with Dash?\" I said YES!"],
        ),
        Say(
            On::Said(Quiz::Slow, false),
            0,
            &["You like the short way. That's all right! I'll wave as you go by. Twice, probably."],
        ),
        Say(
            On::Did(Deed::Decorated),
            0,
            &[
                "There's something NEW at your place! I came round the corner and I had to come round it AGAIN!",
            ],
        ),
        Say(
            On::Did(Deed::Decorated),
            1,
            &[
                "I nearly delivered a letter to your new thing! It looked so much like somebody lived there!",
            ],
        ),
        Say(
            On::Sees(Set::Fairground),
            0,
            &["A FAIR! On a FARM! I could stay all day! I'm a snail! I probably WILL!"],
        ),
        Say(
            On::Sees(Set::Fairground),
            1,
            &[
                "I delivered to a fair once! It had moved on by the time I got there! And now it's HERE!",
            ],
        ),
        Say(
            On::Sees(Set::Farmyard),
            0,
            &["This is so cozy! I'd slow down to look at it, but, well! You know!"],
        ),
        Say(
            On::Sees(Set::Stargazer),
            0,
            &["I've been past most of the stars, on my route! These are the friendliest!"],
        ),
        Say(
            On::Sees(Set::Tinworks),
            0,
            &["It's so SHINY! I saw a very fast snail in it! It was ME!"],
        ),
        Say(
            On::Sees(Set::Cavern),
            0,
            &[
                "Ooh, it GLOWS! I wish my parcels did that! I'd never lose one again! I've never lost one! Much!",
            ],
        ),
        Say(
            On::Sees(Set::Keepsakes),
            0,
            &["You WON that! By DOING something! I'd put it on the letterhead!"],
        ),
        Say(
            On::By(Piece::Carousel),
            0,
            &[
                "I went round eleven times! It's the fastest I've ever BEEN! And I didn't have to do ANYTHING!",
            ],
        ),
        Say(
            On::By(Piece::Balloons),
            0,
            &[
                "I tied one to my shell! Just for a minute! My feet left the ground! My FOOT left the ground!",
            ],
        ),
        Say(
            On::By(Piece::FlagPole),
            0,
            &["Flags! I always feel like I've won when I go under them! I go under them a LOT!"],
        ),
        Say(
            On::By(Piece::Popcorn),
            0,
            &["I've had six bags! It's mostly air! I'm mostly air! We get on!"],
        ),
        Say(
            On::By(Piece::Gramophone),
            0,
            &["It's a record of a slow song! Finally! Somebody who understands me!"],
        ),
        Say(
            On::By(Piece::LittleRocket),
            0,
            &[
                "A rocket MY size! Imagine the post! Imagine it! Whoosh! \"Letter for you!\" Whoosh!",
            ],
        ),
        Say(
            On::By(Piece::Kite),
            0,
            &[
                "It goes up, and it stays on its string, and it's HAPPY about it! I think about that a lot!",
            ],
        ),
        Say(
            On::By(Piece::Fountain),
            0,
            &[
                "A fountain! For looking at! It just goes up and comes down, and nobody minds! Lovely!",
            ],
        ),
        Say(
            On::By(Piece::Checkers),
            0,
            &[
                "A dance floor! I can do the slow one! And the very slow one! Watch! ... That was both!",
            ],
        ),
        Say(
            On::Yard(12),
            0,
            &[
                "\"Turn left at the thing with the lights.\" That's how I tell people where you live now! It's a LANDMARK!",
            ],
        ),
        Say(
            On::Yard(12),
            2,
            &[
                "I've put your farm on my postcards! The far-off stops all want to know who lives there! I say, MY FRIEND!",
            ],
        ),
        Say(
            On::Yard(30),
            0,
            &[
                "It takes me two mornings to look at everything at yours! I plan my whole WEEK around it!",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            0,
            &["I got here FIRST! I set off yesterday! It was worth every INCH!"],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            1,
            &[
                "I'm always AT people's doors, and then I go! And tonight I get to STAY! I don't know where to put my BAG!",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            2,
            &[
                "I brought you a letter! It says \"Thank you for having me!\" I haven't written it yet! It's in progress!",
            ],
        ),
        Say(
            On::Birthday(Who::Dash),
            0,
            &[
                "It's MY birthday! And I had to deliver my own CARDS! I kept going, \"Ooh, who's THIS for?\"",
            ],
        ),
        Say(
            On::Birthday(Who::Dash),
            0,
            &[
                "I've got a HAT ON MY HAT! It's the tallest I've ever been! I can see over the STEP!",
            ],
        ),
        Say(
            On::Birthday(Who::Crumb),
            0,
            &[
                "It's Auntie Crumb's birthday! I left yesterday, so I could be the first to say it! I was SECOND!",
            ],
        ),
        Say(
            On::Birthday(Who::Burr),
            0,
            &[
                "It's Burr's birthday! I sang to him through the door! The hammering stopped! It was VERY moving!",
            ],
        ),
        Say(
            On::Birthday(Who::Gasket),
            0,
            &["It's Gasket's birthday! His card needed three stamps! It's got a BOLT in it!"],
        ),
        Say(
            On::Birthday(Who::Blip),
            0,
            &[
                "It's Blip's birthday! I've got nine cards for Blip in my bag! They're all FROM Blip!",
            ],
        ),
        Say(
            On::Bean(0),
            0,
            &[
                "It came by post! It was too big for the box! So I WAS the box!",
                "You feed it, I'll cheer it on. It's a race! It just doesn't know yet!",
            ],
        ),
        Say(
            On::Bean(1),
            0,
            &["Have you seen how far UP it goes? I've never delivered up!"],
        ),
        Say(
            On::Bean(3),
            0,
            &["I ran round it this morning! Twice! It got bigger between the laps!"],
        ),
        Say(
            On::Flower,
            0,
            &[
                "I can see the flower from every planet on the route! I'll never be lost again! I was never lost before!",
            ],
        ),
        Say(
            On::Flower,
            0,
            &["Everything grows so FAST now! It's like the whole farm's catching up with me!"],
        ),
    ],
    closer: [
        &[
            "It's you! I've started saying that before I can even see who it is. I'm usually right!",
            "I'll drop by the farm, some mornings. It's not on my route. I've moved my route.",
        ],
        &[
            "Can I tell you why I took the mail job? Everyone said, a snail? With THAT foot?",
            "But the old postmaster said, a letter doesn't mind when. It minds whether.",
            "Here, this fell out of a bag years ago, and nobody ever claimed it. I'd like it to be yours.",
        ],
        &[
            "I got a letter last week. Me! An actual letter! I couldn't open it for a day.",
            "It was from Blip, and it said DASH. That's all. It's over my bed.",
            "Listen, when I pass your farm I'll take your crates along to the rocket. Friends carry things.",
        ],
        &[
            "They offered me the express route. Rockets! Whooshing! A hat with a WING on it!",
            "I thought about it the whole way round the planet. That's a lot of thinking.",
            "But express never stops to talk. So I said no. Hello! See? I'd have missed that.",
        ],
    ],
    loves: &[
        "For ME? With MY name on it? It doesn't have my name on it. I'll put my name on it!",
        "Oh! Oh, I'm going to need a bigger bag! No I'm not, it's small! It's PERFECT!",
        "I've carried ten thousand presents, and I've never once been the address.",
        "I'm going to carry this with BOTH eyes on it! Look! They can both look at once!",
        "It's the best thing that's ever been in the bag! And there was a CAKE in it once!",
        "I'm going to deliver this to myself TWICE! It's that good!",
        "Look at it! LOOK at it! I'm going to need a bigger shell!",
        "I didn't know you could GET these! I've been past everywhere!",
    ],
    likes: &[
        "Ooh! I'll take the long way home, so I can look at it for longer!",
        "Thank you! I'll send you a thank-you letter. Expect it. Eventually.",
        "It's lovely! It fits in the bag, right next to the lunch!",
        "You came all this way to give me that! Usually that's MY line!",
        "I'll have it stamped! So everyone knows it arrived!",
        "It's got such a nice corner! I'm a big fan of a good corner!",
        "I'll put it in the front pocket! The front pocket is for FAVORITES!",
        "This makes the whole bag lighter! I don't know how! It just does!",
        "A parcel with no stamp! You just HANDED it to me! So DARING!",
    ],
    fine: &[
        "A present's a present! I'll find out who it's really for. It's me! It's still me!",
        "Thank you! I've no idea what that is, and I'll carry it proudly.",
        "How kind! I'll show it to everyone on the round. It'll be a full tour.",
        "Is it fragile? I'll treat it as fragile. Everything's fragile if you're excited!",
        "A mystery parcel! With no parcel! Just the mystery!",
        "I'll look it up in the book! We've got a book! It's mostly weights!",
        "I'll find it a shelf in my shell! There's a spare room! It's all spare room!",
        "It's the thought that counts, and I counted it! One! One thought!",
        "Look, it fits right between the letters! It's been filed!",
    ],
};
