### What pa3ds says in words of its own, every game alike: the ways and distances on a map, the
### navigation keys' answers, P's guidance, touch mode, and what pa3ds says of itself (ADR-0040).
### A game's own `words.ftl` is read before this one. The game's own words, a place's name, a
### Pokémon's, never come from here: they are read from the player's ROM.
###
### A message's values are inserted as `{ $name }`: a number, or words pa3ds or the game has
### already put together, "Route 101". Each message says what it is said of, and the code says
### where (`own("steps")`).

## Ways and distances

# The ways of the compass, as a leg of a way, a direction key's answer and a bearing say them.
# North is up on the pad (spike 119).
way-north = north
way-east = east
way-south = south
way-west = west
# The diagonals are one word each: some screen readers say "north-east" almost as two.
way-north-east = northeast
way-south-east = southeast
way-south-west = southwest
way-north-west = northwest
# The ways of the player's own frame, soaring and on Lumiose's streets: "9 ahead 8 left".
way-ahead = ahead
way-behind = behind
way-left = left
way-right = right
# Up and down the Circle Pad, as C says where a Super Training round's Pokémon stands:
# "7 up 2 left".
way-up = up
way-down = down
# So many steps one way: a leg of a way, "5 east", and half of a bearing, "3 east 2 north".
steps = { $count } { $way }
# A leg walked with a move, "Surf 3 south": the move's name is the game's.
leg-with = { $how } { $steps } { $way }
# Where something is when it is where the player stands.
here = here
# How far a thing stands above or below the player, in the game's units, 18 to a cell, where
# it is more than two cells' height: "ladder, 2 west, 54 above".
above = { $count } above
below = { $count } below
# A leg on Lumiose's rails, where up walks the way the camera looks and left and right turn the
# player (spike 105): "hold right, 5 forward, 3 back".
rail-forward = { $steps } forward
rail-back = { $steps } back
rail-hold-right = hold right
rail-hold-left = hold left
# A camera a tap left pointing between two ways, which a hold either way settles.
rail-angled = camera angled, hold left, hold right
# A leg in Glittering Cave, where the camera is behind the player and left, right and
# down turn them with it (spike 239): "turn left, 5 forward".
turn-right = turn right
turn-left = turn left
turn-around = turn around

## The list of what is on the map, and the navigation keys' answers

# The categories the list is walked by (`things.CATEGORIES`), the last three the town map's and
# soaring's, whose mirage spots are in ORAS's `words.ftl`: "exits, 3".
category-all = all
category-exits = exits
category-signs = interactables
category-obstacles = obstacles
category-people = people
category-items = items
category-berries = berries
category-ash = ash
category-bike = bike
category-riding = riding
category-climbing = climbing
category-currents = currents
category-arrows = arrows
category-pokemon = pokémon
category-towns = towns
category-routes = routes
category-landmarks = landmarks
# A category chosen, with how many things are in it.
key-category = { $category }, { $count }
# Where a thing is in its category, "1 of 3", and in a list of ways a boulder can be pushed.
position = { $number } of { $count }
# Nothing at all on the map's list that way, or nothing of the category chosen: "no exits north".
key-nothing-way = nothing { $way }
key-none-way = no { $category } { $way }
key-nothing-here = nothing here
key-no-map = no map
key-cant-walk-now = can't walk now
# The ways a key steps through the list: list mode, direction mode and touch mode, which names
# the first thing to touch as it comes on.
key-list-mode = list mode
key-direction-mode = direction mode
key-touch-mode = touch mode, { $first }
# Ctrl and P, leaving out what Shift and P finds no way to, and putting it back.
key-unreachable-hidden = unreachable hidden
key-unreachable-shown = unreachable shown
# Shift and P with no way being followed, and with one, which it drops.
key-path-off = path off
key-no-path = no path
# The battle keys out of a battle.
key-no-battle = no battle
# The battle keys in a battle before the game has drawn their side.
key-battle-not-shown = nothing shown yet
# Y, the last line again, before pa3ds has said anything.
key-nothing-said = nothing said yet
# Comma and period on something with only one way to it.
key-one-way = one way to it
# An exit's arrival somewhere else on the map: "teleporter, 3 east, out at 10 north".
out-at = out at { $bearing }
# Said for a thing on streets reached only through a teleporter, in place of how far it
# is: Anistar City Gym's walkways in space.
past-teleporter = past a teleporter
# What an exit is called, then where it leads, when that is another place, the game's own word
# for it: "edge to Route 101".
leads-to = { $thing } to { $place }
# A part of a place, both the game's own words: Sun's as its sign shows them walking in, the place
# over its part, said on a path into it and on a leg of P's way into it, "path to Hau'oli City
# Marina"; X's Lumiose City by its street on the Town Map, "Lumiose City South Boulevard".
place-part = { $place } { $part }
# A sign named by its first line, the game's own words: "Route 1 sign", "Trainer Tips sign".
sign-saying = { $text } sign
# A thing's coordinates spanning several cells: "x 80 to 119".
span = { $low } to { $high }
# One of two or more: "north, east or west".
either = { $these } or { $last }

## Big boulders

# The way a big boulder is pushed, chosen with comma and period: "push east, 2 of 2".
key-push = push { $way }
boulder-into-hole = { $way } into a hole
# What a big boulder can do, after where it is: "moveable north or east".
boulder-moveable = moveable { $ways }
boulder-immoveable = immoveable
# How far a big boulder has moved from where its room starts it, under `track_boulders`.
boulder-moved = moved { $bearing }

## Renaming

rename-title = Rename
# The box's words, for a thing: "Sign, 1 north. Called: Signpost 1".
rename-label = { $thing }, { $bearing }. { $name }
# And for whoever last spoke.
rename-speaker-label = The last speaker. { $name }
rename-called = Called: { $name }
rename-not-named = Not named yet
# The box's checkbox, for somebody or something that can be named alone, apart from everyone
# drawn as it.
rename-only-this-one = Only this one
# Said back once the box closes: what was renamed, as it was called when the box opened.
rename-now = { $thing } is now { $name }
rename-no-name = { $thing } has no name
rename-the-last-speaker = the last speaker
rename-nothing = nothing to rename
rename-cannot = { $thing } cannot be renamed
rename-already = already renaming
rename-nobody-spoke = nobody has spoken

## P: the way to the thing chosen, and guiding the player along it

