# Changelog

## [1.1.0] - 2027-01-01

### Added

- Spots with ambush encounters are on the map's list, under Pokémon, while the game shows them. In X
  and Y they are shaking grass, shadows and Route 13's dirt mounds. In Sun, Moon and the Ultra games
  they are shaking grass, trees and bushes, shadows, dust and sand clouds, splashes, and the Wimpod
  that run from you. `P` to anything else goes round them.
- On the AreaNav, the Town Map and the Fly map in X, Y, Omega Ruby and Alpha Sapphire, in addition to
  using touch mode to navigate, the places are listed in the normal list mode, grouped by towns,
  routes and landmarks: "Sootopolis City, 2 of 17, 2 west 3 south". The directions indicate how much
  to move the map cursor to select it, and `P` says how far is left as you move.
- The 3 Lumiose City entries on X and Y's map are told apart by the main street of that section:
  North Boulevard, Centrico Plaza, and South Boulevard.
- Places with different wild encounters are properly delineated by pa3ds: "path to Route 111 Desert",
  "stairs up to Frost Cavern 2F", "path to Lush Jungle West". You hear the name each time you walk
  in. Mauville City, Sea Mauville and the hideouts of Team Magma and Team Aqua have names for their
  parts too.
- In Haina Desert, in Sun, Moon and the Ultra games, each way out of a crossroads says how many
  stones are stacked beside it, "path by 2 stones", which is the same navigational aid sighted
  players have in order to reach the Ruins of Abundance.
- `R` says the money you have left in a shop, in the Bag, on the Trainer Card, at a vending machine,
  with someone selling one thing, and as you choose a tip. Where Battle Points or Poké Miles are
  what it takes, `R` says those.
- `R` says a Pokémon's Affection, Fullness and Enjoyment on the page you open Pokémon-Amie from and
  on its Switch screen, without petting first.
- In X's and Y's battles, pa3ds tells you about breakable natural objects in the background, such as
  rocks and Berry trees, that can drop items if certain moves are used during the battle: "rock in
  the background", and when it breaks, "rock broken". `Shift+R` says it again after the enemy's side.
- The Berry field on X's and Y's Route 7 lists each patch by what grows there, "soft soil", "dry
  berry sprout", "berry sprout with weeds", and by its Berry once a tree is ripe.
- Professor Birch's Bag has its name on the map's list on Route 101, where it was "object".
- With `descriptions` on, the old men who give away their O-Powers in Mauville Hills are described.

### Changed

- With `pauses` on, a Pokémon's name, level and HP in battle are said with pauses between them,
  "Blaze♂, L10, 30/30".
- The rooms of the Elite Four and the Champion are described only before you enter the Hall of Fame
  for the first time, as subsequent rematches shorten or remove the animations involved. This fixes a
  bug where descriptions could be narrated even when the rematch has already started.
- In touch mode, the arrows beside Pokémon-Amie's games are "previous game" and "next game".

### Fixed

- Added missing translations for some things that were only in English before.
- pa3ds's sounds follow Azahar's volume and its mute as you change them. Before, they followed only
  once Azahar had been closed.
- A screen's title and instructions are no longer said again after every item, as they were on the
  Secret Base's PC, the AreaNav, the PC Box's marks, X's and Y's Pokédex, and the PC Box's search in
  Sun, Moon and the Ultra games.
- When the game asks a question, pa3ds no longer says "Yes No" before the answer you are on.
- In X, Y, Omega Ruby and Alpha Sapphire, a Pokémon under an Illusion is said as the Pokémon the
  game shows until it wears off.
- Fixed a bug where incorrect HP amounts could be said during battles when a Z-Move's animation
  starts.
- In the summary, a ribbon is said without the Pokémon's nature and characteristic before it, and
  Ultra Sun no longer says a move after the first ribbon.
- HP of one digit is said with its slash, "HP 1/200".
- While soaring, every mirage spot is on the list, where only one of each name was.
- In Sun, Moon and the Ultra games, an item a Pokémon or a broken rock drops leaves the map's list
  as you pick it up.
- In a Secret Base, `P` leads through the open parts of a tent, the Confetti Ball, the Toy PC and the
  Slide, and no longer across the sides of the Stand and the Stairs that the game keeps shut.
- At the Battle Tree, `P` no longer leads round to the back of the PC.
- The way back to a cave's first floor is "stairs" or "passage", where it was "path".

## [1.0.0] - 2026-12-29

At least one game of each pair has now been played with pa3ds from the beginning to past the
credits: Omega Ruby through the Delta Episode and the Battle Maison, X and Y as far as Looker's
story, Sun, and Ultra Sun through Episode RR. There is plenty still to come, such as the whole of
the Pokédex in every game, the town map in Sun, Moon, Ultra Sun and Ultra Moon, the Ultra Warp Ride,
and more of Super Training.

### Added

- The puzzles of Team Rocket's Castle in Ultra Sun and Ultra Moon can be played. The warp tiles,
  the coloured tiles and their button, the spin tiles and the Meowth statues are on the map's list.
  pa3ds says the order the coloured tiles light in, which way each statue faces and which way its
  button turns it. `P` leads through the warp and spin tiles, and keeps you out of a statue's sight.
  The manual's Keys page explains each kind of room.
- The `puzzle_aid` Extra covers the rooms of Meowth statues too: the next thing to do is marked
  "next step" on the map's list.
- With `descriptions` on, much more of Ultra Sun and Ultra Moon is described: Acerola's trial, the
  story from Aether Paradise to Ultra Megalopolis and back, the Pokémon League, the festival and the
  staff roll, and Team Rocket's Castle up to the end of Episode RR.
- With `descriptions` on, the tale Zinnia tells in the Sky Pillar is described in Alpha Sapphire as
  well as Omega Ruby, and the story of AZ in Y as well as X.
- A shiny Pokémon is said so in every battle: on `R`, on `Shift+R` and when you choose a move's
  target, "Shiny Metagross".
- In Poké Pelago, `C` says the Berries in each field of Isle Aplenny, "Field 1: Oran Berry 4, Pecha
  Berry 2", and the Pokémon in each group on Isles Evelup and Avue, "Group 1: Diglett Lv.21".
- In Sun, Moon and the Ultra games, many things on the map that were "object" have names: elevators,
  pedestals, trash cans, ranking boards, shelves, statues, nectar, the signs and boards that show
  only a name, your own house's sign, and what an errand asks you to look at.
- In Ultra Sun and Ultra Moon, the warp holes and the people you meet around them are called by
  name.
- With the `trainer_names` Extra on, trainers in Sun, Moon and the Ultra games who ask whether you
  want to battle, and the last trainer of a place, are said by name too.
- The errand for Mimikium Z in the Ultra games' Thrifty Megamart can be followed: the things there
  are on the map's list, and what happens without a word is described.

### Changed

- Up the ramp of Megalo Tower, `P` says one step of the way, "237 north", as one key held walks all
  of it.
- Sparkles are listed under interactables in Sun, Moon and the Ultra games. What an errand asks you
  to pick up is one of them, and is listed only while it is there.

### Fixed

- In Moon, what happens at the altar on Poni Island and after it is described, as in Sun.
- In Sun, Moon and the Ultra games, `R` and `Shift+R` say the form a Pokémon has changed to in the
  middle of a battle, as by Mega Evolution. The button that Ultra Bursts Necrozma is called "Ultra
  Burst" instead of "UB".
- In Sun, Moon and the Ultra games, `P` ends where you can reach an item ball or a Totem Sticker,
  where it could stop on the wrong side of a table or a floor above. It also finds things up on a
  slope that it said "no path" to, and says "no path" sooner where there is none.
- The three boulders of Mount Lanakila in Ultra Sun and Ultra Moon are no longer said to be
  "immoveable" when you can push them.
- People and things the story keeps out of sight are no longer on the map's list in Sun, Moon and
  the Ultra games. A few might still have been missed, however; the game conceals them from sight
  but leaves them in the room, and nothing says whether something is supposed to be visible
  otherwise.
