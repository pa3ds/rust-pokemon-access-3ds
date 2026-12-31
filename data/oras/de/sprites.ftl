### What to call the people and things on ORAS's maps in German, when nothing better is known.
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
sprite-0x118 = Mutti
# Professor Birch: "Did you get to meet Professor Birch?" (story 253:11)
sprite-0x13e = Professor Birk
# Professor Birch: the same Birch, on Route 101 and in his lab
sprite-0xb3 = Professor Birk
# Nurse: wally.ctm: "Welcome to the Pokémon Center", in two Centers on two saves
sprite-0x12a = Krankenschwester
# Mr. Briney: "Mr. Briney's Cottage" (system 33:383) and story 559:13
sprite-0x11b = Mr. Brack
# Captain Stern: "handed the Scanner to Captain Stern." (story 589:60)
sprite-0x135 = Kapitän Brigg
# Professor Cozmo: "Y-you see... Professor Cozmo..." (story 36:14)
sprite-0x136 = Professor Kosmo
# Lanette: "I'm Lanette." (story 40:2)
sprite-0x161 = Lanette
# Mr. Stone: "Mr. Stone updated your PokeNav Plus!" (story 559:2)
sprite-0x11a = Mr. Trumm
# Looker: the "Looker Ticket" (system 114:712)
sprite-0xd7 = LeBelle
# Tate: "Liza and Tate" (system 123:107), the boy named first but in English
sprite-0xc1 = Ben
# Liza: the same, the girl
sprite-0xc2 = Svenja
# Lisia: "That performance by Lisia and Ali just now was amazing!" (story 39:7)
sprite-0xd2 = Xenia
# Mr. Bonding: "I'm Mr. Bonding, the expert on O-Powers!" (story 570:43)
sprite-0x134 = Mr. Miteinander
# Game Director: "I'm the Game Director." (story 530:0)
sprite-0x139 = Spieldirektor
# Wailmer: its model names Nidoran♂ too, and draws Wailmer's body
sprite-0x1030 = Wailmer