# A leg a move or a bike takes the player along, where the game's own name for it cannot be read:
# where it goes (`guide.OWN_MOVE_WORDS`). "Surf" and the bikes' names are the game's.
how-water = water
how-bush = bush
how-boulder = boulder
how-rock = rock
how-waterfall = waterfall
how-rough-ground = rough ground
how-slope = slope
how-bumpy-slope = bumpy slope
how-rail = rail
# A hop sideways from one of the Acro Bike's rails onto the next beside it, B and the way pressed
# together, a press a hop: "Acro Bike 9 east, hop 3 south, Acro Bike 6 east" (spike 267).
how-hop = hop
# A hop up a bumpy slope, B held until the bike bounces in place, then the way with B still held:
# "bunny hop 2 north" (the Safari Zone, spike 267).
how-bunny-hop = bunny hop
# A step into one of Fortree Gym's rotating doors, which turns it: "push 1 west" (spike 161).
how-push = push
# A leg a current carries the player along (spike 208), and a run of them, by where it leaves
# them: "Surf 3 south, ride the current 28 west 4 north".
how-ride-the-current = ride the current
p-current = ride the current { $bearing }
# The step off a ridden Pokémon, from flat ground onto plain ground, and the rest of its leg:
# "dismount 3 north" (spike 238). Getting on is said with the Pokémon's own name: "Rhyhorn 1 east".
# In Sun, where a ride no longer fits and the rest of the way is walked, before the first leg on
# foot: "3 north, dismount, 5 north" (spike 340).
how-dismount = dismount
# The step into a rock the ridden Pokémon smashes with A: "smash 1 east" (spike 238).
how-smash = smash
# A leg along a climbing wall's face, and the handholds climbed in place before or after one:
# "climb 3 up, 6 east", "climb 6 west, climb 3 down, 1 west" (spike 245).
how-climb = climb
p-climb-up = climb { $holds } up
p-climb-down = climb { $holds } down
# A leg down a climbing wall's slide, which carries the player once they step onto its top:
# "slide 5 south" (spike 245).
how-slide = slide
# A leg along a grind rail, skated onto from the end cell before it, and a run of them, by
# where it lands the player: "3 east, grind the rail 17 east" (spike 247).
how-grind-the-rail = grind the rail
p-grind = grind the rail { $bearing }
# A leg a conveyor belt carries the player along, and a run of them, by where it leaves
# them: "3 north, ride the belt 7 west 4 north" (X's Poké Ball Factory, spike 259).
how-ride-the-belt = ride the belt
p-belt = ride the belt { $bearing }
# A leg an arrow tile pushes the player along, and a run of them, by where the push
# sets them down: "5 west, arrow pushes 3 west, 2 north" (Lysandre Labs, spike 265).
how-arrow-pushes = arrow pushes
p-arrow = arrow pushes { $bearing }
# A way that goes by the switch that turns the belts round, where the way there falls
# short with the belts as they run: the way to the switch, and the way on said once it
# is pressed: "switch first, 7 west, 17 south, 3 east" (X's Poké Ball Factory, spike 259).
p-switch-first = { $thing } first, { $way }
# The step that grabs a vine and its ride, as one leg, said with the way faced to grab it and
# what the ride does: "3 north, face north, climb the vine up, 2 east" (spike 250).
how-climb-the-vine-up = climb the vine up
how-climb-the-vine-down = climb the vine down
how-swing-on-the-vine = swing on the vine
p-vine = face { $way }, { $how }
# How many more vines a way rides past its first, said after it in place of the rest: "face
# north, climb the vine up, then 16 more vines" (spike 250).
p-more-vines = { $count ->
    [one] then 1 more vine
   *[other] then { $count } more vines
}
# How many more teleporters a way takes past its first, said after it in place of the rest: "6
# north, teleporter, then 3 more teleporters" (spike 258).
p-more-teleporters = { $count ->
    [one] then 1 more teleporter
   *[other] then { $count } more teleporters
}
# Out of the room by a teleporter and back by the one it leads to, for what the player comes to by
# it alone, said among the steps of a way: "arrow pushes 8 north, through the teleporter and back, 4
# west" (spike 371).
p-out-and-back = through the teleporter and back
# A crossing, pressed A at from the cell before it, said as a step of the way by what the list
# calls it: "3 west, through the fence, 2 west".
p-through = through the { $thing }
# The end of a way to an exit that walking into does not take, a door or a hole in Sun and Moon:
# the game draws its A button over one faced. "5 north, 2 east, then interact". No key is named,
# a player's keys being their own to set.
p-then-interact = then interact
# The way to face for a crossing where the step before it walks another way, as A crosses only
# facing it: "4 south, face west, through the fence".
p-face = face { $way }, { $then }
# A run of steps up or down a ramp, said as one leg by the way it starts, the key held all along
# it: "up the ramp 25 southeast" (spike 248).
how-up-the-ramp = up the ramp
how-down-the-ramp = down the ramp
# The way chosen to push a big boulder, before the way to its side: "to push east: 3 west".
p-to-push = to push { $way }:
# A step to line up with the next leg, where a wall's corner would catch the player: "a little
# west, then 5 north" (spike 202), and once they have.
p-nudge = a little { $way }
p-nudge-then = { $nudge }, then
p-lined-up = lined up
# A way that goes as near as it can: "5 east, then can't continue, Team Magma Grunt in the way".
p-then-cant-continue = then can't continue
p-cant-continue = can't continue
p-in-the-way = { $thing } in the way
# Where P's way falls short and Shift and P's goes on, every move or bike its steps need, as
# a list: "10 south, then can't continue, requires Acro Bike and Surf".
p-requires = requires { $move }
# Under the sea, where the way goes on from another dive spot (spike 165).
p-surface = surface and go to the dive spot { $bearing }
# A leg that crosses into another place, said with it: "10 east into Route 117".
p-into = { $leg } into { $place }
# A way over a room of thin ice, which cracks every tile on the way (spike 167).
p-and-ice-cleared = and the ice is cleared
p-ice-cleared = ice cleared
p-no-path-to = no path to { $thing }
# P searched 10 seconds and gave up, saying nothing of the way.
p-too-long = no path found in time
# What P says where it finds no way at all: in a game whose ground is not read yet, and off the
# streets of Lumiose the game has loaded.
p-no-route-in-game = no route in this game yet
p-no-route-on-streets = no route on these streets
# What the way led to has gone: a person walked off, a ball was picked up.
p-gone = { $thing } gone

## Touch mode

touch-nothing = nothing to touch
touch-no-drag = nothing to drag
# A message on the bottom screen waiting for a tap to go on, as Super Training's welcome: its ▼.
touch-continue = continue
# A tap asked for where pa3ds cannot tap.
touch-off = touch is off
# Shift, or a key bound to drag, holding a touch on a button, and let go of, with the touch
# where it was carried to.
touch-holding = holding { $target }
touch-dropped = let go on { $target }

## What the field shows without words

