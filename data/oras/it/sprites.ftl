### What to call the people and things on ORAS's maps in Italian, when nothing better is known.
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
sprite-0x118 = Mamma
# Professor Birch: "Did you get to meet Professor Birch?" (story 253:11)
sprite-0x13e = Professor Birch
# Professor Birch: the same Birch, on Route 101 and in his lab
sprite-0xb3 = Professor Birch
# Nurse: wally.ctm: "Welcome to the Pokémon Center", in two Centers on two saves
sprite-0x12a = Infermiera
# Mr. Briney: "Mr. Briney's Cottage" (system 33:383) and story 559:13
sprite-0x11b = Signor Marino
# Captain Stern: "handed the Scanner to Captain Stern." (story 589:60)
sprite-0x135 = Capitano Remo
# Professor Cozmo: "Y-you see... Professor Cozmo..." (story 36:14)
sprite-0x136 = Professor Cosmi
# Lanette: "I'm Lanette." (story 40:2)
sprite-0x161 = Lanette
# Mr. Stone: "Mr. Stone updated your PokeNav Plus!" (story 559:2)
sprite-0x11a = Signor Petri
# Looker: the "Looker Ticket" (system 114:712)
sprite-0xd7 = Bellocchio
# Tate: "Liza and Tate" (system 123:107), the boy named first but in English
sprite-0xc1 = Tell
# Liza: the same, the girl
sprite-0xc2 = Pat
# Lisia: "That performance by Lisia and Ali just now was amazing!" (story 39:7)
sprite-0xd2 = Orthilla
# Mr. Bonding: "I'm Mr. Bonding, the expert on O-Powers!" (story 570:43)
sprite-0x134 = Mr. Fratellanza
# Game Director: "I'm the Game Director." (story 530:0)
sprite-0x139 = Game Director
# Wailmer: its model names Nidoran♂ too, and draws Wailmer's body
sprite-0x1030 = Wailmer

# Shared looks the game never names, called what the ROM's own id for the sprite says they are
# (file 94, `spikes/85_rom_names.py sprite`), since everyone drawn as one hears the same word:
# WOMAN_RS is Mrs. Birch in Littleroot and a woman in 27 other zones. A `_ROOM_RS` sprite is
# the same look indoors. Every one here stands on ORAS's maps; STOPPER3, an invisible blocker
# outside Mauville Gym, is left out.
# Young man: BROTHER_RS: Littleroot and Route 101
sprite-0x119 = Ragazzo
# Little boy: CHILDBOY_RS
sprite-0x11c = Bambino
# Little boy: CHILDBOY_ROOM_RS
sprite-0x150 = Bambino
# Little girl: CHILDGIRL_RS
sprite-0x11d = Bambina
# Little girl: CHILDGIRL_ROOM_RS
sprite-0x151 = Bambina
# Old man: OLDMAN_RS
sprite-0x11e = Anziano
# Old man: OLDMAN_ROOM_RS
sprite-0x152 = Anziano
# Old woman: OLDWOMAN_RS
sprite-0x11f = Anziana
# Old woman: OLDWOMAN_ROOM_RS
sprite-0x153 = Anziana
# Big man: BIGMAN1_RS
sprite-0x120 = Omone
# Big man: BIGMAN2_RS
sprite-0x121 = Omone
# Big man: BIGMAN1_ROOM_RS
sprite-0x154 = Omone
# Big man: BIGMAN2_ROOM_RS
sprite-0x155 = Omone
# Big man: BIGMAN, X's sprite, once in ORAS
sprite-0x70 = Omone
# Middle-aged man: OYAJI1_RS: Mauville, as are the four after it
sprite-0x122 = Uomo di mezza età
# Middle-aged man: OYAJI2_RS
sprite-0x123 = Uomo di mezza età
# Middle-aged man: OYAJI3_RS
sprite-0x124 = Uomo di mezza età
# Middle-aged man: OYAJI4_RS
sprite-0x125 = Uomo di mezza età
# Middle-aged man: OYAJI5_RS
sprite-0x126 = Uomo di mezza età
# Woman: WOMAN_RS
sprite-0x128 = Donna
# Woman: WOMAN2_RS
sprite-0x142 = Donna
# Woman: WOMAN_ROOM_RS
sprite-0x156 = Donna
# Man: MAN_RS
sprite-0x132 = Uomo
# Man: MAN_ROOM_RS
sprite-0x157 = Uomo
# Man: MAN1, X's sprite, once in ORAS
sprite-0x31 = Uomo
# Girl: GIRL_RS
sprite-0x131 = Ragazza
# Young man: COUPLE_M_RS: the young couples' man
sprite-0x10c = Ragazzo
# Young woman: COUPLE_F_RS: and woman
sprite-0x10d = Giovane donna
# Twin: TWIN1_RS
sprite-0x10a = Gemella
# Twin: TWIN2_RS
sprite-0x10b = Gemella
# Trick Master: KARAKURI_RS, "They call me... The Trick Master!" (story 208:9)
sprite-0x127 = Mago del Quiz
# Man in sunglasses: SUNGLASS_RS
sprite-0x129 = Uomo con gli occhiali da sole
# Clerk: SHOP_M_RS
sprite-0x12b = Commesso
# Receptionist: INFORMATION_RS
sprite-0x12c = Receptionist
# Receptionist: INFORMATIONW, X's sprite
sprite-0x3e = Receptionist
# Gym guide: DANPEI_RS: in all eight Gym towns, as X's DANPEI is in all eight Gyms
sprite-0x12d = Guida della Palestra
# Delivery person: DELIVER1_RS: in all sixteen Pokémon Centers
sprite-0x12e = Fattorino
# Delivery person: DELIVER2_RS: likewise
sprite-0x12f = Fattorino
# Assistant: ASSISTANT_M_RS
sprite-0x133 = Assistente
# Assistant: ASSISTANTM, X's sprite
sprite-0x5f = Assistente
# Woman in a kimono: KIMONO3_RS
sprite-0x137 = Donna in kimono
# Office worker: OFFICEWORKER_RS
sprite-0x140 = Impiegato
# Boy playing a game: GAMEBOY_RS
sprite-0x141 = Ragazzo che gioca
# Reporter: REPORTER_RS
sprite-0x108 = Reporter
# Cameraman: CAMERAMAN_RS
sprite-0x109 = Cameraman
# Older teammate: ELDER_RS: the elder of each pair of Teammates, Anna & Meg and three more (spike 193)
sprite-0x10e = Compagno più grande
# Younger teammate: JUNIOR_RS: and the younger
sprite-0x10f = Compagno più piccolo