# Shared looks the game never names, called what the ROM's own id for the sprite says they are
# (file 94, `spikes/85_rom_names.py sprite`), since everyone drawn as one hears the same word:
# WOMAN_RS is Mrs. Birch in Littleroot and a woman in 27 other zones. A `_ROOM_RS` sprite is
# the same look indoors. Every one here stands on ORAS's maps; STOPPER3, an invisible blocker
# outside Mauville Gym, is left out.
# Young man: BROTHER_RS: Littleroot and Route 101
sprite-0x119 = Junger Mann
# Little boy: CHILDBOY_RS
sprite-0x11c = Kleiner Junge
# Little boy: CHILDBOY_ROOM_RS
sprite-0x150 = Kleiner Junge
# Little girl: CHILDGIRL_RS
sprite-0x11d = Kleines Mädchen
# Little girl: CHILDGIRL_ROOM_RS
sprite-0x151 = Kleines Mädchen
# Old man: OLDMAN_RS
sprite-0x11e = Alter Mann
# Old man: OLDMAN_ROOM_RS
sprite-0x152 = Alter Mann
# Old woman: OLDWOMAN_RS
sprite-0x11f = Alte Frau
# Old woman: OLDWOMAN_ROOM_RS
sprite-0x153 = Alte Frau
# Big man: BIGMAN1_RS
sprite-0x120 = Kräftiger Mann
# Big man: BIGMAN2_RS
sprite-0x121 = Kräftiger Mann
# Big man: BIGMAN1_ROOM_RS
sprite-0x154 = Kräftiger Mann
# Big man: BIGMAN2_ROOM_RS
sprite-0x155 = Kräftiger Mann
# Big man: BIGMAN, X's sprite, once in ORAS
sprite-0x70 = Kräftiger Mann
# Middle-aged man: OYAJI1_RS: Mauville, as are the four after it
sprite-0x122 = Mann mittleren Alters
# Middle-aged man: OYAJI2_RS
sprite-0x123 = Mann mittleren Alters
# Middle-aged man: OYAJI3_RS
sprite-0x124 = Mann mittleren Alters
# Middle-aged man: OYAJI4_RS
sprite-0x125 = Mann mittleren Alters
# Middle-aged man: OYAJI5_RS
sprite-0x126 = Mann mittleren Alters
# Woman: WOMAN_RS
sprite-0x128 = Frau
# Woman: WOMAN2_RS
sprite-0x142 = Frau
# Woman: WOMAN_ROOM_RS
sprite-0x156 = Frau
# Man: MAN_RS
sprite-0x132 = Mann
# Man: MAN_ROOM_RS
sprite-0x157 = Mann
# Man: MAN1, X's sprite, once in ORAS
sprite-0x31 = Mann
# Girl: GIRL_RS
sprite-0x131 = Mädchen
# Young man: COUPLE_M_RS: the young couples' man
sprite-0x10c = Junger Mann
# Young woman: COUPLE_F_RS: and woman
sprite-0x10d = Junge Frau
# Twin: TWIN1_RS
sprite-0x10a = Zwilling
# Twin: TWIN2_RS
sprite-0x10b = Zwilling
# Trick Master: KARAKURI_RS, "They call me... The Trick Master!" (story 208:9)
sprite-0x127 = Rätselmeister
# Man in sunglasses: SUNGLASS_RS
sprite-0x129 = Mann mit Sonnenbrille
# Clerk: SHOP_M_RS
sprite-0x12b = Verkäufer
# Receptionist: INFORMATION_RS
sprite-0x12c = Empfangsdame
# Receptionist: INFORMATIONW, X's sprite
sprite-0x3e = Empfangsdame
# Gym guide: DANPEI_RS: in all eight Gym towns, as X's DANPEI is in all eight Gyms
sprite-0x12d = Arenaberater
# Delivery person: DELIVER1_RS: in all sixteen Pokémon Centers
sprite-0x12e = Lieferbote
# Delivery person: DELIVER2_RS: likewise
sprite-0x12f = Lieferbote
# Assistant: ASSISTANT_M_RS
sprite-0x133 = Assistent
# Assistant: ASSISTANTM, X's sprite
sprite-0x5f = Assistent
# Woman in a kimono: KIMONO3_RS
sprite-0x137 = Frau im Kimono
# Office worker: OFFICEWORKER_RS
sprite-0x140 = Büroangestellter
# Boy playing a game: GAMEBOY_RS
sprite-0x141 = Junge mit Spielkonsole
# Reporter: REPORTER_RS
sprite-0x108 = Reporterin
# Cameraman: CAMERAMAN_RS
sprite-0x109 = Kameramann
# Older teammate: ELDER_RS: the elder of each pair of Teammates, Anna & Meg and three more (spike 193)
sprite-0x10e = Älteres Teammitglied
# Younger teammate: JUNIOR_RS: and the younger
sprite-0x10f = Jüngeres Teammitglied

# Trainers' looks the ROM leaves unnamed, one trainer or none of a class standing as each, or a
# pair class beside the class (spike 90); called by the class their id and their trainers share.
# Schoolkid: text 21:135
sprite-0xdd = Schulkind
# Schoolkid: text 21:135
sprite-0x145 = Schulkind
# Schoolkid: text 21:136
sprite-0x146 = Schulkind
# Youngster: text 21:129
sprite-0x143 = Teenager
# Lass: text 21:131
sprite-0x144 = Göre
# Hiker: text 21:156
sprite-0x147 = Wanderer
# Aroma Lady: text 21:132
sprite-0x148 = Aromalady
# Swimmer ♂: text 21:138
sprite-0xe5 = Schwimmer
# Tuber: text 21:142
sprite-0x15c = Planscherin
# Pokémon Breeder: text 21:152
sprite-0xea = Pokémon-Züchter
# Pokémon Breeder: text 21:153
sprite-0xeb = Pokémon-Züchterin
# Fisherman: text 21:134
sprite-0xef = Angler
# Triathlete: text 21:143
sprite-0x101 = Triathlet
# Ace Trainer: text 21:148
sprite-0x149 = Ass-Trainer
# Ace Trainer: text 21:149
sprite-0x14a = Ass-Trainer
# Expert: text 21:161
sprite-0x14b = Experte
# Expert: text 21:189
sprite-0x14c = Expertin
# Street Thug: text 21:227
sprite-0x14d = Raubein
# Delinquent: text 21:228
sprite-0x14e = Halbstarke