# The Dowsing Machine's lights, said as they change: how near a hidden item is, never where
# (spike 145).
dowsing = dowsing { $light }
dowsing-blue = blue
dowsing-green = green
dowsing-yellow = yellow
dowsing-red = red
dowsing-nothing = nothing
# Whether the decoration held over a Secret Base's cell fits there, before the cell's words
# (spike 154).
decorating-placeable = placeable
decorating-not-placeable = not placeable
# A page of dialogue whose only words are one sign the game places on it with blanks, said with
# where it stands, as the Trainers' School's bulletin board in the Ultra games draws a dot in a
# corner of its paper a page: "・, bottom left".
page-placed = { $sign }, { $row ->
        [top] top
       *[bottom] bottom
    } { $side ->
        [left] left
        [middle] middle
       *[right] right
    }

## The Pokédex's habitat map (spike 152)

# A place drawn as the Pokémon's, then how it is found there, by the icons the top screen draws
# in colour. The DexNav's icons say how they are met in the same
# words: "Marill water" (2026-10-20).
habitat-found = Found in { $place }
habitat-grass = grass
habitat-water = water
habitat-fishing = fishing

## Super Training and Pokémon-Amie (spikes 198 and 200)

# A goal of a regimen's, which a tap shoots at: the game's dialogue speaks of "the white goals"
# and "red goals" and names none.
training-goal = goal
training-red-goal = red goal
# A Balloon Bot's barrier, shot as a goal is: the game's coach speaks of "a barrier"
# and names no picture.
training-barrier = barrier
# A ball of the Balloon Bot's in flight, said interrupting: the game says nothing.
training-shot-coming = shot coming
# The clock, every half minute and at ten seconds: "1:30 left".
training-left = { $time } left
# The bag hanging beside the Pokémon when none is in use, as touch mode offers it; the game never
# names it, and a tap on it can find a training bag.
training-empty-bag = empty bag
# Said as the game draws a "!" over the Pokémon: it has finished its training bag, and a tap on it
# gives the bag's effect. Core Training is the game's name for hitting the bag: use your language's
# game's own word for it, as its Super Training says it.
training-bag-finished = { $pokemon } finished Core Training
# Said as the Pokémon on Super Training's page starts to rest, the game drawing an icon over it:
# it will not do a regimen until a tap on it wakes it.
training-resting = { $pokemon } is resting
# What R says on Super Training's page: each stat by how many fifths of the chart it fills, "HP 2
# of 5" (`amie-meter`), or with the Extra on its points, "HP 12"; and the total's label.
training-stat = { $stat } { $points }
training-total = total
training-total-points = total { $points } of { $full }
# A round's score against its goal, as the game's top screen shows it: "34 of 50".
training-score = { $count } of { $goal }
# A press held on a goal: said as its aura comes, and let go then it is a Charged Shot; and if it
# burns out with the press still down.
training-charged = charged
training-fizzled = fizzled
# A Balloon Bot's ball stopped by the barrier the L button raises.
training-blocked = blocked
# What C says in a round with the Pokémon where it started, within half a step.
training-at-start = at the start
# The moment to raise the barrier or dodge, where it is asked for in words.
training-block-now = now
# The meter low in the middle of a round's top screen, as R says it: "energy 4 of 5". The game's
# coach calls it "how much energy your Pokémon has".
training-energy = energy
# R with nothing to read yet, where the game's error sound is off.
training-no-numbers = no numbers yet
# The regimen menu's count of the Pokémon's medals, which the game writes "x 0" beside a picture
# of a medal.
training-medals = { $count ->
    [one] 1 medal
   *[other] { $count } medals
}
# Pokémon-Amie's Pokémon as touch mode offers it, a press that beckons it to turn round and come
# up close, and where a Poké Puff is let go: "beckon Sceptile".
amie-beckon = beckon { $pokemon }
# A Pokémon of another player's visiting the Pokémon-Amie page, as touch mode offers it.
amie-visitor = visiting { $pokemon }
# The stylus the arrows move over the Pokémon in Pokémon-Amie, as touch mode offers it, by the kind
# of part it is on, "stylus, head", or alone where pa3ds cannot tell; a tap or a drag on it rubs
# there.
amie-stylus = stylus
amie-stylus-on = stylus, { $part }
# An arrow that would take the stylus off the screen, where the game's error sound is off.
amie-stylus-edge = edge
# A Pokémon too big for the bottom screen, as touch mode offers it: the game keeps it on the top
# screen until a press held at the touch screen's top edge brings it down. What is said once it
# has moved.
amie-view-down = bring { $pokemon } down
amie-view-up = send { $pokemon } back up
amie-view-came-down = { $pokemon } came down
amie-view-went-up = { $pokemon } went back up
# What a Pokémon in Pokémon-Amie is seen doing, as it starts or stops, with the Amie setting
# descriptions on. Your hand is the one Amie draws where the stylus is.
amie-mood-coming = { $pokemon } comes up to you
amie-mood-back-turned = { $pokemon } has its back turned
amie-mood-turned-round = { $pokemon } turned round
amie-mood-dozing = { $pokemon } is dozing off
amie-mood-asleep = { $pokemon } is asleep
amie-mood-awake = { $pokemon } woke up
amie-mood-too-full = { $pokemon } is too full to eat
amie-mood-puff-seen = { $pokemon } is eyeing the { $puff }
amie-mood-reaching = { $pokemon } is reaching for the { $puff }
amie-mood-eating = { $pokemon } is eating
amie-mood-eaten = { $pokemon } finished the { $puff }
amie-mood-puff-fell = the { $puff } fell
amie-mood-picky = { $pokemon } frowns and turns away
amie-mood-watching = { $pokemon } is watching your hand
amie-mood-looking-around = { $pokemon } is looking around
amie-mood-hand-raised = { $pokemon } is holding up its hand
amie-mood-your-face = { $pokemon } leans in to your face
# What a pet, a puff or a high five shows, with the same setting on: the hearts that float up, and
# the happy dance a puff brings. A pet that gives no hearts and costs Enjoyment was disliked.
amie-hearts = { $count ->
    [one] 1 heart
   *[other] { $count } hearts
}
amie-high-five = High five!
amie-mood-disliked = { $pokemon } didn't like that...
amie-mood-closer = { $pokemon } is overjoyed, and hearts pour out
amie-mood-best-friends = { $pokemon } goes wild with joy in a shower of hearts
# One of Amie's three numbers, the game's own word for it and how many of its five icons are
# filled, on the Switch screen and on the key that says them in Amie itself.
amie-meter = { $label } { $count } of 5
# The O-Power list's energy, as R says it on O-Power's screens: "energy 8 of 10". The game
# draws it as ten orbs and names it "Required Energy" only in a power's cost.
o-power-energy = energy { $count } of 10
# The O-Power list's regen rate, the digit beside its gauge's clock icon, which goes up with the
# steps counted that day: "regen rate 4". The game names it nowhere.
o-power-regen = regen rate { $rate }
# The kinds of part the stylus says as it comes onto one. The game names none: Amie paints each
# kind a grey of its own, the same on every Pokémon, and reacts to each in its own way, a burn on
# a flame, a shock on sparks. Off is off the Pokémon, and says which.
amie-part-off = off { $pokemon }
amie-part-head = head
amie-part-body = body
amie-part-right-eye = right eye
amie-part-left-eye = left eye
amie-part-eye = eye
amie-part-right-ear = right ear
amie-part-left-ear = left ear
amie-part-hand = hand
amie-part-spikes = spikes
amie-part-ghostly = ghostly
amie-part-flame = flame
amie-part-sparks = sparks
amie-part-slime = slime
amie-part-sludge = sludge
amie-part-ice = ice
amie-part = part
# A tile of Pokémon-Amie's Tile Puzzle, as a spreadsheet names a cell, its column a letter from A
# and its row a number from 1 (puzzle-cell): "B3" the second column of the third row. Then where
# the piece of the picture it shows belongs: "B1, in place", "B1, goes to D3". The game says
# neither.
puzzle-cell = { $column }{ $row }
puzzle-home = { $tile }, in place
puzzle-goes = { $tile }, goes to { $home }
# Tile Puzzle's picture, described once a puzzle where descriptions are on: three of the player's
# Pokémon, said left to right, "Metagross on the left, Pikachu Rock Star in front, Blaze on the
# right". The game says nothing of it.
puzzle-picture-left = { $pokemon } on the left
puzzle-picture-front = { $pokemon } in front
puzzle-picture-right = { $pokemon } on the right
# The tile tapped first, which the next tap swaps with.
puzzle-picked = { $tile }, picked
# A Pokémon of Pokémon-Amie's Berry Picker and the berry its bubble shows, said as the bubble comes
# and offered in touch mode to let a dragged berry go on: "Treecko wants Pinap Berry". The game
# shows the berry and says nothing. With `[pa3ds.amie] berry_first`, the berry first, in the order
# it is given, its key and then the Pokémon's: "Pinap Berry for Treecko". Without the Pokémon,
# where its record cannot be read: "Pinap Berry wanted".
berry-picker-wants = { $pokemon } wants { $berry }
berry-picker-for = { $berry } for { $pokemon }
berry-picker-wanted = { $berry } wanted
# Berry Picker's three Pokémon in the game's own order, which its keys go by, said as a round is
# about to start: "Blaze, Pikachu Rock Star and Windsong".
berry-picker-lineup = { $first }, { $second } and { $third }
# Berry Picker's own keys, where the game's error sound is off: a Pokémon's key while it is down
# or wants nothing, and a key with no berry or Pokémon in this round, by its number, "no berry 6".
berry-picker-not-up = { $pokemon } is not up
berry-picker-no-berry = no berry { $number }
berry-picker-no-pokemon = no Pokémon { $number }
# Berry Picker's score key in an Unlimited round, which ends at the third miss: the misses still
# allowed, which the game draws as a digit alone. Head It's own say "Chances:2".
berry-picker-chances = { $count ->
    [one] { $count } chance left
   *[other] { $count } chances left
}
# A ball of yarn of Pokémon-Amie's Head It, said as it comes by the Pokémon it falls at, the one a
# tap heads it back: "Ralts". The game shows the ball and says nothing. Without the Pokémon, where
# its record cannot be read: "ball of yarn".
head-it-ball = { $pokemon }
head-it-ball-nobody = ball of yarn
# Head It's own keys, where the game's error sound is off: a Pokémon's key, by its number left to
# right, while no Pokémon stands there or no ball falls, "no Pokémon 3".
head-it-no-pokemon = no Pokémon { $number }
# Head It's score key, where the game's error sound is off, while no score is on the
# screen: before a round starts and after it ends.
head-it-no-score = no score
# A trade's keys, while no Pokémon is offered on that side yet: "no offer".
pss-no-offer = no offer
# The team choice's key before a battle with another player, while their team is not shown.
pss-no-team = no team shown
# The clock key, C, while the screen shows no clock: in a battle, one with no time limit, or
# Command Time once the player has chosen.
no-timer = no timer
# Head It's three Pokémon left to right, its keys' order, said as each round's opening starts:
# "Metagross, Pikachu and Windsong".
head-it-lineup = { $first }, { $second } and { $third }
# At a round's results, with the cue on: pa3ds's own estimate of the player's lead, how long after
# each "!" they pressed that Pokémon's key, for the head_it_lead setting. Said as pa3ds's, so no
# one takes it for the game's.
head-it-estimate = pa3ds estimates your cue lead at { $seconds } seconds, from { $taps } taps