# Trainers' looks the ROM leaves unnamed, one trainer or none of a class standing as each, or a
# pair class beside the class (spike 90); called by the class their id and their trainers share.
# Schoolkid: text 21:135
sprite-0xdd = Scolaro
# Schoolkid: text 21:135
sprite-0x145 = Scolaro
# Schoolkid: text 21:136
sprite-0x146 = Scolara
# Youngster: text 21:129
sprite-0x143 = Bullo
# Lass: text 21:131
sprite-0x144 = Pupa
# Hiker: text 21:156
sprite-0x147 = Montanaro
# Aroma Lady: text 21:132
sprite-0x148 = Profumina
# Swimmer ♂: text 21:138
sprite-0xe5 = Nuotatore
# Tuber: text 21:142
sprite-0x15c = Ciambellina
# Pokémon Breeder: text 21:152
sprite-0xea = Allevapokémon
# Pokémon Breeder: text 21:153
sprite-0xeb = Allevapokémon
# Fisherman: text 21:134
sprite-0xef = Pescatore
# Triathlete: text 21:143
sprite-0x101 = Triatleta
# Ace Trainer: text 21:148
sprite-0x149 = Fantallenatore
# Ace Trainer: text 21:149
sprite-0x14a = Fantallenatrice
# Expert: text 21:161
sprite-0x14b = Specialista
# Expert: text 21:189
sprite-0x14c = Specialista
# Street Thug: text 21:227
sprite-0x14d = Tipaccio
# Delinquent: text 21:228
sprite-0x14e = Tipaccia

# Things standing on the map that the game never names, called by a word of the line it shows.
# bush: story 254:3, the line Cut asks with
sprite-0x200b = albero spinoso
# cracked boulder: story 254:1, the line Rock Smash asks with
sprite-0x200c = masso incrinato
# big boulder: story 254:5, the line Strength asks with
sprite-0x2009 = masso enorme

