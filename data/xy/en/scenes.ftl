### What X and Y show without words, in pa3ds's own words, a beat at a time, said under [pa3ds.ui]
### descriptions. When each is said is `../scenes.toml`'s, every language's; a beat is found here
### by its id there (ADR-0040). A beat this language has no words for is said in English's.
###
### A name the game shows is never written here: `{ POKEMON(716) }` is the game's own word out of
### the player's ROM, as are `{ ITEM(4) }` and the game's own name, `{ GAME() }`. Words drawn as a
### picture no line holds are the picture's words in `pictures.ftl`, `{ PICTURE("push_start") }`.
###
### Each scene was described from pictures of a replay; the comments say which, and what the
### game shows around it.

# X's title screen, from boot (x_intro_and_title_screen). The prompt is a picture with no line in
# the game's text, said as `pictures.ftl` calls it; the logo is the game's name, as its ROM calls
# it. The bottom screen plays a reel of its own under the logo, Xerneas and then the journey.
x-title-light = The title screen. In the dark, a small blue light glows and grows, flares into a shining cross of light, and bursts into sparks.
x-title-emblem = A great letter X stands dark against a beam of white and green light, its upper arms branching like antlers, and turns deep blue.
x-title-logo = The view rushes into the light. The Pokémon logo shines out over swirling teal light, and the blue X sweeps in beside it.
x-title = The logo reads { GAME() }. Along the bottom, blinking: { PICTURE("push_start") }.
x-title-xerneas = On the bottom screen, { POKEMON(716) } stands in a misty forest in shafts of sunlight: a tall blue and black deer on long thin legs, its great antlers glowing in every colour of the rainbow. The view circles slowly round its head, its legs and its antlers spread wide.
x-title-riding = Then scenes of a journey. A girl in a red hat rides a { POKEMON(672) } along a fenced dirt path and across grassy ledges, and a boy in a red cap rides a { POKEMON(111) } over rocky ground among boulders.
x-title-city = A white archway with a golden emblem, and a tall white tower of steel lattice reaching into the sky. A girl in a red beret walks down a broad avenue of trees and tall stone buildings toward the tower. Then a long avenue of trees leads to a palace.
x-title-amie = { POKEMON(255) }, { POKEMON(25) } and { POKEMON(700) } smile out of a bright sky. On a sunny lawn { POKEMON(700) } dances, a { POKEMON(667) } munches a pink treat, a hand pets a { POKEMON(694) }, and hearts float up.
x-title-skates = The boy, on roller skates, weaves among orange cones on a court, grinds along a rail through the trees, and glides down a path beside the water.
x-title-hats = The girl twirls in a ring of golden music notes, then shows off hats: a white one with sunglasses on its brim, a white cap with a yellow flower, a pink and blue cap.
x-title-flight = The boy stands on sand under streaks of blue light as white feathers drift past. A dark winged shape swoops down, and he rides it up into the sky. A flash of white.
x-title-credit = { POKEMON(716) } stands in the misty forest again, and words fade in below it: { PICTURE("presented_by") } { PICTURE("gf_logo") }.

# Its film, when the title screen is left alone for a minute: quick cuts of battles.
x-movie-ball = A { ITEM(4) } arcs across a blue sky, and { POKEMON(650) } bursts out onto a grassy field.
x-movie-starters = { POKEMON(653) }, { POKEMON(650) } and { POKEMON(656) } appear side by side.
x-movie-fire = { POKEMON(650) } lashes out with a whirl of green leaves at { POKEMON(653) }, which answers with a blast of fire that fills the screen.
x-movie-water = { POKEMON(656) } hurls a swirling ball of water that crashes over { POKEMON(653) }.
x-movie-flashes = Quick flashes: { POKEMON(697) } roaring as a blast bursts against it, { POKEMON(668) } in a flood of white light, a { POKEMON(694) } sparking at a flock of white birds.
x-movie-charizard = In the dark, a black { POKEMON(6) } with blue flames at its mouth spreads its wings on a rocky stage under a spotlight. A pale, broad-shouldered { POKEMON(150) } gathers a glowing blue sphere, and { POKEMON(6) } streaks at it through yellow light. Everything goes dark.

