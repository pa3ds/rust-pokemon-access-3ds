# Known issues

What pa3ds gets wrong or leaves out for now. To report one that is not here, see
[When something goes wrong](../README.md#when-something-goes-wrong).

## Every game

- **Some touch-screen apps are only partly read**: the DexNav, Super Training and the PSS.
  Turning a PlayNav page with its arrows says nothing of the new page.
- **The PSS**: the people shown under Friends, Acquaintances and Passersby are not offered by
  touch mode until you open their list; the PSS Settings do not say which kinds of people are
  ticked. "Yes" may be said on its own as the question about connecting to the Internet opens or closes. The
  O-Power list shows six powers at once, and touch mode offers only those six: the 3DS's L and R
  buttons turn its page to the rest.
- **Battling another player in the PSS**: the battle's "Battle Time" and "Command Time" are
  read from the pictures they are drawn as, checked in Alpha Sapphire and Y so far.
- **Registering each other as friends** after a trade or battle never finishes in Azahar: both
  games wait for good, and only restarting Azahar gets out. Choose "Do not register".
- **X, Y, Sun and Moon** are read less completely than Omega Ruby and Alpha Sapphire.
- **Games translated by fans**, such as the Chinese Omega Ruby, are supported where possible,
  but not as fully as the official games, which pa3ds is built and checked on. Where a
  translation changed how the game keeps something in its memory, pa3ds may say less there, or
  now and then the wrong thing, such as the wrong box's name.
- **The Pokédex's type picker** is read whole as it opens, its first types before the one under
  the cursor.
- **Switching two Pokémon in your party** can now and then say only part of a Pokémon's line as
  the two swap, such as "L51" alone.

## Pokémon-Amie and Pokémon Refresh

- **The names of a Pokémon's own parts** have not been checked by a sighted player yet, so some
  may name the wrong part. In every language but English they are a machine's translation.
- **The descriptions of your Pokémon's animations** were written from still pictures and have
  not been checked by a sighted player either. In every language but English they are a machine's
  translation.
- **With an Azahar older than 2126.2** the stylus says no parts, and a pet goes where the stylus
  is rather than to a part.
- **With full Affection** a pet says no hearts, as the number can rise no further.
- **Poké Puffs**: only the five the bar shows at once are offered.
- **Head It** says when a ball reaches its Pokémon only with `head_it_cue` on.
- **Tile Puzzle**: "Yes" is said as a puzzle begins, the last swap's points are said as it is
  solved, and a tile says where its piece of the picture belongs, not what is on it.

## Super Training

- **Tapping a training bag faster than about twice a second**, some of your Pokémon's hits run
  together and go unheard: about a third of them, at a tap every 0.4 seconds.

## The map

- **How far above or below** a thing is, is in the game's units, 18 to a square (50 in Sun and
  Moon), as `C` and `Shift+C` say heights: a thing 54 below is three squares down, and a slope or stairs can take
  you there in three steps.
- **A part of a town or route joined to the rest only through the next one** can list two or
  more exits to the same place, and `P` walks you out and back in. Step off the way while you are
  out, and pa3ds says the thing you chose is gone, since it can read only the place you are in:
  walk in through the entrance `P` directed you to earlier, then press `P` again.

## The PC Box

- **An empty Battle Box** reads as the box behind it.
- **Turning to the Battle Box** can say "BATTLE BOX" twice.
- **Opening the Box** the first time after starting Azahar may say "Normal Pokérus Paralysis"
  before the first Pokémon: the empty summary the game shows for a moment, held on screen while
  Azahar loads what the Box needs for the first time.

## Omega Ruby and Alpha Sapphire

- **In the Y button's menu**, what Select and Start do is not said.
- **A scene you skip** goes undescribed from there, and a description waits while the emulator is
  paused.
- **A Pokémon met in seaweed under water** is said as one met walking, and as met in grass in the
  Pokédex, because the game itself shows it that way.
- **Shoal Cave's ice** has been tried in Omega Ruby only, and `P`'s way across it has not been
  heard in play yet.