# Things standing on the map, by the model their sprite's record in a/1/3/7 draws (spike 211), and
# called what the game calls that thing among the Secret Base decorations (text 56) or the items
# (text 114).
# Mega Stone: story 330:64
sprite-0x203d = Megapietra
# BAG: story 202:23
sprite-0x2049 = Borsa del Prof. Birch
# Azurill Doll: text 56:111
sprite-0x204a = Bambola Azurill
# Skitty Doll: text 56:112
sprite-0x204b = Bambola Skitty
# Swablu Doll: text 56:113
sprite-0x204c = Bambola Swablu
# Lapras Doll: text 56:120
sprite-0x204d = Bambola Lapras
# Snorlax Doll: text 56:118
sprite-0x204e = Bambola Snorlax
# Blue Orb: text 114:535
sprite-0x204f = Gemma blu
# Red Orb: text 114:534
sprite-0x2050 = Gemma rossa
# mysterious ring: story 141:0
sprite-0x2055 = cerchio misterioso
# Magma Suit: text 114:741
sprite-0x2056 = Tuta Magma
# Aqua Suit: text 114:742
sprite-0x2057 = Tuta Idro
# Shoal Salt: text 114:70
sprite-0x2058 = Sale Ondoso
# Shoal Shell: text 114:71
sprite-0x2059 = Gusciondoso
# letter: LETTER: in Steven's house; the item, text 114:725, is the one to him
sprite-0x205b = lettera

# The game's own words for the story's people, for kinds of trainer and for the Pokémon on
# the map, as `archives` reads them (findings, spikes 90 and 193):
# spikes/91_names_in_languages.py table it.
sprite-0xb4 = Lino
sprite-0xb5 = Lino
sprite-0xb6 = Rocco
sprite-0xb7 = Fosco
sprite-0xb8 = Ester
sprite-0xb9 = Frida
sprite-0xba = Drake
sprite-0xbb = Petra
sprite-0xbc = Rudi
sprite-0xbd = Walter
sprite-0xbe = Fiammetta
sprite-0xbf = Norman
sprite-0xc0 = Alice
sprite-0xc3 = Adriano
sprite-0xc4 = Max
sprite-0xc5 = Ottavio
sprite-0xc6 = Rossella
sprite-0xc9 = Ivan
sprite-0xca = Alan
sprite-0xcb = Ada
sprite-0xd3 = Iperio
sprite-0xd4 = Lyris
sprite-0x13a = Vera
sprite-0x13b = Brendon
sprite-0x13c = Vera
sprite-0x13d = Brendon
sprite-0x13f = Norman
sprite-0x15d = Rudi
sprite-0x15e = Ester
sprite-0x15f = Alice
sprite-0x160 = Fosco
sprite-0xc7 = Team Magma Recluta
sprite-0xc8 = Team Magma Recluta
sprite-0xcc = Team Idro Recluta
sprite-0xcd = Team Idro Recluta
sprite-0xda = Bullo
sprite-0xdb = Pupa
sprite-0xdc = Pigliamosche
sprite-0xde = Scolara
sprite-0xdf = Campeggiatore
sprite-0xe0 = Picnic Girl
sprite-0xe1 = Elegantone
sprite-0xe2 = Lady
sprite-0xe3 = Ciambellino
sprite-0xe4 = Ciambellina
sprite-0xe6 = Nuotatrice
sprite-0xe7 = Gentiluomo
sprite-0xe8 = Marinaio
sprite-0xe9 = Montanaro
sprite-0xed = Combat Girl
sprite-0xee = Cercapokémon
sprite-0xf0 = Pokéfanatico
sprite-0xf1 = Insettologo
sprite-0xf2 = Scoprirovine
sprite-0xf3 = Streghetta
sprite-0xf4 = Sensitivo
sprite-0xf5 = Ninja Boy
sprite-0xf6 = Brandifuoco
sprite-0xf7 = Avicoltore
sprite-0xf8 = Domadraghi
sprite-0xf9 = Chitarrista
sprite-0xfa = Pokémon Ranger
sprite-0xfb = Pokémon Ranger
sprite-0xfc = Bellezza
sprite-0xfd = Ombrellina
sprite-0xfe = Profumina
sprite-0xff = Pokéfan
sprite-0x100 = Pokéfan
sprite-0x102 = Triatleta
sprite-0x103 = Triatleta
sprite-0x104 = Fantallenatore
sprite-0x159 = Nuotatrice
sprite-0xec = Cinturanera
sprite-0x105 = Fantallenatrice
sprite-0x106 = Specialista
sprite-0x110 = Ragazza delle fiabe
sprite-0x107 = Specialista
sprite-0x111 = Fantallenatore
sprite-0x112 = Fantallenatrice
sprite-0x113 = Giramondo
sprite-0x114 = Tipaccio
sprite-0x115 = Tipaccia
sprite-0x116 = Sub
sprite-0x117 = Pescatrice di perle
sprite-0x158 = Pescatore
sprite-0x15a = Nuotatore
sprite-0x15b = Ciambellino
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
tile-0xd7 = TV
# text 155:0
tile-0xd8 = oggetti per i Pokémon
# text 155:9
tile-0xd9 = riviste Pokémon
# text 155:2
tile-0xda = mobile
# text 155:3
tile-0xdb = oggetti utilissimi
# text 155:4
tile-0xdc = articoli legati ai Pokémon
# text 155:6
tile-0xdd = cestino dei rifiuti
# text 155:7
tile-0xde = libri illustrati dei Pokémon
# text 155:10
tile-0xdf = vaso