## What pa3ds says of itself

app-waiting = Waiting for the game
app-ready = pa3ds ready
# Said where "pa3ds ready" would be, by a pa3ds started over one that was running (ADR-0039).
app-restarted = pa3ds restarted
# A reader that failed, logged and snapshotted (ADR-0019).
app-reader-error = Reader error
# The rename box's buttons.
dialog-ok = OK
dialog-cancel = Cancel
# pa3ds's own window, opened when pa3ds is double-clicked: its title, and its menus and their
# items. The letter after & is the one that opens it, underlined, with Alt on a menu.
window-title = Pokémon Access 3DS
window-menu-mod = &Mod
# The Rust port's alone, which updates itself; the Python has no updater.
window-updates = Check for &updates
window-exit = E&xit
window-menu-azahar = &Azahar
window-azahar-portable = Download Azahar (&portable)
window-azahar-installer = Download Azahar (&installer)
window-menu-help = &Help
# Each opens a page of the manual in the browser.
window-documentation = &Documentation...
window-keys = &Key commands...
window-amie = Pokémon-&Amie...
window-known-issues = Known &issues...
window-translating = &Translating...
window-changelog = &Changelog...
window-settings-guide = &Settings guide...
# Puts the link to the newest pa3ds on the clipboard, and says so in a message box, the link in it.
window-copy-download = Copy download &link
window-download-copied = The link to the newest pa3ds is copied to the clipboard: { $link }
window-download-not-copied = The link to the newest pa3ds could not be copied. Here it is: { $link }
window-issues = &Report an issue on GitHub

