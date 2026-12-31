# What pa3ds calls the zones of one place the game gives one name, by zone, with the game's name for
# the place in it, `$place`: "stairs up to Frost Cavern 2F" (ADR-0042). Named where their wild Pokémon
# differ or where two exits said alike lead to different ones of them. Every zone of the place the
# player walks between has a line, or walking back into a named one would say nothing. A cave's floors
# go by how high they are; the second space of a floor is its Inner Chamber.

# Frost Cavern.
part-0x139 = { $place } Exterior
part-0x13a = { $place } 1F
part-0x13d = { $place } 1F Inner Chamber
part-0x13b = { $place } 2F
part-0x13c = { $place } 3F

# Glittering Cave: the winding way in, and the cavern at its end.
part-0x12f = { $place }
part-0x130 = { $place } Inner Cavern

# Terminus Cave: the Inner Chamber is up a flight of stairs from B1F. The last two are caves of their
# own off Route 18.
part-0x157 = { $place } 1F
part-0x158 = { $place } B1F
part-0x159 = { $place } B2F
part-0x15a = { $place } Inner Chamber
part-0x15b = { $place } West Cavern
part-0x15c = { $place } East Cavern

# Victory Road climbs all the way, in the open and through a cavern by turns.
part-0x140 = { $place } Entrance
part-0x142 = { $place } 1F
part-0x143 = { $place } Lower Exterior
part-0x144 = { $place } 2F
part-0x145 = { $place } Middle Exterior
part-0x146 = { $place } 3F
part-0x147 = { $place } Upper Exterior
part-0x148 = { $place } 4F

# Reflection Cave, every floor under the last.
part-0x131 = { $place } 1F
part-0x132 = { $place } B1F
part-0x133 = { $place } B2F
part-0x134 = { $place } B3F