# Things standing on the map that the game never names, called by a word of the line it shows.
# bush: story 254:3, the line Cut asks with
sprite-0x200b = Dornen
# cracked boulder: story 254:1, the line Rock Smash asks with
sprite-0x200c = rissiger Felsen
# big boulder: story 254:5, the line Strength asks with
sprite-0x2009 = großer Felsen

# Things standing on the map, by the model their sprite's record in a/1/3/7 draws (spike 211), and
# called what the game calls that thing among the Secret Base decorations (text 56) or the items
# (text 114).
# Mega Stone: story 330:64
sprite-0x203d = Mega-Stein
# BAG: story 202:23
sprite-0x2049 = Professor Birks Tasche
# Azurill Doll: text 56:111
sprite-0x204a = Azurill-Puppe
# Skitty Doll: text 56:112
sprite-0x204b = Eneco-Puppe
# Swablu Doll: text 56:113
sprite-0x204c = Wablu-Puppe
# Lapras Doll: text 56:120
sprite-0x204d = Lapras-Puppe
# Snorlax Doll: text 56:118
sprite-0x204e = Relaxo-Puppe
# Blue Orb: text 114:535
sprite-0x204f = Blauer Edelstein
# Red Orb: text 114:534
sprite-0x2050 = Roter Edelstein
# mysterious ring: story 141:0
sprite-0x2055 = geheimnisvoller Ring
# Magma Suit: text 114:741
sprite-0x2056 = Magma-Anzug
# Aqua Suit: text 114:742
sprite-0x2057 = Aqua-Anzug
# Shoal Salt: text 114:70
sprite-0x2058 = Küstensalz
# Shoal Shell: text 114:71
sprite-0x2059 = Küstenschale
# letter: LETTER: in Steven's house; the item, text 114:725, is the one to him
sprite-0x205b = Brief

