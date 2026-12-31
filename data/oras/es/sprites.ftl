### What to call the people and things on ORAS's maps in Spanish, when nothing better is known.
###
### The same as data/en/sprites.ftl, in this language: a key is the sprite a move model is
### drawn with (findings, spikes 75 and 89), and a name is looked for in order — what the
### player has called them, what the game calls them out of the player's own ROM, and only
### then this file. So it is heard only when pa3ds cannot read the ROM.
###
### Each table names what the English one does. Most words are the ROM's
### own in this language, out of the line the English word's comment names. Where the ROM has
### none, as for the Nurse and the people the English table calls by what their sprite's id
### says, the word is pa3ds's own, as the English one is.

## sprites
# People the ROM never lists as trainers, read off lines of its own text that name them —
# the same line in every language (spikes/91_names_in_languages.py lines).
# Mom: the speaker's label in "Mom: Norman?" (story 268:0)
sprite-0x118 = Mamá
# Professor Birch: "Did you get to meet Professor Birch?" (story 253:11)
sprite-0x13e = Profesor Abedul
# Professor Birch: the same Birch, on Route 101 and in his lab
sprite-0xb3 = Profesor Abedul
# Nurse: wally.ctm: "Welcome to the Pokémon Center", in two Centers on two saves
sprite-0x12a = Enfermera
# Mr. Briney: "Mr. Briney's Cottage" (system 33:383) and story 559:13
sprite-0x11b = Sr. Arenque
# Captain Stern: "handed the Scanner to Captain Stern." (story 589:60)
sprite-0x135 = Capitán Babor
# Professor Cozmo: "Y-you see... Professor Cozmo..." (story 36:14)
sprite-0x136 = Profesor Cozmo
# Lanette: "I'm Lanette." (story 40:2)
sprite-0x161 = Aredia
# Mr. Stone: "Mr. Stone updated your PokeNav Plus!" (story 559:2)
sprite-0x11a = Sr. Peñas
# Looker: the "Looker Ticket" (system 114:712)
sprite-0xd7 = Handsome
# Tate: "Liza and Tate" (system 123:107), the boy named first but in English
sprite-0xc1 = Vito
# Liza: the same, the girl
sprite-0xc2 = Leti
# Lisia: "That performance by Lisia and Ali just now was amazing!" (story 39:7)
sprite-0xd2 = Ariana
# Mr. Bonding: "I'm Mr. Bonding, the expert on O-Powers!" (story 570:43)
sprite-0x134 = Mr. Buen Rollo
# Game Director: "I'm the Game Director." (story 530:0)
sprite-0x139 = Director del juego
# Wailmer: its model names Nidoran♂ too, and draws Wailmer's body
sprite-0x1030 = Wailmer