## The settings: each one's name in the settings dialog, and what it does, said after the
## name there and above the setting in config.toml
setting-pa3ds-keys = Answer mod keys
setting-pa3ds-keys-about = Answer pa3ds's keys and bind Azahar's buttons, as keys.toml says.
setting-pa3ds-poll_rate = Reads per second
setting-pa3ds-poll_rate-about = How many times a second to read the game: 60, the game's own frame rate; 30 for a slower machine.
setting-pa3ds-azahar_folder = Portable Azahar folder
setting-pa3ds-azahar_folder-about = The folder a portable Azahar is in, the one with azahar.exe and a user folder; empty for an Azahar installed in the usual way, whose settings are in AppData. pa3ds fills it in when you choose the folder it asks for.
setting-pa3ds-hide_window = Hide the mod window while Azahar is open
setting-pa3ds-hide_window-about = Hide pa3ds's window, the one a double-clicked pa3ds opens, while Azahar is open, so nothing of pa3ds's sits in Alt+Tab between you and the game; false keeps it in sight, for OBS to record pa3ds's sounds through it.
setting-pa3ds-ui-pauses = Pauses in screen text
setting-pa3ds-ui-pauses-about = Put pauses between pieces of screen text said together: a colon after a label, as in "OT: Brendan", and a comma between the rest, and between the two ways to something, as in "4 east, 1 north".
setting-pa3ds-ui-interrupt = Menus interrupt speech
setting-pa3ds-ui-interrupt-about = Cut off speech when a menu's cursor moves, instead of queueing; pa3ds's own keys always do.
setting-pa3ds-ui-unfocused = Speak while Azahar is in the background
setting-pa3ds-ui-unfocused-about = Keep saying what the game shows while another window is in front; otherwise pa3ds is quiet then, but for its own keys and messages.
setting-pa3ds-ui-descriptions = Scene descriptions
setting-pa3ds-ui-descriptions-about = Describe the scenes the game shows without words, such as Groudon waking. Each description is said after the line of text the scene follows. Only some scenes are described so far.
setting-pa3ds-ui-trainer_party = How many Pokémon a trainer has
setting-pa3ds-ui-trainer_party-about = As a trainer's battle opens, after "You are challenged by", say how many Pokémon the trainer has ("text"), play a beep for each ("beeps"), or neither ("off"). The beeps are as loud as the tones under [pa3ds.audio].
setting-pa3ds-ui-trainer_party-text = Say it
setting-pa3ds-ui-trainer_party-beeps = A beep for each
setting-pa3ds-ui-trainer_party-off = Neither
setting-pa3ds-ui-credits_names = Names in the credits
setting-pa3ds-ui-credits_names-about = Say the staff's names as they go by in a game's credits. Whatever is left out of the credits is written out of your own game to a file in the credits folder of pa3ds's user folder, to read whenever you like.
setting-pa3ds-ui-credits_song = Words of the song in X and Y's credits
setting-pa3ds-ui-credits_song-about = X and Y write the words of their credits' song on the screen in your language with the French under it, and the last lines in seven languages at once. Say them in your language ("own"), in all of them ("all"), or not at all ("off").
setting-pa3ds-ui-credits_song-own = In your language
setting-pa3ds-ui-credits_song-all = In every language
setting-pa3ds-ui-credits_song-off = Not at all
setting-pa3ds-ui-language = Language
setting-pa3ds-ui-language-about = The language pa3ds says its own words in, as the name of a folder of its data: en, fr, de, es, it, ja, ko, zh-CN or zh-TW. Empty follows the game's own language, which pa3ds reads from the save; set it where that is wrong, as for a fan translation over another language.
setting-pa3ds-audio-tones = Relative volume for tones
setting-pa3ds-audio-tones-about = How loud the short tone is as a map's cursor or touch mode moves, higher the further up and panned the further right, to say where the cursor is: 1 as loud as the game, 0.5 half as loud, 1.5 louder, 0 none; in the settings dialog, in percent, 100 as loud as the game.
setting-pa3ds-audio-footsteps = Relative volume for footsteps
setting-pa3ds-audio-footsteps-about = How loud pa3ds's own footsteps are on the ground where the game plays none, as streets, floors and caves: 1 as loud as the game would play them, 0.5 half as loud, 1.5 louder, 0 none; in the settings dialog, in percent, 100 as loud as the game.
setting-pa3ds-audio-ticks = Relative volume for clock ticks
setting-pa3ds-audio-ticks-about = How loud a short tone is at each second of a game's clock, as in Pokémon-Amie's games; the clock itself is said each half minute and in its last seconds: 1 as loud as the game, 0.5 half as loud, 1.5 louder, 0 none, as it ships; in the settings dialog, in percent, 100 as loud as the game.
setting-pa3ds-audio-feedback_sounds = Relative volume for feedback sounds
setting-pa3ds-audio-feedback_sounds-about = How loud the game's own short sounds are for what a key has done: the PC Box's sounds for picking up and putting down a Pokémon, as touch mode picks up a drag and lets go of it, and the game's error sound for a key with nothing to do, as a berry Berry Picker's round does not have; and Head It's cue. At 0 pa3ds says them instead, and plays no cue, "holding", "let go on" and why: 1 as loud as the game, 0.5 half as loud, 1.5 louder; in the settings dialog, in percent, 100 as loud as the game.
setting-pa3ds-navigation-positions = Announce list position
setting-pa3ds-navigation-positions-about = Say where a thing is in the list, as in "door, 1 of 3".
setting-pa3ds-navigation-position_first = List position before directions
setting-pa3ds-navigation-position_first-about = Say the place in the list before the way to it, "door, 1 of 3, 1 north"; false says "door, 1 north, 1 of 3".
setting-pa3ds-navigation-turn_by_turn = Turn-by-turn directions
setting-pa3ds-navigation-turn_by_turn-about = Once P has found the way, say each turn as it is reached; false says the way once, and P again says it from where you stand.
setting-pa3ds-navigation-guide_to_hidden = Guide to DexNav finds
setting-pa3ds-navigation-guide_to_hidden-about = When a DexNav search finds the Pokémon searched for, or the DexNav finds one by itself while it is open and you are in touch mode, find the way to it as P does and keep P on it, whatever the list was on; one found while the AreaNav is open is left alone.
setting-pa3ds-navigation-track_boulders = Track boulder movement
setting-pa3ds-navigation-track_boulders-about = Say how far a big boulder has moved from where its room starts it, as in "big boulder, 2 east, moved 1 north", so you know which you have pushed; the game shows where each boulder is, never where it started.
setting-pa3ds-navigation-hide_door_signs = Hide door signs
setting-pa3ds-navigation-hide_door_signs-about = Leave a sign out of the list when all it says is the name of a door beside it, as Mauville Hills' "Apt. 13 Wattson's Home"; a sign that says more, as a Gym's does, stays.
setting-pa3ds-navigation-show_y = Announce height
setting-pa3ds-navigation-show_y-about = Say how high as well, as y after x and z, when C says where you stand and shift and C where the thing chosen is: "x 71, z 35, y 20"; in the game's own units, 18 to a square's width, and left out where pa3ds does not know it, as in Sun and Moon.
setting-pa3ds-navigation-sort_by_distance = Sort by distance
setting-pa3ds-navigation-sort_by_distance-about = List mode's list nearest first, which changes as you walk; false keeps each thing in one place in it, the order the game's own tables have, so you can tell which house you have been in by where it is; direction mode is nearest first either way.
setting-pa3ds-navigation-search_in_background = Search in the background
setting-pa3ds-navigation-search_in_background-about = While P looks for a long way, go on reading the game's text, menus and keys, with a pair of tones until it answers; false has pa3ds wait in silence until P has found it, which can find it sooner. Either way P gives up after 10 seconds.
setting-pa3ds-touch-wrap = Wrap around
setting-pa3ds-touch-wrap-about = In touch mode, go from the last button back to the first, and from the bottom row back to the top; false stops at the ends, so pressing O a few times always ends on the bottom row.
setting-pa3ds-touch-next_row = Go on to the next row
setting-pa3ds-touch-next_row-about = In touch mode, J and L go on into the row above or below at a row's end; false keeps them in their row, so pressing L a few times always ends at its right.
setting-pa3ds-touch-drag = How to drag
setting-pa3ds-touch-drag-about = Drag with Shift held, or a key of your own bound to drag in keys.toml, letting go of the touch as it comes up ("hold"), or tap it to pick up and tap it again to let go ("toggle"). Only Pokémon-Amie and Pokémon Refresh drag.
setting-pa3ds-touch-drag-hold = Hold Shift
setting-pa3ds-touch-drag-toggle = Tap to pick up, tap to let go
setting-pa3ds-amie-descriptions = Describe what the Pokémon is doing
setting-pa3ds-amie-descriptions-about = In Pokémon-Amie and Pokémon Refresh, say what your Pokémon is seen doing as it starts and stops: looking around, watching your hand, eating, holding up its hand for a high five. Each of its animations is described as it plays, in a sentence of that Pokémon's own. It also says the hearts a pet brings, and when a high five lands.
setting-pa3ds-amie-fidgets = Describe the Pokémon's idle movements
setting-pa3ds-amie-fidgets-about = With descriptions on, also say the small movements your Pokémon makes by itself every few seconds. Off, only what it does in reaction to you is said.
setting-pa3ds-amie-berry_first = Berry Picker says the berry first
setting-pa3ds-amie-berry_first-about = Say each Pokémon wanting a berry in the order you give it, the berry and then the Pokémon, "Pinap Berry for Pikachu"; false says the Pokémon first, "Pikachu wants Pinap Berry".
setting-pa3ds-amie-one_at_a_time = Berry Picker says one Pokémon at a time
setting-pa3ds-amie-one_at_a_time-about = Say one Pokémon wanting a berry at a time, and the next once you have given a berry or the one said has gone; false says each as it comes.
setting-pa3ds-amie-head_it_cue = Head It sounds when to tap
setting-pa3ds-amie-head_it_cue-about = In Head It, play the game's own "!" sound as the moment to tap a ball comes, as long before the ball reaches its Pokémon as the lead below says, in the ear on that Pokémon's side and both ears for the middle; it needs feedback sounds on.
setting-pa3ds-amie-head_it_lead = Head It's cue lead
setting-pa3ds-amie-head_it_lead-about = How many seconds before a ball reaches its Pokémon the cue sounds: about how long you take from hearing it to pressing the Pokémon's key. At each round's results pa3ds says its estimate of yours, to put here. Raise it if your taps come too late, lower it if they come too early.
setting-pa3ds-amie-berry_picker_style = How Berry Picker tells Pokémon apart
setting-pa3ds-amie-berry_picker_style-about = In Berry Picker, say a Pokémon by its name ("name"), by its own cry ("cry"), or both ("both"). The cry comes from its place in the round's lineup, wherever it pops up: the first in the left ear, the second in both, the third in the right. The cry needs feedback sounds on; where it cannot play, the name is said.
setting-pa3ds-amie-berry_picker_style-name = Name
setting-pa3ds-amie-berry_picker_style-cry = Cry
setting-pa3ds-amie-berry_picker_style-both = Name and cry
setting-pa3ds-amie-head_it_style = How Head It tells Pokémon apart
setting-pa3ds-amie-head_it_style-about = In Head It, say the Pokémon a ball falls at by its name ("name"), by its own cry ("cry"), both ("both"), or neither ("none"), for the cue alone. The cry comes from its place in the round's lineup: the first in the left ear, the second in both, the third in the right. The cry needs feedback sounds on; where it cannot play, the name is said.
setting-pa3ds-amie-head_it_style-name = Name
setting-pa3ds-amie-head_it_style-cry = Cry
setting-pa3ds-amie-head_it_style-both = Name and cry
setting-pa3ds-amie-head_it_style-none = Neither
setting-pa3ds-amie-head_it_score = Head It says the score as it changes
setting-pa3ds-amie-head_it_score-about = In Head It, say the score, the combo and each miss as they come, the score and the combo once while they keep going up; false leaves them to Head It's score key (R), which says them with the time or the chances left whenever you press it.
setting-pa3ds-extras-conditions = Contest conditions as numbers
setting-pa3ds-extras-conditions-about = Say a Pokémon's contest conditions as numbers where the game draws them as a star, on the summary and in the Pokéblock Case: the star is shown to everyone but pa3ds cannot read it, so its numbers are all it can give, and they are more exact than the star.
setting-pa3ds-training-shot_cue = When a Balloon Bot shoots
setting-pa3ds-training-shot_cue-about = In a Super Training regimen, how you hear a Balloon Bot's shot being fired: the game's alert sound, the words "shot coming", or nothing. With feedback sounds off, the sound is said in words.
setting-pa3ds-training-shot_cue-sound = Sound
setting-pa3ds-training-shot_cue-speech = Speech
setting-pa3ds-training-shot_cue-off = Off
setting-pa3ds-training-block_cue = When to block or dodge
setting-pa3ds-training-block_cue-about = In a Super Training regimen, how you hear that a shot is about to arrive: the game's "!" sound, the word "now", or nothing. With feedback sounds off, the sound is said in words.
setting-pa3ds-training-block_cue-sound = Sound
setting-pa3ds-training-block_cue-speech = Speech
setting-pa3ds-training-block_cue-off = Off
setting-pa3ds-training-block_lead = Block cue lead
setting-pa3ds-training-block_lead-about = How many seconds before a shot arrives the block cue comes. A barrier lasts under a second from when you press L.
setting-pa3ds-finder-feedback = What the Poké Finder tells you unasked
setting-pa3ds-finder-feedback-about = In Sun and Moon's Poké Finder, what you hear without pressing a key: which way the camera looks once you stop turning it and where each Pokémon is as it moves ("speech"), beeps leading to the first Pokémon, faster on the crosshair ("tones"), both ("both"), or nothing ("off"). Its keys work with each, and start and stop the beeps.
setting-pa3ds-finder-feedback-both = Speech and tones
setting-pa3ds-finder-feedback-speech = Speech
setting-pa3ds-finder-feedback-tones = Tones
setting-pa3ds-finder-feedback-off = Off
setting-pa3ds-finder-directions = Poké Finder directions
setting-pa3ds-finder-directions-about = Which way the Poké Finder looks, and the way to a Pokémon: in degrees, "facing 135 looking down 20" and "Gengar 40 left 30 down" ("degrees"), or in compass directions, "facing southeast looking down" and "Gengar south looking down" ("compass").
setting-pa3ds-finder-directions-degrees = Degrees
setting-pa3ds-finder-directions-compass = Compass directions
setting-pa3ds-mantine_surf-feedback = What Mantine Surf tells you unasked
setting-pa3ds-mantine_surf-feedback-about = In the Ultra games' Mantine Surf, what you hear without pressing a key: when to push right, turn back, spin and land, your points, your speed, how high the waves are and what is in your way ("speech"); a tone that rises as Mantine climbs the wave and jumps, and beeps quickly while a push of the Circle Pad will speed you up or there is still time for a spin, with a whistle at the lip, at the trough and as each spin ends ("tones"); "both"; or "off". The keys answer, and the results are said, in every one.
setting-pa3ds-mantine_surf-feedback-both = Speech and tones
setting-pa3ds-mantine_surf-feedback-speech = Speech
setting-pa3ds-mantine_surf-feedback-tones = Tones
setting-pa3ds-mantine_surf-feedback-off = Off
setting-pa3ds-extras-base_stats = Super Training's stats as numbers
setting-pa3ds-extras-base_stats-about = Have R on Super Training's page say each stat's points where the game draws them as a chart, rather than a rough share of each.
setting-pa3ds-extras-hidden_items = Hidden items
setting-pa3ds-extras-hidden_items-about = List the hidden items still to be found, as "hidden item", among the items: under the sea alone ("underwater"), where the Dowsing Machine cannot be used and a sighted player may see a glint among the rocks and the weed, or everywhere ("all"), which tells what the game keeps from everyone; "off" lists none.
# What each of the hidden items setting's words is called in the settings dialog.
setting-pa3ds-extras-hidden_items-off = Off
setting-pa3ds-extras-hidden_items-underwater = Under the sea
setting-pa3ds-extras-hidden_items-all = Everywhere
setting-pa3ds-extras-trainer_names = Trainers' own names
setting-pa3ds-extras-trainer_names-about = Call a trainer on the map by their class and own name, "Youngster Jimmy", rather than the kind of trainer they look like: the game shows a trainer's name only once their battle starts.
setting-pa3ds-extras-puzzle_aid = Help with puzzles
setting-pa3ds-extras-puzzle_aid-about = Say how to solve a puzzle, which the game leaves to the player: the next step of the Furfrou chase in Parfum Palace's garden in X and Y and, in Ultra Sun and Ultra Moon, of the rooms of Meowth statues in Team Rocket's Castle, both in the map's list, and which buttons to press in Sophocles's trial in the same two games, on the Roller's key (R).
# The settings dialog: its title, its pages, and what is not a setting's.
settings-title = Mod settings
settings-page-general = General
settings-page-speech = Speech
settings-page-audio = Audio
settings-page-navigation = Navigation
settings-page-touch = Touch mode
settings-page-amie = Pokémon-Amie
settings-page-training = Super Training
settings-page-finder = Poké Finder
settings-page-mantine-surf = Mantine Surf
settings-page-extras = Extras
settings-browse = &Browse...
# The first of the languages pa3ds can speak in: none chosen.
settings-language-game = The game's own language
# Asked once settings are applied.
settings-restart = Restart pa3ds now for these settings to take effect? If you choose No, they take effect the next time pa3ds starts.
settings-unwritten = pa3ds could not write { $path }, so nothing has changed.
dialog-apply = &Apply
window-settings = &Settings...
# This language's own name, in itself, as the settings dialog lists it among the others.
language-name = English

