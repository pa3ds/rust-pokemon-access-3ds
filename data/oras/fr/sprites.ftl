### What to call the people and things on ORAS's maps in French, when nothing better is known.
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
sprite-0x118 = Maman
# Professor Birch: "Did you get to meet Professor Birch?" (story 253:11)
sprite-0x13e = Professeur Seko
# Professor Birch: the same Birch, on Route 101 and in his lab
sprite-0xb3 = Professeur Seko
# Nurse: wally.ctm: "Welcome to the Pokémon Center", in two Centers on two saves
sprite-0x12a = Infirmière
# Mr. Briney: "Mr. Briney's Cottage" (system 33:383) and story 559:13
sprite-0x11b = M. Marco
# Captain Stern: "handed the Scanner to Captain Stern." (story 589:60)
sprite-0x135 = Capitaine Poupe
# Professor Cozmo: "Y-you see... Professor Cozmo..." (story 36:14)
sprite-0x136 = Professeur Kosmo
# Lanette: "I'm Lanette." (story 40:2)
sprite-0x161 = Annette
# Mr. Stone: "Mr. Stone updated your PokeNav Plus!" (story 559:2)
sprite-0x11a = M. Rochard
# Looker: the "Looker Ticket" (system 114:712)
sprite-0xd7 = Beladonis
# Tate: "Liza and Tate" (system 123:107), the boy named first but in English
sprite-0xc1 = Lévy
# Liza: the same, the girl
sprite-0xc2 = Tatia
# Lisia: "That performance by Lisia and Ali just now was amazing!" (story 39:7)
sprite-0xd2 = Atalante
# Mr. Bonding: "I'm Mr. Bonding, the expert on O-Powers!" (story 570:43)
sprite-0x134 = Pierce Hanlov
# Game Director: "I'm the Game Director." (story 530:0)
sprite-0x139 = Réalisateur du jeu
# Wailmer: its model names Nidoran♂ too, and draws Wailmer's body
sprite-0x1030 = Wailmer

# Shared looks the game never names, called what the ROM's own id for the sprite says they are
# (file 94, `spikes/85_rom_names.py sprite`), since everyone drawn as one hears the same word:
# WOMAN_RS is Mrs. Birch in Littleroot and a woman in 27 other zones. A `_ROOM_RS` sprite is
# the same look indoors. Every one here stands on ORAS's maps; STOPPER3, an invisible blocker
# outside Mauville Gym, is left out.
# Young man: BROTHER_RS: Littleroot and Route 101
sprite-0x119 = Jeune homme
# Little boy: CHILDBOY_RS
sprite-0x11c = Petit garçon
# Little boy: CHILDBOY_ROOM_RS
sprite-0x150 = Petit garçon
# Little girl: CHILDGIRL_RS
sprite-0x11d = Petite fille
# Little girl: CHILDGIRL_ROOM_RS
sprite-0x151 = Petite fille
# Old man: OLDMAN_RS
sprite-0x11e = Vieil homme
# Old man: OLDMAN_ROOM_RS
sprite-0x152 = Vieil homme
# Old woman: OLDWOMAN_RS
sprite-0x11f = Vieille dame
# Old woman: OLDWOMAN_ROOM_RS
sprite-0x153 = Vieille dame
# Big man: BIGMAN1_RS
sprite-0x120 = Homme costaud
# Big man: BIGMAN2_RS
sprite-0x121 = Homme costaud
# Big man: BIGMAN1_ROOM_RS
sprite-0x154 = Homme costaud
# Big man: BIGMAN2_ROOM_RS
sprite-0x155 = Homme costaud
# Big man: BIGMAN, X's sprite, once in ORAS
sprite-0x70 = Homme costaud
# Middle-aged man: OYAJI1_RS: Mauville, as are the four after it
sprite-0x122 = Homme d’âge mûr
# Middle-aged man: OYAJI2_RS
sprite-0x123 = Homme d’âge mûr
# Middle-aged man: OYAJI3_RS
sprite-0x124 = Homme d’âge mûr
# Middle-aged man: OYAJI4_RS
sprite-0x125 = Homme d’âge mûr
# Middle-aged man: OYAJI5_RS
sprite-0x126 = Homme d’âge mûr
# Woman: WOMAN_RS
sprite-0x128 = Femme
# Woman: WOMAN2_RS
sprite-0x142 = Femme
# Woman: WOMAN_ROOM_RS
sprite-0x156 = Femme
# Man: MAN_RS
sprite-0x132 = Homme
# Man: MAN_ROOM_RS
sprite-0x157 = Homme
# Man: MAN1, X's sprite, once in ORAS
sprite-0x31 = Homme
# Girl: GIRL_RS
sprite-0x131 = Jeune fille
# Young man: COUPLE_M_RS: the young couples' man
sprite-0x10c = Jeune homme
# Young woman: COUPLE_F_RS: and woman
sprite-0x10d = Jeune femme
# Twin: TWIN1_RS
sprite-0x10a = Jumelle
# Twin: TWIN2_RS
sprite-0x10b = Jumelle
# Trick Master: KARAKURI_RS, "They call me... The Trick Master!" (story 208:9)
sprite-0x127 = Maître des Pièges
# Man in sunglasses: SUNGLASS_RS
sprite-0x129 = Homme à lunettes de soleil
# Clerk: SHOP_M_RS
sprite-0x12b = Vendeur
# Receptionist: INFORMATION_RS
sprite-0x12c = Réceptionniste
# Receptionist: INFORMATIONW, X's sprite
sprite-0x3e = Réceptionniste
# Gym guide: DANPEI_RS: in all eight Gym towns, as X's DANPEI is in all eight Gyms
sprite-0x12d = Guide de l’Arène
# Delivery person: DELIVER1_RS: in all sixteen Pokémon Centers
sprite-0x12e = Livreur
# Delivery person: DELIVER2_RS: likewise
sprite-0x12f = Livreur
# Assistant: ASSISTANT_M_RS
sprite-0x133 = Assistant
# Assistant: ASSISTANTM, X's sprite
sprite-0x5f = Assistant
# Woman in a kimono: KIMONO3_RS
sprite-0x137 = Femme en kimono
# Office worker: OFFICEWORKER_RS
sprite-0x140 = Employé de bureau
# Boy playing a game: GAMEBOY_RS
sprite-0x141 = Garçon qui joue
# Reporter: REPORTER_RS
sprite-0x108 = Journaliste
# Cameraman: CAMERAMAN_RS
sprite-0x109 = Caméraman
# Older teammate: ELDER_RS: the elder of each pair of Teammates, Anna & Meg and three more (spike 193)
sprite-0x10e = Aîné de l’équipe
# Younger teammate: JUNIOR_RS: and the younger
sprite-0x10f = Cadet de l’équipe