# Shared looks the game never names, called what the ROM's own id for the sprite says they are
# (file 94, `spikes/85_rom_names.py sprite`), since everyone drawn as one hears the same word:
# WOMAN_RS is Mrs. Birch in Littleroot and a woman in 27 other zones. A `_ROOM_RS` sprite is
# the same look indoors. Every one here stands on ORAS's maps; STOPPER3, an invisible blocker
# outside Mauville Gym, is left out.
# Young man: BROTHER_RS: Littleroot and Route 101
sprite-0x119 = Joven
# Little boy: CHILDBOY_RS
sprite-0x11c = Niño
# Little boy: CHILDBOY_ROOM_RS
sprite-0x150 = Niño
# Little girl: CHILDGIRL_RS
sprite-0x11d = Niña
# Little girl: CHILDGIRL_ROOM_RS
sprite-0x151 = Niña
# Old man: OLDMAN_RS
sprite-0x11e = Anciano
# Old man: OLDMAN_ROOM_RS
sprite-0x152 = Anciano
# Old woman: OLDWOMAN_RS
sprite-0x11f = Anciana
# Old woman: OLDWOMAN_ROOM_RS
sprite-0x153 = Anciana
# Big man: BIGMAN1_RS
sprite-0x120 = Hombretón
# Big man: BIGMAN2_RS
sprite-0x121 = Hombretón
# Big man: BIGMAN1_ROOM_RS
sprite-0x154 = Hombretón
# Big man: BIGMAN2_ROOM_RS
sprite-0x155 = Hombretón
# Big man: BIGMAN, X's sprite, once in ORAS
sprite-0x70 = Hombretón
# Middle-aged man: OYAJI1_RS: Mauville, as are the four after it
sprite-0x122 = Hombre de mediana edad
# Middle-aged man: OYAJI2_RS
sprite-0x123 = Hombre de mediana edad
# Middle-aged man: OYAJI3_RS
sprite-0x124 = Hombre de mediana edad
# Middle-aged man: OYAJI4_RS
sprite-0x125 = Hombre de mediana edad
# Middle-aged man: OYAJI5_RS
sprite-0x126 = Hombre de mediana edad
# Woman: WOMAN_RS
sprite-0x128 = Mujer
# Woman: WOMAN2_RS
sprite-0x142 = Mujer
# Woman: WOMAN_ROOM_RS
sprite-0x156 = Mujer
# Man: MAN_RS
sprite-0x132 = Hombre
# Man: MAN_ROOM_RS
sprite-0x157 = Hombre
# Man: MAN1, X's sprite, once in ORAS
sprite-0x31 = Hombre
# Girl: GIRL_RS
sprite-0x131 = Muchacha
# Young man: COUPLE_M_RS: the young couples' man
sprite-0x10c = Joven
# Young woman: COUPLE_F_RS: and woman
sprite-0x10d = Mujer joven
# Twin: TWIN1_RS
sprite-0x10a = Gemela
# Twin: TWIN2_RS
sprite-0x10b = Gemela
# Trick Master: KARAKURI_RS, "They call me... The Trick Master!" (story 208:9)
sprite-0x127 = Maestro Treta
# Man in sunglasses: SUNGLASS_RS
sprite-0x129 = Hombre con gafas de sol
# Clerk: SHOP_M_RS
sprite-0x12b = Dependiente
# Receptionist: INFORMATION_RS
sprite-0x12c = Recepcionista
# Receptionist: INFORMATIONW, X's sprite
sprite-0x3e = Recepcionista
# Gym guide: DANPEI_RS: in all eight Gym towns, as X's DANPEI is in all eight Gyms
sprite-0x12d = Guía del Gimnasio
# Delivery person: DELIVER1_RS: in all sixteen Pokémon Centers
sprite-0x12e = Repartidor
# Delivery person: DELIVER2_RS: likewise
sprite-0x12f = Repartidor
# Assistant: ASSISTANT_M_RS
sprite-0x133 = Ayudante
# Assistant: ASSISTANTM, X's sprite
sprite-0x5f = Ayudante
# Woman in a kimono: KIMONO3_RS
sprite-0x137 = Mujer con kimono
# Office worker: OFFICEWORKER_RS
sprite-0x140 = Oficinista
# Boy playing a game: GAMEBOY_RS
sprite-0x141 = Chico con videoconsola
# Reporter: REPORTER_RS
sprite-0x108 = Reportera
# Cameraman: CAMERAMAN_RS
sprite-0x109 = Cámara
# Older teammate: ELDER_RS: the elder of each pair of Teammates, Anna & Meg and three more (spike 193)
sprite-0x10e = Compañero mayor
# Younger teammate: JUNIOR_RS: and the younger
sprite-0x10f = Compañero menor

