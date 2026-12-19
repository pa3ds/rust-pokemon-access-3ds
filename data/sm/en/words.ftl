### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason to.
### Read before every game's `words.ftl`.

## The Pokédex

# A Pokédex's counts on its first menu, drawn beside a Poké Ball (caught) and a mark (seen) the
# game never names: "Alola Pokédex 3 9" is said "Alola Pokédex, 3 caught, 9 seen".
dex-caught = { $count } caught
dex-seen = { $count } seen

# A PC, which the game never names where it stands and opens with no words of its own: a thing
# with no script of its zone's, running the global script's case 5011, a Pokémon Center's and
# Paniola Ranch's.
kind-PC = PC

# A photo spot, where R opens the Poké Finder, which nothing on the field marks: the word
# of story text 78 line 2, "That's a photo spot right there."
kind-photo-spot = photo spot

# A fishing spot, a pile of rocks in the water that bubbles at times, the only place a rod
# is cast: the game never names one, and its people call them "piles of rocks that have
# bubbles erupting from them" (story text 608 line 1).
kind-fishing-spot = fishing spot

# A spray of water on the pond of Lana's trial, where a Pokémon is: riding into it starts
# the scene. The game never names one; Lana calls the totem's "That spray of water you can
# see there!" (story text 128 line 4), whose noun is each language's word here but French's,
# whose line has none ("l'eau bout furieusement"), and is pa3ds's own.
kind-spray = spray

# A square stone platform standing in a pool at the altar over Vast Poni Canyon, where the player
# plays their flute. The game never names it: "you should stand over there" (story text 319
# line 13).
kind-platform = platform

# A bed, which the game describes when the player lies down on it and never names: a
# thing of kind 0x16 to 0x18, running its zone's own script.
kind-bed = bed

# A vending machine, which the game never names where it stands: a thing of kind 0x1d. The
# word of story text 416 line 0, "It's a vending machine!", the game's own in each language.
kind-vending-machine = vending machine

## Places

# A part of a place, as the game's sign shows it walking in, the place over its part, said on a
# path into it and on a leg of P's way into it: "path to Hau'oli City Marina".
place-part = { $place } { $part }

## The summary

# A move's category, which the summary's move panel draws as a picture beside "Category" and the
# game names in no words.
move-category-status = Status
move-category-physical = Physical
move-category-special = Special

## A boutique's clothes, and a fitting room's

# The categories its tabs turn between, drawn as pictures alone: the first eight lines of Ultra
# Sun's file of the clothes' names, which no screen shows and Sun's ROM has in Japanese in every
# language. Tops, bottoms, socks, shoes, bags, hats, eyewear, hair accessories.
clothes-0 = Tops
clothes-1 = Bottoms
clothes-2 = Socks
clothes-3 = Shoes
clothes-4 = Bags
clothes-5 = Hats
clothes-6 = Eyewear
clothes-7 = Hair accessories

# Beside the item being worn, which a tick alone marks on its row. X's and Y's fitting rooms write
# "Wearing" there.
clothes-worn = Wearing

## The PC Box

# The Box's three tabs, as X turns them: pictures alone, which the game's help describes and never
# names, "The second mode is to organize Pokémon's held items." (system text 10, lines 217 to 219).
# The words are the help's own in this language.
box-tab-boxes = boxes
box-tab-items = held items
box-tab-teams = Battle Teams
# A slot of the Battle Team on the Box's right, where the party is on the other tabs.
box-team-slot = Team slot { $number }
# A box with no room left, in the view of every box.
box-full = { $box }, full

## The Poké Finder