# Trainers' looks the ROM leaves unnamed, one trainer or none of a class standing as each, or a
# pair class beside the class (spike 90); called by the class their id and their trainers share.
# Schoolkid: text 21:135
sprite-0xdd = Élève
# Schoolkid: text 21:135
sprite-0x145 = Élève
# Schoolkid: text 21:136
sprite-0x146 = Élève
# Youngster: text 21:129
sprite-0x143 = Gamin
# Lass: text 21:131
sprite-0x144 = Fillette
# Hiker: text 21:156
sprite-0x147 = Montagnard
# Aroma Lady: text 21:132
sprite-0x148 = Aromathérapeute
# Swimmer ♂: text 21:138
sprite-0xe5 = Nageur
# Tuber: text 21:142
sprite-0x15c = Fille à la Bouée
# Pokémon Breeder: text 21:152
sprite-0xea = Éleveur
# Pokémon Breeder: text 21:153
sprite-0xeb = Éleveuse
# Fisherman: text 21:134
sprite-0xef = Pêcheur
# Triathlete: text 21:143
sprite-0x101 = Triathlète
# Ace Trainer: text 21:148
sprite-0x149 = Topdresseur
# Ace Trainer: text 21:149
sprite-0x14a = Topdresseur
# Expert: text 21:161
sprite-0x14b = Expert
# Expert: text 21:189
sprite-0x14c = Experte
# Street Thug: text 21:227
sprite-0x14d = Terreur
# Delinquent: text 21:228
sprite-0x14e = Terreur

# Things standing on the map that the game never names, called by a word of the line it shows.
# bush: story 254:3, the line Cut asks with
sprite-0x200b = arbuste
# cracked boulder: story 254:1, the line Rock Smash asks with
sprite-0x200c = rocher fissuré
# big boulder: story 254:5, the line Strength asks with
sprite-0x2009 = gros rocher