- In Sun, Moon and the Ultra games, the last message of a battle is no longer said twice.
- In the summary in Sun, Moon and the Ultra games, a move you have just moved is said by itself.
- A description no longer comes twice where two lines begin alike.
- The person who hands out Mystery Gifts in Sun, Moon and the Ultra games is no longer called "Café
  owner", and is now properly called "Delivery person". Café owners and Samson Oak are now called
  what they are instead of "old man" and "man in sunglasses".
- With `credits_names` off, the staff's names shown during the festival at the end of the Ultra
  games are left out too.

## [0.20.0] - 2026-12-24

### Added

- Pokémon Refresh works in touch mode in Sun, Moon, Ultra Sun and Ultra Moon: pet your Pokémon with
  the stylus, feed it Poké Beans, and clean and heal it with the care tools. pa3ds says what is
  wrong with your Pokémon and each thing as you put it right, the part under the stylus, and each
  Pokémon's Affection, Fullness and Enjoyment. After a battle that leaves a Pokémon dirty or ill,
  touch mode offers "Care". The manual's Pokémon-Amie page has a section on it.
- Mantine Surf in Ultra Sun and Ultra Moon is said as you ride: "lip", "trough", "spin" and "land"
  when it is time to push, each jump's moves and points, your speed, what is in your way, and the
  results. A tone follows Mantine up and down the wave. `K`, `J`, `L`, `I`, `O`, `R` and `C` say
  more during a ride, and `[pa3ds.mantine_surf] feedback` chooses the words, the tone, both or
  neither. How to surf is on the manual's Keys page.
- Sophocles's trial in Ultra Sun and Ultra Moon: pa3ds says which panels the Charjabug are on and
  which glow orange, as each round starts and after each turn, and `R` says it again.
- The X menu's icons in Sun, Moon and the Ultra games can be put in your own order: in touch mode,
  hold `Shift` on an icon and let go on another. Its marks are said too, "BATTLE VIDEO new" and
  "FESTIVAL PLAZA requests pending".
- In the Ride Pager, touch mode puts a ride on one of the arrows of the D-pad. Each ride is said with
  its arrow, "Tauros Charge left", and "unavailable" where you can't call it.
- In Ultra Sun and Ultra Moon, pa3ds says when Rotom's eyes are flashing or Rotom looks sad, and
  touch mode taps the eyes to start the Roto Loto or cheer it up.
- `R` and `Shift+R` in a battle say the form each Pokémon is drawn in, "Alola Form Raichu",
  "Mega Metagross".
- "Trial Start" and "Trial Complete!" are said in Sun, Moon, Ultra Sun and Ultra Moon.
- Kiawe's trial, the Z-Crystal you are given at the end of each trial, and the Ultra Recon Squad and
  the other scenes at the Aether Foundation are described in Ultra Sun and Ultra Moon, with
  `descriptions` on.
- Two new Extras, both off until you turn them on. `trainer_names` says a trainer on the map by
  name, "Youngster Jimmy", in every game. `puzzle_aid` says how to solve Sophocles's trial and how
  to corner the Furfrou in Parfum Palace's garden.
- Stars the game writes are said in words, "Ball Shop 3 stars".
- The sparkles in the Trainers' School's hallway in Ultra Sun and Ultra Moon are on the map's list,
  and the dots on its bulletin board are said with the corner they are in.
- When a screen makes pa3ds say "Reader error", it saves what it was reading, even with no log, in
  `%LOCALAPPDATA%\pa3ds\captures`. Send those files with your report.

### Changed

- A trainer on the map in Sun, Moon and the Ultra games is the kind of trainer they look like,
  "Youngster", as in the other games: the game shows a trainer's own name only once their battle
  starts. The `trainer_names` Extra brings the names back.
- In X and Y, what to do next to corner the Furfrou in Parfum Palace's garden is on the map's list
  only with the `puzzle_aid` Extra on. The four waiting spots are listed as before.

### Fixed

- pa3ds no longer makes Azahar close in the middle of a game, as it could in Sun, Moon, Ultra Sun and
  Ultra Moon.
- In the Chinese Sun, Moon, Ultra Sun and Ultra Moon, Pokémon's names are said.
- In Ultra Sun and Ultra Moon, all 100 Totem Stickers are called so, not Zygarde Cells, and `P`
  leads to each. "Back" and "Raft Hut" are said right in touch mode.
- In Sun, Moon and the Ultra games, the Bag is no longer read out whole as it opens.
- Coming to Poké Pelago, "Poké Bean Effects Last For:" is said with its time, and choosing Pokémon
  for an isle says the isle's group, not your party.
- More people in Sun, Moon and the Ultra games have their own names, such as the swimmers at Hano
  Beach, and can be renamed one at a time.
- In the credits, "LEAD" is said before its own name, not the next one.
- A page of dialogue that repeats a line of the page before is no longer left out.

## [0.19.0] - 2026-12-19

### Added

- Touch mode works in Sun, Moon, Ultra Sun and Ultra Moon: on the map for the Rotom Dex and the
  questions Rotom asks, and in the Festival Plaza, Poké Pelago and Pokémon Refresh. Petting,
  feeding and grooming in Pokémon Refresh do not work yet.
- In Poké Pelago, each number is said with what it counts, "Plain Beans 134", and each isle you can
  develop with what it takes. `R` says your beans, and `C` what is on the isle: the wild Pokémon
  visiting, with their gender and nature, how long the beans last, and how many are in the crate.
- `Shift+P` now solves big boulder puzzles, with Strength and with Machamp Shove. It works out
  which boulders to push and in what order, "8 north, Strength 2 west, 1 north". In Sun and Moon,
  the holes the boulders drop into are listed too.
- In the Pokémon League of Sun, Moon and the Ultra games, the four doors, the platforms that take
  you on and the throne are listed, and `P` leads to them. So is the platform you are asked to
  stand on at the altar on Poni Island.
- With `descriptions` on, every cutscene that plays by itself is described in Sun, Moon, Ultra Sun
  and Ultra Moon. In Sun and Moon, so are the altar on Poni Island and the Pokémon League, up to
  the credits. In X and Y, so are the Hall of Fame, the parade in Lumiose City, AZ's scene and the
  credits.
- Two new settings for the credits: `credits_names` says the staff's names or leaves them out, and
  `credits_song` says the song in X and Y's credits in your language, in all of them, or not at
  all. What is left out is written to a file in `user\credits`.
- In Sun and Moon battles, a move's button says how well it works, "Super effective", once the game
  shows it, and a Z-Move's details say its type and category.
- In Sun and Moon's PC Box, pa3ds says the box or Battle Team you turn to, the tab, the mode you
  change to with Start and Select, a Pokémon's types, what each Pokémon holds on the held items
  tab, and the "Switch Box" button with the view of every box it opens.
- In Sun and Moon's boutiques and fitting rooms, each category is said, and each item with its
  colour, its price and whether you are wearing it. The fitting rooms are also on the map.
- In the Festival Plaza, staff are said with the facility they run, and guests with the hat and top
  they wear.
- In Sun and Moon's Pokédex, an entry's number and name are said first, then its types, its pages
  and whether it is found on the island you move to. Search by shape says each shape.
- The statue on the altar of each island's ruins is named in Sun and Moon.
- In Pokémon-Amie's Berry Picker, `R` says the misses you have left in Unlimited.

### Changed

- pa3ds keeps up with the game better in Sun, Moon and the Ultra games: it takes about a twentieth
  of the time to look through the game's memory, so the PC Box, the Pokédex and other screens are
  said sooner after a key.
- In X, Y, Omega Ruby and Alpha Sapphire, a battle's menus are said as soon as you move on them,
  and "Yes" about half a second after the game asks whether to save.
- The settings window opens in about a second instead of ten, and takes the focus.
- Touch mode taps through the same connection pa3ds reads the game with, so it no longer changes
  Azahar's touch settings.
- pa3ds no longer reads anything from an Azahar older than 2126.2. It still tells you that you need
  2127.0 or later.

### Fixed

- In Sun and Moon, the Bag no longer says the item you have just left, or your money after every
  item, and each Pokémon is said when you choose who to use an item on in battle.
- In a Sun and Moon Poké Mart, the item is no longer cut off by how many you have, each price is
  its own item's, and the count is said each time you change it.