# Trainers' looks the ROM leaves unnamed, one trainer or none of a class standing as each, or a
# pair class beside the class (spike 90); called by the class their id and their trainers share.
# Schoolkid: text 21:135
sprite-0xdd = Escolar
# Schoolkid: text 21:135
sprite-0x145 = Escolar
# Schoolkid: text 21:136
sprite-0x146 = Escolar
# Youngster: text 21:129
sprite-0x143 = Joven
# Lass: text 21:131
sprite-0x144 = Chica
# Hiker: text 21:156
sprite-0x147 = Montañero
# Aroma Lady: text 21:132
sprite-0x148 = Srta. Aroma
# Swimmer ♂: text 21:138
sprite-0xe5 = Nadador
# Tuber: text 21:142
sprite-0x15c = Playera
# Pokémon Breeder: text 21:152
sprite-0xea = Criapokémon
# Pokémon Breeder: text 21:153
sprite-0xeb = Criapokémon
# Fisherman: text 21:134
sprite-0xef = Pescador
# Triathlete: text 21:143
sprite-0x101 = Triatleta
# Ace Trainer: text 21:148
sprite-0x149 = Entrenador Guay
# Ace Trainer: text 21:149
sprite-0x14a = Entrenadora Guay
# Expert: text 21:161
sprite-0x14b = Pokéabu
# Expert: text 21:189
sprite-0x14c = Pokéabu
# Street Thug: text 21:227
sprite-0x14d = Macarra
# Delinquent: text 21:228
sprite-0x14e = Macarra

# Things standing on the map that the game never names, called by a word of the line it shows.
# bush: story 254:3, the line Cut asks with
sprite-0x200b = espinas
# cracked boulder: story 254:1, the line Rock Smash asks with
sprite-0x200c = roca agrietada
# big boulder: story 254:5, the line Strength asks with
sprite-0x2009 = roca enorme

# Things standing on the map, by the model their sprite's record in a/1/3/7 draws (spike 211), and
# called what the game calls that thing among the Secret Base decorations (text 56) or the items
# (text 114).
# Mega Stone: story 330:64
sprite-0x203d = Megapiedra
# BAG: story 202:23
sprite-0x2049 = Maletín del Profesor Abedul
# Azurill Doll: text 56:111
sprite-0x204a = Muñeco Azurill
# Skitty Doll: text 56:112
sprite-0x204b = Muñeco Skitty
# Swablu Doll: text 56:113
sprite-0x204c = Muñeco Swablu
# Lapras Doll: text 56:120
sprite-0x204d = Muñeco Lapras
# Snorlax Doll: text 56:118
sprite-0x204e = Muñeco Snorlax
# Blue Orb: text 114:535
sprite-0x204f = Prisma Azul
# Red Orb: text 114:534
sprite-0x2050 = Prisma Rojo
# mysterious ring: story 141:0
sprite-0x2055 = anillo misterioso
# Magma Suit: text 114:741
sprite-0x2056 = Traje Magma
# Aqua Suit: text 114:742
sprite-0x2057 = Traje Aqua
# Shoal Salt: text 114:70
sprite-0x2058 = Sal Cardumen
# Shoal Shell: text 114:71
sprite-0x2059 = Concha Cardumen
# letter: LETTER: in Steven's house; the item, text 114:725, is the one to him
sprite-0x205b = carta