# Y's title screen (y_intro_and_title_screen): X's to the frame, with Yveltal for Xerneas and a
# red Y for the blue X; the journey between them is the same.
y-title-light = The title screen. In the dark, a small red light glows, then bursts in a flash of pink and red light.
y-title-emblem = A great letter Y stands dark against a beam of white light, its arms spread like jagged wings, and turns red.
y-title-logo = The view rushes into the light. The Pokémon logo shines out over swirling clouds, and the red Y sweeps in beside it.
y-title = { x-title }
y-title-yveltal = On the bottom screen, { POKEMON(717) } glides among clouds in a purple sky: a huge red and black bird with wide jagged wings and a long tail. The view circles round its wings, its claws and its sharp head with one blue eye.
y-title-riding = { x-title-riding }
y-title-city = { x-title-city }
y-title-amie = { x-title-amie }
y-title-skates = { x-title-skates }
y-title-hats = { x-title-hats }
y-title-flight = { x-title-flight }
y-title-credit = { POKEMON(717) } wheels among the clouds again, and words fade in below it: { PICTURE("presented_by") } { PICTURE("gf_logo") }.

# Its film: X's, with Charizard and Mewtwo in other forms.
y-movie-ball = { x-movie-ball }
y-movie-starters = { x-movie-starters }
y-movie-fire = { x-movie-fire }
y-movie-water = { x-movie-water }
y-movie-flashes = { x-movie-flashes }
y-movie-charizard = In the dark, an orange { POKEMON(6) } with horns and wide wings stands on a rocky stage under a spotlight. A slender, pale { POKEMON(150) } with a long tail gathers a glowing blue sphere, and { POKEMON(6) } streaks at it through yellow light. Everything goes dark.

# Prism Tower's quiz rooms, from the rig's own run through the Gym (spike 252): the picture each
# question shows for a few seconds before it is asked, never named, and the booths at the back.
prism-quiz-1 = Before the question, a black shape in a white frame: a small creature standing on two legs, with two long pointed ears and a tail bent in zigzags like a lightning bolt.
prism-quiz-2 = Before the question, a black shape in a white frame: a small round bird on two thin legs, with a short pointed beak and a tail of long feathers fanned up behind it.
prism-quiz-3 = Before the question, a black shape in a white frame: a small monkey standing on two legs, with big round ears and a thin tail curling at its end. A smooth tuft sweeps up from its head and curls back in one long rounded wave.
prism-quiz-4 = Before the question, three butterflies in black, one after another. The first: a plump body, a round head with two long antennae curling at their tips, and rounded wings. The second, seen from the front: broad wings with wavy, scalloped edges, the upper pair pointed at their tips. The third: a moth with its wings spread wide and flat, notched at their tips, two stubby horns and a fringe under its body.
prism-booths-1 = At the back stand three booths, a trainer in each, with big numbers above them: 1 on the left, 2 in the middle and 3 on the right.
prism-booths-2 = { prism-booths-1 }
prism-booths-3 = { prism-booths-1 }
prism-booths-4 = { prism-booths-1 }

# AZ's story in Lysandre Labs (x_az_flashback): painted pictures under the game's own captions,
# which say it is a man and a Pokémon; neither is named, as the captions name neither.
az-shore = The story is told in pictures like old paintings, in browns and gold. A wide, empty land of sand and scrub lies under a cloudy sky, tall red crags rising at its edge as the sun comes out behind them.
az-friend = A man with long dark hair and a cloth tied round his head holds out his hand. On it stands a small, pale Pokémon, holding up a dark flower on a long stem, taller than itself.
az-war = Fire and smoke. Pokémon of every shape charge and clash, beams of light cross the sky, and sparks fly.
az-war-flies = High in the smoke, a small Pokémon flies among the fighting, lightning and fire bursting round it. The battle fades into darkness and drifting embers.
az-box = The man sits hunched in a dark cloak, his long hair hanging over his face. Beside him stands a small six-sided box, rimmed with gold and carved with patterns.
az-bud = The view moves close into the box. Inside lies the Pokémon's flower, closed into a dark, glossy bud on a red stem with thin red leaves.
az-spire = A tall green spire rises into a blazing sky, a ring round its top, where a small cloaked figure stands.
az-revived = In a burst of light and stars, the small Pokémon rises over three pale crystal points, and the man, a dark shape below, reaches up to it.
az-flower = A flash. The Pokémon floats among the stars, alive, its flower open again above it, dark petals edged with red.
az-night = Night. On a hilltop under bare branches, the man stands alone, his long cloak blowing in the wind, as embers drift past.
az-light = Beside him a cold green light blazes up: a shining orb, cradled in great pale petals like a flower of crystal.
az-blast = A flash. The man flings out his arm, his cloak streaming, as a vast column of white light bursts up from the crystal flower.
az-beam = Seen from high above, the land curves away under a dark red sky full of stars. The light shoots up, bends, and plunges back down, striking the land in a swirl of blue and purple. Everything turns white.
az-leaves = Dry leaves drift down through the white.
az-alone = Close up, the small Pokémon holds the stem of its flower, alone, its head bowed and its eyes cast down.
az-stones = The picture fades to white. Through the mist, great grey stones shaped like crouching Pokémon stand on either side of a low stone gateway. Shafts of pale light fall, and dry leaves drift down. Darkness.
# Y's light is red, a spike in flames for X's orb, and strikes in orange and gold.
y-az-light = Beside him a fiery red light blazes up: a tall glowing spike wrapped in flames, rising from great pale petals like a flower of crystal.
y-az-beam = Seen from high above, the land curves away under a dark red sky full of stars. The light shoots up, bends, and plunges back down, striking the land in a swirl of orange and gold. Everything turns white.