- **Team Magma's and Team Aqua's Hideouts**: `P` now leads you through a teleporter pad into the
  same hideout as one step of the way, as in Lysandre Labs, and nobody has tried it there.
- **The Acro Bike's rails** work with `P` on Route 119's top. In the Safari Zone `P` led you to
  the end of a rail standing over low ground, where no way goes on; that is fixed, and the
  Safari Zone's rails have not been tried with `P` since. The rail at Route 119's foot has not
  been tried.
- **The moves `P` says a way needs** are those of `Shift+P`'s shortest way, so one of them may only
  be a shortcut, such as a slope the Mach Bike rides up where a longer way goes round on foot.
- **The Safari Zone's other quarters**: someone in another quarter is listed where they start,
  and may have wandered off until you walk into their quarter. Until you have been in a quarter
  since starting pa3ds, it may also list someone the game has taken away.
- **Parts of a place**: a few places with several rooms of one name, such as Lilycove City's
  department store and Cave of Origin, have no names for them, so their exits say only what they
  are.
- **Your house and Professor Birch's in Littleroot Town** are named by their signs, "Brendan's
  House", in every language but French, where both are still "door".
- **Secret Bases**: `P` goes round the mats and panels that move you, the Heterarchical Loop, and
  the Slide's sliding side, so it may find no way where a base's owner made the only one across
  them.

## X and Y

- **The Pokédex's Start and Select** turn to the Central, Coastal and Mountain Pokédexes, and
  which one you turned to is not said: the game draws its name as a picture. The counts change
  with it, "SEEN 82".
- **A scene you skip** goes undescribed from there, and a description waits while the emulator is
  paused.
- **In the Berry field**, a tree a wild Pokémon is shaking has not been tried in the game yet.
- **What stands behind a battle** has been checked for a rock and a stalagmite. The Berry trees,
  the snow, the ice and the rest are said the same way, but one's name may not fit what it looks
  like.
- **Cyllage Gym's climbs** have been tried on one wall, the one nearest the entrance. On the walls
  facing east or west, "north" and "south" along the wall may not be the keys that climb it.
- **Slides** have been tried in Cyllage Gym, and on the drops down to the ball under the slope in
  Snowbelle City. `P` also slides down other short drops that look the same, in Cyllage City,
  Frost Cavern and on Routes 8 and 10 among them, which nobody has tried.
- **Frost Cavern's ice**: `P`'s way to the ball past the ice room, with its diagonal slide, has
  been tried on the emulator but not heard in play. Where a diagonal slide would run off the ice
  onto floor with nothing beside it, nobody knows yet where it stops, so `P` never takes one there,
  and may find no way where there is one.
- **Route 12's Skiddo**: where `P`'s way starts with "dismount", B may put you on another
  side of the Skiddo than `P` reckoned: press `P` again. Riding in the middle of the pasture, `P` rides
  to its edge before "dismount", which can be a longer way than getting off at once and
  walking. Riding, `P`'s way to another Skiddo rides onto it, which the game does not let
  you do.
- **Shalour Gym's rails**: `P` takes the rail out of the Gym only from the centre down to the
  entrance, never back up it. Skating onto a rail with the D-pad has not been tried.
- **The Tower of Mastery's ramp**: the camera turns as you climb, and `P` says the way in the
  keys of the camera you are under, so the steps past the next turn of the camera change once
  you reach it. Listen for the next step at each landing. One place in Coumarine City has ways
  high over the ground like it, walked the same way, and nobody has tried it.
- **Anistar Gym** has been tried from the entrance up to the first Psychic and through the first
  teleporter and back. The rest of the way to Olympia has not been walked with `P`.
- **Coumarine Gym's vines**: `P` never reaches the vine on the west platforms from the fourth
  level up to the fifth, and goes round it. The way down from the top level is listed, but `P`
  does not take it on the way to anything, so `P` to the way out from the top climbs back down
  the vines.
