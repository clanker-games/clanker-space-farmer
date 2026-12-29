//! Auntie Crumb, who bakes: warm, dry, and sure that you have not eaten.

use super::*;

pub static VOICE: Voice = Voice {
    says: &[
        // any day
        Say(
            On::Any,
            0,
            &["Flour, water, patience. People always forget the third one."],
        ),
        Say(
            On::Any,
            0,
            &["I name every loaf. It makes slicing them a bit sad, so I hum."],
        ),
        Say(
            On::Any,
            0,
            &["A pie has no corners. That's why nobody ever gets the bad one."],
        ),
        Say(
            On::Any,
            0,
            &["My cap's real crust, dear. No, you may not. Well. A corner."],
        ),
        Say(
            On::Any,
            0,
            &["Somebody ate the sample. I put out a sample of the sample. Gone too."],
        ),
        Say(
            On::Any,
            0,
            &["If a bun rises and nobody's awake, is it still breakfast?"],
        ),
        Say(
            On::Any,
            0,
            &["I burned a tray today. Don't look so shocked. I did it on purpose, for Burr."],
        ),
        Say(
            On::Any,
            0,
            &["You walk like somebody who skipped lunch. I can tell by the elbows."],
        ),
        Say(
            On::Any,
            1,
            &["I've started leaving a chair free by the oven. It's not for anybody. It's for you."],
        ),
        Say(
            On::Any,
            1,
            &["I tried a square pie once. We don't talk about the square pie."],
        ),
        Say(
            On::Any,
            1,
            &["Gasket says he can't taste anything. He says it with his mouth full."],
        ),
        Say(
            On::Any,
            2,
            &["When I'm cross I knead. When I'm very cross there's bread for everyone."],
        ),
        Say(
            On::Any,
            2,
            &["You can tell me things, you know. I'm a mushroom. We're mostly ears."],
        ),
        Say(
            On::Any,
            2,
            &[
                "I put a little star in every crust. It lets the steam out. That's what I tell people.",
            ],
        ),
        Say(
            On::Any,
            3,
            &[
                "I made too much soup again. I always make exactly one bowl too much, since you came.",
            ],
        ),
        Say(
            On::Any,
            3,
            &[
                "My sister asked who \"the farmer\" is, in all my letters. I said, that's who. That's them.",
            ],
        ),
        Say(
            On::Any,
            4,
            &["The recipe's in the blue tin, dear. If I'm ever out. Only you know that."],
        ),
        // parts of the day
        Say(
            On::In(Part::Morning),
            0,
            &["Morning, dear! The first tray's out. The second one's thinking about it."],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["I've been up since the dough. The dough's been up since midnight."],
        ),
        Say(
            On::In(Part::Morning),
            1,
            &["Good morning! You've got pillow on your helmet."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["Midday's for crumbs. I sweep, they come back. We understand each other."],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["It's too hot to bake and too late to stop."],
        ),
        Say(
            On::In(Part::Evening),
            0,
            &["The light goes the color of crust about now. Best part of the day."],
        ),
        Say(
            On::In(Part::Evening),
            1,
            &["Sit down a minute. The farm won't float off. It's the planet."],
        ),
        Say(
            On::In(Part::Night),
            0,
            &["Can't sleep? Me neither. The yeast snores."],
        ),
        Say(
            On::In(Part::Night),
            1,
            &["Shh. The buns are proving. They like it quiet, and a bit of company."],
        ),
        // the week
        Say(
            On::Day(Weekday::Bunday),
            0,
            &["It's Bunday! One bun each. Two, if you say nothing to Burr."],
        ),
        Say(
            On::Day(Weekday::Tunesday),
            0,
            &["Music tonight. I dance like dough. Slowly, and then all at once."],
        ),
        Say(
            On::Day(Weekday::Weldsday),
            0,
            &["Burr won't say what he's building. I've offered him a tart. Two tarts!"],
        ),
        Say(
            On::Day(Weekday::Thirstday),
            0,
            &["Picnic at the pond this evening. I'm packing for five and for you, so, seven."],
        ),
        Say(
            On::Day(Weekday::Fryday),
            0,
            &["Fryday supper tonight! Bring your appetite. I'll know if you don't."],
        ),
        Say(
            On::Day(Weekday::Starday),
            0,
            &["Stars tonight. I put a bowl out once, and one landed in it. It was salty."],
        ),
        Say(
            On::Day(Weekday::Snoozeday),
            0,
            &["Snoozeday. I'm not baking. This? This is just warm flour. In a tin."],
        ),
        // evenings together
        Say(
            On::Evening(Weekday::Bunday),
            0,
            &["He tells it differently every time. I like the one where the crate lives."],
        ),
        Say(
            On::Evening(Weekday::Tunesday),
            0,
            &["Come on, dear, knees! It's all in the knees! I don't have knees!"],
        ),
        Say(
            On::After,
            0,
            &["He's got the cloth out again. You're very shiny on the left, dear."],
        ),
        Say(
            On::After,
            0,
            &[
                "I leave a bun by the statue every Weldsday. It's gone by morning. Don't tell me it's Blip.",
            ],
        ),
        Say(
            On::Evening(Weekday::Weldsday),
            0,
            &["I say it's an oven. If it's not an oven, it's a waste of a good shape."],
        ),
        Say(
            On::Evening(Weekday::Thirstday),
            0,
            &["Shoes off, feet in. If you can get those boots off. No? Boots in, then."],
        ),
        Say(
            On::Evening(Weekday::Fryday),
            0,
            &["Eat while it's hot! Then eat it when it's cold, that's a different supper."],
        ),
        Say(
            On::Evening(Weekday::Starday),
            0,
            &["That one looks like a baguette. They all look like a baguette, if you're hungry."],
        ),
        // what the farmer did
        Say(
            On::Did(Deed::Woke),
            0,
            &["A robot of your own! Does it eat? Don't tell me if it doesn't."],
        ),
        Say(
            On::Did(Deed::BigCan),
            0,
            &["Look at the size of that can! You could water a planet. Oh. Well, yes."],
        ),
        Say(
            On::Did(Deed::Learned),
            0,
            &["Your robots know the word \"then\"? Good. That's how recipes work."],
        ),
        Say(
            On::Did(Deed::Welded),
            0,
            &["I saw sparks from the farm. I thought, somebody's browning something."],
        ),
        Say(
            On::Did(Deed::Round),
            0,
            &["A furrow all the way round! It's a pie crust, dear. You've crimped the planet."],
        ),
        Say(
            On::Did(Deed::Full),
            0,
            &["Your rocket's full, I hear. You'll want sandwiches. I'll cut the crusts on."],
        ),
        Say(
            On::Did(Deed::Landed),
            0,
            &["So this is the new planet! It's very green. Is it supposed to give like that?"],
        ),
        Say(
            On::Did(Deed::Baked),
            0,
            &["How was that pie? You've still got some on your visor. The outside."],
        ),
        Say(
            On::Did(Deed::MendedPan),
            0,
            &["That pan you mended is mine! It sings now when I fry. One note, but it means it."],
        ),
        Say(
            On::Did(Deed::Shopped),
            0,
            &[
                "You've been to Burr's shelf. He smiled all lunch. It's hard to see. It's under the nose.",
            ],
        ),
        Say(
            On::Did(Deed::Dressed),
            0,
            &[
                "New overalls! Turn round. Oh, that's lovely. Now turn round again, there's flour on them.",
            ],
        ),
        Say(
            On::Did(Deed::Traded),
            0,
            &["The till says you drive a hard bargain. The till says that to everyone."],
        ),
        Say(
            On::Did(Deed::OddJob),
            0,
            &[
                "I saw you took a job off the board. My sister was like that. Couldn't sit through a pudding.",
            ],
        ),
        Say(
            On::Did(Deed::Mailed),
            0,
            &["All your crops went right over my roof! One of them waved."],
        ),
        Say(
            On::Did(Deed::Oiled),
            0,
            &["Your robots stopped squeaking. I'd got used to it. I was kneading in time."],
        ),
        Say(
            On::Did(Deed::Harvest),
            0,
            &["All that picking today, by hand! Let me see those gloves. Hm. Honest gloves."],
        ),
        Say(
            On::Did(Deed::Cleared),
            0,
            &["You went down there and he LEFT? With his claws? Sit. Eat. Tell me all of it."],
        ),
        Say(
            On::Did(Deed::ThrownOut),
            0,
            &[
                "I heard you came out of that cave rather fast. Never mind. Everybody burns the first one.",
            ],
        ),
        Say(
            On::Did(Deed::SetUp),
            0,
            &["So the cave digs by itself now? I want one of those for potatoes."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Burr)),
            0,
            &["Burr showed me what you gave him. Twice. He never shows anybody anything."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Dash)),
            0,
            &["Dash told me all about your present. It took a while. The story's slow too."],
        ),
        Say(
            On::Did(Deed::Gave(Who::Gasket)),
            0,
            &[
                "You gave old Gasket something. He pretended there was dust in his eye. He has no eye dust.",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Blip)),
            0,
            &["You'll spoil that child. Good. Somebody has to, I only have two hands."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Tunesday)),
            0,
            &["I saw you dance! I've seen bread fall over with more plan. It was wonderful."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Fryday)),
            0,
            &["You had seconds at supper. I count, you know. It's the nicest number there is."],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Bunday)),
            0,
            &["Did you sleep, after that story? I had to leave the oven light on."],
        ),
        // on the farm
        Say(
            On::Crops,
            0,
            &["So this is where they come from! Hello, melons. Don't look at my bag."],
        ),
        Say(
            On::Crops,
            1,
            &["I came for the air. And the melons. Mostly I came to see if you'd eaten."],
        ),
        Say(
            On::Farm,
            1,
            &["You've got rows! I do trays. It's the same thing, only yours blink."],
        ),
        Say(
            On::Crops,
            2,
            &["I could smell these droopberries from my bed. They smell worried. It's delicious."],
        ),
        Say(
            On::Helped,
            3,
            &["I left something warm by your rocket. Don't make a speech, just eat it."],
        ),
        Say(
            On::Ripe,
            0,
            &["Those want picking, dear. They're starting to look at each other."],
        ),
        Say(
            On::Bare,
            0,
            &["Not much in the ground yet. That's all right. Every pie starts as a table."],
        ),
        Say(
            On::Filling,
            0,
            &["Your rocket's over half full! I'd put a lid on it."],
        ),
        Say(
            On::Robots(4),
            0,
            &["Four robots! That's a kitchen. Who does the washing up?"],
        ),
        // things about them, and the others
        Say(
            On::Ribbon,
            0,
            &["That ribbon suits your hat. The hat was lonely before. I didn't like to say."],
        ),
        Say(
            On::Boots,
            0,
            &["Is it the boots, or are you just glad to see me? It's the boots."],
        ),
        Say(
            On::Knows(Who::Gasket),
            2,
            &["Gasket's saved you the good end of the bench. He'd rather rust than say so."],
        ),
        Say(
            On::Knows(Who::Blip),
            2,
            &["Blip drew the two of you on my flour sacks. You're the tall one with six arms."],
        ),
        Say(
            On::Present,
            1,
            &[
                "I still have <gift> you gave me. It's on the shelf where I can see it from the dough.",
            ],
        ),
        Say(
            On::Secret(1, 3),
            0,
            &["Burr's thing has feet now. An oven doesn't need feet. I'm trying not to worry."],
        ),
        Say(
            On::Secret(6, 6),
            0,
            &["It was you all along! I cried into the batter. Those were very good buns."],
        ),
        // on the second planet
        Say(
            On::Dry,
            0,
            &["Baked right through, this planet. A touch long in the oven, if you ask me."],
        ),
        Say(
            On::Dry,
            1,
            &["They named it Biscuit and never asked me. I've said nothing about it. Twice."],
        ),
        Say(
            On::Dark,
            0,
            &["You can't tell a brown crust from a black one in here. I've stopped looking."],
        ),
        Say(
            On::Dark,
            1,
            &["That hill's wearing a nightcap. I'd have knitted it a longer one."],
        ),
        Say(
            On::DryPicnic,
            0,
            &["A picnic by the lake, and not one wet sandwich. I could get used to this."],
        ),
        Say(
            On::Main,
            0,
            &["New shop, same oven. We rolled it up the road. It only got away twice."],
        ),
        Say(
            On::Main,
            1,
            &[
                "So much room here! I walked a whole minute without asking a soul to mind their elbows.",
            ],
        ),
        Say(
            On::Moss,
            0,
            &["I came over with the parcels. I was labeled \"this way up\". It wasn't."],
        ),
        Say(
            On::Moss,
            0,
            &["Moss everywhere. I've some cousins who'd love it. I've some cousins it might BE."],
        ),
        Say(
            On::Moss,
            1,
            &["The shop's shut for the day. I left a note: \"Gone to see if they're eating.\""],
        ),
        Say(
            On::Said(Quiz::Crust, true),
            0,
            &[
                "Another crust person! I knew it. I told Dash. The filling's only there to hold it apart.",
            ],
        ),
        Say(
            On::Said(Quiz::Crust, false),
            0,
            &["Filling first, you said. I've thought about it. I've decided to like you anyway."],
        ),
        Say(
            On::Did(Deed::Decorated),
            0,
            &[
                "You've been putting things out at the farm! I saw it from the oven. I burned a tray, looking.",
            ],
        ),
        Say(
            On::Did(Deed::Decorated),
            1,
            &[
                "A farm with things on it that don't do anything useful. That's a home, dear. That's what that is.",
            ],
        ),
        Say(
            On::Sees(Set::Farmyard),
            0,
            &["Now THIS is a proper farmyard. I could cry. I won't, I've an apron on."],
        ),
        Say(
            On::Sees(Set::Farmyard),
            1,
            &[
                "My mother had a corner just like this. Hers had more flour in it, but everything did.",
            ],
        ),
        Say(
            On::Sees(Set::Stargazer),
            0,
            &["It's like having the night sky in for tea. Does it want anything? Does it eat?"],
        ),
        Say(
            On::Sees(Set::Tinworks),
            0,
            &["I do like a thing with a bolt in it. You always know where you are with a bolt."],
        ),
        Say(
            On::Sees(Set::Cavern),
            0,
            &["From the cave, is it? It's lovely, dear. It can stay outside."],
        ),
        Say(
            On::Sees(Set::Fairground),
            0,
            &["I met Mr. Crumb at a fair. He won me a fish. We had it for supper. Happy days."],
        ),
        Say(
            On::Sees(Set::Keepsakes),
            0,
            &[
                "You earned that one. I tell everyone who comes in. I tell them twice, and then the price of pie.",
            ],
        ),
        Say(
            On::By(Piece::Stove),
            0,
            &[
                "A stove! Out of doors! I've been in here twenty minutes, dear, and I'm never leaving.",
            ],
        ),
        Say(
            On::By(Piece::Stove),
            1,
            &[
                "She draws a bit to the left, your stove. They all do. You lean, that's all. You both lean.",
            ],
        ),
        Say(
            On::By(Piece::PieStand),
            0,
            &["That's my pie. In tin. For ever. It's the only one that ever lasted past noon."],
        ),
        Say(
            On::By(Piece::FlowerBox),
            0,
            &["You planted something you can't sell. Good. I was starting to worry about you."],
        ),
        Say(
            On::By(Piece::Bench),
            0,
            &["Budge up, dear. There's room for two and a bun."],
        ),
        Say(
            On::By(Piece::Parasol),
            0,
            &[
                "A table, a cloth, a bit of shade. All it wants is a pie. I'll see to it. I always do.",
            ],
        ),
        Say(
            On::By(Piece::Popcorn),
            0,
            &["It's just corn, giving up all at once. I've had mornings like that."],
        ),
        Say(
            On::By(Piece::StrawFriend),
            0,
            &[
                "I've been telling your straw friend about my knees. Lovely manners. Never once looked at his watch.",
            ],
        ),
        Say(
            On::By(Piece::Barrow),
            0,
            &["Flowers in a barrow! Now they can go and see other flowers."],
        ),
        Say(
            On::Yard(12),
            0,
            &["People say to me, have you seen the farm lately? And I say, seen it? I sat on it."],
        ),
        Say(
            On::Yard(12),
            2,
            &[
                "I moved my shelf to the other wall. I saw your place, and I thought, well, why not me too?",
            ],
        ),
        Say(
            On::Yard(30),
            0,
            &[
                "It takes me an hour to walk past your farm now. I stop at everything. I bring a sandwich.",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            0,
            &[
                "Your own place, and all of us on it! I brought cushions. I brought too many. Sit on two.",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            1,
            &["I haven't been a guest in years. I keep wanting to wash something. Stop me, dear."],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            2,
            &[
                "Look at them all, sitting on your things. You did that. You put a chair out, and people came.",
            ],
        ),
        Say(
            On::Birthday(Who::Crumb),
            0,
            &[
                "My birthday! I'm not to touch an oven all day. It's killing me, dear. Is something burning? Can I help?",
            ],
        ),
        Say(
            On::Before(Who::Crumb),
            0,
            &[
                "Another year, and not a crack in the crust. Come to the pond tonight. Somebody else has baked. Pray for us.",
            ],
        ),
        Say(
            On::Birthday(Who::Burr),
            0,
            &[
                "It's Burr's birthday. I've made his favorite. It's gravel cake. It's oats, dear, but don't tell him.",
            ],
        ),
        Say(
            On::Birthday(Who::Dash),
            0,
            &[
                "Dash's birthday! I iced a cake in the shape of a snail. It took so long that it's accurate.",
            ],
        ),
        Say(
            On::Birthday(Who::Gasket),
            0,
            &[
                "It's Gasket's big day. I asked how many candles. He said, do you have a bigger pond?",
            ],
        ),
        Say(
            On::Birthday(Who::Blip),
            0,
            &["It's Blip's birthday! I've made two cakes. One to eat, and one to land in."],
        ),
        Say(
            On::Bean(0),
            0,
            &["A bean that size wants feeding, dear, and I've never let anyone leave hungry."],
        ),
        Say(
            On::Bean(2),
            0,
            &["Ten crops from five farms. That's not a meal, dear, that's a wedding."],
        ),
        Say(
            On::Bean(4),
            0,
            &[
                "The last course is mine to look after, dear. You never rush a last course.",
                "One more helping and it opens. I can smell it. A bit like Sunday.",
            ],
        ),
        Say(
            On::Flower,
            0,
            &[
                "It's in flower, dear. I came out with flour. We had a good laugh about it, the bean and I.",
            ],
        ),
    ],
    closer: [
        &[
            "You keep coming back, dear. Most people only come once, for the smell.",
            "I'd like to see that farm of yours. I'll bring something. I always bring something.",
        ],
        &[
            "Do you know why I've a shop shaped like a pie? I was new here too, once.",
            "Nobody knew me, so I built something nobody could walk past. It worked on you!",
            "Here. That's for your pocket. And you don't need to ask before you come in, any more.",
        ],
        &[
            "I'll tell you something. I bake at night because it's quiet, and quiet's too big for one.",
            "Since you came there's always somebody to bake FOR. It's made my crust better.",
            "So when I pass your farm I'll leave you a warm one. No, don't argue with a pie.",
        ],
        &[
            "My sister's asked me back to the big moon. A proper bakery. Nine ovens.",
            "I wrote back this morning. I said I've got one oven, and a farmer.",
            "She'll understand. She burns the buns, but she understands.",
        ],
    ],
    loves: &[
        "A feather's what you brush a crust with, dear! Or a shell to cut it. However did you know?",
        "Oh! Oh, now that goes on the good shelf. Move over, jam.",
        "For me? I'll have to sit down. I'm sitting. I'll have to stand up.",
        "I've a drawer for things too good to use. It's been empty. It's not empty now.",
        "Look at that! Look at THAT! I'm going to bake something worthy of it. Give me a day.",
        "Oh, you've gone and found the very thing. Come here. Mind the flour.",
        "I had a day, dear. And now I've had a better one.",
        "That's going on the good shelf. The good shelf has been waiting for years.",
    ],
    likes: &[
        "Well, isn't that lovely! I know just the pie. I mean the place.",
        "That's kind. That's very kind. Have a bun. Have two.",
        "Ooh. I'll put it with the nice spoons.",
        "You've been thinking of me! While farming! Mind your fingers when you do that.",
        "That goes straight in the window. Let them walk past and wonder.",
        "Now I'll have to feed you. That's how it works. I don't make the rules. I do, actually.",
        "Isn't that nice! I'll find a jar for it. I find a jar for everything.",
        "Well, that's cheered the counter up no end.",
        "You've a kind pair of gloves, dear.",
    ],
    fine: &[
        "Thank you, dear. I'll find out what it's for, and then I'll use it for something else.",
        "How thoughtful! It's... well, it's very itself, isn't it.",
        "I've nothing like it. I can promise you that.",
        "Well! I'd never have thought of it. And I think of a great many things, dear.",
        "I'll put it by the till. It'll be a conversation. I like a conversation.",
        "Bless you. If it's food, I'll find out. If it isn't, I'll also find out.",
        "I'll put it in the drawer with the string. That's a very good drawer.",
        "How thoughtful! What does it do? No, don't tell me. It can surprise me.",
        "Another one for the windowsill. They keep each other company.",
    ],
};