# The ultimate weapon activated, from Lysandre Labs (x_activate_weapon): the monitor's picture of
# the town, then the town itself.
weapon-monitor = On the monitor, in grainy green, { PLACE(52) } from high above: a ring of houses round a round path, and three standing stones at its middle.
weapon-stones = Then the town itself, under heavy grey storm clouds. The view circles the three tall, mossy standing stones.
weapon-sink = The stones are gone, sunk into the ground. Only dark holes are left, and dust rises from them.
weapon-dust = The ground bursts. A great cloud of brown dust rolls up across the town.
weapon-spike = Houses tilt as the earth heaves, and the tip of a huge crystal spike shoots up into the sky, flinging rocks.
weapon-rocks = Rocks rain down on the town, crashing onto its paths and by its fences.
weapon-bud = Up between the houses rises a vast bud of clear crystal, shimmering like a soap bubble, on a dark red stalk. It climbs on past the rooftops into the clouds.
weapon-above = Seen from above, the bud's pointed tip stands high over the town.
weapon-beam = Darkness. A beam of blue light pours down into the bud, and its crystal petals glow.
weapon-bloom = In purple light, rings of light spread round it, and the bud opens: its petals unfold into a huge star-shaped flower of crystal, a blue orb glowing at its heart.
weapon-canopy = Seen from below, the flower spreads wide over the town like a canopy, on its thin red stalk.
weapon-heart = Close by its petals, over the broken rocks and houses, the blue orb at the flower's heart glows and smokes.
weapon-over-town = Seen from above, the crystal flower lies open over the whole town. It fades into darkness.
# Y's, the same until the beam: its light pink and red, and a red spike at the flower's heart.
y-weapon-monitor = { weapon-monitor }
y-weapon-stones = { weapon-stones }
y-weapon-sink = { weapon-sink }
y-weapon-dust = { weapon-dust }
y-weapon-spike = { weapon-spike }
y-weapon-rocks = { weapon-rocks }
y-weapon-bud = { weapon-bud }
y-weapon-above = { weapon-above }
y-weapon-canopy = { weapon-canopy }
y-weapon-beam = Darkness. A beam of pink light pours down into the bud, and its crystal petals glow.
y-weapon-bloom = In pink light, rings of light spread round it, and the bud opens: its petals unfold into a huge star-shaped flower of crystal, glowing at its heart.
y-weapon-heart = Close by its petals, over the broken rocks and houses, a tall spike of glowing red stands at the flower's heart, narrowing to a point, wrapped in smoke.
y-weapon-over-town = Seen from above, the crystal flower lies open over the whole town, its red spike at its heart. It fades into darkness.

