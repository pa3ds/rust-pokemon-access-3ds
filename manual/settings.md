# Settings

Settings are in `user\config.toml`, written with the defaults on the first start. pa3ds adds the
settings later versions bring, at their defaults, takes out the ones it no longer has, a setting
that moved among them, and keeps its tables in order with `[azahar]` last; it changes no other line
you have. Each setting has a comment in the file saying what it does.

The mod settings change them for you: in pa3ds's window, Settings in the **Mod** menu. It has a tab
for each table below, and Ctrl+Tab and Ctrl+Shift+Tab change the tab from anywhere in it; Tab walks
a tab's settings, each said with what it does after it. A relative volume is in percent there, 100
as loud as the game. OK and Apply write only the settings you changed, and ask whether to restart
pa3ds now for them to take effect; otherwise they take effect the next time pa3ds starts.

| Setting | Default | What it does |
|---|---|---|
| **`[pa3ds]`** | | |
| `keys` | `true` | Answer pa3ds's keys, and rebind Azahar's buttons as `keys.toml` says. |
| `poll_rate` | `60` | How many times a second pa3ds reads the game. 30 for a slower machine. |
| `azahar_folder` | `""` | The folder of a portable Azahar. Empty, pa3ds uses the open Azahar's folder or its own where either is a portable Azahar. pa3ds fills it in when you choose the folder it asks for. |
| `hide_window` | `true` | Hide the window a double-clicked pa3ds opens while Azahar is open, so it is not in Alt+Tab. `false` keeps it in sight, for OBS to record pa3ds's sounds through it. |
| **`[pa3ds.ui]`** | | |
| `pauses` | `false` | Pause between pieces of screen text said together, such as a label and what follows it, between the two ways to something, "4 east, 1 north", and between a Pokémon's name, level and HP in battle, "Blaze♂, L10, 30/30". |
| `interrupt` | `false` | Cut off speech when a menu's cursor moves, and when a Pokémon comes onto the Poké Finder's crosshair, instead of queueing. pa3ds's own keys always cut off speech. |
| `unfocused` | `false` | Keep saying what the game shows while another window is in front. |
| `language` | `""` | The language of pa3ds's own words: `en`, `fr`, `de`, `es`, `it`, `ja`, `ko`, `zh-CN` or `zh-TW`. Empty follows your save. See [Languages](languages.md). |
| `descriptions` | `true` | Describe the scenes the game shows without words, and Tile Puzzle's picture, said as "Narration:". The rooms of the Elite Four and the Champion are described until you are Champion. |
| `trainer_party` | `"text"` | As a trainer's battle opens, after "You are challenged by", how many Pokémon they have, from the balls the game shows: `"text"` says "2 Pokémon", `"beeps"` plays a beep for each, as loud as `tones`, and `"off"` neither. |
| `credits_names` | `true` | Say the staff's names as they go by in a game's credits. With `false`, the pictures behind them are still described. |
| `credits_song` | `"own"` | The words of the song in X and Y's credits, which the game writes in your language with the French under it, and the last lines in seven languages at once: `"own"` says them in your language, `"all"` in every one, and `"off"` not at all. When any of the credits is left unsaid, pa3ds writes all of their words from your own game to a file in `user\credits`, such as `X and Y.txt`, as they start. |
| **`[pa3ds.audio]`** | | How loud pa3ds's own sounds are, beside the game's. Each follows Azahar's volume: 1 as loud as the game, 0.5 half as loud, 1.5 louder, 0 none. |
| `tones` | `1.0` | The short tone as the map's cursor or touch mode moves: higher the further up, panned the further right. Also the tone as the way up walks you turns, and the pair of tones while `P` looks for a way or a key waits on pa3ds. |
| `footsteps` | `1.0` | pa3ds's footsteps, where the game plays none. |
| `ticks` | `0.0` | A short tone at each second of a game's clock, as in Pokémon-Amie's games, the time to choose your team before a battle with another player, and the battle's Command Time. The clock is said each half minute and in its last seconds either way. Off as it ships. |
| `feedback_sounds` | `1.0` | The game's own short sounds for what a key has done: the PC Box's sounds for picking up and putting down a Pokémon, as touch mode picks up a drag and lets go, and the game's error sound for a key with nothing to do, as a berry Berry Picker's round does not have or the stylus at the edge of the screen; Head It's cue; and, in Ultra Sun and Ultra Moon, the sound Rotom makes as it opens a screen, when its eyes begin to flash or it looks sad. At 0, pa3ds says them instead: "holding", "let go on" and what was wrong, and plays no cue; what Rotom's eyes show is said either way. It was called `drag_sounds` before. |
| **`[pa3ds.navigation]`** | | |
| `positions` | `true` | Say where a thing is in the list: "door, 1 of 3". |
| `position_first` | `true` | Say the place in the list before the way to it. `false` says "door, 1 north, 1 of 3". |
| `turn_by_turn` | `true` | Say each turn of the way `P` found as you reach it. `false` says the whole way once. |
| `guide_to_hidden` | `true` | When the DexNav finds a hidden Pokémon, find the way to it as `P` does. |
| `track_boulders` | `false` | Say how far a big boulder has moved from where it started, so you know which you have pushed. Off by default, since the game never shows where a boulder started. |
| `hide_door_signs` | `true` | Leave a sign out of the list when all it says is the name of the door beside it. |
| `sort_by_distance` | `true` | List mode's list nearest first. `false` keeps each thing in one place in the list as you walk, so you can tell by its place which house you have been in. Direction mode is nearest first either way. |
| `search_in_background` | `true` | While `P` looks for a long way, go on reading the game's text, menus and keys, with a pair of tones until it answers. `false` has pa3ds wait in silence, answering no key, until `P` has found the way, which can find it sooner. Either way `P` gives up after 10 seconds: "no path found in time". |
| `show_y` | `false` | `C` and `Shift+C` say how high as well, after x and z, in the game's units: 18 to a square, 50 in Sun and Moon. |
| **`[pa3ds.touch]`** | | Touch mode. These were `touch_wrap`, `touch_next_row` and `drag` under `[pa3ds.navigation]`, and pa3ds carries your values over. |
| `wrap` | `true` | Go from the last button back to the first, and from the bottom row back to the top. `false` stops at the ends, so pressing `O` a few times always ends on the bottom row. |
| `next_row` | `true` | `J` and `L` go on into the next row at a row's end. `false` keeps them in their row, so pressing `L` a few times always ends at its right. |
| `drag` | `"hold"` | How to drag: `"hold"` holds Shift, or a key you bind to drag, while you choose where to and lets go as it comes up; `"toggle"` picks up with one press and lets go with the next. Pokémon-Amie, Pokémon Refresh and the X menu of Sun, Moon, Ultra Sun and Ultra Moon drag. |
| **`[pa3ds.amie]`** | | Pokémon-Amie and its games, and Pokémon Refresh ([Pokémon-Amie and Pokémon Refresh](amie.md)). `berry_picker_style` and `head_it_style` were one `feedback_style` for both games, and pa3ds carries your choice to each. |
| `descriptions` | `false` | Say what your Pokémon is seen doing in Pokémon-Amie or Pokémon Refresh as it starts and stops, "Pikachu is looking around", and each of its animations as it plays, in a sentence of that Pokémon's own. It says when your Pokémon holds up its hand for a high five and when one lands, and what a pet shows: "3 hearts", or "Pikachu didn't like that...". See [Pokémon-Amie](amie.md). |
| `fidgets` | `false` | With `descriptions` on, also say the small movements your Pokémon makes by itself every few seconds. |
| `berry_first` | `true` | Berry Picker says the berry first, in the order you give it: "Pinap Berry for Pikachu". `false` says "Pikachu wants Pinap Berry". |
| `one_at_a_time` | `true` | Berry Picker says one Pokémon wanting a berry at a time, and the next once you have given a berry or the one said has gone. `false` says each as it comes. |
| `berry_picker_style` | `"name"` | How Berry Picker says a Pokémon: `"name"` by its name; `"cry"` by its own cry, from its place in the round's lineup: the first in the left ear, the second in both, the third in the right, wherever it pops up, and the berry alone ("Pinap Berry wanted"); `"both"` its name and its cry. The round's lineup is said by name either way. The cry needs `feedback_sounds` above 0. |
| `head_it_cue` | `false` | Head It plays the game's own "!" sound `head_it_lead` seconds before a ball reaches its Pokémon, as the moment to tap, in the ear on that Pokémon's side, both ears for the middle. It needs `feedback_sounds` above 0. |
| `head_it_lead` | `0.4` | How many seconds before a ball reaches its Pokémon the cue sounds: about how long you take from hearing it to pressing the key. At each round's results pa3ds says its estimate of yours, to put here. Raise it if your taps come too late, lower it if too early. |
| `head_it_style` | `"name"` | How Head It says the Pokémon a ball falls at: `"name"`, `"cry"` (the cry alone) or `"both"`, as in Berry Picker, or `"none"`, nothing, for the cue alone with `head_it_cue`. The round's lineup is said by name either way. |
| `head_it_score` | `false` | Head It says the score, the combo and each MISS! as they come, the score and the combo once while they keep counting up. `false` leaves them to Head It's `R`, which says them whenever you press it. |
| **`[pa3ds.training]`** | | Super Training's regimens. |
| `shot_cue` | `"sound"` | How you hear a Balloon Bot's shot being fired: `"sound"` the game's alert sound, `"speech"` the words "shot coming", or `"off"`. With `feedback_sounds` at 0, `"sound"` is said in words. |
| `block_cue` | `"sound"` | How you hear that it's time to block or dodge: `"sound"` the game's "!" sound, `"speech"` the word "now", or `"off"`. With `feedback_sounds` at 0, `"sound"` is said in words. |
| `block_lead` | `0.6` | How many seconds before a shot arrives `block_cue` comes. A barrier lasts under a second from when you press L, so this less your own reaction time is how early you raise it. |
| **`[pa3ds.finder]`** | | Sun and Moon's Poké Finder. See [The Poké Finder](keys.md#the-poké-finder). |
| `feedback` | `"both"` | What you hear without pressing a key while the Finder's camera is up: `"speech"` which way the camera looks once you stop turning it and where each Pokémon is as it moves; `"tones"` beeps leading to the first Pokémon from the moment the camera is up, faster on the crosshair, as `P` gives them; `"both"`; or `"off"`, nothing. The Finder's keys work with each, and `Alt+P` stops the beeps until `P`. |
| `directions` | `"degrees"` | `"degrees"` says which way the camera looks as a compass bearing, "facing 135 looking down 20", and a Pokémon as degrees to turn, "Gengar 40 left 30 down". `"compass"` says them in compass directions, up or down past 10 degrees: "facing southeast looking down", and the way to face to have the Pokémon on the crosshair, "Gengar south looking down". |
| **`[pa3ds.mantine_surf]`** | | Ultra Sun and Ultra Moon's Mantine Surf. See [Mantine Surf](keys.md#mantine-surf). |
| `feedback` | `"both"` | What you hear without pressing a key during a ride: `"speech"` when to push, "lip", "trough", "spin" and "land", each jump's moves and points as it ends, your speed as it settles, the waves as they get high or low, and what is in your way; `"tones"` the tone that follows Mantine, and the whistles at the lip, the trough and each spin's end; `"both"`; or `"off"`, nothing. The ride's keys work, and its results are said, with each. |
| **`[pa3ds.extras]`** | | See [Extras](#extras). |
| `conditions` | `false` | Say a Pokémon's contest conditions as numbers, on its summary and in the Pokéblock Case. |
| `hidden_items` | `"off"` | List the hidden items you have not found yet among the items, as "hidden item": `"underwater"` under the sea alone, `"all"` everywhere. |
| **`[azahar]`** | | See [Azahar settings pa3ds needs](#azahar-settings-pa3ds-needs). |

If `config.toml` or `keys.toml` has a mistake pa3ds cannot read past, pa3ds uses its defaults,
leaves the file as it is, and says as it starts which line the mistake is on.

## Extras

pa3ds says what the game shows, and no more. An Extra says more exactly something the game shows
in a way pa3ds cannot otherwise put into words. Each is off until you turn it on under
`[pa3ds.extras]`.

- **`conditions`**: the game draws a Pokémon's contest conditions as a star. pa3ds cannot read
  the star, so it says the numbers the star is drawn from, after the rest of the summary's
  conditions page. With it off, the star's labels are not said, having no values.
- **`base_stats`**: the game draws each stat your Pokémon has gained in Super Training as a
  chart. `R` on its page says how many fifths of it each fills; with this on, it says the
  points.
- **`hidden_items`**: under the sea the Dowsing Machine cannot be used, and a hidden item is
  something a sighted player may spot among the rocks and weed, so `"underwater"` lists those,
  and the Scanner under Sea Mauville until you take it. `"all"` lists every hidden item, which
  the game keeps from everyone: on land, the Dowsing Machine finds them. Sun, Moon and the
  Ultra games have no Dowsing Machine and no sea floor, so there only `"all"` lists them.
- **`trainer_names`**: in every game a trainer on the map is the kind of trainer they look like,
  "Youngster": the game shows a trainer's own name only once their battle starts. With this on, a
  trainer is their class and name, "Youngster Jimmy". Some trainers stay unnamed even then: see
  [Known issues](known-issues.md).
- **`puzzle_aid`**: some puzzles are left to you to work out. With this on, pa3ds says how to
  solve three of them: [Sophocles's trial](keys.md#sophocless-trial) in Ultra Sun and Ultra Moon,
  where `R` ends with the buttons left to press; the rooms of
  [Meowth statues](keys.md#finding-the-way) in Team Rocket's Castle in the same games, where the
  map's list has the next step; and the Furfrou in Parfum Palace's garden in X and Y, where it has
  the [next step](keys.md#finding-the-way) too.

## Command-line options

Run `pa3ds.exe --help` for the full list. The ones a player may want:

- `--rom PATH`: your decrypted ROM, if pa3ds does not find it among the ones Azahar has opened.
- `--no-keys`: answer no keys and rebind no buttons.

## Azahar settings pa3ds needs

pa3ds writes these into Azahar's `qt-config.ini`, in `%APPDATA%\Azahar\config`, or for a portable
Azahar in `user\config` beside `azahar.exe`. They come from the `[azahar]` table of
`user\config.toml`, so you can change them there.

| Setting | Value | Why |
|---|---|---|
| `enable_rpc_server` | `true` | **Required.** pa3ds reads the game through it, and touch mode taps through it. Azahar ships it off. |
| `log_filter` | `*:Info RPC_Server:Error` | Stops Azahar's log from growing by a megabyte a second. |
| `graphics_api` | `2` (Vulkan) | With OpenGL, Azahar's window is slow to answer the screen reader. |
| `async_shader_compilation` | `true` | Fewer stutters. |
| `shaders_accurate_mul` | `false` | Faster, at the cost of a rare wrong pixel. |
| `use_vsync` | `false` | Faster. |

Put a `#` in front of a line to leave that setting as Azahar has it. A line you delete is put
back the next time pa3ds starts. Any other Azahar setting can be added by its name in
`qt-config.ini`; a name Azahar has no setting for is taken out.

## Your files

Everything that is yours is in the `user` folder beside `pa3ds.exe`. Copy that folder to keep it
all when you move pa3ds. Updating keeps it where it is.

- `config.toml`: settings.
- `keys.toml`: keys.
- `names\`: your names, a file for each pair of games.
- `logs\`: what pa3ds did and said in each of the last ten runs, `pa3ds.log` the latest, then
  `pa3ds.1.log` back to `pa3ds.9.log`.
- `pa3ds.lock`: there while pa3ds runs, so a pa3ds started again can take its place.
- `credits\`: the words of a game's credits, from your own game, written when any of them is left
  unsaid (`credits_names` and `credits_song`).
- `cache\`: what pa3ds worked out from your ROM. Safe to delete; it is built again.

The `data` folder beside `user` is pa3ds's, not yours: its words, the names it gives people and
things, and its descriptions of scenes. An update replaces it. Without it pa3ds says "pa3ds data
folder not found" as it starts, and has much less to say.