# The game's own words for the story's people, for kinds of trainer and for the Pokémon on
# the map, as `archives` reads them (findings, spikes 90 and 193):
# spikes/91_names_in_languages.py table es.
sprite-0xb4 = Blasco
sprite-0xb5 = Blasco
sprite-0xb6 = Máximo
sprite-0xb7 = Sixto
sprite-0xb8 = Fátima
sprite-0xb9 = Nívea
sprite-0xba = Dracón
sprite-0xbb = Petra
sprite-0xbc = Marcial
sprite-0xbd = Erico
sprite-0xbe = Candela
sprite-0xbf = Norman
sprite-0xc0 = Alana
sprite-0xc3 = Plubio
sprite-0xc4 = Magno
sprite-0xc5 = Tatiano
sprite-0xc6 = Carola
sprite-0xc9 = Aquiles
sprite-0xca = Matías
sprite-0xcb = Silvina
sprite-0xd3 = Perico
sprite-0xd4 = Tristana
sprite-0x13a = Aura
sprite-0x13b = Bruno
sprite-0x13c = Aura
sprite-0x13d = Bruno
sprite-0x13f = Norman
sprite-0x15d = Marcial
sprite-0x15e = Fátima
sprite-0x15f = Alana
sprite-0x160 = Sixto
sprite-0xc7 = Equipo Magma Recluta
sprite-0xc8 = Equipo Magma Recluta
sprite-0xcc = Equipo Aqua Recluta
sprite-0xcd = Equipo Aqua Recluta
sprite-0xda = Joven
sprite-0xdb = Chica
sprite-0xdc = Cazabichos
sprite-0xde = Escolar
sprite-0xdf = Campista
sprite-0xe0 = Dominguera
sprite-0xe1 = Niño Bien
sprite-0xe2 = Damisela
sprite-0xe3 = Playero
sprite-0xe4 = Playera
sprite-0xe6 = Nadadora
sprite-0xe7 = Aristócrata
sprite-0xe8 = Marinero
sprite-0xe9 = Montañero
sprite-0xed = Luchadora
sprite-0xee = Pokécolector
sprite-0xf0 = Pokémaníaco
sprite-0xf1 = Bichomaníaco
sprite-0xf2 = Ruinamaníaco
sprite-0xf3 = Bruja
sprite-0xf4 = Médium
sprite-0xf5 = Chico Ninja
sprite-0xf6 = Prendefuegos
sprite-0xf7 = Ornitólogo
sprite-0xf8 = Domadragón
sprite-0xf9 = Guitarrista
sprite-0xfa = Pokémon Ranger
sprite-0xfb = Pokémon Ranger
sprite-0xfc = Modelo
sprite-0xfd = Dama Parasol
sprite-0xfe = Srta. Aroma
sprite-0xff = Pokéfan
sprite-0x100 = Pokéfan
sprite-0x102 = Triatleta
sprite-0x103 = Triatleta
sprite-0x104 = Entrenador Guay
sprite-0x159 = Nadadora
sprite-0xec = Karateka
sprite-0x105 = Entrenadora Guay
sprite-0x106 = Pokéabu
sprite-0x110 = Niña Soñadora
sprite-0x107 = Pokéabu
sprite-0x111 = Entrenador Guay
sprite-0x112 = Entrenadora Guay
sprite-0x113 = Mochilero
sprite-0x114 = Macarra
sprite-0x115 = Macarra
sprite-0x116 = Buceador
sprite-0x117 = Buceadora
sprite-0x158 = Pescador
sprite-0x15a = Nadador
sprite-0x15b = Playero
sprite-0x1006 = Rhyhorn
sprite-0x1009 = Lucario
sprite-0x100f = Rhyhorn
sprite-0x1013 = Marill
sprite-0x1014 = Rhyhorn
sprite-0x101b = Groudon
sprite-0x101d = Kyogre
sprite-0x101f = Rayquaza
sprite-0x1021 = Latias
sprite-0x1022 = Latios
sprite-0x1023 = Latias
sprite-0x1024 = Latios
sprite-0x1025 = Machoke
sprite-0x1026 = Wingull
sprite-0x1029 = Kecleon
sprite-0x102a = Regirock
sprite-0x102b = Regice
sprite-0x102c = Registeel
sprite-0x102d = Poochyena
sprite-0x102e = Skitty
sprite-0x102f = Zigzagoon
sprite-0x1031 = Plusle
sprite-0x1032 = Minun
sprite-0x1033 = Meditite
sprite-0x1034 = Shroomish
sprite-0x1035 = Slakoth
sprite-0x1036 = Roselia
sprite-0x1037 = Taillow
sprite-0x1039 = Whismur
sprite-0x103a = Electrike
sprite-0x103b = Altaria
sprite-0x103c = Poochyena
sprite-0x103d = Groudon
sprite-0x103e = Kyogre
sprite-0x103f = Machoke

## tiles
# What each kind of use tile is: a cell of the map the player faces and presses A at, with no
# record behind it (spike 83). The game runs one script for each kind wherever it stands, and each
# of those shows one line of text file 155, which says what is there; the word here is taken from
# that line (spike 210). The PC's and the TV's are the game's own names for them. The PC's word is
# read from the ROM ahead of this one.
# the PC's own lines (archives.PC_LINES)
tile-0xd5 = PC
# text 56:138, the TV among the Secret Base decorations
tile-0xd7 = televisión
# text 155:0
tile-0xd8 = artículos Pokémon
# text 155:9
tile-0xd9 = revistas sobre Pokémon
# text 155:2
tile-0xda = mueble
# text 155:3
tile-0xdb = cosas útiles
# text 155:4
tile-0xdc = mueble práctico
# text 155:6
tile-0xdd = papelera
# text 155:7
tile-0xde = libros ilustrados de Pokémon
# text 155:10
tile-0xdf = jarrón

