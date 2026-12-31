# The parts of a place the game splits into zones on one map, by zone, each a name of pa3ds's own
# with the game's name for the place in it, `$place`, so a way out of the Weather Institute says
# "way out to Northern Route 119" (ADR-0042). A zone of a place in
# parts with no other name of its own says the place alone, as Route 120's main stretch does.
#
# Route 119: the strips north and south of the bridge's west end.
part-0x2e = Northern { $place }
part-0x2f = Southern { $place }
# Route 120: the main stretch, an L, and the raised plateau with its pond at the southwest.
part-0x30 = { $place }
part-0x31 = { $place } Plateau
# The Safari Zone's four quarters, as Serebii names them.
part-0xdb = { $place } Northwest
part-0xdc = { $place } Northeast
part-0xdd = { $place } Southwest
part-0xde = { $place } Southeast
# Route 123's hill, four berry plots parted by paths.
part-0x1dd = { $place } Northwest Berry Plot
part-0x211 = { $place } Northeast Berry Plot
part-0x212 = { $place } Southwest Berry Plot
part-0x213 = { $place } Southeast Berry Plot

## Zones of one place on maps of their own

# Zones the game joins by a warp alone and calls one place, named where their wild Pokémon differ or
# where two exits said alike lead to different ones of them. Every zone of the place the player walks
# between has a line, or walking back into a named one would say nothing. A cave's floors go by the
# numbers the guides use; the second space of a floor is its Inner Chamber.

# Route 111: the desert, and the stretches north and south of it, each on a map of its own.
part-0x24 = Northern { $place }
part-0x23 = { $place } Desert
part-0x25 = Southern { $place }
# Route 104, either side of Petalburg Woods, and Route 112, either side of Fiery Path.
part-0x1a = Northern { $place }
part-0x1b = Southern { $place }
part-0x26 = Northern { $place }
part-0x27 = Southern { $place }

# Mt. Pyre: four floors inside, the slope outside, and the summit, which has a copy.
part-0x56 = { $place } 1F
part-0x57 = { $place } 2F
part-0x58 = { $place } 3F
part-0x59 = { $place } 4F
part-0x5a = { $place } Exterior
part-0x5b = { $place } Summit
part-0x215 = { $place } Summit

# Granite Cave: the Inner Chamber off its first floor has a copy.
part-0x4e = { $place } 1F
part-0x51 = { $place } 1F Inner Chamber
part-0x214 = { $place } 1F Inner Chamber
part-0x4f = { $place } B1F
part-0x50 = { $place } B2F

# Meteor Falls.
part-0x47 = { $place } 1F
part-0x48 = { $place } 1F Inner Chamber
part-0x49 = { $place } B1F
part-0x4a = { $place } B1F Inner Chamber

# Victory Road.
part-0x7b = { $place } 1F
part-0x7c = { $place } 1F Inner Chamber
part-0x7d = { $place } B1F
part-0x7e = { $place } 2F
part-0x7f = { $place } 2F Inner Chamber

# Scorched Slab.
part-0xa4 = { $place } 1F
part-0xa5 = { $place } B1F
part-0xa6 = { $place } B2F
part-0xa7 = { $place } B3F

# Shoal Cave: its first two caverns are a zone each at each tide, and the way on is dry at low tide
# alone. The Stair Cavern climbs in five even steps.
part-0x84 = { $place } High Tide Entrance
part-0x85 = { $place } High Tide Inner Cavern
part-0x80 = { $place } Low Tide Entrance
part-0x81 = { $place } Low Tide Inner Cavern
part-0x82 = { $place } Stair Cavern
part-0x83 = { $place } Lower Cavern
part-0x86 = { $place } Ice Cavern

# Seafloor Cavern: all but the last on one level, joined by passages, named by where each lies from
# the Central Chamber. The Descent and what is under it are a zone each in either version.
part-0x63 = { $place } Entrance
part-0x64 = { $place } Front Chamber
part-0x65 = { $place } Central Chamber
part-0x66 = { $place } West Water Chamber
part-0x67 = { $place } East Water Chamber
part-0x68 = { $place } North Chamber
part-0x69 = { $place } Far North Chamber
part-0x6a = { $place } South Chamber
part-0x6b = { $place } Far South Chamber
part-0x6c = { $place } Descent
part-0x6d = { $place } Descent
part-0x6e = { $place } Deepest Chamber
part-0x6f = { $place } Deepest Chamber

# Sea Mauville: the deck, the tall flooded hall under it, the rooms off either side of the hall, the
# room the Storage Key opens, and, by diving in the hall, the water under it and the room the
# Scanner is in.
part-0x91 = { $place } Exterior
part-0x92 = { $place } Hall
part-0x93 = { $place } West Rooms
part-0x9b = { $place } East Rooms
part-0x9c = { $place } Storage Room
part-0x94 = { $place } Underwater
part-0x9a = { $place } Control Room

# Mauville City: the courtyard in the middle, the shops round it, the homes over them and the roof.
part-0xf = { $place } Courtyard
part-0x1bd = { $place } 1F
part-0x1be = { $place } 2F
part-0x1bf = { $place } Rooftop

# Team Aqua's Hideout and Team Magma's, mirrored: the one flight of stairs is between 1F and B1F.
# The rest is reached by warp panel alone, and says the place.
part-0x5c = { $place } Entrance
part-0x5d = { $place } 1F
part-0x5e = { $place } B1F
part-0x5f = { $place }
part-0x60 = { $place }
part-0x61 = { $place }
part-0xa9 = { $place } Entrance
part-0xaa = { $place } 1F
part-0xab = { $place } B1F
part-0xac = { $place }
part-0xad = { $place }
part-0xae = { $place }