# The game's own words for the story's people, for kinds of trainer and for the Pokémon on
# the map, as `archives` reads them (findings, spikes 90 and 193):
# spikes/91_names_in_languages.py table de.
sprite-0xb4 = Heiko
sprite-0xb5 = Heiko
sprite-0xb6 = Troy
sprite-0xb7 = Ulrich
sprite-0xb8 = Antonia
sprite-0xb9 = Frosina
sprite-0xba = Dragan
sprite-0xbb = Felizia
sprite-0xbc = Kamillo
sprite-0xbd = Walter
sprite-0xbe = Flavia
sprite-0xbf = Norman
sprite-0xc0 = Wibke
sprite-0xc3 = Wassili
sprite-0xc4 = Marc
sprite-0xc5 = Kalle
sprite-0xc6 = Jördis
sprite-0xc9 = Adrian
sprite-0xca = Wolfgang
sprite-0xcb = Kordula
sprite-0xd3 = Johnson
sprite-0xd4 = Amalia
sprite-0x13a = Maike
sprite-0x13b = Brix
sprite-0x13c = Maike
sprite-0x13d = Brix
sprite-0x13f = Norman
sprite-0x15d = Kamillo
sprite-0x15e = Antonia
sprite-0x15f = Wibke
sprite-0x160 = Ulrich
sprite-0xc7 = Team Magma Rüpel
sprite-0xc8 = Team Magma Rüpel
sprite-0xcc = Team Aqua Rüpel
sprite-0xcd = Team Aqua Rüpel
sprite-0xda = Teenager
sprite-0xdb = Göre
sprite-0xdc = Käfersammler
sprite-0xde = Schulkind
sprite-0xdf = Camper
sprite-0xe0 = Picknickerin
sprite-0xe1 = Schnösel
sprite-0xe2 = Lady
sprite-0xe3 = Planscher
sprite-0xe4 = Planscherin
sprite-0xe6 = Schwimmerin
sprite-0xe7 = Gentleman
sprite-0xe8 = Matrose
sprite-0xe9 = Wanderer
sprite-0xed = Kämpferin
sprite-0xee = Pokémon-Sammler
sprite-0xf0 = Pokémaniac
sprite-0xf1 = Käfermaniac
sprite-0xf2 = Ruinenmaniac
sprite-0xf3 = Hexe
sprite-0xf4 = Psycho
sprite-0xf5 = Ninjajunge
sprite-0xf6 = Hitzkopf
sprite-0xf7 = Vogelfänger
sprite-0xf8 = Drachenprofi
sprite-0xf9 = Gitarrist
sprite-0xfa = Pokémon Ranger
sprite-0xfb = Pokémon Ranger
sprite-0xfc = Schönheit
sprite-0xfd = Schirmdame
sprite-0xfe = Aromalady
sprite-0xff = Pokéfan
sprite-0x100 = Pokéfan
sprite-0x102 = Triathlet
sprite-0x103 = Triathlet
sprite-0x104 = Ass-Trainer
sprite-0x159 = Schwimmerin
sprite-0xec = Schwarzgurt
sprite-0x105 = Ass-Trainer
sprite-0x106 = Experte
sprite-0x110 = Träumerin
sprite-0x107 = Expertin
sprite-0x111 = Ass-Trainer
sprite-0x112 = Ass-Trainer
sprite-0x113 = Backpacker
sprite-0x114 = Raubein
sprite-0x115 = Halbstarke
sprite-0x116 = Taucher
sprite-0x117 = Taucherin
sprite-0x158 = Angler
sprite-0x15a = Schwimmer
sprite-0x15b = Planscher
sprite-0x1006 = Rihorn
sprite-0x1009 = Lucario
sprite-0x100f = Rihorn
sprite-0x1013 = Marill
sprite-0x1014 = Rihorn
sprite-0x101b = Groudon
sprite-0x101d = Kyogre
sprite-0x101f = Rayquaza
sprite-0x1021 = Latias
sprite-0x1022 = Latios
sprite-0x1023 = Latias
sprite-0x1024 = Latios
sprite-0x1025 = Maschock
sprite-0x1026 = Wingull
sprite-0x1029 = Kecleon
sprite-0x102a = Regirock
sprite-0x102b = Regice
sprite-0x102c = Registeel
sprite-0x102d = Fiffyen
sprite-0x102e = Eneco
sprite-0x102f = Zigzachs
sprite-0x1031 = Plusle
sprite-0x1032 = Minun
sprite-0x1033 = Meditie
sprite-0x1034 = Knilz
sprite-0x1035 = Bummelz
sprite-0x1036 = Roselia
sprite-0x1037 = Schwalbini
sprite-0x1039 = Flurmel
sprite-0x103a = Frizelbliz
sprite-0x103b = Altaria
sprite-0x103c = Fiffyen
sprite-0x103d = Groudon
sprite-0x103e = Kyogre
sprite-0x103f = Maschock

## tiles
# What each kind of use tile is: a cell of the map the player faces and presses A at, with no
# record behind it (spike 83). The game runs one script for each kind wherever it stands, and each
# of those shows one line of text file 155, which says what is there; the word here is taken from
# that line (spike 210). The PC's and the TV's are the game's own names for them. The PC's word is
# read from the ROM ahead of this one.
# the PC's own lines (archives.PC_LINES)
tile-0xd5 = PC
# text 56:138, the TV among the Secret Base decorations
tile-0xd7 = Fernseher
# text 155:0
tile-0xd8 = Pokémon-Objekte
# text 155:9
tile-0xd9 = Pokémon-Magazine
# text 155:2
tile-0xda = Gegenstände
# text 155:3
tile-0xdb = praktische Items
# text 155:4
tile-0xdc = Schränkchen
# text 155:6
tile-0xdd = Abfalleimer
# text 155:7
tile-0xde = Pokémon-Bücher
# text 155:10
tile-0xdf = Vase