## As pa3ds starts: its keys, its settings and Azahar's

# Two or more things, as a list is heard: "c, d and the C-stick".
both = { $these } and { $last }
# The emulator's buttons pa3ds's keys sit on, the buttons by Azahar's names for them.
keys-taken = pa3ds takes { $controls }
keys-applied = keys applied to Azahar
keys-waiting = close Azahar and start pa3ds again to apply your keys
# A key pa3ds gained that the player's file already uses for something else (ADR-0022).
keys-commented-out = new key in { $file } commented out: { $key } for { $action }, because { $key } is already { $taken }
keys-edit-to-choose = edit { $file } to choose
# A file of the player's that will not parse; the problem is the TOML reader's own words.
file-unreadable = { $file } could not be read: { $problem }. Fix it, or delete it for pa3ds to write a new one
# The Azahar settings pa3ds writes (ADR-0026).
azahar-settings-applied = Azahar settings applied
azahar-settings-waiting = close Azahar and start pa3ds again to apply its settings
azahar-settings-missing = Azahar's settings were not found: start Azahar once, close it, and start pa3ds again
# The folder picker's title, read out with it, asking for a portable Azahar's folder, and again
# after a folder that is not one.
azahar-folder-ask = Azahar's settings were not found. Choose the folder azahar.exe is in, or cancel if Azahar is installed
azahar-folder-again = { $problem }, choose another folder or cancel
azahar-folder-no-exe = { $folder } has no azahar.exe in it
azahar-folder-not-portable = { $folder } has no user folder beside its azahar.exe, so this Azahar keeps its settings in AppData and not beside it
# Said once as a game starts, where Azahar's window names a release older than pa3ds is made for.
azahar-too-old = This Azahar is version { $build }. pa3ds needs Azahar { $minimum } or later.

