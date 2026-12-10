### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason to.
### Read before every game's `words.ftl`.

## The Pokédex

# A Pokédex's counts on its first menu, drawn beside a Poké Ball (caught) and a mark (seen) the
# game never names: "Alola Pokédex 3 9" is said "Alola Pokédex, 3 caught, 9 seen".
dex-caught = { $count } caught
dex-seen = { $count } seen

# A Pokémon Center's PC, which the game never names where it stands and opens with no words of its own:
# a thing of the zone's with no script, of kind 8.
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

# A bed, which the game describes when the player lies down on it and never names: a
# thing of kind 0x16 to 0x18, running its zone's own script.
kind-bed = bed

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