- **Lumiose City's plazas**: walking off a street onto a plaza at its "open ground" has not been
  tried. Round Prism Tower the directions have been tried on the tower's west side only, and `P`
  to a street off it from the Pokémon Center's street and from Autumnal Avenue; where it used to
  leave you a step short of the street, saying a direction that walked you into a wall, it now
  takes you to where that direction steps onto the street, which has not been tried in the game
  yet.
- **The Poké Ball Factory's conveyor belts** were tried while Team Flare holds the factory. Of the
  belts the switch could turn, two have not been ridden turned; `P` takes them to run as before.
- **Lysandre Labs** has been tried from the entrance west over the first arrow tile. Riding a
  round pad, a push that crosses a second arrow, and the rooms behind the doors have not been
  tried; the doors are said as "passage", and the books and the report in the room with the
  bookshelves are not named yet.
- **Snowbelle Gym**: its four switches are listed by colour, and `P` goes round the gaps in the
  coloured floors as the switches have turned them. Where the gaps cut the way, `P` says "can't
  continue" rather than which switch to step on. Only the pink switch has been tried. Step on a
  switch within half a minute of loading a save in the Gym and `P` may not know it turned yet.
  After Wulfric is beaten, the ice slide up the middle has not been tried with `P`.
- **Riding on Routes 9 and 17**: getting off and smashing a rock have not been tried with `P`.
- **Rails outside Shalour Gym**, on Routes 5, 13 and 18 and in Dendemille and Couriway Towns, are
  found the same way and nobody has tried them. Route 5's rail over the water has a notch the
  walkthroughs say to build up speed for; `P` does not say so, and has not been tried on it.
- **The Pokémon League's Radiant Chamber**: the way up to the Champion is listed as an elevator,
  the round glass platform, and `P` walks you onto it. The door it takes you to is not listed,
  since it stands in the wall. `P` onto the platform has not been tried in the game yet.
- **The Elite Four's rooms**: `P` now walks you straight north from the platform you arrive on,
  over the way back down, which only takes you down walking south. A way out of a building
  across its mat going north is the same rule, and has been tried in the Elite Four's rooms
  only.

## Sun and Moon

- **What happens between the lines of a talk** is described only in some scenes: up to the one
  just after the altar on Poni Island, and from the Pokémon League to the end. It was mostly
  written from Sun, so where Moon shows something else, a description may be missing or wrong. The
  story's cutscenes that play by themselves are described in both games.
- **Mantine Surf** (Ultra Sun and Ultra Moon): in every language but English, the single spins' names
  are a machine's translation, and may not be the ones the game shows.
- **The Poké Finder's six photos**, which you choose among after a shoot, are each said
  "photobutton".
- **In Poké Pelago**, the isle for hot springs has not been tried.
- **At the Festival Plaza** the bottom screen is empty until Sophocles has finished showing you
  around, and touch mode says "nothing to touch" until then. The people who come to play have no
  name pa3ds can read: each is "person" in the map's list, with the hat and top they wear. Two
  dressed alike there are said alike.
- **Changing your contacts at a fitting room** can now and then say a colour the cursor has left.
- **Shaking bushes**, where a wild Pokémon leaps out, are listed as the other such spots are but
  have not been tried in the game yet.
- **Townspeople are named by how they look**, "Old woman", "Clerk", "Little boy": the game has
  no word for them, so pa3ds chose one from their clothes and what they say, and one can be
  wrong. A few people, about 15 in the whole game, are still "person".
- **With the `trainer_names` Extra on, some trainers still have no name of their own**, only
  the kind they look like: in X, Y, Omega Ruby and Alpha Sapphire those you battle by talking to
  them, as in X and Y's restaurants; in Sun and Moon the two preschoolers who battle together at
  Brooklet Hill and in Konikoni City, who look alike, and the Pokémon Breeder at Paniola Ranch.
- **Who is speaking** is said only where the game shows a name over the message, for someone you
  talked to with A, for a trainer who walks up to battle you, and for Rotom in the Rotom Dex. A
  line in a scene with no name over it says nobody. Rotom's tip already showing as the game
  loads is said without its name: pa3ds learns where Rotom speaks a moment after.