## What a thing on the map is, where neither the game nor a name says

# Each kind is said as the thing's name where it has none: "door, 3 north". The game's own word
# for a kind comes first where it has one ("PC"), and so do the use tiles and furniture of each
# game's `sprites.ftl`.
kind-door = door
kind-way-out = way out
# The way off Coumarine Gym's top level, walked onto east, which drops the player to the
# ground (spike 250).
kind-way-down = way down
# Dewford Gym's belts (spike 132), and each way onto one of the Poké Ball Factory's (spike 259).
kind-conveyor-belt = conveyor belt
kind-switch = switch
# Snowbelle City Gym's four switches, each by the colour of the platform it stands at the end
# of: the game names none of them (x_eighth_gym).
kind-pink-switch = pink switch
kind-blue-switch = blue switch
kind-yellow-switch = yellow switch
kind-green-switch = green switch
kind-warp = warp
kind-path = path
# An edge, where a zone's ground runs on into the next, is said as a path is: the player
# walks on that way into somewhere else either way (ADR-0042).
kind-edge = path
kind-stairs = stairs
kind-stairs-up = stairs up
kind-stairs-down = stairs down
# A warp walked through on a level with where it leads (spike 159).
kind-passage = passage
kind-entrance = entrance
kind-teleporter = teleporter
kind-elevator = elevator
kind-sign = sign
kind-flag = flag
kind-object = object
kind-person = person
kind-item-ball = item ball
# What the Dowsing Machine finds, listed under the hidden items setting.
kind-hidden-item = hidden item
# Sun's: an item a broken rock drops, a small speck where the rock stood until it is picked up; the game names the item only then.
kind-dropped-item = dropped item
kind-barrier = barrier
kind-hole = hole
# Sun's: a hole crawled through on A, as in Po Town's hedge and Melemele Meadow's way into Seaward Cave;
# not "hole", where a big boulder drops.
kind-gap = gap
kind-dive-spot = dive spot
kind-current = current
# Under obstacles: a patch of the water Surf goes onto, at its edge nearest the player, and a waterfall.
kind-water = water
kind-waterfall = waterfall
# An arrow tile in Lysandre Labs, by the way it pushes the player (spike 265).
kind-arrow-east = arrow east
kind-arrow-west = arrow west
kind-arrow-north = arrow north
kind-arrow-south = arrow south
kind-flat-ground = flat ground
# Where one of Lumiose's streets ends on ground walked on the grid, as its plazas are (spike 251).
kind-open-ground = open ground
# The small square in each of Prism Tower's quiz rooms that asks Bonnie's question, and asks it again (spike 252).
kind-quiz-panel = quiz panel
# A run of the blue spots a climbing wall is climbed from, and one on a ledge at its side, where
# the climber steps off it: the Gym's guide says "those blue spots" (spike 245).
kind-blue-spot = blue spot
kind-wall-ledge = wall ledge
# An end of one of Coumarine Gym's vines, by what its ride does from there: up a level, down
# one, or across a gap on one (spike 250).
kind-vine-up = vine up
kind-vine-down = vine down
kind-swinging-vine = swinging vine
# Where Shalour Gym's leader comes out to meet the player, at the centre's edges (spike 247).
kind-gym-leader-spot = gym leader's spot
# The four places Shauna waits at in the hedge maze of Parfum Palace's garden, each with what it
# is by: the maze is hedges alone, so its paths are the only landmarks (spike 292).
kind-north-waiting-spot = north waiting spot, by the dead end
kind-south-waiting-spot = south waiting spot, by the maze's entrance
kind-east-waiting-spot = east waiting spot, east end of the middle path
kind-west-waiting-spot = west waiting spot, west end of the middle path
# What to do next to corner the Furfrou there, listed with the spots at the cell to walk to.
furfrou-wait = next step, { $shauna } waits here
furfrou-fetch = next step, talk to { $shauna } so she follows
furfrou-chase = next step, walk here and { $furfrou } runs
# The line across the path that sends it the wrong way while that step is to walk to it: a way
# P finds goes round this.
furfrou-keep-off = keep off, { $furfrou } gets away from here
furfrou-leave = next step, leave the maze here
furfrou-enter = next step, go back into the maze
# The machine in the Team Flare Secret HQ's deepest room that holds the Legendary Pokémon,
# listed where the player walks up to it.
kind-machine = machine
kind-slope = slope
kind-bumpy-slope = bumpy slope
kind-rail = rail
# Sootopolis Gym's rooms of thin ice, by where the way over each comes out (spike 167).
kind-ice = ice
# What the Secret Base's decorating cursor is on, where no decoration is (spike 154).
kind-blank = blank
kind-wall = wall
kind-crumbled-cliff = crumbled cliff
# Where a Berry is planted, ORAS's spots and the patches of X's and Y's Berry field:
# what grows in one, unread.
kind-berry-spot = berry spot
# A tree whose Berries are ready to pick, its Berry unnamed where the game's text has no
# name for it (spike 293).
kind-harvestable-berry-tree = harvestable berry tree
# A tree with Berries to pick, by the game's name for its Berry: "harvestable Nanab
# Berry tree". The Berries on the tree show which it is.
berry-tree-harvestable = harvestable { $berry } tree
# A Berry growing, by its stage as the game says it facing the spot, "This is where you
# planted the Pecha Berry!" to "The Pecha Berry tree is in bloom!", each dry while its
# soil is: "The soil is dry...".
kind-planted-berry = planted berry
kind-dry-planted-berry = dry planted berry
kind-berry-sprout = berry sprout
kind-dry-berry-sprout = dry berry sprout
kind-growing-berry-tree = growing berry tree
kind-dry-growing-berry-tree = dry growing berry tree
kind-berry-tree-in-bloom = berry tree in bloom
kind-dry-berry-tree-in-bloom = dry berry tree in bloom
# X's and Y's alone, as they say them: "The Pecha Berry tree has buds!", "The Pecha
# Berry tree has withered...", and, of what grows in a patch with weeds round it, "A weed
# is growing here.".
kind-berry-tree-with-buds = berry tree with buds
kind-dry-berry-tree-with-buds = dry berry tree with buds
kind-withered-berry-tree = withered berry tree
berry-weeds = { $what } with weeds
# A tree a wild Pokémon is shaking, one it leaps out at: Sun's, listed only while they
# shake, and those of X's and Y's Berry field.
kind-shaking-tree = shaking tree