# Things standing on the map, by the model their sprite's record in a/1/3/7 draws (spike 211), and
# called what the game calls that thing among the Secret Base decorations (text 56) or the items
# (text 114).
# Mega Stone: story 330:64
sprite-0x203d = Méga-Gemme
# BAG: story 202:23
sprite-0x2049 = Sacoche du Professeur Seko
# Azurill Doll: text 56:111
sprite-0x204a = Poupée Azurill
# Skitty Doll: text 56:112
sprite-0x204b = Poupée Skitty
# Swablu Doll: text 56:113
sprite-0x204c = Poupée Tylton
# Lapras Doll: text 56:120
sprite-0x204d = Poupée Lokhlass
# Snorlax Doll: text 56:118
sprite-0x204e = Poupée Ronflex
# Blue Orb: text 114:535
sprite-0x204f = Gemme Bleue
# Red Orb: text 114:534
sprite-0x2050 = Gemme Rouge
# mysterious ring: story 141:0
sprite-0x2055 = cercle mystérieux
# Magma Suit: text 114:741
sprite-0x2056 = Scaphandre Magma
# Aqua Suit: text 114:742
sprite-0x2057 = Scaphandre Aqua
# Shoal Salt: text 114:70
sprite-0x2058 = Sel Tréfonds
# Shoal Shell: text 114:71
sprite-0x2059 = Coquille Tréfonds
# letter: LETTER: in Steven's house; the item, text 114:725, is the one to him
sprite-0x205b = lettre

# The game's own words for the story's people, for kinds of trainer and for the Pokémon on
# the map, as `archives` reads them (findings, spikes 90 and 193):
# spikes/91_names_in_languages.py table fr.
sprite-0xb4 = Timmy
sprite-0xb5 = Timmy
sprite-0xb6 = Pierre
sprite-0xb7 = Damien
sprite-0xb8 = Spectra
sprite-0xb9 = Glacia
sprite-0xba = Aragon
sprite-0xbb = Roxanne
sprite-0xbc = Bastien
sprite-0xbd = Voltère
sprite-0xbe = Adriane
sprite-0xbf = Norman
sprite-0xc0 = Alizée
sprite-0xc3 = Marc
sprite-0xc4 = Max
sprite-0xc5 = Kelvin
sprite-0xc6 = Courtney
sprite-0xc9 = Arthur
sprite-0xca = Matthieu
sprite-0xcb = Sarah
sprite-0xd3 = Millepertuis
sprite-0xd4 = Amaryllis
sprite-0x13a = Flora
sprite-0x13b = Brice
sprite-0x13c = Flora
sprite-0x13d = Brice
sprite-0x13f = Norman
sprite-0x15d = Bastien
sprite-0x15e = Spectra
sprite-0x15f = Alizée
sprite-0x160 = Damien
sprite-0xc7 = Team Magma Sbire
sprite-0xc8 = Team Magma Sbire
sprite-0xcc = Team Aqua Sbire
sprite-0xcd = Team Aqua Sbire
sprite-0xda = Gamin
sprite-0xdb = Fillette
sprite-0xdc = Scout
sprite-0xde = Élève
sprite-0xdf = Fan de Camping
sprite-0xe0 = Fan de Pique-Nique
sprite-0xe1 = Richard
sprite-0xe2 = Mademoiselle
sprite-0xe3 = Garçon à la Bouée
sprite-0xe4 = Fille à la Bouée
sprite-0xe6 = Nageuse
sprite-0xe7 = Gentleman
sprite-0xe8 = Marin
sprite-0xe9 = Montagnard
sprite-0xed = Combattante
sprite-0xee = Collectionneur
sprite-0xf0 = Pokémaniac
sprite-0xf1 = Entomomaniac
sprite-0xf2 = Ruinemaniac
sprite-0xf3 = Mystimaniac
sprite-0xf4 = Kinésiste
sprite-0xf5 = Ninja Amateur
sprite-0xf6 = Saltimbanque
sprite-0xf7 = Ornithologue
sprite-0xf8 = Dracologue
sprite-0xf9 = Guitariste
sprite-0xfa = Pokémon Ranger
sprite-0xfb = Pokémon Ranger
sprite-0xfc = Canon
sprite-0xfd = Sœur Parasol
sprite-0xfe = Aromathérapeute
sprite-0xff = Pokéfan
sprite-0x100 = Pokéfan
sprite-0x102 = Triathlète
sprite-0x103 = Triathlète
sprite-0x104 = Topdresseur
sprite-0x159 = Nageuse
sprite-0xec = Karatéka
sprite-0x105 = Topdresseur
sprite-0x106 = Expert
sprite-0x110 = Fillette de Conte
sprite-0x107 = Experte
sprite-0x111 = Topdresseur
sprite-0x112 = Topdresseur
sprite-0x113 = Randonneur
sprite-0x114 = Terreur
sprite-0x115 = Terreur
sprite-0x116 = Plongeur
sprite-0x117 = Pêcheuse de Perles
sprite-0x158 = Pêcheur
sprite-0x15a = Nageur
sprite-0x15b = Garçon à la Bouée
sprite-0x1006 = Rhinocorne
sprite-0x1009 = Lucario
sprite-0x100f = Rhinocorne
sprite-0x1013 = Marill
sprite-0x1014 = Rhinocorne
sprite-0x101b = Groudon
sprite-0x101d = Kyogre
sprite-0x101f = Rayquaza
sprite-0x1021 = Latias
sprite-0x1022 = Latios
sprite-0x1023 = Latias
sprite-0x1024 = Latios
sprite-0x1025 = Machopeur
sprite-0x1026 = Goélise
sprite-0x1029 = Kecleon
sprite-0x102a = Regirock
sprite-0x102b = Regice
sprite-0x102c = Registeel
sprite-0x102d = Medhyèna
sprite-0x102e = Skitty
sprite-0x102f = Zigzaton
sprite-0x1031 = Posipi
sprite-0x1032 = Négapi
sprite-0x1033 = Méditikka
sprite-0x1034 = Balignon
sprite-0x1035 = Parecool
sprite-0x1036 = Rosélia
sprite-0x1037 = Nirondelle
sprite-0x1039 = Chuchmur
sprite-0x103a = Dynavolt
sprite-0x103b = Altaria
sprite-0x103c = Medhyèna
sprite-0x103d = Groudon
sprite-0x103e = Kyogre
sprite-0x103f = Machopeur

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
tile-0xd8 = objets Pokémon colorés
# text 155:9
tile-0xd9 = magazines Pokémon
# text 155:2
tile-0xda = objets bien rangés
# text 155:3
tile-0xdb = objets utiles
# text 155:4
tile-0xdc = objets Pokémon
# text 155:6
tile-0xdd = poubelle
# text 155:7
tile-0xde = albums de Pokémon
# text 155:10
tile-0xdf = vase