- **Some doors are only "door"**: every plain house, which the game never names, and a few
  buildings its map does not place, such as the Trainers' School and the Thrifty Megamart.
- **Hau'oli City's Shopping Mall** is shuttered early in the game. It is listed all the same,
  and `P` leads to the shutter and says "then can't continue"; nothing says it is shut. From
  far off `P` may say the whole way, as the shutter is not known until the game loads it.
- **`P` to something nothing leads to** can take several seconds in a large town: 6 to 8
  to Hau'oli City's shuttered Shopping Mall. With `search_in_background` set to `false`,
  pa3ds says nothing and answers no key meanwhile. Either way `P` gives up after 10
  seconds: "no path found in time".
- **The four doors of the Pokémon League in Ultra Sun and Ultra Moon are each "door"**, with no
  type, as nobody has seen their emblems yet.
- **Some boulders in Ultra Sun and Ultra Moon are called "object"**, as nobody has seen yet what
  they look like. `Shift+P` pushes them all the same.
- **On Tauros or Mudsdale, `P` says "dismount" before every ledge**, a step or two from it,
  and has you jump it on foot: pa3ds does not know yet whether either jumps one.
- **On Tauros or Mudsdale, `P` can say "dismount" at a gap where a wider way goes round
  it**, when that way is more than six steps from the one you would walk.
- **On Tauros or Mudsdale, `Shift+P` across water says no "dismount" at the shore.** Get off
  there, and call Lapras as it says.
- **Facing the water where a way ends may not call Lapras**: at some places on a shore the game
  offers Lapras only a little to one side. Step a little along the shore and try again.
- **Ways across much of Route 12 are slow**: `P` to things past its rough ground can take a
  second or two, and to the path to Secluded Shore, past all of it, ten seconds or more, so it
  may give up. On Mudsdale they take a second or two longer still. Go part of the way and ask
  again.
- **Some ways on Route 15 are slow**: from the pier, `P` to the rocks in the far west of the
  water can take ten seconds or more, so it may give up, and `Shift+P` five or six; and from the
  island in the far west, `P` to the trainers in the east, the long way round by land. Ride out
  onto the water and ask again.
- **On the other rides on land, `P` gives a way for someone on foot.** A ride is wider than you
  are, and the way may go through a gap it does not fit. If you are stopped there, get off.
- **For the first few seconds after a save loads**, `P` can lead through things that stand in
  the way, a rock among them: pa3ds learns of them a moment after the ground. Press `P` again.
- **`P` can say "no path" to a thing past a passage about as wide as you are**, though you can
  walk there. Go towards it by the list's bearing and press `P` again nearer it.
- **In the Ultra games' Trainers' School, `P` says "no path" to the sparkle in the hallway's
  top left corner**, though you can walk onto it: it stands against two walls at once. Walk to
  the bottom left one, which `P` leads to, then north along the wall as the list says.
- **Someone standing right before a door**: `P` cannot lead you to the spot before it, and
  says "then can't continue". Walk towards the door as the list says it and press A facing
  it.
- **A ladder is listed twice**, as in Professor Kukui's lab: "stairs up" is its foot and
  "stairs down" its top. `P` leads you to the end on your own floor, and says "no path" to the
  other.
- **Most things are "object"**: the game names only its signs and boards, so diaries, shelves
  and the like are "object" until you face them and read what the game says, or name them
  yourself. A PC is "PC", every bed "bed", every vending machine "vending machine", every
  house's TV "TV", and what the game has more than one of is mostly called what it says it is when
  you face it, "elevator", "pedestal", "trash can", "ranking board". The piles of
  Berries under trees are "Berry tree", the places where R opens the Poké Finder "photo spot", and
  the piles of rocks in the water where you cast a rod "fishing spot", among the interactables. Whether a
  fishing spot is bubbling is not said. The sprays of water in Lana's trial are "spray", among
  the interactables too, while the game shows them: ride into one to start its scene, no button needed.