## furniture
# What a piece of furniture is, by the game's shared script it runs: a record's own number from
# 0x7d0 up, or the one its zone's script runs for it (spike 210). Every vending machine runs one of
# 0x28f0 to 0x28f4, and is called what the game calls the one among the Secret Base decorations
# (text 56:144); the wardrobes say so (story 460:35).
# text 56:144
furniture-0x28f0 = distributore
# text 56:144
furniture-0x28f1 = distributore
# text 56:144
furniture-0x28f2 = distributore
# text 56:144
furniture-0x28f3 = distributore
# text 56:144
furniture-0x28f4 = distributore
# story 460:35
furniture-0x284e = armadietto per i costumi
# The elevators' word is the Mauville Hills computer's, story 264:15; the bedrooms', the lines the
# player's room shows.
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27da = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27db = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dc = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dd = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27de = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27df = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e0 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e1 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e2 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e3 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e4 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e5 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e6 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e7 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e8 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e9 = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27ea = ascensore
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27eb = ascensore
# clock: story 253:36, the player's room and the neighbour's
furniture-0x2956 = orologio
# Wii U: story 253:43, both rooms
furniture-0x2961 = Wii U
# Town Map: text 114:442
furniture-0x2962 = Mappa Città
# notebook: story 253:41, both rooms
furniture-0x2963 = quaderno
# notebook: Mom's, in both houses
furniture-0x2965 = quaderno