## furniture
# What a piece of furniture is, by the game's shared script it runs: a record's own number from
# 0x7d0 up, or the one its zone's script runs for it (spike 210). Every vending machine runs one of
# 0x28f0 to 0x28f4, and is called what the game calls the one among the Secret Base decorations
# (text 56:144); the wardrobes say so (story 460:35).
# text 56:144
furniture-0x28f0 = distributeur
# text 56:144
furniture-0x28f1 = distributeur
# text 56:144
furniture-0x28f2 = distributeur
# text 56:144
furniture-0x28f3 = distributeur
# text 56:144
furniture-0x28f4 = distributeur
# story 460:35
furniture-0x284e = meuble
# The elevators' word is the Mauville Hills computer's, story 264:15; the bedrooms', the lines the
# player's room shows.
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27da = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27db = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dc = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dd = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27de = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27df = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e0 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e1 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e2 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e3 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e4 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e5 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e6 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e7 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e8 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e9 = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27ea = ascenseur
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27eb = ascenseur
# clock: story 253:36, the player's room and the neighbour's
furniture-0x2956 = horloge
# Wii U: story 253:43, both rooms
furniture-0x2961 = Wii U
# Town Map: text 114:442
furniture-0x2962 = Carte
# notebook: story 253:41, both rooms
furniture-0x2963 = cahier
# notebook: Mom's, in both houses
furniture-0x2965 = cahier

