# pa3ds

A screen reader accessibility layer for 3DS Pokémon games running in the
[Azahar](https://azahar-emu.org/) emulator.

pa3ds reads the game's memory while you play and sends what it finds to your screen reader
through [Prism](https://github.com/ethindp/prism): NVDA, another screen reader Prism supports, or
SAPI. The game's words are read from the game itself, in your game's language, and pa3ds's own
words, for what the game never says, are in your language too. pa3ds never presses a button for
you. The one exception is touch mode, where it taps the touch-screen button it has just named,
and only when you press its tap key.

Inspired by [pokemon-access](https://github.com/nuive/pokemon-access), which does the same job for
the Game Boy games. Nothing here is taken from its code.

**Status: pre-alpha.** pa3ds is one program, `pa3ds.exe`, with nothing to install.

## The manual

- This page: the games, what pa3ds says, setting it up, and updating.
- [Keys](manual/keys.md): pa3ds's keys, the map's list, touch mode, finding the way, and naming
  things.
- [Pokémon-Amie and Pokémon Refresh](manual/amie.md): petting, high fives, Poké Puffs and Poké
  Beans, cleaning and healing in Refresh, and the keys of Amie and its three games.
- [Settings](manual/settings.md): every setting, the Azahar settings pa3ds changes, and your files.
- [Languages](manual/languages.md): the language pa3ds speaks, and translating it.
- [Known issues](manual/known-issues.md): what pa3ds gets wrong or leaves out for now.

## Games

- **Omega Ruby and Alpha Sapphire**: the most complete.
- **X and Y**: most of what Omega Ruby has, with some screens still silent.
- **Sun and Moon**: dialogue, menus and screens, the name entry keyboard, battles, Poké Marts,
  boutiques, the PC Box, and the map's doors, signs, people and items, with pathfinding.
  Trainers, signs, the things you can check and many buildings' doors are called by the game's
  own words.
- **Ultra Sun and Ultra Moon**: read as Sun and Moon are, and played so far through the story to the
  credits and through Episode RR after them. The warp tiles, coloured tiles, spin tiles and Meowth
  statues of its castle are listed and led through ([the list](manual/keys.md#the-maps-list)).

## What it says

- **Dialogue**, a page at a time, with who is speaking where pa3ds knows.
- **Menus**: the item under the cursor, then its details, such as a description or a count.
- **Screen text**: labels, options and questions as they appear and when they change. In
  Pokémon-Amie's games the clock is said each half minute, and a countdown at 10 seconds and
  each of its last 5; at the end, your rank and the stars it earned.
- **Name entry**: the key under the cursor.
- **Battles**: the battle text, how many Pokémon a trainer has as their battle opens, and each
  side's Pokémon with its name, gender, level and HP. Your HP is said exactly, the enemy's as a
  percentage, because a bar is all the game shows. A move's category, power, accuracy and
  description on the move info screen, where the four moves are said by number, and when a move
  is to be forgotten. In Sun and Moon, how well a move works on the Pokémon facing yours, once
  the game shows it on the move's button: "Super effective". In the Bag, a pocket's page as you
  turn to it, then the item. Choosing a move's target, a shiny Pokémon is said so: "Shiny
  Zigzagoon". In X and Y, a thing in the background that some moves break for the item in it,
  "rock in the background", and when it breaks, "rock broken".
- **The PC Box, the party, the Bag and the Pokédex**, the habitat map included. A Pokémon's
  summary says each page as you turn to it, then the button under it if it has one, and as you
  switch Pokémon its name, level and item and only the page you are on. In Check Moves each move
  is said in the words of the page you are on: its type and PP, or its contest kind. The PC Box
  says its mode as Start and Select change it, and each box's name as the box turns, by the name
  you gave it; in Sun and Moon its tab too as X turns it, boxes, held items or Battle Teams,
  each slot of the team, what each Pokémon holds on the held items' tab, and the "Switch Box"
  button below the last row with the view of every box it opens. The Pokédex's first choices say
  the one you move onto, in X and Y each region with its count. Its list says each entry as you
  move onto it, and a jump of a page only where it lands; X and Y's by its number and name, "004
  Fennekin". In search and sort, each field is said with its name, "COLOR ---", "NAME A", and one
  left blank by its name alone, "TYPE". Search by shape says each body shape the game draws as a
  silhouette in pa3ds's words, "Quadruped", "Multi-winged", and SHAPE its chosen one, "SHAPE
  Finned".
- **Boutiques and fitting rooms** in X, Y, Sun and Moon: each category, and each item with its
  colour, its price and whether you are wearing it. In Sun and Moon a fitting room says what you
  have on in a category as you turn to it, "Wearing Water Shoes".
- **A Poké Mart's count**, to buy or to sell, with its price, each time it changes: hold a key and
  every number is said as it passes, each cutting off the last. A jump of a page through the
  Mart's list with left or right says only the item it lands on.
- **Contests and the Pokéblock Kit**: each move with its appeal and jamming, the entrant whose
  portrait you move onto, before their moves, each entrant's place, and your berries and blocks
  with how many you have.
- **The Bag's own sort**: an item picked up with Y, said as you pick it up, and at each step the
  two it would land between.
- **The Y button's menu**: each registered key item with the way that uses it, "up Mach Bike".
- **Where you are**: the place name when you arrive somewhere new.
- **The map**: exits, interactables (signs and the like), people, items, berry spots, obstacles
  and more, each with its direction and distance, and the way to any of them on foot. In the
  Festival Plaza, staff with the facility they run, and guests by what they wear.
- **Stars the game writes**, which screen readers skip, in words: a Festival Plaza facility's
  rating, "Ball Shop 3 stars".
- **The touch screen**: the buttons on the bottom screen where the game needs a touch, which
  touch mode can tap for you: the PokéNav's and PlayNav's apps, the PSS, the AreaNav's places,
  Pokémon-Amie and Super Training, and in Sun and Moon the Rotom Dex, the Festival Plaza, Poké
  Pelago, Pokémon Refresh, the X menu's icons, which you can put in your own order, and the Ride
  Pager, where a ride can be put on the D-pad. A PSS profile's History, a row of icons on the screen, is
  said as how many times each is shown: "History Battle 3 times, Trade once".
- **The X menu's marks**, in Sun, Moon, Ultra Sun and Ultra Moon: "BATTLE VIDEO new" for an icon the
  game has given you and you have not opened yet, and "FESTIVAL PLAZA requests pending" while a
  guest there has a request.
- **Poké Pelago's numbers**, each with what it counts: "Plain Beans 134" as you pick one up, the
  Pokémon and beans you have in the raft hut, and as you fill the crate how many of that bean you
  have put in, how many in all and how long they last, "Plain Beans 10, 10/20, 03:20". Each isle
  you can develop is said as you turn to it, then what it takes, "You need Pokémon 15, Plain Beans
  30". `R` says your beans there, and `C` the isle, with the beans in its crate and how long they
  last ([Poké Pelago's keys](manual/keys.md#poké-pelago)).
- **Pokémon-Amie** ([its own page](manual/amie.md)): the arrow keys move a stylus over your
  Pokémon, saying the part it is on, and touch mode pets that part; beckoning, high fives and
  Poké Puffs; your Pokémon's numbers, and what it is doing, each animation in a sentence of its
  own. In Berry Picker which berry each Pokémon wants, in Head It which Pokémon each ball falls
  at, and in Tile Puzzle where each tile's piece belongs, each game with keys of its own.
- **Pokémon Refresh** ([its section](manual/amie.md#pokémon-refresh)): what is wrong with your
  Pokémon after a battle and each thing as you put it right; the part under the stylus as you
  pet it; the beans by kind and colour; and what your Pokémon is doing.
- **The AreaNav, the Town Map and the Fly map**: each place as the cursor comes onto it, even
  one it glides straight through, then what is there and what it is like, with a tone as the
  cursor moves. Outside Sun and Moon and the Ultra games, the map's list has every place, by
  towns, routes and landmarks, and which way the cursor goes to it. In the AreaNav, the Pokémon
  seen there, as the DexNav says them, and in Trainer's Eye, Berry Trees and Secret Bases the
  area first as you switch to it, then each row without it: each berry with its time since
  planting, each trainer with their card.
- **The DexNav**: the area's Pokémon, which are met on the water or by fishing, and which you
  have caught, searching, and a hidden Pokémon's details.
- **The Poké Finder** in Sun and Moon: which way the camera looks once you stop turning it, its
  compass bearing in degrees and how far up or down, "facing 135 looking down 20", and each
  Pokémon in view, where it is from the crosshair, as it comes into view, moves and leaves:
  "Haunter up left", "Haunter on the crosshair", "Haunter out of view"; and beeps leading to the
  first Pokémon, faster on the crosshair. Its own keys say how many degrees to turn to a Pokémon,
  and start and stop the beeps ([The Poké Finder's keys](manual/keys.md#the-poké-finder)).
  Settings choose words, beeps, both or neither, and degrees or compass directions. In Acerola's
  trial, a photo with the Pokémon on the crosshair starts the battle.
- **Mantine Surf** in Ultra Sun and Ultra Moon: a word for when to push, "trough" to turn back up
  and "lip" to turn back down or jump, "spin" and "land" in the air; a tone that rises as Mantine
  climbs the wave and jumps; each jump's moves and points, your speed, what is in your way, and the
  results. Its own keys say more ([how to surf, and its keys](manual/keys.md#mantine-surf)).
- **The words across the screen in a trial** in Sun, Moon, Ultra Sun and Ultra Moon: "Trial Start"
  as it begins and "Trial Complete!" as you hold up its Z-Crystal, or "Grand Trial Complete!".
- **Sophocles's trial** in Ultra Sun and Ultra Moon: which panels the Charjabug are on and which
  glow orange, as each round starts and after each turn
  ([how it goes](manual/keys.md#sophocless-trial)).
- **The Dowsing Machine**, **soaring** on Latios or Latias, and **Secret Bases**, decorating
  them included, a category of decorations you have none of said empty, and other players'
  bases named as the game names them.
- **Pictures the game never names**: the boy and the girl to choose from as a game begins, and
  the Trainer Passport's photos in Sun and Moon, described in pa3ds's own words.
- **Scenes without words**, described unless the `descriptions` setting is turned off: many in
  Omega Ruby and Alpha Sapphire, the story's in X and Y, down to the sketches behind the credits,
  and in Sun, Moon, Ultra Sun and Ultra Moon every cutscene of the story that plays by itself, the
  Z-Crystal you are given as a trial is completed, and the dances of Kiawe's trial, each pose they
  end in, with, in Sun and Moon, much of what the game shows between two lines of a talk: Meowth
  waking you, the Z-Ring, the island challenge amulet, the visit to Aether Paradise, the Pikachu
  that runs off after each battle of Acerola's trial, the story at Aether Paradise from Lusamine's
  room to the Master Ball Gladion gives you, the altar on Poni Island and all that follows there,
  and the Pokémon League, the festival after it and the pictures behind the credits. Pokémon-Amie's
  Tile Puzzle says which of your Pokémon stand where in each picture it draws, and where the
  picture is set.
- **Footsteps** where Omega Ruby, Alpha Sapphire, X and Y play none, as on streets, floors and in
  caves: the game's own step sound, as loud as the game and Azahar would play it.

pa3ds says only what the game shows. Hidden information such as IVs or the enemy's exact HP is
not read.

## What you need

- Windows.
- Azahar 2127.0 or later, installed or portable. With an older release pa3ds says so as your
  game starts: "This Azahar is version 2126.2. pa3ds needs Azahar 2127.0 or later."
- Your own Pokémon game, dumped from your own 3DS, as a **decrypted** ROM (`.3ds` or `.cci`). An
  encrypted one still plays and is still read, but pa3ds is missing the names it reads from the
  ROM: places, buildings, your rival, and the people and Pokémon on the map. ROMs are not
  distributed here and never will be.
- A screen reader: NVDA, or any other Prism supports. Without one, pa3ds speaks with SAPI.

## Setting up

1. Unpack pa3ds into a folder of its own that you can write to, such as one in Documents, not
   under Program Files: pa3ds keeps its settings beside itself. Before unpacking, open the zip's
   Properties and check Unblock, or Windows SmartScreen stops pa3ds when it starts. Unpack with
   Extract All rather than running `pa3ds.exe` from inside the zip, where the settings you
   change are lost on the next start.
2. Start Azahar once and close it, so that it writes its settings file.
3. With Azahar closed, run `pa3ds.exe`. pa3ds writes its own settings into the `user` folder
   beside it,
   changes the [Azahar settings it needs](manual/settings.md#azahar-settings-pa3ds-needs), and
   says "Azahar settings applied".
4. Start Azahar and your game. pa3ds says "Waiting for the game" until the game is running, then
   "pa3ds ready".

After that, start pa3ds and Azahar in either order. pa3ds closes when Azahar does. To restart
pa3ds, start it again: it takes the running one's place and says "pa3ds restarted".

pa3ds can change Azahar's settings only while Azahar is closed. If it says "close Azahar and start
pa3ds again to apply its settings", do exactly that. If it says "Azahar's settings were not
found", start Azahar once, close it, and start pa3ds again.

With a portable Azahar, one with a `user` folder beside `azahar.exe`, pa3ds finds it on its own
when Azahar is open or pa3ds is in the same folder. Otherwise pa3ds asks the first time for the
folder `azahar.exe` is in. Choose it, and pa3ds remembers it. Cancel instead if Azahar is
installed the usual way.

Started by double-clicking or from a shortcut, pa3ds opens a window, Pokémon Access 3DS, which
is only a menu bar: press Alt for its menus. **Mod** has Settings, Check for updates and Exit,
**Azahar** downloads Azahar's latest portable zip or its installer, and **Help** opens a page of
this manual in your browser, copies a link that always downloads the newest pa3ds, to pass on to
someone, or reports an issue on GitHub. Settings opens the mod settings
([Settings](manual/settings.md)). It hides the window while Azahar is open, so it is not in
Alt+Tab; `hide_window` keeps it in sight. While another window is in front of Azahar, pa3ds says
nothing of the game, but still answers its keys.

## Updating

When pa3ds starts, it checks for a newer version. If there is one, a window asks whether to
update. Yes downloads it, replaces `pa3ds.exe`, the `data` folder, the manual, `CHANGELOG.md` and
the licences, and starts the new pa3ds; your `user` folder is kept. No starts the version you
have, and pa3ds asks again on its next start. Check for updates, in the **Mod** menu of
pa3ds's window, asks the same at any time, or says you have the latest.

What changed in each version is in `CHANGELOG.md` beside `pa3ds.exe`, and on the
[releases page](https://github.com/pa3ds/rust-pokemon-access-3ds/releases).

## When something goes wrong

- **pa3ds says "Waiting for the game" and nothing more while the game runs**: Azahar's RPC server
  is off. Close Azahar, start pa3ds, then start Azahar.
- **pa3ds says "Reader error"**: part of pa3ds failed on that screen. The log has the details,
  and even with no log, pa3ds saves what it was reading and why it failed in
  `%LOCALAPPDATA%\pa3ds\captures`, three files named for the moment it happened, ending
  `_reader-error`: send those with your report.
- **pa3ds has gone quiet or stopped answering its keys**: start pa3ds again.

To report a problem, send `user\logs\pa3ds.log` from the run where it happened, and say what you
were doing. What is already known is in [Known issues](manual/known-issues.md).

## For developers

Building pa3ds, and how this port follows the Python pa3ds:
[BUILDING.md](https://github.com/pa3ds/rust-pokemon-access-3ds/blob/main/BUILDING.md).