- In Sun and Moon's summary, the name comes first when you turn to another Pokémon, each value
  comes after its label, two types are said with a slash, and swapping two moves no longer says the
  whole page again.
- In Sun and Moon, the game's question is said before the "Yes" that answers it, and a Pokémon's
  maximum HP is no longer said in another kind of digit.
- In Sun and Moon, a move with fewer than 10 PP left says "PP 9/10", not "PP9/10".
- In Sun and Moon, `P` counts steps correctly along a leg, no longer goes a step out and back for
  nothing, finds the way up the ramp in Vast Poni Canyon, and leads part of the way where it said
  "no path", such as from the path into Hau'oli City's Beachfront.
- In the world reached through the altar in Sun and Moon, the altar and the lake are each called by
  the right name.
- In the credits, the names still showing are no longer said again as each new one appears.
- In Omega Ruby, Alpha Sapphire, X and Y, giving an item right after catching a Pokémon no longer
  names the wrong one.

## [0.18.0] - 2026-12-15

### Added

- In Sun and Moon, the Poké Finder has been made accessible. pa3ds says which way the camera looks
  once you stop turning it, "facing 135 looking down 20", and where each Pokémon is from the
  crosshair, "Haunter up left". Beeps also lead you to the first Pokémon: turn toward the ear you
  hear them in, look up or down as they get higher or lower, and take the photo when they speed
  up. In Acerola's trial, a photo with the Pokémon on the crosshair starts the battle. Photos are
  not yet described on the selection screen to choose which one to upload. Each is still just
  called "photobutton" for now until we can figure out a way to dynamically describe them in
  realtime somehow.
- While the Poké Finder's camera is up, `J` and `L` choose a Pokémon, `K` says how many degrees to
  turn to it, `P` starts the beeps, `Alt+P` stops them, and `C` says which way you are looking. A
  new Poké Finder page in the settings chooses between speech, tones, both or neither, and between
  degrees and compass directions.
- The Sharpedo Jet and Mudsdale Gallop now work with pathfinding in Sun and Moon. The rocks in the
  water that Sharpedo breaks are listed under obstacles, and `Shift+P` guides you through them. It
  also guides you over the rough ground that only Mudsdale can cross, as on Route 12. While you
  ride Mudsdale, `P` says "dismount" before anywhere too narrow for it, as it does on Tauros.
- In Sun and Moon, pathfinding goes through the paths that join the parts of Wela Volcano Park,
  and the gaps you crawl through in Po Town, "1 north, through the hedge, 3 east".
- More things are listed or named in Sun and Moon: vending machines, the things to photograph in
  Acerola's trial, items dropped by rocks you break, the teleporters in Lusamine's room and her
  collection while the story uses them, and, once you have the Zygarde Cube, Zygarde Cells and
  Cores.
- With `descriptions` on, more of Sun and Moon is described: the dances in Kiawe's trial, the
  Pikachu that runs off after each battle in Acerola's trial, and the story at Aether Paradise,
  including the scenes that differ in Moon.
- In X and Y, each Gogoat Shuttle stop in Lumiose City is said by its own name, such as "Café
  Soleil Stop".

### Changed

- In Sun and Moon, pathfinding now takes into account that you slide along walls, as the game
  does. `P` finds its way through narrow passages it often missed before, and gives fewer, longer
  steps.
- In Sun and Moon, when you are already in front of a door and within about two steps of it, `P`
  says only which way to face, "Pokémon Center, northwest, then interact".
- The names you give are now shared between the two games of a pair, so a name given in X is said
  in Y too. If you named things before, pa3ds joins your files when it starts, and keeps the old
  ones in a `merged` folder beside them.
- In Sun and Moon, a hole you crawl through is now a "gap" in the list. They were called holes
  before, but this might cause confusion with the holes for boulder puzzles.

### Fixed

- In Moon, pathfinding, the names of people, signs and exits, and scene descriptions now work as
  they do in Sun. Before, pa3ds could not read them properly, because the ROMs stored their maps
  and data in slightly different places.
- In Sun and Moon, `P` no longer says "no path" to almost everything from some spots, such as on
  Routes 8 and 12, and leads to the item in Wela Volcano Park that it stopped on the cliff above.
- In Sun and Moon, the Pokémon Centers on Mount Hokulani and Mount Lanakila, and the PC at Paniola
  Ranch, are named.
- In Sun and Moon, naming a townsperson offers "Only this one", so that everyone who looks like
  them no longer has to share the name.
- In Sun and Moon battles, HP is said before a Z-Move starts, an opponent called "???" has its HP
  said, and the party list says a Pokémon's name before its level.

## [0.17.0] - 2026-12-11

### Added

- In Sun and Moon, `P` pathfinds in 8 directions (4 cardinal + 4 ordinal), as these games allow
  diagonal movement, and characters move freely instead of being aligned to grids. The player's
  collision box is taken into account during pathfinding to hopefully make it more accurate,
  especially on narrower paths or while using Poké Rides.
- Pathfinding now runs on its own thread by default so that pa3ds can continue responding to
  dialog text, menus and other keypresses even while searching. If pathfinding takes longer than
  about half a second, a two-tone sequence is played regularly to let you know it is still
  working on it in the background. In addition, to prevent pa3ds from stalling and constantly
  retrying pathfinding, the mod gives up after 10 seconds if it still hasn't found a way by then.
- In Sun and Moon, `P` should now guide you to doors and other exits more precisely. If an exit
  requires player interaction instead of being something you can just walk through, it should
  inform you accordingly.
- In Sun and Moon, certain exits or barriers, like the fences in the Trainers' School, the gates
  in Hau'oli City, and the tunnels in Verdant Cavern now work correctly with pathfinding. pa3ds
  says "Through the fence", "Through the tunnel", or "Through the object", which indicates that
  the object needs to be interacted with in order to move you to the other side. The mod also
  tries to bypass unpassable gates or fences, like the ones with wet paint in Hau'oli City before
  the first trial's completion.
- Some of Sun and Moon's Poké Rides, namely the Tauros Charge and Lapras Paddle, have been made
  accessible. Obstacles like the sturdy rocks and rippling water are listed and guided through
  properly. The boulders requiring Machamp Shove are listed, but not guided through yet.