## furniture
# What a piece of furniture is, by the game's shared script it runs: a record's own number from
# 0x7d0 up, or the one its zone's script runs for it (spike 210). Every vending machine runs one of
# 0x28f0 to 0x28f4, and is called what the game calls the one among the Secret Base decorations
# (text 56:144); the wardrobes say so (story 460:35).
# text 56:144
furniture-0x28f0 = expendedora
# text 56:144
furniture-0x28f1 = expendedora
# text 56:144
furniture-0x28f2 = expendedora
# text 56:144
furniture-0x28f3 = expendedora
# text 56:144
furniture-0x28f4 = expendedora
# story 460:35
furniture-0x284e = cómoda
# The elevators' word is the Mauville Hills computer's, story 264:15; the bedrooms', the lines the
# player's room shows.
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27da = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27db = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dc = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dd = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27de = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27df = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e0 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e1 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e2 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e3 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e4 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e5 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e6 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e7 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e8 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e9 = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27ea = ascensor
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27eb = ascensor
# clock: story 253:36, the player's room and the neighbour's
furniture-0x2956 = reloj
# Wii U: story 253:43, both rooms
furniture-0x2961 = Wii U
# Town Map: text 114:442
furniture-0x2962 = Mapa
# notebook: story 253:41, both rooms
furniture-0x2963 = cuaderno
# notebook: Mom's, in both houses
furniture-0x2965 = cuaderno