## furniture
# What a piece of furniture is, by the game's shared script it runs: a record's own number from
# 0x7d0 up, or the one its zone's script runs for it (spike 210). Every vending machine runs one of
# 0x28f0 to 0x28f4, and is called what the game calls the one among the Secret Base decorations
# (text 56:144); the wardrobes say so (story 460:35).
# text 56:144
furniture-0x28f0 = Getränkeautomat
# text 56:144
furniture-0x28f1 = Getränkeautomat
# text 56:144
furniture-0x28f2 = Getränkeautomat
# text 56:144
furniture-0x28f3 = Getränkeautomat
# text 56:144
furniture-0x28f4 = Getränkeautomat
# story 460:35
furniture-0x284e = Kleiderschrank
# The elevators' word is the Mauville Hills computer's, story 264:15; the bedrooms', the lines the
# player's room shows.
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27da = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27db = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dc = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dd = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27de = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27df = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e0 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e1 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e2 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e3 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e4 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e5 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e6 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e7 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e8 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e9 = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27ea = Aufzug
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27eb = Aufzug
# clock: story 253:36, the player's room and the neighbour's
furniture-0x2956 = Uhr
# Wii U: story 253:43, both rooms
furniture-0x2961 = Wii U
# Town Map: text 114:442
furniture-0x2962 = Karte
# notebook: story 253:41, both rooms
furniture-0x2963 = Notizbuch
# notebook: Mom's, in both houses
furniture-0x2965 = Notizbuch