- In Sun and Moon, areas that are split into parts (like Route 1, Hau'oli City and Brooklet Hill)
  are now named, and objects/NPCs from different parts should no longer clutter up the
  pathfinding list.
- More objects have been named in Sun and Moon, such as beds, fishing spots, the dens and tunnels
  in Verdant Cavern, and the sprays of water in Lana's trial.
- A few items in X and Y, such as the item ball under the slope in Snowbelle City, the Frost
  Breath TM and a hidden item in Frost Cavern, and some others now work correctly with
  pathfinding. The mod can now guide you through the slopes, diagonal slides on ice, and riding
  Skiddo across ledges in Route 12.
- With `pauses` on, the two ways to something are paused between: "4 east, 1 north".

### Changed

- Diagonals are said as one word, "northeast", and a thing a corner away is said by the corner,
  "hidden item, 1 northwest".
- `P` says "dismount" where it said "get off", as on Rhyhorn and Mamoswine.

### Fixed

- Fixed a few issues with pathfinding through waterfalls. The mod now takes into account that
  you need the Waterfall move from either side of the obstacle, instead of just one side.
- The Poké Finder's tutorial says to press R, so the story goes on past it with buttons alone.
- In X and Y, `P` knows you are surfing, not on the bike, while you are on the water. With the
  National Pokédex, the Pokédex says its fourth region.
- Switching to another game after X or Y without restarting pa3ds no longer leaves its ways
  turned as the last place's camera was.
- Azahar 2127, whose title has no ".0", is no longer said to be too old.

## [0.16.0] - 2026-12-03

### Added

- In Sun and Moon, the Bag says the item under the cursor and the pocket as you turn to it, a TM's
  type and category beside their labels, and the Bag's own sort with `Y`, as in the other games.
- In a Sun and Moon battle, the action menu is said as you move on it, each move says its type
  and category, and the Bag says its pockets, "Empty" for an empty one, the item you choose and
  the party plate you choose it for, "Nyah Lv. 8 1/25".
- In Sun and Moon, a summary's move rows say each move's type, turning back to the stats page
  says the stats again, and the memo page says the Pokémon you turned to.
- In Sun and Moon, the PC Box says each slot's Pokémon, then its details, each value after its
  label. Box Search says each list's choice under the cursor, and the Pokédex says its entry as
  soon as the cursor lands on it.
- In Sun and Moon, whoever you talk to with `A` is named, and the Rotom Dex's lines are said as
  Rotom's.
- In Sun and Moon, the map names signs, boards and fishing spots, and says heights as in the other
  games. The professor's lab lists its two floors apart.
- With `descriptions` on, Kukui's call, Meowth waking you, the Z-Ring and the amulet are described
  in Sun, and Sun's descriptions come in every language pa3ds speaks.
- The nickname keyboard is read, and a name entry's digits are said at once.
- An option on the Help menu copies a link that always downloads the newest pa3ds.
- pa3ds now requires Azahar 2127.0 or later, especially for Sun, Moon, Ultra Sun and Ultra Moon,
  and tells you when yours is older. It still runs on older versions for now, but may crash the
  emulator in some cases.

### Changed

- In Sun and Moon, scene spots are no longer listed, and `P` no longer leads to them or round
  them.
- `P` finds no new way while the game holds you in a scene, a talk or a menu, so a way is not
  said again at every step a script walks you; it is found once you are free to walk.
- In Sun and Moon, pa3ds reads each screen as the game itself reaches it, so menus, lists and
  battles are said sooner after a key, and more reliably.

### Fixed

- A key held by the screen reader no longer stops pa3ds's keys from working.
- Hopefully fixed a few cases of partial, "torn" words being said while the game rewrites them,
  and other cases of things being said in a garbled way.
- In Ultra Sun, symbols for a 3DS button such as A, B, X or Y are said as the button's name.
- The number of Pokémon the opponent has in a trainer battle is counted correctly.
- A navigation key pressed while an area is still loading, or while pathfinding is running, is no
  longer dropped.
- While pa3ds waits for a game to start, it says why. pa3ds now attaches correctly to an emulator
  with other background processes running, so linking a real 3DS console to Azahar works with it
  again.

### Known issues

- In Sun and Moon, leaving a summary says the whole party again.
- In Sun and Moon, choosing a Pokémon in the party can say its held item after the question, as
  in "What would you like to do with Puka?, Magnet".
- In Sun and Moon, the save screen's clock can be said without its colon, "1012" for 10:12.
- Touch mode is not yet implemented for Sun, Moon, Ultra Sun and Ultra Moon, so Ultra Sun can only
  be played up to Hau’oli City: the Poké Finder tutorial needs the touchscreen.

## [0.15.0] - 2026-11-28

### Added

- Ultra Sun and Ultra Moon are read as Sun and Moon are. So far they are checked in the opening,
  up to your first Pokémon on Route 1 and its Pokémon Center: dialogue with who is speaking,
  choices, menus, the Bag, the party, the summary, a wild battle and Hau's, a Poké Mart's buy
  list, and the map's doors, things and people, with pathfinding. With `descriptions` on, the
  opening cutscene is described.
- In Sun and Moon, pa3ds reads your game's language from your save, as in the other games:
  `language` no longer needs setting.
- In Sun and Moon, a Poké Mart's buy list says the item under the cursor with its price, how many
  you have and its description. The PC Box says each slot as the cursor comes to it, "row 1,
  column 6, Slowpoke", then the Pokémon's summary. The Pokédex's list says each entry where the
  cursor lands, an entry's page as it opens, and the counts as caught and seen.
- In Sun and Moon, a summary says the Pokémon's types and its stats by name, each value after its
  label, and a level-up's stats are read whole, the gains and then the totals.
- In Sun and Moon, how many Pokémon a trainer has is said as their battle opens, as
  `trainer_party` does in the other games.
- In Sun and Moon, the map lists each "scene spot", a place the game starts a scene when you walk
  onto it, usually where the story goes next. `P` leads you there and walks round every other
  scene spot on the way, unless the only way crosses one. `P` also jumps down ledges, a Pokémon
  Center's PC is listed as "PC", Festival Plaza is named as the X menu names it, and
  `hidden_items = "all"` lists hidden items.
- With `descriptions` on, the rescue on Mahalo Trail's bridge is described in Sun.
- Touch mode works in the PSS: its screens on the map, a profile and its icon choice, the screen
  asking whether to register someone as a friend, and the question after a trade or battle
  whether to do something else. A button the game shows greyed out is said with "unavailable"
  after it.
- On the PSS's O-Power list, or with its Active panel up, `R` says the energy and its regen rate,
  "energy 5 of 10, regen rate 4", then each power running with its level and time left, from
  each page of the panel.
- A PSS profile says each row's value after its label, "Location 1: United States", and its
  History as how many times each icon is shown: "History Battle 3 times, Trade once".
- In a trade with another player, each slot is said with its Pokémon. `R` says the Pokémon you
  offered, and `Shift+R` the one they offered.
- Choosing your team before a battle with another player, `Shift+R` says the team they chose and
  `C` the time left, with a tick each second under `ticks`. The Battle Box and party you choose
  from are said one by one, each Pokémon's name, gender and level. Touch mode works there too.
- In a battle with another player, `C` says the Command Time and `Shift+C` the Battle Time, or "no
  timer". Command Time ticks under `ticks`.
- In Pokémon-Amie's Berry Picker, Head It and Tile Puzzle, `C` says the time left.
- In the PC Box, the box's name above the slots and the "change box" button below them are said
  as the cursor comes to them, even when it only passes them.

### Changed

- `R` says what is yours, `Shift+R` what is the other side's, and `C` the clock on a screen that
  has one. In a Super Training regimen, `C` now says the time left and `Shift+C` where your
  Pokémon stands. Head It's `R` no longer says the time: `C` does.
- On the map, the words on the bottom screen's buttons are no longer read as they appear: touch
  mode says each button as you come to it. A question, a description or a count is still read.
- A clock's ticks, a trainer's Pokémon counted as beeps and the turns of a way up are a brighter
  tone, easier to hear.

### Fixed

- In X and Y, `P` reaches Route 5's TM01 along the grind rail with a bend, and props nobody
  answers at, as on the tables in Café Soleil, are no longer listed.
- Someone the game keeps in the map's corner before their scene, as Shabboneau Castle's
  caretaker, is no longer listed.
- X's Pokédex says each region with its count as you move onto it, and Omega Ruby's says its
  first choice as soon as it shows.
- In Sun and Moon, `P` leads you to people the game talks to you from a step away or across a
  counter, such as Sophocles in Festival Plaza's doorway and its lottery clerk.
- In Sun and Moon, a ball you pick up, and someone who walks away during a scene, leave the list.
- In Sun and Moon, the compass no longer starts at north before it has read the camera, which
  could send `P`'s first way wrong.

## [0.14.0] - 2026-11-21

### Added

- Menus are said the moment their cursor moves: the X menu, the options, the party, the name
  entry's keyboard, the PC's menus, the move screens, the title menu and the starter's Poké
  Balls. An option's value is said as you turn it.
- The Bag says a pocket as you turn to it, before its item, and an item picked up with Y as you
  pick it up. In battle, the Bag says each page as you turn to it, then the item.
- Choosing a move's target in a horde, a shiny Pokémon is said so: "Shiny Zigzagoon".
- A Pokémon's summary says each page as you turn to it, then the button under it if it has one,
  and as you switch Pokémon their name, level and item and only the page you are on. In Check
  Moves each move is said in the words of the page you are on.
- The PC Box says each slot as soon as the pointer sets off, and each box's name as the box turns,
  by the name you gave it.
- A Poké Mart's count, to buy or to sell, is said with its price each time it changes, and a jump
  of a page through its list says only the item it lands on.
- In contests, the entrant whose portrait you move onto is said before their moves, and R and
  Shift+R say each entrant's place as the game keeps it.
- The AreaNav, the Town Map and the Fly map, X and Y's too, say each place as the cursor comes
  onto it, even one it glides through, with a tone as the cursor moves. In Trainer's Eye, Berry
  Trees and Secret Bases the area is said first as you switch to it, then each row: each berry
  with its time since planting, each trainer with their card.
- The Pokédex's list says each entry as you move onto it; X and Y's by its number and name, "004
  Fennekin". Search and sort says each field with its name, "COLOR ---", and search by shape
  says each body shape in words, "Quadruped".
- The Move Reminder says each move's details as you move onto it: its description, category,
  power and accuracy, or its appeal and jamming.
- The Secret Base PC says a category of decorations you have none of empty.

### Fixed

- In X and Y, types, move categories and language tabs are said, where a type was said as
  nothing.
- X's Town Map in touch mode names its places, where it named them as party slots.
- X's fitting room no longer reads its whole screen as it opens, and says "Do you want to quit
  without changing clothes?" when you leave it with B.
- Back from forgetting a move, the Bag or the Move Reminder is no longer read whole between the
  game's messages.
- The Pokéblock Case no longer says a Pokémon's moves and the block given again when you come back
  from the Blender, and says a second block given to the same Pokémon.
- TEXT SPEED's description is no longer said again each time you change the speed.
- An item's menu over the battle Bag's list no longer reads the list whole.
- Carrying a Pokémon in the PC Box, the slot it is over says who is in it, in a box with the same
  name as another too.
- A list such as YES and NO, the party's actions or the Bag's USE is said as it opens, without
  the second or so it waited before, and pa3ds no longer falls silent for a second as you start
  moving through a menu just opened.
- A settings file pa3ds cannot add to safely is left as it was, where pa3ds could write one that
  made the next start go back to every default.

### Known issues

- Games translated by fans, such as the Chinese Omega Ruby, are supported where possible, but not
  as fully as the official games: pa3ds may say less there, or now and then the wrong thing.
- The Pokédex's type picker is read whole as it opens, and which of the Central, Coastal and
  Mountain Pokédexes Start and Select turn to is not said.
- Switching two Pokémon in your party can now and then say only part of a Pokémon's line, such
  as "L51" alone.
- Turning to the Battle Box can say "BATTLE BOX" twice, and "Choose a mark." is said again each
  time you move between CONFIRM and CANCEL on the marks screen.

## [0.13.0] - 2026-11-14

### Added

- Southern Island is described in Omega Ruby and Alpha Sapphire: Latias or Latios flying in on
  Route 118, the flight to the island, the Pokémon waiting there, Team Magma or Team Aqua coming
  for its Mega Stone, the Mega Bracelet on your wrist, and the way back.
- Berry spots say what grows in them: "soft soil" with nothing planted, then "planted berry",
  "berry sprout", "growing berry tree" and "berry tree in bloom", with "dry" in front while the
  soil needs water, and a tree ready to pick by its Berry, "harvestable Nanab Berry tree".
- Water and waterfalls are listed under obstacles. `P` to water walks you to the nearest of its
  shore you can reach, facing it, where A starts Surf.
- While soaring, the mirage spots list the storm clouds where Tornadus, Thundurus and Landorus
  are met, and the dimensional rift where Dialga, Palkia and Giratina are.
- In X and Y, the Furfrou chase in Parfum Palace's garden lists the maze's four waiting spots,
  the next step to take and a "keep off" line, and `P` leads you through it.
- Your house and Professor Birch's in Littleroot Town are named by their signs, Slateport's and
  Lilycove's harbours by their plates on the quay, and Fortree City's houses up its trees
  "tree house".

### Changed

- `Shift+P` rides a bike over a bumpy slope, onto a rail or up a slope only where no way without
  one goes.
- In Lilycove City only the way into the hideout of your own story is listed.

### Fixed

- A Pokémon the story puts on the map, as Latios on Southern Island, is named instead of
  "person", and so is its cry's speaker.
- Seafloor Cavern's way back out from under Route 128, and the Trick House's way out of its end
  room, are listed.
- People the game has hidden, as round Aarune in the Secret Base Guild, are no longer listed, and
  nobody is listed in your own place.
- A key pressed the moment you arrive somewhere waits for the place to be set up, so it never
  counts anybody the game is about to hide.
- A way that cannot reach its goal ends as near to it as it can get.
- The rings where legendary Pokémon wait are "mysterious ring", and the TV in Littleroot's houses
  "TV".
- In the DexNav, a hidden Pokémon is said caught only when it is, and Potential's red mark is no
  longer read as "3 stars/!".
- The Pokédex's labels wait for their values, an Egg's summary says no moves, the Box says its
  short lines as it releases a Pokémon, and the name entry's Shift key is said "shift".
- `R` in a battle before its sides are drawn says so, rather than "no battle".
- A line of dialogue left on screen by a scroll is said as its own page's.
- Something changing on screen that no cursor has been over no longer cuts speech off.

### Known issues

- Your house and Professor Birch's in Littleroot Town are still "door" in French.
- Opening the Box the first time after starting Azahar may say "Normal Pokérus Paralysis" before
  the first Pokémon.

## [0.12.0] - 2026-11-11

### Added

- Pokémon-Amie has a page of its own in the manual. The arrow keys move a stylus over your
  Pokémon, saying the part it comes onto by what it is on that Pokémon, "Pikachu's cheeks", and
  `Ctrl` and an arrow jump it to the next part. Choose the stylus in touch mode to pet that part:
  `U` rubs it for about a second, and holding `Shift` rubs for as long as you hold it. Touch mode
  also offers to beckon your Pokémon, and to bring a Pokémon too big for the bottom screen down.
- In Pokémon-Amie, high fives: hold `Shift` off your Pokémon until it holds up its hand, then
  `Ctrl` and an arrow jump the stylus to it. Poké Puffs are said by their kind, a visiting
  Pokémon by its name, "visiting Sceptile", and the Switch screen's buttons by the Pokémon on
  them. `R` says your Pokémon's Affection, Fullness and Enjoyment.
- The `descriptions` setting under `[pa3ds.amie]` says what your Pokémon is seen doing in Amie,
  and each of its animations as it plays, in a sentence of that Pokémon's own. `fidgets` adds its
  small movements. Both are off as pa3ds ships.
- Super Training's page: touch mode offers the training bag beside your Pokémon, and a tap makes
  it hit the bag, each hit heard. pa3ds says when a bag is finished, "Ralts finished Core
  Training", and when your Pokémon is resting. `R` says how much of each base stat it has trained
  and the kind of shot it fires; the `base_stats` Extra says the points.
- Super Training's regimens: touch mode offers each goal, numbered from the left when several are
  up, and a Balloon Bot's barrier. `U` shoots at it wherever it has moved, and holding `Shift`
  charges a shot. The Bot's shots are heard as one is fired and when to block or dodge, set by
  `shot_cue`, `block_cue` and `block_lead`, and "blocked" is said when you stop one. `C` says
  where your Pokémon stands, and `R` the score, the time left and the energy meter.
- As a trainer's battle opens, pa3ds says how many Pokémon they have, "2 Pokémon", in Omega Ruby,
  Alpha Sapphire, X and Y. `trainer_party` makes it a beep for each, or turns it off.
- `Y` says again the last thing pa3ds said.
- The PC Box says its mode as Start and Select change it.
- The Y button's menu says each registered key item with the way that uses it, "up Mach Bike".
- Sorting the Bag with Y says the item you carry and the two it would land between.
- In X and Y, Snowbelle Gym's four switches are listed by colour, and `P` goes round the gaps in
  its floors as the switches turn them. The way from the Pokémon League's entrance into its hall
  is listed, and the Radiant Chamber's platform up to the Champion as an elevator.
- In X and Y, the Elite Four's and the Champion's chambers are described.
- Lumiose City's exits say where they go where the game puts no sign up: its alleys by their
  plaza, "Rouge Plaza", and the doors the game never names by what is behind them, "back alley".
- In Sun and Moon, trainers are named by their class and name, "Youngster Jimmy", signs by their
  first line, the things you can check by the first thing they say, and many buildings' doors by
  the building. The story's people and the townspeople are named by pa3ds, by how they look.

### Changed

- Scenes without words are described as pa3ds ships: `descriptions` under `[pa3ds.ui]` is on in a
  new settings file. If yours says `false`, set it to `true` to hear them.
- Each feedback sound plays on a voice of its own, so a cue no longer cuts off the sound before it.
- A screen's own keys answer with `Shift` held, as `R` and `C` do in a regimen while you charge.

### Fixed

- In Victory Road, `P` no longer walks onto the jumping stones or the launches from the pit's
  floor.
- A big boulder says only the ways you can push it, from the sides you can get to.
- `P` walks you across a building's mat going north where that is the way, as in the Elite Four's
  rooms.
- A name is said before the picture built left of it: the Move Reminder's "Sky Attack Flying",
  the Bag's "erza Skarmory".
- A count the game draws under its word is said with it, as Head It's total and Berry Picker's
  berries are, and Head It's numbers are said without the zeros the game pads them with.
- Touch mode taps a picture in the middle of what it draws, so Super Training's hanging bag is
  hit.
- In Simplified Chinese, names and trainer classes are the Chinese games' own.

### Known issues

- To use Pokémon-Amie fully, update Azahar to 2126.2 or newer. Azahar 2126.1 runs Amie without
  crashing, but pa3ds cannot read which parts of your Pokémon you can pet: the stylus says no
  parts, and a pet goes where the stylus is rather than to a part.
- Super Training is still being worked on. So far only the tutorials, Core Training, the six
  Level 1 regimens and one Level 2 regimen, Graveler's for Defense, have been checked working.
- The names of your Pokémon's parts in Amie, and the descriptions of its animations, have not
  been checked by a sighted player yet. In every language but English they are a machine's
  translation.
- In X and Y, only Snowbelle Gym's pink switch has been tried, and `P` onto the Radiant Chamber's
  platform has not been tried in the game yet. The manual's Known issues page has the rest.

## [0.11.0] - 2026-11-05

### Added

- In Head It, `R` says the score, the combo and the time or the misses left: "819, 98-HIT COMBO,
  Time Left: 23". With the `head_it_score` setting on, the score, the combo and each MISS! are
  said as they come instead, the score and the combo once while they keep counting up.
- `feedback_style` is now two settings, `berry_picker_style` and `head_it_style`, and pa3ds
  carries your choice to each. `head_it_style` can also be `"none"`, for the cue alone with
  `head_it_cue`.
- Route 111's fossils are listed under items, by their names in the game: Root Fossil to the west,
  Claw Fossil to the east.

### Changed

- Head It's cue is timed by each ball itself, and sounds at the moment that heads it at its sweet
  spot, so taps by the cue score far more. Two balls due together are cued in the order they
  come.
- pa3ds takes out of `user\config.toml` the settings it no longer has, and out of
  `user\keys.toml` the keys bound to something it no longer does, and keeps both files' tables in
  order with `[azahar]` last. A name in `[azahar]` that Azahar has no setting for is taken out.
- The field's things are listed about a second sooner after a place loads, and in a Secret Base
  within two seconds.

### Fixed

- Head It no longer falls behind the balls in long rounds: the score, the combo and each MISS!
  are left unsaid while balls fall, so the names keep up. The game plays its own sound for a miss.
- In the mod settings, `head_it_lead` is a box of seconds. It showed as a checkbox, and applying
  any change set it back to 0.4.
- In X, Pokémon-Amie's stars are said on the results and the difficulty buttons: "Hard 4 stars".
- Clerks behind a counter are listed: Lavaridge's herbalist, the Lilycove Department Store's
  receptionists, Devon's fossil scientist and the Secret Base Guild's two shops.
- In a Secret Base, `P` walks across Stands, Stairs, Tall Grass, Solid Boards and Pitfall Mats,
  and through a Breakable Door between its ends.
- Round Prism Tower, `P` into a street off Centrico Plaza takes you onto the street, where it used
  to leave you a step short, saying a direction that walked into a wall.

## [0.10.0] - 2026-11-03

### Added

- Pokémon-Amie's Head It: pa3ds says which Pokémon each ball of yarn falls at, "Ralts", and touch
  mode offers each Pokémon to tap while the round runs. Each round starts by saying its three
  Pokémon left to right, and `8`, `9` and `0` tap the left, middle and right one.
- Head It's cue: with the `head_it_cue` setting on, the game's "!" sound plays as the moment to
  tap comes, in the ear on that Pokémon's side. `head_it_lead` sets how early it sounds, and at
  each round's results pa3ds says its estimate of your lead.
- The `feedback_style` setting: Berry Picker and Head It can say a Pokémon by its own cry, from its
  place in the lineup, or by its name and its cry. Cries of two Pokémon play over each other.
- In Pokémon-Amie, the tap key strokes your Pokémon across its head, or its body when its head
  hardly shows, wherever it stands. This needs Azahar 2126.2 or newer.
- The Acro Bike: the bike category lists each end of a rail on Route 119 and in the Safari Zone.
  `P` says a ride along a rail, "Acro Bike 9 east", a hop across its bars, "hop 3 south", and a
  bunny hop up or down a bumpy slope, "bunny hop 2 north".
- Parts of a place: the Safari Zone's quarters and the parts of Routes 119, 120 and 123 are named
  as you walk into them and in exits and steps of the way. The ways into the next part are listed
  as one exit. The Safari Zone's list holds all four quarters, and `P` leads you from one to the
  next. Of two ways as short, `P` takes the one through fewer parts.
- Where only `Shift+P` reaches the chosen thing, `P` now says every move and bike the way needs,
  and anyone standing in it: "then can't continue, requires Acro Bike and Surf, Team Magma Grunt in
  the way".
- In X and Y, the Team Flare Secret HQ's lift in Geosenge Town: its panel is listed as "elevator",
  and the exits list the one way out its door leads to. The machine in the HQ's deepest room is
  listed too.
- In X and Y, with `descriptions` on, the ultimate weapon rising, Xerneas or Yveltal waking, and
  the weapon firing its last after Lysandre's battle are described.

### Changed

- Shift drags in touch mode as a key like any other: `"shift" = "drag"` under
  `[pa3ds.navigation.touch]`. Change it to another key and that key drags instead of Shift.

### Fixed

- A modifier key held while you switched away from Azahar no longer stays held when you come back.
- A volume setting below 0 plays at its default, for all four volumes.
- On a way over a bridge and back under it, `P` says Surf only on the water.
- `P` rides only the bike you are on, and no longer takes Route 119's north bridge as a drop.
- Riding a Pokémon on Routes 9 and 17, `P` keeps its wider body clear of walls and rocks.
- A touch asked for while the stylus is still down lifts it first.
- Trainer names in a Chinese patch of Omega Ruby and Alpha Sapphire are read correctly.
- After you leave a Pokémon-Amie page, the next page is read straight away, so your Pokémon is no
  longer named as the one before.

## [0.9.0] - 2026-10-31

### Added

- Pokémon-Amie's touch screen: touch mode names its three buttons, Poké Puffs, games and return,
  and the Poké Puffs bar says each puff by its kind. To give one, hold Shift on it, carry it to
  your Pokémon, and let go once you hear it finish eating and cry.
- Drag in Pokémon-Amie: hold Shift on a button, choose where to with `J`, `L`, `I` and `O`, and
  let go of Shift to drop it, with the PC Box's sounds for picking up and putting down. The `drag`
  setting chooses holding or pressing twice, and a key of your own can drag too.
- Pokémon-Amie's games: the clock is said each half minute and in its last seconds, the `ticks`
  setting adds a tone each second, and the results say your rank and the stars it earned.
- Tile Puzzle: each tile is said as a spreadsheet names a cell, and where its piece belongs, "B1,
  goes to D3". The Normal and Hard boards are read, its difficulties say the best stars earned,
  and with `descriptions` on its picture and background are described, Play Again's too.
- Berry Picker: touch mode offers the berries on the tree and each Pokémon wanting one, "Pinap
  Berry for Treecko", said one at a time. Hold Shift on a berry, choose the Pokémon and let go to
  give it. `1` to `7` pick up a berry and `8`, `9` and `0` are the round's three Pokémon. The
  `berry_first` and `one_at_a_time` settings change how it is said.
- When a message on the bottom screen waits for a tap, as Super Training's welcome does, touch
  mode offers "continue".
- The `[pa3ds.touch]` settings `wrap` and `next_row` stop touch mode's keys at the ends and keep
  `J` and `L` in their row. The `feedback_sounds` setting sets the game's sounds for a drag and
  for a key with nothing to do, or says them instead at 0.
- In X and Y, `P` climbs and swings on Coumarine Gym's vines, and the climbing category lists each
  end of a vine.
- In X and Y, Prism Tower's Gym lists its lift and its quiz panels, and with `descriptions` on
  each question's picture is described.
- In X and Y, Laverre Gym's and Anistar Gym's teleporters are listed with where each puts you, and
  `P` leads you through them. Anistar Gym's walkways are said by the compass.
- In X and Y, `P` rides the Poké Ball Factory's conveyor belts, and goes by its switch where a belt
  needs turning round first.
- In X and Y, `P` takes Lysandre Labs' arrow tiles and round pads, the arrows category lists the
  tiles, and AZ's story there is described. X's masked heroes and Lysandre Labs' beds are named.
- In X and Y, `P` crosses Route 17's deep snow on the Mamoswine, as Route 9's spikes on the
  Rhyhorn.
- In X and Y, a gate is said with the place beyond it, "Lumiose Gate to Route 4", and Lysandre Café
  is named.
- Round Prism Tower in Lumiose City the directions turn with the camera, and a street that ends on
  a plaza lists that end as "open ground". A short tone plays each time the way up walks you
  turns.
- In Omega Ruby and Alpha Sapphire, Dewford Gym's switches and conveyor belts are listed, and
  Stern's Shipyard is named.
- Another player's Secret Base is named as the game names it, "Team Tarin's Base".
- Where only `Shift+P` reaches a thing, `P` takes you as far as the spot where a move is needed
  and says which, "then can't continue, requires Surf".

### Changed

- Touch mode works only where the game needs a touch: on the map with the PokéNav Plus, in the
  AreaNav, Pokémon-Amie and Super Training. Elsewhere it says "nothing to touch".
- In touch mode, `I` and `O` go to the nearest button in the row above and below.
- Of ways as short as each other, `P` says first the one with the fewest, longest steps.
- Every message pa3ds says in English is said in each of the other languages too.

### Fixed

- On Route 120's bridges `P` walks you over the deck, and while surfing under one you stay on the
  water.
- A warp across a diagonal street is listed once, and exits side by side into the same place are
  one exit.
- In X, `P` never steps off the side of a ramp, and nowhere climbs a step higher than a stair.
- Touch mode leaves out a list's buttons once the list has gone, and no longer names a button by
  the picture inside it.
- In the PC Box, each key waits half as long before saying the slot.

### Thanks

- [@cat123go](https://github.com/cat123go) translated pa3ds's words into Simplified Chinese: the
  mod window and its settings, and the scene descriptions of Omega Ruby, Alpha Sapphire, X and Y
  (#28). The lines of theirs that read better than ours are in the Chinese this version ships.
- Luyi translated into Simplified Chinese the names pa3ds gives the people and things of Omega Ruby
  and Alpha Sapphire, Mr. Briney's 哈奇 among them.

## [0.8.0] - 2026-10-26

### Added

- Started by double-clicking or from a shortcut, pa3ds opens a window of its own, Pokémon Access
  3DS, which is only a menu bar: press Alt for its menus. **Mod** has Settings, Check for updates
  and Exit, **Azahar** downloads Azahar's portable zip or its installer, and **Help** opens a page
  of the manual or reports an issue. The window hides while Azahar is open; `hide_window` keeps it
  in sight, for OBS to record pa3ds's sounds through it.
- The mod settings: Settings in the **Mod** menu changes every setting, on a tab for each part of
  `config.toml`, each said by a short name and then what it does, in your language.
- The `hidden_items` setting lists the hidden items you have not found yet among the items, as
  "hidden item": `"underwater"` under the sea, where the Dowsing Machine cannot be used, with the
  Scanner under Sea Mauville until you take it; `"all"` everywhere. `P` takes you beside one,
  facing it. It is off unless you turn it on.
- A thing more than two squares' height above or below you says how far: "item ball, 1 north,
  90 below".
- A step of `P`'s way that takes you into another town or route names it: "5 north into Route
  101".
- In X, `P` climbs Cyllage Gym's rock walls and slides down the two you slide down, "slide 5
  south". The climbing category lists the walls' blue spots and ledges.
- In X, `P` grinds Shalour Gym's rails on roller skates, and the spot where Korrina comes out is
  listed as the gym leader's spot.
- In X and Y, `P` climbs the Tower of Mastery's ramp, each stretch of it one step of the way:
  "8 west, up the ramp 22 east".
- X's Dowsing Machine is said as Omega Ruby's is.
- X and Y's title screen and the film it plays are described.
- In X's boutiques the fitting room is listed, and its tabs are said by the game's own words,
  "hat", "top" and the rest.
- Choosing a partner for a Multi Battle in the Battle Maison says each partner's name.
- In the PC Box, a slot says who is in it while you carry a Pokémon. The Battle Box's slots are
  said, and touch mode leaves out the box drawn behind them.
- In Shoal Cave, the way in from Route 125 and the ways out are listed, the entrance room is
  described at high tide, and `P` slides across the ice room's ice.
- The rocks that evolve Eevee are called the ice rock and the moss rock.

### Changed

- Every known problem is on a page of its own in the manual, Known issues.

### Fixed

- The Contest Spectacular Halls' lobbies no longer list ten people who are not there.
- In Omega Ruby and Alpha Sapphire, directions follow the camera where it turns, as on the Battle
  Resort's beach.
- A name a button shows as a picture is said once, not "Torchic Torchic L14".
- Past the League, the Bag and the Battle Maison's screens name your party's Pokémon, and the
  Maison names the Battle Box's.
- The PC Box's summary reads its stats, then its moves, instead of across both.
- The fitting room's card is said once, when it is written, and not again as you move between
  Change and Back; moving onto the AreaNav's Pokémon no longer says the route again.
- During a contest's appeals, `R` and `Shift+R` say the places, not "no battle".
- On Mt. Chimney's summit, `P` goes round and down the path to an item ball far below instead of
  saying it is beside you, and never walks up to a thing from the top of a cliff above it.
- The Mega Stone's sparkle is listed under items.
- Sea Mauville's locked doors are listed as doors, at the water, and diving under Sea Mauville
  lists the way into its sunken control room.

## [0.7.0] - 2026-10-23

### Added

- Omega Ruby's and Alpha Sapphire's intros and title screens are described, with the words they
  show as pictures: "Presented by", "Game Freak", the game's name and "Press Start". A scene you
  skip goes undescribed from there, and a description waits while the emulator is paused.
- More of Omega Ruby and Alpha Sapphire is described: the Sky Pillar, from Zinnia's tale to
  Rayquaza, and the end of the Delta Episode, from Deoxys to home. Playing as a girl, Brendan's
  room next door and the Beautifly over Route 102 are described too.
- In X, `P` crosses a mud pit by its jumping stones, two squares a hop.
- On Route 9 in X and Y, the riding category lists the flat ground where you get on a Rhyhorn.
  `P` walks you to the Rhyhorn, across the spiky ground and off again, "get off 3 north", and on
  it says the rocks to smash, "smash 1 east".
- In X's Glittering Cave, where the camera stays behind you, things are said from the way you
  face, "9 ahead 8 left", and `P` says the turns, "turn left, 5 forward". The cave's lurking
  Pokémon are listed under pokémon, and `P` walks through them.
- The `sort_by_distance` setting: `false` keeps list mode's list in one order as you walk, so
  you can tell by its place which house you have been in.
- Simplified Chinese is complete: the names of things on the map in all four games, and the
  scenes and pictures that were still in English.

### Fixed

- pa3ds finds a portable Azahar on its own when Azahar is open or pa3ds is in its folder, even
  with an older Azahar's settings left in AppData.
- In X, `P` no longer leads through the cliff on Route 8, and keeps the way to Cyllage City
  instead of saying "no path to edge" as you walk.
- The sparkle where a Mega Stone lies in Omega Ruby and Alpha Sapphire is called a Mega Stone.

## [0.6.0] - 2026-10-21

### Added

- The AreaNav is read. Touch mode offers each place on the map by name, and a tap chooses it.
  Left and right say its tabs, Places to Berries. Once a place is named, the Pokémon seen there
  are said a line for each way they are met, those met walking first: "Swablu, Seedot caught",
  "water: Marill". The icons along the top of the PokéNav's AreaNav window are named by the view
  each opens.
- The DexNav says which of the area's Pokémon are met on the water or by fishing: "Magikarp
  fishing caught".
- Footsteps in X and Y where the game plays none, as in Omega Ruby and Alpha Sapphire.
- In X, the map's directions turn with the camera, as in Parfum Palace's garden: north is the way
  up walks you.

### Fixed

- Touch mode offers the DexNav's Pokémon you have not caught again, and more than the magnifier
  while a hidden Pokémon is up.
- Touch mode's taps are no longer dropped for a while after the game restarts, its language is
  read again or pa3ds is started again.
- The AreaNav keeps its buttons in touch mode each time it opens, not only the first, and its
  View Details is said again on coming back to the Trainer's Eye.
- In X, the map finds its streets and the ways between outdoor places, says each step of a street
  by the key that walks it, and names Route 6's rare item ball and shaking grass. The way to a
  thing goes round the people it can.
- The scene after Groudon or Kyogre is described when you knock it out, as when you catch it.

### Known issues

- In the AreaNav's Pokémon Distribution, touch mode names a Pokémon you have caught twice:
  "Surskit Surskit". A later release fixes it.

## [0.5.0] - 2026-10-20

### Added

- Touch mode reads Pokémon-Amie's decorate screen: its arrows, return and exit, each Poké Puff by
  its kind and each Interior Item by name.
- More scenes are described under `descriptions`: May's room before you meet her, the Beautifly
  on Route 102, and the mural in Granite Cave, each version's own, then Steven leaving.

### Fixed

- In X and Y, the Pokémon-Amie page names your Pokémon and its menu offers PLAY, DECORATE and
  SWITCH; the Super Training page names your party, so a tap changes Pokémon, and names its
  training bags, its regimens and its Super Training button.
- While a panel or a Yes and No is up in Super Training, touch mode leaves out the buttons behind
  it that a tap no longer reaches, and the PlayNav's arrows and the X menu's icons while a page
  has the input.
- The PC's menus say only the row the cursor moves to, not the other rows as new.
- X's language select says the language: "Play Pokémon X in English".
- The Bag says "Nothing" at an empty pocket again.
- A TM named for its move's type, as TM29 Psychic is, says its type among its details.
- The Bag no longer stops with a reader error as it opens.

## [0.4.0] - 2026-10-19

### Added

- pa3ds's own words, the names it gives and the scenes it describes are in your game's language:
  German, English, Spanish, French, Italian, Japanese, Korean and Chinese. Omega Ruby, Alpha
  Sapphire, X and Y take it from your save; in Sun and Moon, set `language` under `[pa3ds.ui]`.
  The translations began as a machine's. The Languages page of the manual says how to correct a
  word or translate pa3ds into another language.
- Footsteps where Omega Ruby and Alpha Sapphire play none, as on streets, floors and in caves: the
  game's own step sound, as loud as the game and Azahar would play it.
- `[pa3ds.audio]` sets how loud pa3ds's own sounds are beside the game's: `tones` for the map's
  cursor and touch mode, `footsteps` for the footsteps. 1 is as loud as the game, 0 none. If you
  had turned the tones off, they stay off.
- The battle's move info screen is read: each move's category, power, accuracy and description,
  with the four moves said as "move 1" to "move 4". So is the move to forget after a level up.

### Changed

- The map's signs category is called interactables, in every language.
- The tones follow Azahar's volume slider and its slider in Windows' mixer, as the footsteps do.
- The manual is a short README, with pages for keys, settings and languages in the `manual`
  folder.
- The `data` folder holds only pa3ds's words, the files you translate. The rest is built into
  pa3ds.

### Fixed

- The Bag says only what is new as you move: not the pocket and the item's name again before its
  count and description, not the party's ABLE!, UNABLE! and levels at every TM, and not the whole
  Bag as it comes back from teaching a move. The move to forget no longer reads the Pokémon's
  number, name and stats with every move.
- pa3ds no longer stops while you soar on Latios or Latias.
- On Sharpedo, on Kyogre and under the water, pa3ds no longer says you are on the bike, and says
  where a current that catches you will leave you.
- Battles are said on the Chinese Omega Ruby translated by fans.
- X and Y's Poké Mart says your money, each item's description and how many you are buying.
- The moving truck at the start of Omega Ruby and Alpha Sapphire lists its way out to Littleroot
  Town.
- A comment in `config.toml` or `keys.toml` holding an unusual line break no longer breaks the
  file when pa3ds adds a setting to it.
- The manual names `U` as touch mode's tap key, not Enter.

## [0.3.0] - 2026-10-17

### Added

- While Azahar is open, pa3ds hides its own window, so it is not in Alt+Tab between you and the
  game. When you close Azahar, pa3ds closes too.
- To restart pa3ds, start it again: the new one closes the one running, says "pa3ds restarted",
  and carries on the same log.
- With a portable Azahar, pa3ds asks for the folder `azahar.exe` is in the first time it finds no
  Azahar settings, records it as `azahar_folder` in `user\config.toml`, and changes that Azahar's
  settings in the same start.
- `keys.toml` and `config.toml` gain the keys and settings each new version of pa3ds adds, and
  never lose a line you have. A new key whose default you already use for something else is added
  with a `#` in front of it, and pa3ds says so as it starts.
- If `config.toml` or `keys.toml` has a mistake pa3ds cannot read past, pa3ds says so as it
  starts, with the line the mistake is on, and uses its defaults until you fix it.

## [0.2.1] - 2026-10-17

### Fixed

- `P` finds the way across Santalune Gym's spider web in X and Y, along its diagonal threads, and
  says a step along one as "1 north-east".
- In Santalune Gym, the pole down to the web and the one back up are exits, as are the stairs past
  Viola's tent, and the lobby's statues and photographs are said as statues and photographs.
- The gate behind Viola in Santalune Gym is no longer listed as five nameless people.

## [0.2.0] - 2026-10-17

### Added

- X and Y name what is on their maps the way Omega Ruby and Alpha Sapphire do: their people
  ("Dexio", "Hairdresser"), the Pokémon walking about ("Fletchling"), things like the bedroom's
  Kalos Pokédex awards, Berry trees, sparkles and cones, and what you face and read, a TV, a trash
  can, an elevator, a photo spot, a bed, a Gogoat Shuttle stop.
- X and Y's obstacles: bushes for Cut, cracked boulders and cracked walls for Rock Smash, and big
  boulders for Strength.
- More scenes described with the `descriptions` setting. In Omega Ruby: Wally on Victory Road, the
  Elite Four's bridges as you cross them and their rooms, Steven and the Hall of Fame, the
  credits, May's night on Route 103, and the Delta Episode's opening. In Alpha Sapphire: the Hall
  of Fame, the credits, and the Delta Episode's opening.
- The credits name the Pokémon your own save remembers from each Gym and great battle, by the
  nickname you gave it, or else by its species in the form it had then ("Primal Reversion Groudon").

### Changed

- In your house in X and Y, only the room you are in is listed, with its stairs.
- Sun and Moon's passport photos are described in every language, in English for now.
- The release zip keeps every licence in one `licenses` folder, one file each.

### Fixed

- Doors and door mats facing east, west or south are said as a door or a way out instead of a
  warp.
- Lumiose City's openings onto the next street are said as paths.
- Pokémon walking about in X and Y, like Mom's Rhyhorn, are named instead of said as a person.

## [0.1.0] - 2026-10-16

The first release. pa3ds is a screen reader accessibility layer for 3DS Pokémon games running in the Azahar emulator: it reads the game's own memory while you play and sends what it finds to your screen reader, every word in your game's language. It reads Omega Ruby and Alpha Sapphire most completely, X and Y with some screens still silent, and Sun and Moon's dialogue, menus and screens, name entry, battles and map.