## places
# Furniture the game shows alike in many zones, each with a message of its own zone's, so named by
# its slot as the player's names file names one: zone, furniture, index (spike 211). A slot is in a
# group where its message opens as the group's does in any one language; Omega Ruby and Alpha
# Sapphire have the same.
# bed: story 341:8, "There's a bed.", in the Magma Hideout
place-0xaa-furniture-0 = letto
# bed
place-0xaa-furniture-1 = letto
# bed
place-0xaa-furniture-2 = letto
# bed
place-0xaa-furniture-3 = letto
# bed
place-0xaa-furniture-4 = letto
# bed
place-0xaa-furniture-5 = letto
# bed
place-0xaa-furniture-6 = letto
# bed
place-0xaa-furniture-7 = letto
# bed: story 420:16, in the Aqua Hideout
place-0x5d-furniture-0 = letto
# bed
place-0x5d-furniture-1 = letto
# bed
place-0x5d-furniture-2 = letto
# bed
place-0x5d-furniture-3 = letto
# bed
place-0x5d-furniture-4 = letto
# bed
place-0x5d-furniture-5 = letto
# bed
place-0x5d-furniture-6 = letto
# bed
place-0x5d-furniture-7 = letto
# bed: story 169:14, at the Weather Institute
place-0x188-furniture-0 = letto
# bed
place-0x188-furniture-1 = letto
# bed: story 70:0, "It's a bed.", on the S.S. Tidal
place-0xda-furniture-0 = letto
# Pokémon Journal: story 58:5, "Aha! Pokémon Journal", in the Pokémon Centers
place-0xe4-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0xe8-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0xec-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0xf0-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0xf6-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0xfd-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x103-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x109-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x116-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x11c-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x12d-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x135-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x14a-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x155-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x161-furniture-0 = Pokémon Magazine
# Pokémon Journal
place-0x206-furniture-0 = Pokémon Magazine
# Hoenn Rangers: story 587:13, "Hoenn's Local Heroes / The Hoenn Rangers Coexistence Force!": posters, figures, a face board
place-0x115-furniture-5 = Hoennger
# Hoenn Rangers
place-0x115-furniture-6 = Hoennger
# Hoenn Rangers
place-0x143-furniture-4 = Hoennger
# Hoenn Rangers
place-0x143-furniture-5 = Hoennger
# Hoenn Rangers
place-0x148-furniture-0 = Hoennger
# Hoenn Rangers
place-0x151-furniture-1 = Hoennger
# Hoenn Rangers
place-0x151-furniture-2 = Hoennger
# Hoenn Rangers
place-0x188-furniture-4 = Hoennger
# Hoenn Rangers
place-0x188-furniture-5 = Hoennger
# Hoenn Rangers
place-0x1c2-furniture-10 = Hoennger
# Hoenn Rangers
place-0x1c2-furniture-11 = Hoennger
# Hoenn Rangers
place-0x20d-furniture-0 = Hoennger
# locked door: story 206:0, the Trick House's scroll doors
place-0x175-furniture-0 = porta chiusa a chiave
# locked door
place-0x176-furniture-0 = porta chiusa a chiave
# locked door
place-0x177-furniture-0 = porta chiusa a chiave
# locked door
place-0x178-furniture-0 = porta chiusa a chiave
# locked door
place-0x179-furniture-0 = porta chiusa a chiave
# locked door
place-0x17a-furniture-0 = porta chiusa a chiave
# Project AZOTH: story 341:0, "PROJECT AZOTH / File No. 1", in both hideouts
place-0xaa-furniture-8 = Progetto AZOTH
# Project AZOTH
place-0xaa-furniture-9 = Progetto AZOTH
# Project AZOTH
place-0xaa-furniture-10 = Progetto AZOTH
# Project AZOTH
place-0xaa-furniture-11 = Progetto AZOTH
# Project AZOTH
place-0xab-furniture-1 = Progetto AZOTH
# Project AZOTH
place-0x5d-furniture-8 = Progetto AZOTH
# Project AZOTH
place-0x5d-furniture-9 = Progetto AZOTH
# Project AZOTH
place-0x5d-furniture-10 = Progetto AZOTH
# Project AZOTH
place-0x5d-furniture-11 = Progetto AZOTH
# Project AZOTH
place-0x5e-furniture-1 = Progetto AZOTH
# Team Magma flag: story 338:0, "It's the Team Magma flag!"
place-0xad-furniture-0 = bandiera del Team Magma
# Team Magma flag
place-0xad-furniture-1 = bandiera del Team Magma
# Team Magma flag
place-0xae-furniture-2 = bandiera del Team Magma
# Team Aqua flag: story 417:4, "It's the Team Aqua flag!"
place-0x60-furniture-4 = stendardo del Team Idro
# Team Aqua flag
place-0x60-furniture-5 = stendardo del Team Idro
# Team Aqua flag
place-0x61-furniture-2 = stendardo del Team Idro
# Azurill Doll: text 56:111
place-0xdf-furniture-0 = Bambola Azurill
# Azurill Doll: text 56:111
place-0xe1-furniture-0 = Bambola Azurill
# TV: text 56:138
place-0xdf-furniture-2 = TV
# TV: text 56:138
place-0xe1-furniture-1 = TV
# Azurill Doll: text 56:111
place-0x18f-furniture-0 = Bambola Azurill
# ice rock: story 378:0, "It's a rock that is covered in ice.", in Shoal Cave
place-0x86-furniture-0 = masso ghiacciato
# moss rock: story 432:45, "The surface is covered with moss.", in Petalburg Woods
place-0x52-furniture-2 = masso muschioso
# tree house: story 536:0, "The tree houses of Fortree are great!", each language's
# word from it: Fortree City's houses up its trees, zone 0x11, warps 3 to 8, the Secret Base
# Guild's among them, which the game names nowhere and were said "passage"
place-0x11-warp-3 = casa sull’albero
place-0x11-warp-4 = casa sull’albero
place-0x11-warp-5 = casa sull’albero
place-0x11-warp-6 = casa sull’albero
place-0x11-warp-7 = casa sull’albero
place-0x11-warp-8 = casa sull’albero
