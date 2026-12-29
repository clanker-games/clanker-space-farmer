//! Blip, who is this many: every day is the best day, and most facts are new.

use super::*;

pub static VOICE: Voice = Voice {
    says: &[
        Say(
            On::Any,
            0,
            &[
                "Did you know that melons are just suns that stopped? I made that up. It's true though.",
            ],
        ),
        Say(On::Any, 0, &["I'm faster than yesterday! I raced it!"]),
        Say(
            On::Any,
            0,
            &["I have a secret! I'll tell you! It's that I have a secret!"],
        ),
        Say(
            On::Any,
            0,
            &["Is your helmet full of regular air or space air? Can I smell it?"],
        ),
        Say(On::Any, 0, &["I found a hole! I put it back."]),
        Say(
            On::Any,
            0,
            &["When I grow up I'm going to be a rocket. Or a baker. A rocket that bakes!"],
        ),
        Say(
            On::Any,
            0,
            &["I walked all the way round the planet and I was behind myself!"],
        ),
        Say(
            On::Any,
            0,
            &["If I jump at the same time as everybody, does the planet notice?"],
        ),
        Say(
            On::Any,
            1,
            &["I told Auntie Crumb you're my best friend. She said that's nice. IT IS."],
        ),
        Say(
            On::Any,
            1,
            &["I'm practicing whistling. Fff. Fffff. That was the hard part of the song."],
        ),
        Say(
            On::Any,
            1,
            &["I drew you! It's you and me and a dog. We don't have a dog. YET."],
        ),
        Say(
            On::Any,
            2,
            &["Do you ever wake up and it's STILL TODAY? I love that."],
        ),
        Say(
            On::Any,
            2,
            &["I lost a tooth! No I didn't. I only have the one. I just wanted to say it."],
        ),
        Say(
            On::Any,
            2,
            &[
                "I made us a clubhouse! It's behind the pump. It's a bucket. You can have it Tunesdays.",
            ],
        ),
        Say(
            On::Any,
            3,
            &[
                "I was scared of the dark, and then I thought, what if the dark's scared of ME? So I said sorry.",
            ],
        ),
        Say(
            On::Any,
            3,
            &["I can write now! I wrote your name. It's a B. Mine's a B too! We MATCH!"],
        ),
        Say(
            On::Any,
            4,
            &[
                "When you're old like Gasket I'm going to carry YOU. I've been practicing on a pillow.",
            ],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["GOOD MORNING! I've been awake for a hundred. I had breakfast at both ends!"],
        ),
        Say(
            On::In(Part::Morning),
            0,
            &["It's a NEW one! Look at it! Nobody's used it yet!"],
        ),
        Say(
            On::In(Part::Morning),
            1,
            &["You're here! I waited for you since I got up! That was just now!"],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &["My shadow went small! Where does the rest of it GO?"],
        ),
        Say(
            On::In(Part::Noon),
            0,
            &[
                "Lunch is when you eat a sandwich, and then you're a person with a sandwich IN them.",
            ],
        ),
        Say(
            On::In(Part::Evening),
            0,
            &["The sky's going orange! Who's doing that? They're doing it GOOD."],
        ),
        Say(
            On::In(Part::Evening),
            1,
            &["I'm not tired. This is just how my eyes go when I'm extra awake."],
        ),
        Say(
            On::In(Part::Night),
            0,
            &["I'm asleep! This is me sleep talking! Hello!"],
        ),
        Say(
            On::In(Part::Night),
            1,
            &["Shh, it's a sleepover! Just us! And Gasket, but he doesn't know!"],
        ),
        Say(
            On::Day(Weekday::Bunday),
            0,
            &[
                "BUNDAY! I had a bun and then I had ANOTHER bun and the second one didn't even mind!",
            ],
        ),
        Say(
            On::Day(Weekday::Tunesday),
            0,
            &["Band tonight! I play the spoon! It's one spoon! It goes tink!"],
        ),
        Say(
            On::Day(Weekday::Weldsday),
            0,
            &[
                "Burr's making a dinosaur tonight. He didn't say it's a dinosaur. He didn't say it's NOT.",
            ],
        ),
        Say(
            On::Day(Weekday::Thirstday),
            0,
            &["Picnic day! I'm bringing a towel and my other towel and a rock!"],
        ),
        Say(
            On::Day(Weekday::Fryday),
            0,
            &["Big supper tonight! There's peas. I have a plan about the peas."],
        ),
        Say(
            On::Day(Weekday::Starday),
            0,
            &[
                "STARS FALL DOWN TONIGHT and we're allowed to KEEP them! Who made that rule? THANK YOU!",
            ],
        ),
        Say(
            On::Day(Weekday::Snoozeday),
            0,
            &["It's Snoozeday so I'm doing nothing. LOOK how much nothing I'm doing! Look! LOOK!"],
        ),
        Say(
            On::Evening(Weekday::Bunday),
            0,
            &["He's doing the VOICE! Do the voice again! Shh, he's doing it!"],
        ),
        Say(
            On::Evening(Weekday::Tunesday),
            0,
            &["This is my dance! It's called Knees! It has elbows in it as well!"],
        ),
        Say(
            On::After,
            0,
            &["I climbed on you! I was SO HIGH! I could see my own HOUSE! It's right there!"],
        ),
        Say(
            On::After,
            0,
            &["Burr says no climbing on Weldsdays, because of the polish! I slid right OFF!"],
        ),
        Say(
            On::Evening(Weekday::Weldsday),
            0,
            &["It's a dinosaur with a HAT. I'm nearly sure. I'm a hundred sure."],
        ),
        Say(
            On::Evening(Weekday::Thirstday),
            0,
            &[
                "I splashed Gasket! He said it's fine! He said it four times, and then he sat over there!",
            ],
        ),
        Say(
            On::Evening(Weekday::Fryday),
            0,
            &["Don't look under my plate. There's nothing under it. There's NO PEAS under it."],
        ),
        Say(
            On::Evening(Weekday::Starday),
            0,
            &[
                "That one's mine! And that one! You can have that one. You can have ALL the ones on that side!",
            ],
        ),
        Say(
            On::Did(Deed::Woke),
            0,
            &[
                "You have a ROBOT! Is it a boy or a girl or a toaster? What's its favorite color? Is it beep?",
            ],
        ),
        Say(
            On::Did(Deed::BigCan),
            0,
            &["That can's as big as ME! Can I get in it? Can you water with me IN it?"],
        ),
        Say(
            On::Did(Deed::Learned),
            0,
            &["The robots know \"then\"! I know \"then\"! And then, and then, and THEN, and then!"],
        ),
        Say(
            On::Did(Deed::Welded),
            0,
            &["You did fire on the tractor! On PURPOSE! Nobody even got in trouble!"],
        ),
        Say(
            On::Did(Deed::Round),
            0,
            &["You drew a line round the WHOLE PLANET! If I did that, I'd have to wash it off!"],
        ),
        Say(
            On::Did(Deed::Full),
            0,
            &["The rocket's full! Is there room for me? I'm small! I can be a melon!"],
        ),
        Say(
            On::Did(Deed::Landed),
            0,
            &["WE'RE ON A DIFFERENT PLANET! I'm going to tell the other planet!"],
        ),
        Say(
            On::Did(Deed::Baked),
            0,
            &["You had a magic pie! Your hands went all FAST! Do my shoes! Do my shoes fast!"],
        ),
        Say(
            On::Did(Deed::MendedPan),
            0,
            &["You glued a pan with LIGHTNING! I'm going to break a pan so I can watch!"],
        ),
        Say(
            On::Did(Deed::Shopped),
            0,
            &["You bought a THING! With your own cogs! I have a cog. I'm saving up for two cogs."],
        ),
        Say(
            On::Did(Deed::Dressed),
            0,
            &["That's MY trunk you got that out of! You look like a crayon! The BEST crayon!"],
        ),
        Say(
            On::Did(Deed::Traded),
            0,
            &["I tried to sell the till a leaf. It gave me the leaf back. PROFIT!"],
        ),
        Say(
            On::Did(Deed::OddJob),
            0,
            &["You did a job! I did a job too! I looked at a snail! Dash paid me in hello!"],
        ),
        Say(
            On::Did(Deed::Mailed),
            0,
            &["The melons went FOOOMP! Can I go foomp? I asked Dash. Dash is still thinking!"],
        ),
        Say(
            On::Did(Deed::Oiled),
            0,
            &["Your robots drink OIL? I tried it. I don't want to talk about it."],
        ),
        Say(
            On::Did(Deed::Harvest),
            0,
            &["You picked a MILLION! I counted! I counted to ten and then I did it again a bit!"],
        ),
        Say(
            On::Did(Deed::Cleared),
            0,
            &["You beat the CAVE GUY! Was he big? Was he THIS big? Did he cry? Is he okay?"],
        ),
        Say(
            On::Did(Deed::ThrownOut),
            0,
            &["The cave threw you up! Like a pea! That's okay. I get thrown out of bath time."],
        ),
        Say(
            On::Did(Deed::SetUp),
            0,
            &["There's a machine in the cave that eats rocks? It should be friends with my rock!"],
        ),
        Say(
            On::Did(Deed::Gave(Who::Crumb)),
            0,
            &[
                "Auntie Crumb hugged your present. It's not even a person! She hugged it like a person!",
            ],
        ),
        Say(
            On::Did(Deed::Gave(Who::Burr)),
            0,
            &["Burr smiled! I SAW it! It was there and then it went back in!"],
        ),
        Say(
            On::Did(Deed::Gave(Who::Dash)),
            0,
            &["Dash got a present, and did a victory lap! It's not finished yet!"],
        ),
        Say(
            On::Did(Deed::Gave(Who::Gasket)),
            0,
            &["Gasket let me hold your present with TWO HANDS and no running!"],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Tunesday)),
            0,
            &["You did the dance! You did it WRONG and it was BETTER!"],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Thirstday)),
            0,
            &["You came to the picnic! My rock had such a good time! It never goes out!"],
        ),
        Say(
            On::Did(Deed::Joined(Weekday::Starday)),
            0,
            &["I wished for a dog! It hasn't come yet. It's probably walking."],
        ),
        Say(
            On::Farm,
            0,
            &["This is your FARM? You have your own DIRT? I'm not allowed dirt!"],
        ),
        Say(
            On::Farm,
            1,
            &["I came to play! What are we playing? Is it called Farm? I'm the cow!"],
        ),
        Say(
            On::Crops,
            1,
            &["The droopberries look sad, so I told them a joke. Now they look sad at ME."],
        ),
        Say(
            On::Farm,
            2,
            &["I counted your robots and there's all of them!"],
        ),
        Say(
            On::Helped,
            3,
            &["I watered them for you! I did it with my mouth. I'm joking! I did it with a boot!"],
        ),
        Say(
            On::Ripe,
            0,
            &["They opened their eyes! They saw ME first! I'm the first thing they ever saw!"],
        ),
        Say(
            On::Bare,
            0,
            &[
                "There's nothing growing! Did you try shouting? I'll do it. GROW! ... It needs a minute.",
            ],
        ),
        Say(
            On::Filling,
            0,
            &["The rocket's more than half! I looked in the window, and something looked OUT!"],
        ),
        Say(
            On::Robots(2),
            0,
            &["I raced your robot and I won! It didn't know it was racing. That's STRATEGY."],
        ),
        Say(
            On::CaveShut,
            0,
            &["There's a rock that BREATHES by your farm. I said hi. It said hhhhhh."],
        ),
        Say(
            On::Ribbon,
            0,
            &["You look like a PRESENT! Who are you for?"],
        ),
        Say(
            On::Boots,
            0,
            &["BOING BOOTS! Jump! Do it! Do it again! Do it with me on!"],
        ),
        Say(
            On::Knows(Who::Burr),
            2,
            &[
                "Burr says I can use the small hammer if you're there. So you have to be there. FOREVER.",
            ],
        ),
        Say(
            On::Knows(Who::Gasket),
            2,
            &["Gasket told me a story about you! You carried a piano! Up a MOON!"],
        ),
        Say(
            On::Present,
            1,
            &["I sleep with <gift> you gave me! It's the big spoon!"],
        ),
        Say(
            On::Secret(5, 5),
            0,
            &["I looked under Burr's sheet! It's a leg! It's just a leg! WHOSE LEG IS IT?"],
        ),
        Say(
            On::Secret(6, 6),
            0,
            &[
                "IT'S YOU! It's a big YOU! I say good morning to it, and then I come and say it to you!",
            ],
        ),
        Say(
            On::Dry,
            0,
            &["The whole planet's a BISCUIT! I licked it! It's NOT!"],
        ),
        Say(
            On::Dry,
            1,
            &["The pump keeps saying YES! I asked it for a PONY!"],
        ),
        Say(
            On::Dark,
            0,
            &["It's DARK! My eye is HUGE now! Is my eye HUGE?"],
        ),
        Say(
            On::Dark,
            0,
            &["I said boo to a mushroom, and it went OUT! Then it came back ON!"],
        ),
        Say(
            On::Dark,
            1,
            &["I found a moth! It's called LAMP! It doesn't know that's not it!"],
        ),
        Say(On::DryPicnic, 0, &["I jumped in the lake! It's the FLOOR!"]),
        Say(
            On::Main,
            0,
            &["This planet is SO BIG I got lost on PURPOSE!"],
        ),
        Say(
            On::Main,
            1,
            &["There's a kettle as big as a HOUSE! I asked it for tea! It's thinking about it!"],
        ),
        Say(
            On::Moss,
            0,
            &[
                "The ground here is a BED! The whole planet is a BED! I've been jumping on it all day!",
            ],
        ),
        Say(
            On::Moss,
            0,
            &[
                "I'm the only kid on this planet! So I'm the best at everything! I'm also the worst!",
            ],
        ),
        Say(
            On::Moss,
            1,
            &["I told the moss about home. It listened really good. It's my best listener."],
        ),
        Say(
            On::Said(Quiz::Pet, true),
            0,
            &["We're getting a dog, remember? You SAID a dog. I've told the dog. When it's a dog."],
        ),
        Say(
            On::Said(Quiz::Pet, false),
            0,
            &[
                "You said a big snail, so I asked Dash if Dash is our pet. Dash cried! The happy kind!",
            ],
        ),
        Say(
            On::Did(Deed::Decorated),
            0,
            &["You got a NEW THING! I saw it! I touched it! I touched it again to make SURE!"],
        ),
        Say(
            On::Did(Deed::Decorated),
            1,
            &[
                "I told the pump about your new thing! And the bench! They're coming to see it! They're SLOW!",
            ],
        ),
        Say(
            On::Sees(Set::Stargazer),
            0,
            &[
                "That's what it looks like where I'm FROM! Only there it's BIGGER! And you can't SIT on it!",
            ],
        ),
        Say(
            On::Sees(Set::Stargazer),
            1,
            &["I'm going to live here now! Between the moon and the other moon! Bring my melon!"],
        ),
        Say(
            On::Sees(Set::Farmyard),
            0,
            &["It's a farm FOR the farm! So the farm has somewhere to GO!"],
        ),
        Say(
            On::Sees(Set::Tinworks),
            0,
            &["If you put all of this together, does it make a GASKET? Can we TRY?"],
        ),
        Say(
            On::Sees(Set::Cavern),
            0,
            &["It's glowing at me! I'm glowing BACK! Can you see it? I'm doing it REALLY HARD!"],
        ),
        Say(
            On::Sees(Set::Fairground),
            0,
            &["It's my BIRTHDAY! It isn't! But LOOK at it! It is NOW!"],
        ),
        Say(
            On::Sees(Set::Keepsakes),
            0,
            &[
                "I want one of those! What did you have to do? ... Oh! That's a LOT! I'll just look at yours!",
            ],
        ),
        Say(
            On::By(Piece::Fountain),
            0,
            &["It's a pond that JUMPS! I've been in it four times! That was four! THAT was five!"],
        ),
        Say(
            On::By(Piece::Orrery),
            0,
            &["That one's US! We're on that! WAVE! ... We waved back! Did you see?"],
        ),
        Say(
            On::By(Piece::Telescope),
            0,
            &["I looked in it and there was an EYE! It was MINE! I have such a good eye!"],
        ),
        Say(
            On::By(Piece::MoonSeat),
            0,
            &[
                "I'm on the MOON! Look at me! I can see your HOUSE! You don't have a house! I can see your ROCKET!",
            ],
        ),
        Say(
            On::By(Piece::Kite),
            0,
            &["You kept my KITE! It's still UP! I said hold on to it, and you DID!"],
        ),
        Say(
            On::By(Piece::Balloons),
            0,
            &[
                "If I have ONE balloon I go up a bit! If I have ALL the balloons, tell my melon I love it!",
            ],
        ),
        Say(
            On::By(Piece::CurlSpring),
            0,
            &["BOING! It's the best word, and the best THING! BOING!"],
        ),
        Say(
            On::By(Piece::GlowCaps),
            0,
            &["I tickled one, and it LAUGHED! So I tickled ALL of them, and now we can't STOP!"],
        ),
        Say(
            On::By(Piece::StrawFriend),
            0,
            &["He won the staring game! I did my BEST! I've got ONE EYE, and he's got BUTTONS!"],
        ),
        Say(
            On::By(Piece::Gate),
            0,
            &["I went in! I went out! I went in! It lets you do it as MUCH AS YOU WANT!"],
        ),
        Say(
            On::Yard(12),
            0,
            &["Your farm is a PLACE now! Before, it was just a WHERE!"],
        ),
        Say(
            On::Yard(12),
            2,
            &[
                "I drew your farm! I ran out of paper! I did the rest on the MELON! Come and see your lamp, it's by my bed!",
            ],
        ),
        Say(
            On::Yard(30),
            0,
            &[
                "I played hide and seek at yours! There was so much to hide behind! I'm still hiding! This is a DIFFERENT Blip!",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            0,
            &[
                "EVERYBODY is at YOUR PLACE! And I know where EVERYTHING is! I'm showing them ROUND!",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            1,
            &[
                "Can we do this EVERY day? Every WEEK? Okay! Every week is okay! I can COUNT to that!",
            ],
        ),
        Say(
            On::Evening(Weekday::Snoozeday),
            2,
            &[
                "When it's all quiet, I listen to everybody just SITTING. It's my second best sound!",
            ],
        ),
        Say(
            On::Birthday(Who::Blip),
            0,
            &["IT'S MY BIRTHDAY! I'm a WHOLE NUMBER! I don't know which! It's a BIG ONE!"],
        ),
        Say(
            On::Birthday(Who::Blip),
            0,
            &[
                "I've got a hat! I've got a CAKE! I've got a YOU! That's all the things! That's ALL of them!",
            ],
        ),
        Say(
            On::Birthday(Who::Crumb),
            0,
            &[
                "It's Auntie Crumb's birthday! I made her a card! It's a PIE! It's a card of a pie! It's got pie ON it!",
            ],
        ),
        Say(
            On::Birthday(Who::Burr),
            0,
            &[
                "It's BURR's birthday! I got him a rock! He's got a lot of rocks! This one's got a FACE! I drew the FACE!",
            ],
        ),
        Say(
            On::Before(Who::Dash),
            0,
            &[
                "It's Dash's birthday! I'm going to push him all the way to the party! WHEEE! That's how it'll go!",
            ],
        ),
        Say(
            On::Birthday(Who::Gasket),
            0,
            &[
                "It's Gasket's birthday! He said he's older than the BENCH! NOTHING is older than the bench!",
            ],
        ),
        Say(
            On::Bean(0),
            0,
            &["Is it a baby planet? Is it an EGG? Don't tell me! I want to be surprised!"],
        ),
        Say(
            On::Bean(3),
            0,
            &[
                "It's MY turn to look after the beanstalk! I read it a story! It grew at the good bits!",
                "I told it what's at the top! There's MORE at the top!",
            ],
        ),
        Say(
            On::Bean(4),
            0,
            &["I climbed it up to the first leaf! That's the highest I've been without a rocket!"],
        ),
        Say(
            On::Flower,
            0,
            &["I waved from the top of the flower! Did you see? I was the one waving!"],
        ),
        Say(
            On::Flower,
            0,
            &[
                "It glows in the night! Now the planet has a night light! I don't need one! It's for the planet!",
            ],
        ),
    ],
    closer: [
        &[
            "You came to see ME? On purpose? You weren't even lost?",
            "I'm coming to your house! I'll bring my cap! I'll bring my FACE!",
        ],
        &[
            "Do you want to know why I live by myself in a melon? It's because I grew in it!",
            "Everybody asks where I'm from, and I just point at the door. It saves time!",
            "This is my third best thing. I'm giving it to you. The second best is my tooth.",
        ],
        &[
            "Sometimes I spin the cap really hard, and I still don't fly, and I don't tell anybody.",
            "But you can know. Because you didn't laugh. You looked UP, to check.",
            "I'm going to help at your farm now! I'm the Boss of Water! I made a badge!",
        ],
        &[
            "I did it. I did it. I FLEW. It was this high. It was only a second. It was off a crate.",
            "Nobody saw. But I thought, I'm going to tell the farmer. And then it was real.",
            "So thank you for being who I tell.",
        ],
    ],
    loves: &[
        "IT'S SO GOOD! IT'S SO GOOD! I'm going to show it to it!",
        "For me? For KEEPS? Is it my birthday? It's my birthday! It's my birthday NOW!",
        "I love it! I love it so much I'm going to need to run! Hold it! No, I'LL hold it!",
        "I'm going to put it under my pillow, and then I'm going to be AWAKE!",
        "How did you KNOW? Can you see inside my HEAD? What's it like in there?",
        "I'm going to FALL OVER! I fell over! It's THAT good!",
        "Is this what I DREAMED about? It IS! How did you get IN there?",
        "You're the BEST! And this is the BEST! There's TWO bests!",
    ],
    likes: &[
        "WOW! It's a thing! It's a thing AND it's mine!",
        "Can I keep it in my hat? It's in my hat now! Hello, hat friend!",
        "I'm going to give it a name! I'm going to give it TWO names!",
        "It's SO shiny! It's shiny even if you close ONE eye!",
        "I'm going to run and tell EVERYBODY! Except Dash! Dash can find out later!",
        "Mine! Mine now! Thank you! I said thank you! I'm very good at it!",
        "I'm giving it a NAME! Its name is Blip! We've got the SAME NAME!",
        "Ooh! Does it BOUNCE? ... No! But it tried REALLY HARD!",
        "I'll put it with my treasures! Now I've got SOME treasures!",
    ],
    fine: &[
        "Thank you! What is it? No, don't tell me! I want it to be a surprise forever!",
        "I can use this for SO many things. I can use it as a hat. That's one of them.",
        "It's pretty great! It's not a dog. But it's pretty great!",
        "Does it do anything if you shake it? No? What if I shake it LOTS?",
        "I'm going to trade it for something and then trade it BACK! Because I like it!",
        "It's a treasure! I'm digging a hole for it! I'm digging it RIGHT NOW!",
        "I don't know what it is! I LOVE not knowing what it is!",
        "Can I lick it? I licked it! It's GREAT!",
        "Look, everybody! I've got a WHATEVER THIS IS!",
    ],
};