# Xerneas waking in the Team Flare Secret HQ (x_legend_wakening_boss): the tree in its cage of
# red pipes, until its battle.
xerneas-walk = A flash of white. Close by your boots, you walk slowly up to the machine.
xerneas-look = You look up, wide-eyed.
xerneas-light = Purple light flares round the white tree inside its cage of glowing red pipes.
xerneas-sphere = Beams of blue light sweep round the tree, and a sphere of light forms round it, sparks circling.
xerneas-white = The tree glows pink and white, brighter and brighter, until all is white. A great pink jewel shines in the cage.
xerneas-stands = In the tree's place stands { POKEMON(716) }: a tall deer, its body blue, its long legs dark, its antlers pale and colourless.
xerneas-eye = Close up, its blue eye opens, and sparks of light circle its head.
xerneas-descends = Held in a sphere of blue light, it floats down out of the cage in a burst of white, and its long legs reach the floor.
xerneas-you = You stand back in the dark, startled.
xerneas-colours = In a blaze of pink light, its antlers fill with colour: yellow, pink, blue and purple, every colour of the rainbow.
xerneas-turns = It lifts its head among drifting purple lights and turns to look across the room at you.
xerneas-gaze = Close up, its blue eyes look down at you, its rainbow antlers spread wide.
# Y's: a dark cocoon for the tree, and Yveltal.
yveltal-walk = Darkness. Then, close by your boots, you walk slowly up to the machine.
yveltal-look = { xerneas-look }
yveltal-light = Purple light flares round the dark cocoon inside its cage of glowing red pipes: grey and black, with pale diamond markings.
yveltal-sphere = Beams of blue light sweep round the cocoon, and a sphere of light forms round it, sparks circling.
yveltal-white = The cocoon glows white, brighter and brighter, until all is white. A great golden jewel shines in the cage.
yveltal-stands = In the cocoon's place is { POKEMON(717) }, curled up with its wings wrapped round it: a great bird, red and black, with a pale ruff at its neck.
yveltal-eye = { xerneas-eye }
yveltal-descends = Held in a sphere of red light, it floats down out of the cage in a burst of white, its wings spread wide, and its claws reach the floor.
yveltal-you = { xerneas-you }
yveltal-colours = In a blaze of pink light, its wings and tail glow bright pink.
yveltal-turns = { xerneas-turns }
yveltal-gaze = Close up, its blue eyes look down at you, its great red wings spread wide.

# The ultimate weapon fires its last, Lysandre beaten (x_legend_wakening_boss): the crystal flower
# over the town, then the town as the player arrives.
weapon-fires-flower = { PLACE(52) }, under grey storm clouds. The crystal flower lies open over the houses, and a column of blue light rises from its heart.
weapon-fires-above = Seen from above, rings of light spread round the blue orb at the flower's heart, and beams of light rise round it.
weapon-fires-beam = Its petals fold up round the glowing orb, and a great beam of blue light shoots out of it into the sky.
weapon-fires-world = Far above, the world curves away below, white cloud and green land. The beam bursts up out of it into space.
weapon-fires-spark = Among pink and purple stars, the light streaks on and dwindles to a tiny spark.
weapon-fires-falls = The spark turns and falls back like a comet, trailing blue light, down through the clouds onto the flower.
weapon-fires-blast = A blast of golden light bursts out across the town.
weapon-fires-arch = Seen through a stone arch, flames and golden light roar beyond it.
weapon-fires-smoke = The crystal stands glowing among fire and rolling smoke.
weapon-fires-sinks = As the dust settles, the crystal sinks down into a round pit in the middle of the town, until only the pit is left.
weapon-fires-column = A tall column of dark smoke rises out of the pit.
weapon-fires-pit = Seen from above, the smoke thins over the empty pit among the houses. Darkness.
weapon-fires-arrive = You look down into the pit. A ring of dark machinery lines its walls, and broken rocks fill its floor. Then the view pulls back to the path at its edge, where you stand with everyone.
# Y's: a red spike at the flower's heart, pink light for the blue, and a red blast.
y-weapon-fires-flower = { PLACE(52) }, under grey storm clouds. The crystal flower lies open over the houses, and a column of red light rises from the red spike at its heart.
y-weapon-fires-above = Seen from above, red rings of light spread round the glowing spike at the flower's heart, and beams of light rise round it.
y-weapon-fires-beam = Its petals fold up round the spike, and a great beam of pink light shoots out of it into the sky.
y-weapon-fires-world = { weapon-fires-world }
y-weapon-fires-spark = { weapon-fires-spark }
y-weapon-fires-falls = The spark turns and falls back like a comet, trailing pink light, down through the clouds onto the flower.
y-weapon-fires-blast = A blast of red light bursts out across the town.
y-weapon-fires-arch = { weapon-fires-arch }
y-weapon-fires-smoke = { weapon-fires-smoke }
y-weapon-fires-sinks = { weapon-fires-sinks }
y-weapon-fires-column = { weapon-fires-column }
y-weapon-fires-pit = { weapon-fires-pit }
y-weapon-fires-arrive = { weapon-fires-arrive }