## places
# Furniture the game shows alike in many zones, each with a message of its own zone's, so named by
# its slot as the player's names file names one: zone, furniture, index (spike 211). A slot is in a
# group where its message opens as the group's does in any one language; Omega Ruby and Alpha
# Sapphire have the same.
# bed: story 341:8, "There's a bed.", in the Magma Hideout
place-0xaa-furniture-0 = Bett
# bed
place-0xaa-furniture-1 = Bett
# bed
place-0xaa-furniture-2 = Bett
# bed
place-0xaa-furniture-3 = Bett
# bed
place-0xaa-furniture-4 = Bett
# bed
place-0xaa-furniture-5 = Bett
# bed
place-0xaa-furniture-6 = Bett
# bed
place-0xaa-furniture-7 = Bett
# bed: story 420:16, in the Aqua Hideout
place-0x5d-furniture-0 = Bett
# bed
place-0x5d-furniture-1 = Bett
# bed
place-0x5d-furniture-2 = Bett
# bed
place-0x5d-furniture-3 = Bett
# bed
place-0x5d-furniture-4 = Bett
# bed
place-0x5d-furniture-5 = Bett
# bed
place-0x5d-furniture-6 = Bett
# bed
place-0x5d-furniture-7 = Bett
# bed: story 169:14, at the Weather Institute
place-0x188-furniture-0 = Bett
# bed
place-0x188-furniture-1 = Bett
# bed: story 70:0, "It's a bed.", on the S.S. Tidal
place-0xda-furniture-0 = Bett
# Pokémon Journal: story 58:5, "Aha! Pokémon Journal", in the Pokémon Centers
place-0xe4-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0xe8-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0xec-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0xf0-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0xf6-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0xfd-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x103-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x109-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x116-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x11c-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x12d-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x135-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x14a-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x155-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x161-furniture-0 = Pokémon-Journal
# Pokémon Journal
place-0x206-furniture-0 = Pokémon-Journal
# Hoenn Rangers: story 587:13, "Hoenn's Local Heroes / The Hoenn Rangers Coexistence Force!": posters, figures, a face board
place-0x115-furniture-5 = Hoenn-Ranger
# Hoenn Rangers
place-0x115-furniture-6 = Hoenn-Ranger
# Hoenn Rangers
place-0x143-furniture-4 = Hoenn-Ranger
# Hoenn Rangers
place-0x143-furniture-5 = Hoenn-Ranger
# Hoenn Rangers
place-0x148-furniture-0 = Hoenn-Ranger
# Hoenn Rangers
place-0x151-furniture-1 = Hoenn-Ranger
# Hoenn Rangers
place-0x151-furniture-2 = Hoenn-Ranger
# Hoenn Rangers
place-0x188-furniture-4 = Hoenn-Ranger
# Hoenn Rangers
place-0x188-furniture-5 = Hoenn-Ranger
# Hoenn Rangers
place-0x1c2-furniture-10 = Hoenn-Ranger
# Hoenn Rangers
place-0x1c2-furniture-11 = Hoenn-Ranger
# Hoenn Rangers
place-0x20d-furniture-0 = Hoenn-Ranger
# locked door: story 206:0, the Trick House's scroll doors
place-0x175-furniture-0 = verschlossene Tür
# locked door
place-0x176-furniture-0 = verschlossene Tür
# locked door
place-0x177-furniture-0 = verschlossene Tür
# locked door
place-0x178-furniture-0 = verschlossene Tür
# locked door
place-0x179-furniture-0 = verschlossene Tür
# locked door
place-0x17a-furniture-0 = verschlossene Tür
# Project AZOTH: story 341:0, "PROJECT AZOTH / File No. 1", in both hideouts
place-0xaa-furniture-8 = Projekt AZOTH
# Project AZOTH
place-0xaa-furniture-9 = Projekt AZOTH
# Project AZOTH
place-0xaa-furniture-10 = Projekt AZOTH
# Project AZOTH
place-0xaa-furniture-11 = Projekt AZOTH
# Project AZOTH
place-0xab-furniture-1 = Projekt AZOTH
# Project AZOTH
place-0x5d-furniture-8 = Projekt AZOTH
# Project AZOTH
place-0x5d-furniture-9 = Projekt AZOTH
# Project AZOTH
place-0x5d-furniture-10 = Projekt AZOTH
# Project AZOTH
place-0x5d-furniture-11 = Projekt AZOTH
# Project AZOTH
place-0x5e-furniture-1 = Projekt AZOTH
# Team Magma flag: story 338:0, "It's the Team Magma flag!"
place-0xad-furniture-0 = Banner von Team Magma
# Team Magma flag
place-0xad-furniture-1 = Banner von Team Magma
# Team Magma flag
place-0xae-furniture-2 = Banner von Team Magma
# Team Aqua flag: story 417:4, "It's the Team Aqua flag!"
place-0x60-furniture-4 = Banner von Team Aqua
# Team Aqua flag
place-0x60-furniture-5 = Banner von Team Aqua
# Team Aqua flag
place-0x61-furniture-2 = Banner von Team Aqua
# Azurill Doll: text 56:111
place-0xdf-furniture-0 = Azurill-Puppe
# Azurill Doll: text 56:111
place-0xe1-furniture-0 = Azurill-Puppe
# TV: text 56:138
place-0xdf-furniture-2 = Fernseher
# TV: text 56:138
place-0xe1-furniture-1 = Fernseher
# Azurill Doll: text 56:111
place-0x18f-furniture-0 = Azurill-Puppe
# ice rock: story 378:0, "It's a rock that is covered in ice.", in Shoal Cave
place-0x86-furniture-0 = Eisfelsen
# moss rock: story 432:45, "The surface is covered with moss.", in Petalburg Woods
place-0x52-furniture-2 = Moosfelsen
# tree house: story 536:0, "The tree houses of Fortree are great!", each language's
# word from it: Fortree City's houses up its trees, zone 0x11, warps 3 to 8, the Secret Base
# Guild's among them, which the game names nowhere and were said "passage"
place-0x11-warp-3 = Baumhaus
place-0x11-warp-4 = Baumhaus
place-0x11-warp-5 = Baumhaus
place-0x11-warp-6 = Baumhaus
place-0x11-warp-7 = Baumhaus
place-0x11-warp-8 = Baumhaus