## Battle

# Each side's Pokémon, its name and gender sign, its level, and its HP: yours as the game shows it,
# "20/20", the enemy's as a share of its bar, since a bar is all the game shows (ADR-0015).
# The gap is a space, or a comma and a space under `pauses`.
battle-battler = { $name }{ $gap }L{ $level }{ $gap }{ $hp }
# A Pokémon with the form the game draws it in, its name from the game's own Pokédex, for
# the battle keys that say a side again: "Alola Form Raichu♂", "Pom-Pom Style Oricorio".
pokemon-form = { $form } { $name }
battle-share = { $percent }%
battle-party = { $count } Pokémon

## Scenes

# Who a scene's description is said as, named as a speaker is when it takes over from whoever
# spoke last: "Narration: Groudon rises."
narration = Narration

# The Y button's menu: a way of the circle pad or D-pad and the key item it uses, "up Mach Bike".
registered-slot = { $way } { $item }
registered-up = up
registered-right = right
registered-down = down
registered-left = left

# An item carried in the Bag's own sort, and where it would land: "moving Pearl, between Macho Brace and Icy Rock".
bag-moving = moving { $item }
bag-between = between { $above } and { $below }
bag-above = above { $below }
bag-below = below { $above }

# A shiny Pokémon under a battle's target cursor, which the game draws sparkling and never
# names: "Shiny Zigzagoon".
shiny-pokemon = Shiny { $name }