# The Elite Four's chambers (x_elite-fire, x_elite-water, x_elite-steel and x_elite-dragon). Each
# corridor is the same marble hall with a lift at its end, said on arriving and as the player
# steps up to the lift; the lift rises past windows of the chamber's colour. Each room plays a show
# of its own as the player arrives, then a close view of the member as the player reaches the top
# of the steps, before their first line. The chamber's name is the game's, on its banner, and
# never written here.
league-corridor-fire = A tall hall of pale marble runs north between great columns, to a round room with a platform in its floor ringed in dark blue, under a tall white statue with long curving arms.
league-lift-fire-1 = You step onto the platform. A column of blue light rises around you, and the platform lifts you up through it.
league-lift-fire-2 = Tall windows of pink stained glass slide past as you rise, and the light fades into darkness.
league-corridor-water = { league-corridor-fire }
league-lift-water-1 = { league-lift-fire-1 }
league-lift-water-2 = Tall windows of blue stained glass slide past as you rise, and the light fades into darkness.
league-corridor-steel = { league-corridor-fire }
league-lift-steel-1 = { league-lift-fire-1 }
league-lift-steel-2 = Tall windows of clear glass slide past as you rise, and the light fades into darkness.
league-corridor-dragon = { league-corridor-fire }
league-lift-dragon-1 = { league-lift-fire-1 }
league-lift-dragon-2 = Tall windows of purple stained glass slide past as you rise, and the light fades into darkness.

# Malva's room, zone 0xfb.
malva-room-1 = You stand on a round platform in a dark room. Its floor is a great round window of red, yellow and green glass. Ahead, a red carpet runs up steep steps to { TRAINER(269) }, before a tall window of red and gold.
malva-room-2 = Balls of fire burst into flame on either side of you, die away, and burst again.
malva-room-3 = Two great pillars of fire roar up on either side, and flames run all around the edge of the floor, lighting the room orange.
malva-waits = Close up, { TRAINER(269) } sits on a throne at the top of the steps, her legs crossed, in red glasses.

# Siebold's room, zone 0xfc.
siebold-room-1 = You stand on a round platform in a dim blue room. Its floor is a great round window of blue and purple glass. On either side of you a star-shaped basin sits in the floor, with a long chain of blue links hanging into it from above. Ahead, a blue carpet runs up steep steps to { TRAINER(271) }, before two tall windows of blue glass.
siebold-room-2 = The two basins rise up out of the floor on blue columns.
siebold-room-3 = Water bursts up out of both in great fountains, and spray fills the room with white.
siebold-room-4 = It clears. The room shines blue, and water pours down all around the edge of the floor like a waterfall.
siebold-waits = Close up, { TRAINER(271) } stands beside you at the top of the steps, in a white coat.

# Wikstrom's room, zone 0xfd.
wikstrom-room-1 = You stand on a round platform in a dark room of steel. Its floor is a round window of blue and purple glass, and a great dark wall rises just ahead of you.
wikstrom-room-2 = On either side of you a great steel arm swings up out of the floor, a round blue orb set in its head.
wikstrom-room-3 = Green light flashes down a seam in the middle of the wall.
wikstrom-room-4 = The wall splits down the seam and its two halves slide away. Behind it, steep steps rise to { TRAINER(187) }, before a tall window of purple glass.
wikstrom-waits = The view rises over a tall arched window of purple glass, then sinks to { TRAINER(187) } at the top of the steps, in silver armour trimmed with gold.

# Drasna's room, zone 0xfe.
drasna-room-1 = You stand on a round platform in a room full of purple haze. Its floor is a great round window of blue and purple glass, with a stone urn on either side of you.
drasna-room-2 = The haze clears. A great dragon of pale stone looms over the top of the far steps, its head above { TRAINER(270) } and its wings spread along the walls on either side.
drasna-room-3 = The dragon's head glows, and its light floods across the room.
drasna-room-4 = Purple smoke rises from both urns.
drasna-waits = Close up, { TRAINER(270) } stands at the top of the steps before a window of purple and teal glass, smiling, her eyes closed and her hands folded.

# The Radiant Chamber, zone 0xff, and the Champion's room, 0x100 (x_champion).
champion-hall = A long, grand hall of pale stone runs north through a white mist, with balconies along both sides above rows of arches trimmed in gold. Far ahead, a round platform of rainbow glass is set in the floor before a flight of steps.
champion-lift = You step onto the glass platform. It rises beneath you on a drum of glowing glass, and white light pours down from above until all is white.
champion-room = You stand in a bright room of cream and gold. Its floor is a great round window of glass in every colour, patterned with flowers. Ahead, beyond a short flight of steps, a tall door is crowned by a round red and white window like a Poké Ball, and { TRAINER(276) } stands before it.
diantha-waits = The light dims, and the view sinks from the round window over the door to you and { TRAINER(276) }, face to face.