## places
# Furniture the game shows alike in many zones, each with a message of its own zone's, so named by
# its slot as the player's names file names one: zone, furniture, index (spike 211). A slot is in a
# group where its message opens as the group's does in any one language; Omega Ruby and Alpha
# Sapphire have the same.
# bed: story 341:8, "There's a bed.", in the Magma Hideout
place-0xaa-furniture-0 = lit
# bed
place-0xaa-furniture-1 = lit
# bed
place-0xaa-furniture-2 = lit
# bed
place-0xaa-furniture-3 = lit
# bed
place-0xaa-furniture-4 = lit
# bed
place-0xaa-furniture-5 = lit
# bed
place-0xaa-furniture-6 = lit
# bed
place-0xaa-furniture-7 = lit
# bed: story 420:16, in the Aqua Hideout
place-0x5d-furniture-0 = lit
# bed
place-0x5d-furniture-1 = lit
# bed
place-0x5d-furniture-2 = lit
# bed
place-0x5d-furniture-3 = lit
# bed
place-0x5d-furniture-4 = lit
# bed
place-0x5d-furniture-5 = lit
# bed
place-0x5d-furniture-6 = lit
# bed
place-0x5d-furniture-7 = lit
# bed: story 169:14, at the Weather Institute
place-0x188-furniture-0 = lit
# bed
place-0x188-furniture-1 = lit
# bed: story 70:0, "It's a bed.", on the S.S. Tidal
place-0xda-furniture-0 = lit
# Pokémon Journal: story 58:5, "Aha! Pokémon Journal", in the Pokémon Centers
place-0xe4-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0xe8-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0xec-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0xf0-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0xf6-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0xfd-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x103-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x109-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x116-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x11c-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x12d-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x135-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x14a-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x155-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x161-furniture-0 = Gazette Pokémon
# Pokémon Journal
place-0x206-furniture-0 = Gazette Pokémon
# Hoenn Rangers: story 587:13, "Hoenn's Local Heroes / The Hoenn Rangers Coexistence Force!": posters, figures, a face board
place-0x115-furniture-5 = Hoenngers
# Hoenn Rangers
place-0x115-furniture-6 = Hoenngers
# Hoenn Rangers
place-0x143-furniture-4 = Hoenngers
# Hoenn Rangers
place-0x143-furniture-5 = Hoenngers
# Hoenn Rangers
place-0x148-furniture-0 = Hoenngers
# Hoenn Rangers
place-0x151-furniture-1 = Hoenngers
# Hoenn Rangers
place-0x151-furniture-2 = Hoenngers
# Hoenn Rangers
place-0x188-furniture-4 = Hoenngers
# Hoenn Rangers
place-0x188-furniture-5 = Hoenngers
# Hoenn Rangers
place-0x1c2-furniture-10 = Hoenngers
# Hoenn Rangers
place-0x1c2-furniture-11 = Hoenngers
# Hoenn Rangers
place-0x20d-furniture-0 = Hoenngers
# locked door: story 206:0, the Trick House's scroll doors
place-0x175-furniture-0 = porte fermée à clé
# locked door
place-0x176-furniture-0 = porte fermée à clé
# locked door
place-0x177-furniture-0 = porte fermée à clé
# locked door
place-0x178-furniture-0 = porte fermée à clé
# locked door
place-0x179-furniture-0 = porte fermée à clé
# locked door
place-0x17a-furniture-0 = porte fermée à clé
# Project AZOTH: story 341:0, "PROJECT AZOTH / File No. 1", in both hideouts
place-0xaa-furniture-8 = Projet AZOTH
# Project AZOTH
place-0xaa-furniture-9 = Projet AZOTH
# Project AZOTH
place-0xaa-furniture-10 = Projet AZOTH
# Project AZOTH
place-0xaa-furniture-11 = Projet AZOTH
# Project AZOTH
place-0xab-furniture-1 = Projet AZOTH
# Project AZOTH
place-0x5d-furniture-8 = Projet AZOTH
# Project AZOTH
place-0x5d-furniture-9 = Projet AZOTH
# Project AZOTH
place-0x5d-furniture-10 = Projet AZOTH
# Project AZOTH
place-0x5d-furniture-11 = Projet AZOTH
# Project AZOTH
place-0x5e-furniture-1 = Projet AZOTH
# Team Magma flag: story 338:0, "It's the Team Magma flag!"
place-0xad-furniture-0 = drapeau de la Team Magma
# Team Magma flag
place-0xad-furniture-1 = drapeau de la Team Magma
# Team Magma flag
place-0xae-furniture-2 = drapeau de la Team Magma
# Team Aqua flag: story 417:4, "It's the Team Aqua flag!"
place-0x60-furniture-4 = drapeau de la Team Aqua
# Team Aqua flag
place-0x60-furniture-5 = drapeau de la Team Aqua
# Team Aqua flag
place-0x61-furniture-2 = drapeau de la Team Aqua
# Azurill Doll: text 56:111
place-0xdf-furniture-0 = Poupée Azurill
# Azurill Doll: text 56:111
place-0xe1-furniture-0 = Poupée Azurill
# TV: text 56:138
place-0xdf-furniture-2 = TV
# TV: text 56:138
place-0xe1-furniture-1 = TV
# Azurill Doll: text 56:111
place-0x18f-furniture-0 = Poupée Azurill
# ice rock: story 378:0, "It's a rock that is covered in ice.", in Shoal Cave
place-0x86-furniture-0 = pierre glacée
# moss rock: story 432:45, "The surface is covered with moss.", in Petalburg Woods
place-0x52-furniture-2 = pierre mousse
# tree house: story 536:0, "The tree houses of Fortree are great!", each language's
# word from it: Fortree City's houses up its trees, zone 0x11, warps 3 to 8, the Secret Base
# Guild's among them, which the game names nowhere and were said "passage"
place-0x11-warp-3 = cabane
place-0x11-warp-4 = cabane
place-0x11-warp-5 = cabane
place-0x11-warp-6 = cabane
place-0x11-warp-7 = cabane
place-0x11-warp-8 = cabane