# A Pokémon in the Poké Finder's view, said as it comes into view and as it moves about the
# crosshair, where it is from the crosshair in `way-up`, `way-down`, `way-left` and `way-right`,
# up or down first: "Haunter up left". The game shows the Pokémon and says nothing.
finder-pokemon = { $pokemon } { $where }
# A Pokémon over the crosshair, where a photo now would have it: "Mimikyu on the crosshair".
finder-crosshair = on the crosshair
# A Pokémon gone from the view: "Haunter out of view".
finder-gone = { $pokemon } out of view
# Which way the Poké Finder looks, said once it stops turning and asked with C: its compass
# bearing in degrees, 0 north and 90 east, the compass turned as on the field, and how many
# degrees it looks up or down: "facing 135 looking down 20".
finder-facing-level = facing { $bearing }
finder-facing-up = facing { $bearing } looking up { $degrees }
finder-facing-down = facing { $bearing } looking down { $degrees }
# With directions set to the compass: which way the Poké Finder looks, in the compass's eighths
# turned as on the field, and up or down past 10 degrees, "facing south looking down"; and the
# way to face to have a Pokémon on the crosshair, as `finder-pokemon`'s `$where`: "Gengar south
# looking down".
finder-compass-level = facing { $way }
finder-compass-up = facing { $way } looking up
finder-compass-down = facing { $way } looking down
finder-toward-level = { $way }
finder-toward-up = { $way } looking up
finder-toward-down = { $way } looking down
# Where the chosen Pokémon is from the crosshair, asked with K or P, as a tripod's head pans and
# tilts: degrees left or right, then up or down, either left out at 0, as `finder-pokemon`'s
# `$where`: "Gengar 40 left 30 down".
finder-left = { $degrees } left
finder-right = { $degrees } right
finder-up = { $degrees } up
finder-down = { $degrees } down
# The chosen Pokémon dead ahead but too small or too far for a photo to have it.
finder-ahead = straight ahead
# J, K, L or P with no Pokémon in the Poké Finder's camera.
finder-none = no Pokémon
# Alt and P: the beeps leading to a Pokémon stopped.
finder-aim-off = beeps off

## Poké Pelago

# What a touch reaches on an isle, drawn as models and never named there; the words are what Mohn
# calls each in this language (story text 371, lines 6, 17, 182 and 206).
# A bean on the ground, by its kind.
pelago-bean-plain = Plain Bean
pelago-bean-patterned = Patterned Bean
pelago-bean-rainbow = Rainbow Bean
# The crate's arrows, on the kinds of bean it counts, with how many each adds or takes away: "Plain
# Beans up 10".
pelago-beans-plain = Plain Beans
pelago-beans-patterned = Patterned Beans
pelago-beans-rainbow = Rainbow Beans
# A number beside one of those kinds' picture, and one beside a Poké Ball's: "Plain Beans 133",
# "Pokémon 40".
pelago-beans = { $beans } { $count }
pelago-pokemon = Pokémon { $count }
# The beans put in an isle's crate, said last of what C says of the isle: "Poké Bean Crate: 20".
pelago-crate = { $crate }: { $count }
pelago-more-beans = { $beans } up { $count }
pelago-fewer-beans = { $beans } down { $count }
# The same arrows on any other number.
pelago-more = up { $count }
pelago-fewer = down { $count }
# The beanstalk in the middle of Isle Abeens, which a touch shakes beans off, and a bottle of beans
# washed up on an isle.
pelago-beanstalk = Poké Beanstalk
pelago-bottle = Bean Bottle
# A berry plant with berries to pick on Isle Aplenny; one still growing is said by the berry alone.
pelago-ripe = ripe { $berry }
# A place on the planting screen with a Berry in it, which a tap takes back out.
pelago-take-out = remove { $berry }

## The Festival Plaza

# A facility, by what the game calls its kind and its name: "haunted house Ghosts’ Den ★".
plaza-facility = { $kind } { $name }
# Somebody running one of those: "Veteran running haunted house Ghosts’ Den ★".
plaza-staff = { $person } running { $about }
# A guest, by the hat and the top they wear: "person in Trilby Hat White, Tank Top Red".
plaza-guest = { $person } in { $about }

## Touch mode

# Sliding a list no button of the game's moves, by most of a page.
touch-list-up = scroll up
touch-list-down = scroll down