- **The compass turns with the camera**: where the camera swings as you walk a bend, the list's
  ways turn with it an eighth at a time, and a thing said a few steps before can be said another
  way. `P` says each leg in the keys you will walk it with.
- **`P` can stop short of a thing at the end of a narrow nook**, an item ball that fills it or
  the stairs in the professor's lab: walk on towards it.
- **`P` can take a second or two** in Sun and Moon to find a long way across a large place such
  as Hau'oli City, now and then, and a few seconds to find there is none. Everything else goes
  on being read while it looks, and pa3ds plays a pair of tones until it answers. With `Ctrl+P`
  leaving things out, the first list key after each step waits the same way.
- **`P`'s way can be a step or two longer than the shortest** in Sun and Moon, and have a leg
  more: it is found fast by keeping to straight lines between open ground, and now and then
  that goes a little out of the way. Where a way ends a step out and back, "1 south, 1 north",
  that step turns you to face the thing.
- **A message can now and then be said half-written**, its start run into the end of the one
  before, and said again whole a moment later.
- **`P` during a scene**: a scene moves the camera as the game's own map of its camera never
  says. `P` waits up to a second for a scene's camera to hold still and says the way by it,
  which can be wrong once the scene gives the camera back: press `P` again then.
- **The PC Box** says each slot as the cursor comes to it, "row 1, column 6, Slowpoke" or "Party
  1, Rowlet" or "row 1, column 5, empty", and then the Pokémon's whole summary on the top screen
  at once, each value after its label, ending with its name and level. The summary comes a
  moment after the slot, once the game has finished writing it. Start and Select say the mode
  they change to, "swap mode", and X the tab, "held items", where a slot says what its Pokémon
  holds after its name, "Party 2, Rowlet, Decidium Z". The button below the last row says "Switch
  Box": it opens a view of every box, each said by its name, with "empty" or "full" where it is.
  Choosing a box there has not been played with yet.
- **The Pokédex's list** says each entry where the cursor lands, "001 Rowlet", "012 ?????":
  entries passed while you hold a direction are not said. An entry's page is read whole as it
  opens.
- **Fences you cross with A** have been crossed by `P` only on the game's map data, not yet in
  the game. Hau'oli City's, which put you over into a yard, are listed as "object": what they
  are is not known yet, so they are not called fences as the Trainers' School's is.
- **Hidden items**, listed with `hidden_items = "all"`: `P` says "here" anywhere within the
  patch of ground the game gives one.
- **A board can run its two lines together** where its second line has no quotation marks:
  "Hau'oli Police Station Keep our roads safe!".
- **Leaving a summary says the whole party again.**
- **Two Z-Moves of one name are said alike**, name and type, as the game shows them alike: each
  stands where the move it comes from stood,
  first to fourth, and a move with no Z-Move stays in its place, dimmed. `L` and `A` together
  open its details, which end with the move it comes from and that move's PP.

## Ultra Sun and Ultra Moon

- **Played to the credits, and through Episode RR after them.** What comes later, and the menus
  nobody has opened by then, are read as in Sun and Moon but not yet checked.
- **Ultra Moon** has not been played: it is read as Ultra Sun.
- **What happens between the lines of a talk is described only in places**: at the old bridge, in
  Kiawe's and Acerola's trials, at Aether Paradise and from there to Ultra Megalopolis and back, and
  from the Pokémon League to the credits, and from the first bosses of Team Rocket's Castle to the end
  of Episode RR.
  In Ultra Moon some of these are told from Ultra Sun's pictures, and may not fit it everywhere.
- **The Ultra Warp Ride** says nothing of the wormholes ahead or of how you are steering, which is
  done by tilting. The ride cannot be failed: leave it alone and it ends in some world. In the story
  you may land in the wrong one: interact with its warp hole to go back, and ask to set off again.
  One player who never steered reached Ultra Megalopolis on the third try.
- Everything listed for Sun and Moon above applies too.
