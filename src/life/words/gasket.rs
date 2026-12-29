//! Gasket, who is retired: he has seen it all, and would like to sit down and tell you about it.

use super::*;

pub static VOICE: Voice = Voice {
    says: &[
        Say(
            On::Any,
            0,
            &[
                "I've been retired eleven years. It's harder than it looks. You can't stop for a break.",
            ],
        ),
        Say(
            On::Any,
            0,
            &["My left knee says rain. There's no rain here. It's a very hopeful knee."],
        ),
        Say(
            On::Any,
            0,
            &[
                "I once carried a piano up a moon. There was a piano up there already. Nobody'd said.",
            ],
        ),
        Say(
            On::Any,
            0,
            &["This mustache is steel wool. I can shave and do the dishes at once."],
        ),
        Say(
            On::Any,
            0,
            &["I had a serial number. Then I had a nickname. I'd say that's progress."],
        ),
        Say(
            On::Any,
            0,
            &[
                "They built me with an off switch, but not where I could reach it. I try not to dwell on it.",
            ],
        ),
        Say(
            On::Any,
            0,
            &[
                "Every part of me's been swapped at some time. Except the hat. So I must be the hat.",
            ],
        ),
        Say(
            On::Any,
            0,
            &["I walk with a stick now. I don't need it. It needs me. It was in a cupboard."],
        ),
        Say(
            On::Any,
            1,
            &["You've got a good way of standing still. It's a lost art, that."],
        ),
        Say(
            On::Any,
            1,
            &["Crumb gives me soup. I pour it in at the top and it keeps the pipes from ticking."],
        ),
        Say(
            On::Any,
            1,
            &[
                "I tried a hobby. Whittling. I made a stick into a smaller stick. It was a big success.",
            ],
        ),
        Say(
            On::Any,
            2,
            &["I don't miss the lifting. I miss somebody saying \"mind your back\"."],
        ),
        Say(
            On::Any,
            2,
            &[
                "There's a dent in me from every job I ever did. I can find any of them in the dark.",
            ],
        ),
        Say(
            On::Any,
            2,
            &["Come and sit. You don't have to say anything. I'll say when we've said enough."],
        ),
        Say(
            On::Any,
            3,
            &[
                "I put you in my long memory. There's not much room in there. I took out a warehouse.",
            ],
        ),
        Say(
            On::Any,
            3,
            &["You ask after my knee. Nobody's asked after the knee since the big crane."],
        ),
        Say(
            On::Any,
            4,
            &[
                "If they ever build me new, I've left a note inside. \"Keep the hat. Find the farmer.\"",
            ],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["Morning. Give me a minute. I'm booting. I'm up to the feet."],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["I was up before the light. I like to see that somebody's doing it properly."],
        ),
        Say(
            On::In(Part::Morning),
            1,
            &[
                "Good morning. I saved you the sunny end of the bench. I've been sitting on it to keep it warm.",
            ],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["Midday. I heat up like a kettle. If I whistle, it's nothing personal."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["I'm having my nap in parts today. This is between the second and the third."],
        ),
        Say(
            On::In(Part::Evening),
            0,
            &["Evenings, the rivets cool off one by one. It's like applause, very far away."],
        ),
        Say(
            On::In(Part::Evening),
            1,
            &["That's another day carried up the stairs. Set it down gently."],
        ),
        Say(
            On::In(Part::Night),
            0,
            &["You should be asleep. So should I. Let's neither of us report it."],
        ),
        Say(
            On::In(Part::Night),
            1,
            &["At night I count crates. I always wake up when I get to the heavy one."],
        ),
        Say(
            On::Day(Weekday::Bunday),
            0,
            &["Bunday. I tell a story on the square tonight. All true. Some of it twice."],
        ),
        Say(
            On::Day(Weekday::Tunesday),
            0,
            &["I play the squeezebox tonight. It's mostly my own bellows. Saves carrying two."],
        ),
        Say(
            On::Day(Weekday::Weldsday),
            0,
            &["Burr's working on that thing tonight. I've been asked not to lean on it. Again."],
        ),
        Say(
            On::Day(Weekday::Thirstday),
            0,
            &[
                "A picnic, by water. I'm made of iron. I'll be the one at the back, enjoying it bravely.",
            ],
        ),
        Say(
            On::Day(Weekday::Fryday),
            0,
            &["Supper tonight. I'll take the wobbly chair. I've got the weight for it."],
        ),
        Say(
            On::Day(Weekday::Starday),
            0,
            &[
                "Stars tonight. I used to unload those. No, that was sacks. It was dark. I called them stars.",
            ],
        ),
        Say(
            On::Day(Weekday::Snoozeday),
            0,
            &["Snoozeday. At last, a day that keeps up with me."],
        ),
        Say(
            On::Evening(Weekday::Bunday),
            0,
            &[
                "Sit down, sit down. I'd only just got to the good part. There's no hurry, it's all good part.",
            ],
        ),
        Say(
            On::Evening(Weekday::Tunesday),
            0,
            &["I know four tunes. This is all of them."],
        ),
        Say(
            On::After,
            0,
            &["I asked Burr for a small plaque. \"Not a goose.\" It clears things up."],
        ),
        Say(
            On::After,
            0,
            &[
                "I nod to your statue on the way past. It's never once nodded back. Good listener, mind.",
            ],
        ),
        Say(
            On::Evening(Weekday::Weldsday),
            0,
            &["It's a goose. Look at it. If that's not a goose, I've been wrong about geese."],
        ),
        Say(
            On::Evening(Weekday::Thirstday),
            0,
            &["Lovely, water. From here. From just here, thank you, Blip."],
        ),
        Say(
            On::Evening(Weekday::Fryday),
            0,
            &["I don't eat. I just like to be asked. Yes, a little more, please."],
        ),
        Say(
            On::Evening(Weekday::Starday),
            0,
            &[
                "I wish for the same thing every time. It keeps coming true, so I keep on. Sit down.",
            ],
        ),
        Say(
            On::Did(Deed::Woke),
            0,
            &[
                "You woke one of the young ones. Be kind to it. The first day's all noise and elbows.",
            ],
        ),
        Say(
            On::Did(Deed::BigCan),
            0,
            &[
                "Big can, eh? Lift with the legs. That's all I know about anything, and it's plenty.",
            ],
        ),
        Say(
            On::Did(Deed::Learned),
            0,
            &["\"Then.\" They gave them \"then\"! We had to end every job by standing there."],
        ),
        Say(
            On::Did(Deed::Welded),
            0,
            &["Nice weld. I've had worse on my own chest. I've had worse from surgeons."],
        ),
        Say(
            On::Did(Deed::Round),
            0,
            &["All the way round, and back where you started. That's most of my career, that is."],
        ),
        Say(
            On::Did(Deed::Full),
            0,
            &[
                "Full rocket. I loaded a few of those. The trick's knowing when to stop. You've stopped. Good.",
            ],
        ),
        Say(
            On::Did(Deed::Landed),
            0,
            &["They sent me by parcel post. \"Contents: one gentleman.\" I wrote that myself."],
        ),
        Say(
            On::Did(Deed::Baked),
            0,
            &["You've had one of Crumb's pies. I can tell. You're vibrating a bit. It passes."],
        ),
        Say(
            On::Did(Deed::MendedPan),
            0,
            &["I heard you mended a pan. I'm proud of that pan. We came here in the same crate."],
        ),
        Say(
            On::Did(Deed::Shopped),
            0,
            &["Bought from Burr, did you? He tested it on me first. I'm fine. It's very good."],
        ),
        Say(
            On::Did(Deed::Dressed),
            0,
            &["New overalls. I had a coat of paint once. I felt taller for a week."],
        ),
        Say(
            On::Did(Deed::Traded),
            0,
            &["That stall's a fair one. I knew a till that cheated. It ended up a toaster."],
        ),
        Say(
            On::Did(Deed::OddJob),
            0,
            &[
                "You took a job off the board. I look at that board every day. From here. It's lovely.",
            ],
        ),
        Say(
            On::Did(Deed::Mailed),
            0,
            &["All those crates, through a pipe. And us with our backs. I'm not bitter. I'm rust."],
        ),
        Say(
            On::Did(Deed::Oiled),
            0,
            &[
                "You oiled your robots. I was sitting right here. Not a word. Just so you know I noticed.",
            ],
        ),
        Say(
            On::Did(Deed::Harvest),
            0,
            &["You picked all day by hand. You've got four robots' worth of stubborn. I like it."],
        ),
        Say(
            On::Did(Deed::Cleared),
            0,
            &[
                "You saw off the big fellow. I met him once. We looked at each other. We both had things to do.",
            ],
        ),
        Say(
            On::Did(Deed::ThrownOut),
            0,
            &[
                "Thrown out of a cave, eh? I've been thrown out of better. It's all in how you land.",
            ],
        ),
        Say(
            On::Did(Deed::SetUp),
            0,
            &["That extractor's a cousin of mine. On the pipe side. Tell it to stand up straight."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Crumb)),
            0,
            &[
                "Crumb's gone and dusted a shelf for your present. She never dusts. She calls it seasoning.",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Burr)),
            0,
            &[
                "Burr's hung your present on a hook. By the door. That's his good hook. That's his ONLY good hook.",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Dash)),
            0,
            &[
                "Dash came to show me your present. I'd had lunch, a nap and a birthday by the time it got here.",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Blip)),
            0,
            &[
                "Blip's named your present. And it's had a wedding. I was the priest. It was very moving.",
            ],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Bunday)),
            0,
            &[
                "You listened right to the end. They usually drift off at the winch. Good ears, those.",
            ],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Tunesday)),
            0,
            &[
                "You danced to all four. My bellows were in good voice. We'll take it on the road. To the pump.",
            ],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Starday)),
            0,
            &[
                "That was a good quiet, the other night. You don't often get five folk in one quiet.",
            ],
        ),
        Say(
            On::Crew(2),
            0,
            &["I came to see the young ones work. Look at that. Not one of them's sighing."],
        ),
        Say(
            On::Sort(Kind::Hauler),
            1,
            &[
                "Is that your hauler? Look at it, up in the air. We had to be DOWN HERE with the crates.",
            ],
        ),
        Say(
            On::Farm,
            1,
            &["I'll just stand here. If anything needs lifting, don't tell me. I'll only do it."],
        ),
        Say(
            On::Farm,
            2,
            &[
                "Nice farm. Nobody's shouting. Every place I ever worked, there was somebody whose job it was.",
            ],
        ),
        Say(
            On::Helped,
            3,
            &[
                "I gave your robots the once-over with my own oil. Family bottle. Don't mention it to them.",
            ],
        ),
        Say(
            On::Ripe,
            0,
            &["Your crops are looking at me. In my day they had the manners to be potatoes."],
        ),
        Say(
            On::Filling,
            0,
            &[
                "More than half full. It's the second half that's heavy. It's the same weight. It just is.",
            ],
        ),
        Say(
            On::Robots(1),
            0,
            &["Your robot nodded at me. I nodded back. That's a whole conversation, for us."],
        ),
        Say(
            On::Robots(4),
            0,
            &[
                "Four of them, and each knows its place in the line. I could watch it all day. I do.",
            ],
        ),
        Say(
            On::Ribbon,
            0,
            &[
                "A ribbon. Very smart. I'd wear one, but where would you tie it? No, don't answer that.",
            ],
        ),
        Say(
            On::Boots,
            0,
            &[
                "Springs in your boots. I had springs once. Everywhere. It was a very long Tunesday.",
            ],
        ),
        Say(
            On::Knows(Who::Blip),
            2,
            &["Blip asked if you're my grandchild. I said it's possible. I've had a lot of parts."],
        ),
        Say(
            On::Knows(Who::Dash),
            2,
            &[
                "Dash says you're the best stop on the route. Then stood there and thought about it for an hour.",
            ],
        ),
        Say(
            On::Present,
            1,
            &["I've still got <gift>. From you. I sat on it by mistake and apologized to it."],
        ),
        Say(
            On::Secret(1, 5),
            0,
            &[
                "I know what Burr's making. He told me in confidence. I've forgotten it, so it's safe.",
            ],
        ),
        Say(
            On::Secret(6, 6),
            0,
            &[
                "So it was you, not a goose. I'd like it noted that there's a bit of goose in the shoulders.",
            ],
        ),
        Say(
            On::Dry,
            0,
            &["Dry air. Best thing for the joints. Listen. Nothing. Not a squeak."],
        ),
        Say(
            On::Dry,
            0,
            &["I asked that boat what it's waiting for. We're waiting together now."],
        ),
        Say(
            On::Dry,
            1,
            &["That pump has nodded at me for years. I nod back. It'd be rude not to."],
        ),
        Say(
            On::Dark,
            0,
            &["Bedtime all day. I've nothing to add. That's the whole of it."],
        ),
        Say(
            On::Dark,
            1,
            &["I wished that hill good night. It wished me one back, I think. It takes its time."],
        ),
        Say(
            On::DryPicnic,
            0,
            &["No water at all. Finest picnic by the water I've ever been to."],
        ),
        Say(
            On::Main,
            0,
            &["There's a robot asleep by the lake. I sat with him a while. He's a good listener."],
        ),
        Say(
            On::Main,
            1,
            &["I knew a town like this once. Smaller. It was a shelf."],
        ),
        Say(
            On::Moss,
            0,
            &["I came for the day. They put a stamp on my forehead. I've left it on. I like it."],
        ),
        Say(
            On::Moss,
            0,
            &["Soft ground's kind to the feet. My feet are asking if we live here now."],
        ),
        Say(
            On::Moss,
            1,
            &["New planet, same farmer. That's the right way round."],
        ),
        Say(
            On::Said(Quiz::Bench, true),
            0,
            &["You said the bench. I've told the bench. It didn't say anything. It was touched."],
        ),
        Say(
            On::Said(Quiz::Bench, false),
            0,
            &["You'd rather be up and about. I was like that. Then I was like this. No rush."],
        ),
        Say(
            On::Did(Deed::Decorated),
            0,
            &[
                "You've put something nice out, I hear. Good. A farm shouldn't look like it's about to leave.",
            ],
        ),
        Say(
            On::Did(Deed::Decorated),
            1,
            &["I came to see the new thing. It's been standing very well. I told it so."],
        ),
        Say(
            On::Sees(Set::Tinworks),
            0,
            &[
                "Cogs and pipes! You've made a garden out of my relations. I'm touched. They're touched.",
            ],
        ),
        Say(
            On::Sees(Set::Tinworks),
            1,
            &["They don't make them like this now. They don't make me like this now, either."],
        ),
        Say(
            On::Sees(Set::Farmyard),
            0,
            &[
                "Look at that. I used to paint a fence like that every spring. I miss the fence. Not the painting.",
            ],
        ),
        Say(
            On::Sees(Set::Stargazer),
            0,
            &["The stars used to be further off, you know. Or I used to be shorter. One of those."],
        ),
        Say(
            On::Sees(Set::Cavern),
            0,
            &["Handsome stuff, that. Older than me. It's nice to be the young one, for once."],
        ),
        Say(
            On::Sees(Set::Fairground),
            0,
            &[
                "I ran a ferris wheel, one summer. Everybody was glad to go up, and gladder to come down. Good work.",
            ],
        ),
        Say(
            On::Sees(Set::Keepsakes),
            0,
            &["That's a thing you can point at when you're old. I recommend it. I've got a hat."],
        ),
        Say(
            On::By(Piece::Gramophone),
            0,
            &[
                "That's my tune! That's OUR tune, from the works! Wind it again. I've something in my eye. It's oil.",
            ],
        ),
        Say(
            On::By(Piece::Gramophone),
            1,
            &["Go on, then. One dance. Mind my left knee. It's from a different robot."],
        ),
        Say(
            On::By(Piece::GardenBot),
            0,
            &[
                "This little fellow and I have been chatting. He asked what I did all day. I said, this. He was thrilled.",
            ],
        ),
        Say(
            On::By(Piece::Bench),
            0,
            &["You bought a bench. I've tested it for an hour. I'd like to test it further."],
        ),
        Say(
            On::By(Piece::TinLamp),
            0,
            &["I knew a fellow with a head like that. Very bright. Terrible to share a tent with."],
        ),
        Say(
            On::By(Piece::Spinner),
            0,
            &[
                "It goes round when there's wind, and it stops when there isn't. That's the whole of wisdom, that is.",
            ],
        ),
        Say(
            On::By(Piece::Stool),
            0,
            &[
                "A spring stool! Sat down, came up, sat down again. Best exercise I've had since the war on rust.",
            ],
        ),
        Say(
            On::By(Piece::Telescope),
            0,
            &[
                "I had a look through that. Saw a planet with a robot asleep on a bench. Very wise. Then I turned it round.",
            ],
        ),
        Say(
            On::By(Piece::Weathervane),
            0,
            &["It points where the wind's off to. I always like to see somebody off."],
        ),
        Say(
            On::Yard(12),
            0,
            &[
                "There's somewhere to sit at yours, now, and something to look at. That's all a town ever was.",
            ],
        ),
        Say(
            On::Yard(12),
            2,
            &[
                "I told my old crew about your place. By letter. They want to know if there's a bench. I said, IS there a bench.",
            ],
        ),
        Say(
            On::Yard(30),
            0,
            &[
                "I set out to see all of your farm on Bunday. I've got as far as the second lamp. No hurry.",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            0,
            &["An evening off, on somebody else's chairs. I trained my whole life for this."],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            1,
            &[
                "We used to sit out like this at the works, when the whistle went. Same quiet. Better seats.",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            2,
            &[
                "You could've put a wall there, you know. You put a chair. I've been thinking about it all evening.",
            ],
        ),
        Say(
            On::Birthday(Who::Gasket),
            0,
            &[
                "It's my birthday. I was built on a Thirstday. They finished me off on the Fryday, but it's the thought.",
            ],
        ),
        Say(
            On::Birthday(Who::Gasket),
            0,
            &[
                "Somebody asked if I felt older. I said, let me sit down and check. That was this morning.",
            ],
        ),
        Say(
            On::Before(Who::Crumb),
            0,
            &[
                "It's Crumb's birthday. Eat whatever they give you tonight, and smile. Burr did the baking.",
            ],
        ),
        Say(
            On::Birthday(Who::Burr),
            0,
            &["It's Burr's birthday. If he says \"hm\" twice, he's overcome. Give him some room."],
        ),
        Say(
            On::Before(Who::Dash),
            0,
            &[
                "It's Dash's birthday. The surprise party's at the pond. We told him last week, so he'd be there.",
            ],
        ),
        Say(
            On::Birthday(Who::Blip),
            0,
            &[
                "It's Blip's birthday. I gave the little one a whistle. I'd like to say sorry to everybody.",
            ],
        ),
        Say(
            On::Bean(0),
            0,
            &["That's a big bean for a small town. I like its chances."],
        ),
        Say(
            On::Bean(1),
            0,
            &[
                "My turn to mind the beanstalk. I brought a chair. Then I brought a second chair, for it.",
                "Fed and hooped, that's all a beanstalk wants. That's all I ever wanted.",
            ],
        ),
        Say(
            On::Bean(4),
            0,
            &["I leaned on it a while. It leaned back. That's manners."],
        ),
        Say(
            On::Flower,
            0,
            &[
                "Eleven years I've sat on that bench, and now it's got a view. Best thing I never built.",
            ],
        ),
    ],
    closer: [
        &[
            "You came back! They mostly say \"we must do this again\" and then there's a war or a sale.",
            "I might walk over to your farm. See how the young ones are getting on. Slowly, mind.",
        ],
        &[
            "I'll tell you why I stopped hauling. They sent for a newer model, and it was a nice lad.",
            "He asked me where the heavy ones go. Nobody'd ever asked me before. So I showed him.",
            "Here. That was in my pocket on my last day. I'd like it to be in somebody's pocket.",
        ],
        &[
            "I've a rattle, just here. Burr's looked. There's nothing loose. It's only when it's quiet.",
            "It stops when there's company. So I've decided it isn't a rattle.",
            "I'll oil your four when I come by. It does them good to know an old one.",
        ],
        &[
            "I've been thinking about what I was for. Lifting, I thought. Eleven years I've thought that.",
            "But you put a thing down in the end. What's left is who you were carrying it with.",
            "You and me haven't carried a thing together. We've just sat here. I think this was the job.",
        ],
    ],
    loves: &[
        "One button! One sock! I've had one of everything all my life. It'll feel at home with me.",
        "Well now. Well now. I'm leaking a bit. It's oil. It's oil, I said.",
        "I'll wear that. I don't care where it goes. I'll have Burr put in a place for it.",
        "Forty years of service, and they gave me a pencil. You gave me THIS.",
        "Hold on. Let me look at it with the good eye. ... Yes. That's what I thought. Oh, my.",
        "Now that takes me back. I don't know where to. But I like it there.",
        "I had one just like it, in the old days. I've missed it for forty years. Hello, you.",
        "You'll make an old boiler steam up. There. I've steamed up.",
    ],
    likes: &[
        "That's a proper present. It's got weight to it. I judge everything by weight.",
        "Thank you. I'll put it in my chest. I mean that. There's a little door.",
        "I had one like it in the warehouse days. It wasn't mine. This one's mine!",
        "You've an eye for a solid object. That's rarer than you'd think.",
        "I'll show it to the kettle. We don't have secrets.",
        "Well, aren't you a good sort. I said so to the chair only yesterday.",
        "Very decent of you. I'll look at it after my nap. And before it.",
        "That'll go in my hat, for walks. It ought to see something of the world.",
        "A thing like that wants a story. Leave it with me.",
    ],
    fine: &[
        "Very kind. I'll hold on to it until I remember what it does.",
        "In my day we'd have had to carry that. Now you just hand it over. Marvelous.",
        "Thank you. I'll put it under the short leg of the table. That's a place of honor.",
        "Is it for eating or for holding? I'll hold it, to be safe.",
        "I'll add it to the inventory. The inventory is me, a chair, and this.",
        "Thank you kindly. It's not heavy at all. I'll try not to hold that against it.",
        "Well now. I'm sure it's somebody's favorite. It can be mine till they come.",
        "I'll keep it in the boiler. No, not that part. The other part.",
        "Nice and light. I approve of light things, at my time of life.",
    ],
};