# The Hall of Fame, zone 0x101, the parade in Lumiose and Floette's return (y_credits). The player's
# own looks and the rival, a boy's or a girl's, are left unsaid, as either may be anyone's.
hall-of-fame-room = You and { TRAINER(276) } stand on a round floor of stained glass, in a dark hall of stone lined with thick pillars. Ahead, steps lead up to a machine with a blue basin on top, between two windows that glow blue. Over it hangs a great round emblem like a Poké Ball.
hall-of-fame-steps = The two of you climb the steps to the machine. Around its basin are six round hollows.
hall-of-fame-balls = One by one, your Poké Balls are set into the hollows. Then they all light up gold, and the basin shines bright blue.
hall-of-fame-pokemon = One by one, your Pokémon appear, each before a background of its own colour, as gold confetti falls.
hall-of-fame-you = You stand with your Pokémon circling around you. { PICTURE("congra_font02") }
parade-street = Golden sunlight. A huge crowd lines both sides of a red carpet, and confetti falls. You walk up it, your friends behind you, to a domed stage where { TRAINER(327) } waits with two assistants in white.
parade-stage = The five of you stand in a row on the stage: { TRAINER(324) }, { TRAINER(325) }, you, { TRAINER(321) } and your rival.
parade-medal = In { TRAINER(327) }'s open hand lies a small medal: a white tower like { PLACE(24) } between a blue point and a red one, on a green and white striped ribbon.
parade-thanks = { TRAINER(327) } throws his arms wide, and confetti rains down on the five of you.
parade-az = { TRAINER(602) } stands on the carpet before the stage, huge and ragged, a patched pack on his back. Long white hair hangs from under his orange hat.
parade-face = You step down from the stage and stand before him. He towers over you.
floette-sky = { TRAINER(602) } looks up. In the golden sky, a small dark shape drifts down out of the sun.
floette-eye = He stares up at it. In his wide eye is its reflection: a tiny white Pokémon under a great flower.
floette-hands = The small Pokémon floats down beneath its flower, black edged with red. He reaches up with both hands, and it settles in them.
floette-kneels = He sinks to his knees and gazes at it, and it looks up at him from his hands.
floette-bows = He bows his head over it.
floette-watch = You stand and watch them. { TRAINER(327) } comes up beside you.
floette-together = { TRAINER(602) } smiles down at { POKEMON(670) } in his hands.
floette-city = The crowd, the stage and the rooftops drop away below, until { PLACE(22) } lies spread out in golden light, with { PLACE(24) } standing tall above it.
floette-bird = A { POKEMON(661) } flits across the sky, wheels round and flies up close. Darkness.

# The credits and The End (y_credits): a notebook's sketches, X's two of its own named in with the
# twelve it shares with Y.
credits-paper = Old, stained paper, like a page from a notebook. The names pass up over it, and drawings come and go behind them in brown ink, with scribbled notes around each.
credits-ball = A { ITEM(4) }.
credits-letter = A letter, sealed with wax and a ribbon.
credits-skates = { ITEM(643) }: the shoe, its sole, and the wheels, folded away under it and then let down.
credits-tower = { PLACE(24) } by the water, and a plan of it.
credits-flute = The { ITEM(651) }, with a round bulge near its mouthpiece, and its parts drawn around it.
credits-ring = A { ITEM(696) }, and beside it a closer drawing of the stone set in it.
credits-caster = A { ITEM(641) }, open and casting a cone of light below it, and beside it one that is closed.
credits-flower = The crystal flower that rose over { PLACE(52) }, its long petals spread flat and a round orb at its heart.
credits-ornament = A half-circle ornament, its curling scrolls spread around a pointed oval.
credits-machine = A bee, and under it a machine built like one, with wings, jointed legs and a long tail. Where the bee has its head, it has a lamp.
credits-tree = { POKEMON(716) } as it slept: a tall, bare tree with twisting branches and roots.
credits-house = Your house in { PLACE(6) }: its path between two brick gateposts, and the big tree in its garden.
# Y's two drawings of its own: the spike at the flower's heart, and Yveltal's cocoon.
y-credits-flower = The crystal flower that rose over { PLACE(52) }, its long petals spread flat and a tall, ridged spike at its heart.
y-credits-cocoon = { POKEMON(717) } as it slept: a cocoon with three points like fingers, coloured red with yellow spots.
the-end = Pale, crumpled paper, and on it, over a curling line: { PICTURE("the_end_txt") }
