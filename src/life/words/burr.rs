//! Burr, who mends: few words, each of them load-bearing.

use super::*;

pub static VOICE: Voice = Voice {
    says: &[
        Say(On::Any, 0, &["Hm."]),
        Say(
            On::Any,
            0,
            &["Measure twice, cut once. Measure three times, it's lunch."],
        ),
        Say(
            On::Any,
            0,
            &["I don't see far. I see close. Most things worth seeing are close."],
        ),
        Say(
            On::Any,
            0,
            &["A bolt's honest. It's either tight or it isn't."],
        ),
        Say(
            On::Any,
            0,
            &["Somebody left a drawer open. All my drawers are open now. Out of sympathy."],
        ),
        Say(
            On::Any,
            0,
            &["There's a rattle in town. I've narrowed it down to all of it."],
        ),
        Say(
            On::Any,
            0,
            &["People say a mole should dig. I do. I dig for my keys, every morning."],
        ),
        Say(
            On::Any,
            0,
            &["That's a good hinge on your helmet. I noticed. I notice hinges."],
        ),
        Say(
            On::Any,
            1,
            &["I put an extra washer in the bag last time. Didn't charge. Don't spread it about."],
        ),
        Say(
            On::Any,
            1,
            &["I fixed Crumb's oven door. She paid me in tart. I may loosen it again."],
        ),
        Say(
            On::Any,
            1,
            &["Tried being chatty. Yesterday. For about a minute. Wasn't for me."],
        ),
        Say(
            On::Any,
            2,
            &["You're good company. You stand there and don't fill the holes with noise."],
        ),
        Say(
            On::Any,
            2,
            &["I tested a ladder today. Good ladder. It was fine up there. Bright."],
        ),
        Say(
            On::Any,
            2,
            &["I made a wrench too small for anything. Kept it. It's not its fault."],
        ),
        Say(
            On::Any,
            3,
            &[
                "I sharpened your spade while you were looking the other way. Look the other way more.",
            ],
        ),
        Say(
            On::Any,
            3,
            &["When something's worn, folk throw it out. I think worn is how you know it worked."],
        ),
        Say(
            On::Any,
            4,
            &["If you ever break down out there. Anywhere. I'd dig to you. That's all."],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["Morning. Forge is warm. I'm getting there."],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["Early light's best for finding what you dropped last night."],
        ),
        Say(
            On::In(Part::Morning),
            1,
            &["Morning. You've a strap loose. There. Now it's a good morning."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["Too bright. I like noon best from underneath."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["Lunch is a tool as well. Keeps the hands steady."],
        ),
        Say(
            On::In(Part::Evening),
            0,
            &["Put your tools away clean and tomorrow starts itself."],
        ),
        Say(
            On::In(Part::Evening),
            1,
            &["The metal ticks as it cools. Best sound there is. Listen."],
        ),
        Say(
            On::In(Part::Night),
            0,
            &["Night's when I see best. You look tired. Very clearly tired."],
        ),
        Say(
            On::In(Part::Night),
            1,
            &["Couldn't sleep. Got up and sorted screws. You're welcome to sort with me."],
        ),
        Say(
            On::Day(Weekday::Bunday),
            0,
            &["Bunday. I had one bun. If Crumb asks, one bun."],
        ),
        Say(
            On::Day(Weekday::Tunesday),
            0,
            &["I'm on drums tonight. It's a barrel. It knows what it did."],
        ),
        Say(
            On::Day(Weekday::Weldsday),
            0,
            &["Weldsday. I'll be on the square this evening. Working. On nothing. Don't ask."],
        ),
        Say(
            On::Day(Weekday::Thirstday),
            0,
            &["Picnic tonight. I'll hold the rope. There's no rope. I'll bring one."],
        ),
        Say(
            On::Day(Weekday::Fryday),
            0,
            &[
                "Those are my pans they fry in tonight. Every one was cracked once. Think about that.",
            ],
        ),
        Say(
            On::Day(Weekday::Starday),
            0,
            &["Stars tonight. To me it's a warm blur. I'm told it's a lot of small ones."],
        ),
        Say(
            On::Day(Weekday::Snoozeday),
            0,
            &["Snoozeday. Forge is out. I don't know what to do with my hands. Here. Hold these."],
        ),
        Say(
            On::Evening(Weekday::Bunday),
            0,
            &["Shh. This is the part with the winch."],
        ),
        Say(
            On::Evening(Weekday::Tunesday),
            0,
            &["Can't talk. Counting. One, two. One, two. That's the whole of it."],
        ),
        Say(
            On::After,
            0,
            &["Bit of polish. Bronze likes company. So I'm told. By me."],
        ),
        Say(
            On::After,
            0,
            &["Somebody asked for a statue of a goose. I'm thinking about it. Don't tell Gasket."],
        ),
        Say(
            On::Evening(Weekday::Weldsday),
            0,
            &["It's a surprise. That's all you're getting. It's also slightly to scale."],
        ),
        Say(
            On::Evening(Weekday::Thirstday),
            0,
            &["Water's just loose metal. Colder. No, I haven't thought it through."],
        ),
        Say(
            On::Evening(Weekday::Fryday),
            0,
            &["Good pan, that. See how it holds the heat? You did that seam, maybe."],
        ),
        Say(
            On::Evening(Weekday::Starday),
            0,
            &["Tell me when there's one. ... There? ... I'll take your word. It sounded nice."],
        ),
        Say(
            On::Did(Deed::Woke),
            0,
            &["New robot. Sound joints. Whoever built it cared. Mind you keep caring."],
        ),
        Say(
            On::Did(Deed::BigCan),
            0,
            &["That's a proper can. Riveted, not glued. You can tell by the pour."],
        ),
        Say(
            On::Did(Deed::Learned),
            0,
            &["They know \"then\" now. Next they'll want \"if\". Don't give them \"why\"."],
        ),
        Say(
            On::Did(Deed::Welded),
            0,
            &["I ran a thumb over your weld. Then I ran it over again. For pleasure."],
        ),
        Say(
            On::Did(Deed::Round),
            0,
            &["Your furrow meets itself. No gap. I went and checked. With a feeler gauge."],
        ),
        Say(
            On::Did(Deed::Full),
            0,
            &["Rocket's full. I'd check the door seal. I did check it. It's good."],
        ),
        Say(
            On::Did(Deed::Landed),
            0,
            &[
                "You brought it down in one piece. I looked. All the bolts are the ones you left with.",
            ],
        ),
        Say(
            On::Did(Deed::Baked),
            0,
            &["You smell of pie. It's not a complaint."],
        ),
        Say(
            On::Did(Deed::MendedPan),
            0,
            &["That pan you did. I put it at the front of the rack. Handle out."],
        ),
        Say(
            On::Did(Deed::Shopped),
            0,
            &["How's it holding up, what you bought? Good. It would. I said it would."],
        ),
        Say(
            On::Did(Deed::Dressed),
            0,
            &["New color. Can't tell which. The stitching's straight, though."],
        ),
        Say(
            On::Did(Deed::Traded),
            0,
            &["Fair swaps, that stall. I built the scales. They lean a little. Toward you."],
        ),
        Say(
            On::Did(Deed::OddJob),
            0,
            &["You did a job off the board. Finished it, too. People forget the second half."],
        ),
        Say(
            On::Did(Deed::Mailed),
            0,
            &["Used the tube, did you. I made the tube. Never been sure about the bend."],
        ),
        Say(
            On::Did(Deed::Oiled),
            0,
            &["Your robots run quiet. That's you. That's what looking after sounds like."],
        ),
        Say(
            On::Did(Deed::Harvest),
            0,
            &["Lot of picking today. Mind your wrists. They don't come in sizes."],
        ),
        Say(
            On::Did(Deed::Cleared),
            0,
            &["You got him out. With a wrench. I'm not one for hugging. Hm. ... Well done."],
        ),
        Say(
            On::Did(Deed::ThrownOut),
            0,
            &[
                "He threw you out? Watch his claws. When they stick in the ground, that's your moment.",
            ],
        ),
        Say(
            On::Did(Deed::SetUp),
            0,
            &["Heard your extractor through the floor. Good steady knock. Slept like a stone."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Crumb)),
            0,
            &["Crumb's been singing since your present. She does the high part now as well."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Dash)),
            0,
            &[
                "Dash showed me what you gave. Asked me to appraise it. I said, priceless. Dash wrote it down.",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Gasket)),
            0,
            &["Gasket asked for a small shelf today. For one thing. He said you'd know."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Blip)),
            0,
            &["Blip wants a safe. For your present. I made one. It's a jar. Blip's delighted."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Tunesday)),
            0,
            &["You kept time last night. Most don't. Most lose it by the second barrel."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Weldsday)),
            0,
            &["You held the lamp steady. You didn't ask what it was. I noticed both."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Fryday)),
            0,
            &["Good supper. You passed the salt before I asked. That's engineering."],
        ),
        Say(
            On::Farm,
            0,
            &["Came to look at the tractor. Don't mind me. Hello, tractor."],
        ),
        Say(
            On::Farm,
            1,
            &[
                "Good ground, this. I tried a bit. Under the fence. You don't have a fence. I'd tried a lot.",
            ],
        ),
        Say(
            On::Farm,
            1,
            &["You've got her parked level. That's respect."],
        ),
        Say(
            On::Farm,
            2,
            &["I walked round your rocket. Twice. No reason. She's a good shape."],
        ),
        Say(
            On::Helped,
            3,
            &["Went over your tractor's seam while I was here. Should hold a while longer now."],
        ),
        Say(
            On::Ripe,
            0,
            &["Those are ready. Even I can see that. They're looking right at me."],
        ),
        Say(
            On::Filling,
            0,
            &[
                "Over half full. Spread the weight. Heavy ones low. That's not farming, that's just true.",
            ],
        ),
        Say(
            On::Robots(4),
            0,
            &["Four of them. If one stops, the other three wait. Good crew. I'd like a crew."],
        ),
        Say(
            On::CaveShut,
            0,
            &[
                "There's something big in that cave. I hear it turn over in its sleep. Bring a wrench.",
            ],
        ),
        Say(
            On::CaveClear,
            1,
            &["The cave's gone quiet since you cleared it. I almost miss the snoring. Almost."],
        ),
        Say(
            On::Ribbon,
            0,
            &["Ribbon still on? Good. I tied that knot. It does nothing. Beautifully."],
        ),
        Say(
            On::Boots,
            0,
            &["The springs in those boots are mine. Don't jump indoors. I've patched one ceiling."],
        ),
        Say(
            On::Knows(Who::Crumb),
            2,
            &[
                "Crumb saves the burned ones for me. I never told her I like them best. You could mention it.",
            ],
        ),
        Say(
            On::Knows(Who::Blip),
            2,
            &[
                "Blip asked what I'm building. I said a surprise. Blip told four people it's a surprise.",
            ],
        ),
        Say(
            On::Present,
            1,
            &["I use <gift>, you know. What you gave me. Not for anything. I just use it."],
        ),
        Say(
            On::Secret(1, 2),
            1,
            &[
                "Making a thing, for the square. Need to know somebody a bit better before I do the next piece.",
            ],
        ),
        Say(
            On::Secret(3, 5),
            1,
            &[
                "Nearly there with the thing. Stand still a second. No reason. Turn left. No reason.",
            ],
        ),
        Say(
            On::Secret(6, 6),
            0,
            &["Got the elbows right in the end. Elbows are hard. You swing yours."],
        ),
        Say(
            On::Dry,
            0,
            &["Ground's cracked clean across. Can't weld it. I tried."],
        ),
        Say(
            On::Dry,
            1,
            &["Met a cactus. Says nothing, stands up straight. We got on."],
        ),
        Say(
            On::Dark,
            0,
            &["Up at noon, wind the light. Up at midnight, wind the light. Suits me."],
        ),
        Say(
            On::Dark,
            0,
            &["That lens is ground from a jam jar. Don't tell Crumb which."],
        ),
        Say(
            On::Dark,
            1,
            &["It never got dark here. It just is. I find that restful."],
        ),
        Say(
            On::DryPicnic,
            0,
            &["Sat in the boat. Doesn't leak. Nothing to leak."],
        ),
        Say(
            On::Main,
            0,
            &["Long road. Good surface. I'd have used more stones."],
        ),
        Say(
            On::Main,
            1,
            &["That windmill turns too fast. I told it so. It waved."],
        ),
        Say(
            On::Moss,
            0,
            &["Soft planet. Nothing to push against. I don't trust it. Nice, though."],
        ),
        Say(
            On::Moss,
            1,
            &["Came by post. In a crate. Best journey I ever had. Dark, and it smelled of straw."],
        ),
        Say(
            On::Moss,
            0,
            &["Moss gets in the bearings. Check yours. Check mine, if you have a minute."],
        ),
        Say(
            On::Said(Quiz::Hammer, true),
            0,
            &["You'd say hammer. I've been thinking about that. It's a direct answer. I like it."],
        ),
        Say(
            On::Said(Quiz::Hammer, false),
            0,
            &[
                "You'd say glue. I've been thinking about that. Glue's patient. All right. Glue has its day.",
            ],
        ),
        Say(
            On::Did(Deed::Decorated),
            0,
            &["You've set things out. At yours. I walked round it. Level. Mostly level. Good."],
        ),
        Say(
            On::Did(Deed::Decorated),
            1,
            &[
                "Saw the new piece. You put it a bit off the middle. Don't move it. That's the right place.",
            ],
        ),
        Say(
            On::Sees(Set::Cavern),
            0,
            &["Stone. Real stone. Out here in the air, like it's nothing. Hm. Good of you."],
        ),
        Say(
            On::Sees(Set::Cavern),
            1,
            &["Smells of home. I'll just stand here. You carry on. I'll be quiet at it."],
        ),
        Say(
            On::Sees(Set::Farmyard),
            0,
            &["Pegged joints. No nails. Somebody cared about that. Might stand longer than we do."],
        ),
        Say(
            On::Sees(Set::Stargazer),
            0,
            &[
                "Never had much use for the sky. Too far off to fix. This bit's near enough, though.",
            ],
        ),
        Say(
            On::Sees(Set::Tinworks),
            0,
            &["I know that rivet. That's one of mine. Hello, rivet."],
        ),
        Say(
            On::Sees(Set::Fairground),
            0,
            &[
                "It's loud. It's bright. It does nothing at all. I've been here a while. Don't tell Dash.",
            ],
        ),
        Say(
            On::Sees(Set::Keepsakes),
            0,
            &[
                "Can't buy that one. I'd not sell it, either. You did the thing. Now it stands there and says so.",
            ],
        ),
        Say(
            On::By(Piece::Gong),
            0,
            &["You hit it, and it tells you about the mountain. All of it. Hit it again."],
        ),
        Say(
            On::By(Piece::Brazier),
            0,
            &["Fire in a bowl. That's a forge with nothing to do. I envy it."],
        ),
        Say(
            On::By(Piece::ShardLamp),
            0,
            &[
                "We hung those down the long stair. You'd count them, going home. Forty-one. This is forty-two.",
            ],
        ),
        Say(
            On::By(Piece::GeodeSeat),
            0,
            &["Best chair there is. Looks like a rock. Is a rock. No surprises."],
        ),
        Say(
            On::By(Piece::Striker),
            0,
            &["I rang the bell on that. First go. Then I fixed it, so other people could."],
        ),
        Say(
            On::By(Piece::Stove),
            0,
            &[
                "Good stove. I'd move the pipe a finger to the right. I have moved it. You're welcome.",
            ],
        ),
        Say(
            On::By(Piece::StoneGrump),
            0,
            &[
                "That's him. That's the look. Somebody got the claws right. It was me. I got the claws right.",
            ],
        ),
        Say(
            On::By(Piece::GardenBot),
            0,
            &[
                "Asked the little bot how it runs. It said beep. Honest answer. More than most give.",
            ],
        ),
        Say(
            On::By(Piece::Stool),
            0,
            &[
                "A stool on a spring. Shouldn't work. Sat on it. Works. I'm annoyed, and I'm staying.",
            ],
        ),
        Say(
            On::Yard(12),
            0,
            &["Your farm's got corners now. Before, it just stopped. Corners are better."],
        ),
        Say(
            On::Yard(12),
            2,
            &["I go round by yours on the way home. It isn't on the way home. I've measured."],
        ),
        Say(
            On::Yard(30),
            0,
            &[
                "That's a lot of things, out at yours. I counted. Then I sat down. Then I counted the seat.",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            0,
            &[
                "I don't go to people's houses. This is outside. So it's fine. I like it. Don't make a thing of it.",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            1,
            &["Brought my own cup. Force of habit. You had a cup out for me already. ... Hm."],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            2,
            &["I checked your bolts. All of them. That's how I say thank you for having me."],
        ),
        Say(
            On::Birthday(Who::Burr),
            0,
            &[
                "It's my birthday. I didn't tell anyone. They all knew. ... It's a good day, that's all.",
            ],
        ),
        Say(
            On::Birthday(Who::Burr),
            0,
            &["They gave me a hat. Paper. No use in a forge. I'm wearing it in the forge."],
        ),
        Say(
            On::Birthday(Who::Crumb),
            0,
            &["Crumb's birthday. I baked. Measured it, cut it, sanded it. It's level."],
        ),
        Say(
            On::Birthday(Who::Dash),
            0,
            &[
                "Dash's day. Made him a little ramp for the step at the post office. He'll still take an hour. Nicer hour.",
            ],
        ),
        Say(
            On::Birthday(Who::Gasket),
            0,
            &[
                "Gasket's birthday. Gave him a bolt. He knows what it means. You'd have to be a bolt.",
            ],
        ),
        Say(
            On::Birthday(Who::Blip),
            0,
            &[
                "Blip's birthday. The noise began at dawn. Made earplugs. Then I didn't use them. Hm.",
            ],
        ),
        Say(
            On::Bean(0),
            0,
            &["It's a bean. Big one. Hm. Somebody ought to weld something to it."],
        ),
        Say(
            On::Bean(2),
            0,
            &[
                "My go with the beanstalk. I checked your hoops. Hm. They'll hold.",
                "Clean seam, tall bean. That's all there is to it.",
            ],
        ),
        Say(
            On::Bean(3),
            0,
            &["It creaks at night. Good creak. I'd know a bad one."],
        ),
        Say(
            On::Flower,
            0,
            &["The flower. Hm. I looked up at it. Properly up. Never needed to before."],
        ),
    ],
    closer: [
        &[
            "You're back. Hm. Good.",
            "I'd like a look at that tractor, sometime. In person. If you're about, that's fine too.",
        ],
        &[
            "I had a workshop under a mountain. Before. Good stone. Nobody ever came down.",
            "I thought that was what I liked about it.",
            "Here. Found this in a drawer. I've had it since then. You have it now.",
        ],
        &[
            "I don't see faces well. I know folk by how they knock.",
            "You knock like somebody who'd wait. I've listened for it, some days.",
            "I'll keep your tractor tight, when I pass. Call it practice. It isn't practice.",
        ],
        &[
            "I made you a key. To the shop. It doesn't fit the lock.",
            "I never lock it. But a friend ought to have a key. So I made the key.",
            "That's the longest I've ever talked. I'm going to go and stand by the forge now.",
        ],
    ],
    loves: &[
        "... This is good. This is very good. I'm going to need a minute with this.",
        "Look at the grain on that. Look at it. Nobody ever gives me one of these.",
        "Hm! ... Hm. ... I had a sentence ready and it's gone.",
        "I'll sleep with this on the bench beside me. Not strange. It's not strange.",
        "You looked at that and thought of me. Hm. ... Hm.",
        "Where did you find it? No. Don't say. I'd only go and stand there.",
        "Hm. ... I'm going to be no use for the rest of the day.",
        "Put it in my hand. Heavier than it looks. Like most good things.",
    ],
    likes: &[
        "Useful. Handsome, too. That's rare in one thing.",
        "I'll find it a drawer. No. I'll find it a hook. Hooks are for what you look at.",
        "Hm. Thank you. That'll fit something. Things find their place.",
        "That's well made. I can say that about four things. Now five.",
        "Good heft. I'll find a use. If I can't, I'll build one.",
        "Didn't need to. Glad you did. Moving on.",
        "That's going by the window. For the light on it.",
        "Good edges. I notice edges.",
        "I'll oil it. Doesn't need it. It's a courtesy.",
    ],
    fine: &[
        "Right. Thank you. I'll take it apart and see what it thinks.",
        "Never had one. Now I do. That's how it works, I suppose.",
        "Kind of you. I'll put it with the others. There aren't others. I'll start a shelf.",
        "Hm. What's it do? Nothing? Restful.",
        "Thank you. I'll measure it. Then I'll know something about it.",
        "It's a thing. You brought it to me. That's two good facts.",
        "I'll hang a label on it. The label will say, from the farmer.",
        "Not sure what it's for. Same with me, some days. We'll manage.",
        "There's a hole in the wall that shape. There is now.",
    ],
};