## places
# Furniture the game shows alike in many zones, each with a message of its own zone's, so named by
# its slot as the player's names file names one: zone, furniture, index (spike 211). A slot is in a
# group where its message opens as the group's does in any one language; Omega Ruby and Alpha
# Sapphire have the same.
# bed: story 341:8, "There's a bed.", in the Magma Hideout
place-0xaa-furniture-0 = cama
# bed
place-0xaa-furniture-1 = cama
# bed
place-0xaa-furniture-2 = cama
# bed
place-0xaa-furniture-3 = cama
# bed
place-0xaa-furniture-4 = cama
# bed
place-0xaa-furniture-5 = cama
# bed
place-0xaa-furniture-6 = cama
# bed
place-0xaa-furniture-7 = cama
# bed: story 420:16, in the Aqua Hideout
place-0x5d-furniture-0 = cama
# bed
place-0x5d-furniture-1 = cama
# bed
place-0x5d-furniture-2 = cama
# bed
place-0x5d-furniture-3 = cama
# bed
place-0x5d-furniture-4 = cama
# bed
place-0x5d-furniture-5 = cama
# bed
place-0x5d-furniture-6 = cama
# bed
place-0x5d-furniture-7 = cama
# bed: story 169:14, at the Weather Institute
place-0x188-furniture-0 = cama
# bed
place-0x188-furniture-1 = cama
# bed: story 70:0, "It's a bed.", on the S.S. Tidal
place-0xda-furniture-0 = cama
# Pokémon Journal: story 58:5, "Aha! Pokémon Journal", in the Pokémon Centers
place-0xe4-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0xe8-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0xec-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0xf0-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0xf6-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0xfd-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x103-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x109-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x116-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x11c-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x12d-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x135-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x14a-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x155-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x161-furniture-0 = El Poké de las cosas
# Pokémon Journal
place-0x206-furniture-0 = El Poké de las cosas
# Hoenn Rangers: story 587:13, "Hoenn's Local Heroes / The Hoenn Rangers Coexistence Force!": posters, figures, a face board
place-0x115-furniture-5 = Hoenn Rangers
# Hoenn Rangers
place-0x115-furniture-6 = Hoenn Rangers
# Hoenn Rangers
place-0x143-furniture-4 = Hoenn Rangers
# Hoenn Rangers
place-0x143-furniture-5 = Hoenn Rangers
# Hoenn Rangers
place-0x148-furniture-0 = Hoenn Rangers
# Hoenn Rangers
place-0x151-furniture-1 = Hoenn Rangers
# Hoenn Rangers
place-0x151-furniture-2 = Hoenn Rangers
# Hoenn Rangers
place-0x188-furniture-4 = Hoenn Rangers
# Hoenn Rangers
place-0x188-furniture-5 = Hoenn Rangers
# Hoenn Rangers
place-0x1c2-furniture-10 = Hoenn Rangers
# Hoenn Rangers
place-0x1c2-furniture-11 = Hoenn Rangers
# Hoenn Rangers
place-0x20d-furniture-0 = Hoenn Rangers
# locked door: story 206:0, the Trick House's scroll doors
place-0x175-furniture-0 = puerta cerrada
# locked door
place-0x176-furniture-0 = puerta cerrada
# locked door
place-0x177-furniture-0 = puerta cerrada
# locked door
place-0x178-furniture-0 = puerta cerrada
# locked door
place-0x179-furniture-0 = puerta cerrada
# locked door
place-0x17a-furniture-0 = puerta cerrada
# Project AZOTH: story 341:0, "PROJECT AZOTH / File No. 1", in both hideouts
place-0xaa-furniture-8 = Proyecto AZOTH
# Project AZOTH
place-0xaa-furniture-9 = Proyecto AZOTH
# Project AZOTH
place-0xaa-furniture-10 = Proyecto AZOTH
# Project AZOTH
place-0xaa-furniture-11 = Proyecto AZOTH
# Project AZOTH
place-0xab-furniture-1 = Proyecto AZOTH
# Project AZOTH
place-0x5d-furniture-8 = Proyecto AZOTH
# Project AZOTH
place-0x5d-furniture-9 = Proyecto AZOTH
# Project AZOTH
place-0x5d-furniture-10 = Proyecto AZOTH
# Project AZOTH
place-0x5d-furniture-11 = Proyecto AZOTH
# Project AZOTH
place-0x5e-furniture-1 = Proyecto AZOTH
# Team Magma flag: story 338:0, "It's the Team Magma flag!"
place-0xad-furniture-0 = bandera del Equipo Magma
# Team Magma flag
place-0xad-furniture-1 = bandera del Equipo Magma
# Team Magma flag
place-0xae-furniture-2 = bandera del Equipo Magma
# Team Aqua flag: story 417:4, "It's the Team Aqua flag!"
place-0x60-furniture-4 = estandarte del Equipo Aqua
# Team Aqua flag
place-0x60-furniture-5 = estandarte del Equipo Aqua
# Team Aqua flag
place-0x61-furniture-2 = estandarte del Equipo Aqua
# Azurill Doll: text 56:111
place-0xdf-furniture-0 = Muñeco Azurill
# Azurill Doll: text 56:111
place-0xe1-furniture-0 = Muñeco Azurill
# TV: text 56:138
place-0xdf-furniture-2 = televisión
# TV: text 56:138
place-0xe1-furniture-1 = televisión
# Azurill Doll: text 56:111
place-0x18f-furniture-0 = Muñeco Azurill
# ice rock: story 378:0, "It's a rock that is covered in ice.", in Shoal Cave
place-0x86-furniture-0 = roca hielo
# moss rock: story 432:45, "The surface is covered with moss.", in Petalburg Woods
place-0x52-furniture-2 = roca musgo
# tree house: story 536:0, "The tree houses of Fortree are great!", each language's
# word from it: Fortree City's houses up its trees, zone 0x11, warps 3 to 8, the Secret Base
# Guild's among them, which the game names nowhere and were said "passage"
place-0x11-warp-3 = casa del árbol
place-0x11-warp-4 = casa del árbol
place-0x11-warp-5 = casa del árbol
place-0x11-warp-6 = casa del árbol
place-0x11-warp-7 = casa del árbol
place-0x11-warp-8 = casa del árbol
