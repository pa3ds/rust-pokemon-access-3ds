### What to call the people and things on Sun and Moon's maps that the ROM's own rules leave unnamed, in es.
###
### A key is the model a person is drawn as, model n file n of a/1/9/6 (findings, spike
### 291). A name is looked for in order: what the player has called them, then what the
### game itself calls them, out of the player's own ROM (`sm.rom.gametext`), and only then
### this file. Each table names what the English one does, and each entry says where
### it came from: the ROM's own class and trainer names in this language, ORAS's table's
### word for townsfolk, the story text's, or pa3ds's own. Townsfolk are named by their
### look (their textures) and what they say, so their words are the least sure here.

## sprites
# The story's people, who battle never or as another model.
# Mom: model 0x21, tr0032, standing only in Route 1's zones, the player's house and its rooms, with her Meowth; the word X's table calls the player's mother in this language
sprite-0x21 = Mamá
# Professor Kukui: model 0x5, tr0004, a lab coat, glasses and a cap, on Route 1 by his lab and at the Pokémon League, his battles drawn as 0x11b; "That's got to be Professor Kukui"
sprite-0x5 = Profesor Kukui
# Lillie: model 0x2, tr0001, the white dress, the sun hat and braided blond hair; "Please, you have to help save Nebby!" on Mahalo Trail; "You can call me Lillie."
sprite-0x2 = Lylia
# Lillie: model 0x3, tr0002, her later outfit, a white top, a ponytail and a pink skirt, on Poni and at the altars
sprite-0x3 = Lylia
# The story's people the ROM names, whose look it cannot tell from a crowd's: the ROM's words
# Ilima: class 151, no trainers, every byte but its model Ilima's class 38's; pink hair, at his trial in Verdant Cavern and in Hau'oli
sprite-0x14 = Capitán Liam
# Lana: class 152, no trainers, Lana's class 44's but its model; Brooklet Hill, her trial
sprite-0x16 = Capitán Nereida
# Kiawe: class 43, Kiawe the one trainer; Wela Volcano Park, Paniola
sprite-0x15 = Capitán Kiawe
# Mallow: class 45, Mallow the one trainer; Lush Jungle, her trial
sprite-0x17 = Capitán Lulú
# Sophocles: class 142, Sophocles the one trainer; Hokulani Observatory
sprite-0x18 = Capitán Chris
# Mina: class 153, Mina the one trainer; Poni Gauntlet, Vast Poni Canyon
sprite-0x1a = Capitán Rika
# Nanu: class 50, no trainers, Nanu's class 141's but its model; Po Town, Malie, the altars
sprite-0x1d = Kahuna Denio
# Lusamine: class 71, Lusamine the one trainer; Aether Paradise, the altars
sprite-0x7 = Presidenta Æther Samina
# Guzma: class 140, Guzma the one trainer; Hau'oli, Route 2
sprite-0xf = Jefe del Team Skull Guzmán
# Plumeria: class 79, Plumeria the one trainer; Route 13
sprite-0x11 = Comandante Skull Francine
# Ryuki: class 143, Ryuki the one trainer
sprite-0x20 = Olano
# Red: class 83, Red the one trainer; the Battle Tree
sprite-0x24 = Rojo
# Blue: class 84, Blue the one trainer; the Battle Tree
sprite-0x25 = Azul
# Sina: class 166, Sina the one trainer; Heahea, Route 16
sprite-0x27 = Sina
# Anabel: class 171, Anabel the one trainer; Routes 2, 8 and 13, beside Looker
sprite-0x2a = Destra
# Zossie: model 0x15b, no class of trainers, small, an orange braid, beside Dulse in the Ultra games; "An Alola to you!" (us_aether_paradise_story); the word the game calls Dulse and Soliera by, and her name, the system text's file 58 line 55
sprite-0x15b = Unidad Ultra Zoe
# Phyco: model 0x15d, no class of trainers, beside Soliera in the Ultra games; "This is Captain Phyco. And I am Soliera." (us_nebby_story_finale_3); the same word, and his name, file 58 line 57
sprite-0x15d = Unidad Ultra Siro
# The Royal: class 92, The Royal the one trainer; the Battle Royal Dome
sprite-0x2e = Royale
# Looks many share: the ROM's word for the class
# Trial Guide: class 42, the Trial Guide Ben its one trainer, but standing at every island's trials
sprite-0x6b = Ayudante de Prueba
# Bellhop: class 55, the Bellhop Jody its one trainer, but in both hotels
sprite-0x60 = Botones
# Firefighter: class 56, the Firefighter Alex its one trainer, but in Heahea, Malie and Route 13
sprite-0x61 = Bombero
# Worker: class 58's word: a uniform; "we've compacted the soil with a good Bulldoze", the roads City Hall keeps
sprite-0x3f = Operario
# Police Officer: class 52's word: a police uniform and a riding helmet; "I can patrol even the peak of a mountain"
sprite-0xbb = Policía
# Townsfolk, by their look and their words: ORAS's table's word
# Clerk: a blue uniform shirt; the shops', the mall's and the ferry terminals' staff
sprite-0x40 = Dependiente
# Receptionist: a dark suit and tie; "Welcome to the mall!", the hotel's, the Battle Royal Dome's
sprite-0x41 = Recepcionista
# Old man: white hair, a lined forehead; "Opening a window lets night come creeping in"
sprite-0x3d = Anciano
# Old man: grey hair and a moustache; Iki Town's talk of "Old Hala"
sprite-0x102 = Anciano
# Old woman: grey hair in a bun, a lined forehead; "Time to lend a hand, Meowth!"
sprite-0x3e = Anciana
# Woman: long brown hair, pink; "Our family is growing!"
sprite-0x36 = Mujer
# Woman: long brown hair, red and pink; "Welcome to the Alola tourist bureau!"
sprite-0x37 = Mujer
# Woman: brown hair, a pink cardigan; "But, honey, I heard you can fish up..."
sprite-0x38 = Mujer
# Woman: "My son had his hair styled like a Pikipek", "that hubby of mine!"
sprite-0x3b = Mujer
# Young woman: dark hair, a skirt; "It takes an adult to appreciate both the bitter and the sweet"
sprite-0x34 = Mujer joven
# Young man: a light blue shirt; "My little brother...", "We're going to get married!"
sprite-0x35 = Joven
# Young man: 0x35's clothes and a riding helmet, on Route 2
sprite-0x8a = Joven
# Young man: "Everyone who works on the ranch loves a good Pokémon battle!"
sprite-0x33 = Joven
# Man: a flowered shirt; "When I see her roughhousing with my little girl"
sprite-0x3a = Hombre
# Man: 0x3a's clothes and a riding helmet, in Hau'oli Cemetery
sprite-0xc5 = Hombre
# Man: a cap; "My house is overrun with kids and Pokémon"
sprite-0x39 = Hombre
# Middle-aged man: "I'd love to perform my best song up on stage someday", "Welcome to Malie City!"
sprite-0x3c = Hombre de mediana edad
# Little boy: a red cap; "Granny! Please! You've gotta buy me a Masked Royal mask!"
sprite-0x31 = Niño
# Little boy: 0x31's look; "I just got a Mewtwo through Wonder Trade!!!"
sprite-0x138 = Niño
# Little boy: spiky blond hair, sandals; "Wow! A Trainer!", "Pokémon are in space, too? Wow!"
sprite-0x30 = Niño
# Little boy: a cap; "I wanna get carried around in Pelipper's beak, too!"
sprite-0x32 = Niño
# Little boy: 0x32's look; "I really want your Psyduck! Come on, let's trade again!"
sprite-0x139 = Niño
# Little boy: 0x32's look and a riding helmet, in Heahea
sprite-0xb9 = Niño
# Others the ROM never names
# Wicke: purple hair; only at Aether Paradise; "My name is Wicke." (the story text's name in each language)
sprite-0xa = Zyra
# Looker: a trench coat; Routes 2, 8 and 13, Seafolk Village, Aether Paradise, beside Anabel; "Mr. Looker?" (the story text's name in each language)
sprite-0x26 = Handsome
# Professor Samson Oak: model 0x23, sunglasses, a flowered shirt and a watch, everyone drawn as it in all four games; "I'm Oak—Samson Oak. I'm a Pokémon researcher" (Sun's story text 383 line 3), the story text's name in each language with its word for a professor
sprite-0x23 = Profesor Gabriel Oak
# Delivery person: model 0xb8, a striped shirt and an apron, in every Pokémon Center while a Mystery Gift waits, in the Shopping District and in Pikachu Valley, each handing one over; "I've got Mystery Gifts here with your name on them" (Sun's story text 372 line 0); the word X's table has
sprite-0xb8 = Repartidor
# Poké Ball: tr1000, red and white, the three Hala carries in Iki Town and throws to send the starters out, drawn only through the throw (spike 321); the game's word for the item in this language
sprite-0xc8 = Poké Ball
# Meowth statue: in three rooms of Team Rocket's Castle in the Ultra games, drawn as a person's model; "The Meowth statue is looking straight ahead." (Ultra Sun's story text 446 lines 0 and 1), the game's own word in each language
sprite-0x172 = estatua de Meowth
# The spots a wild Pokémon leaps out at, listed only while the game shows them: the
# field's models it0001_00_grass to it0005_00_water, 0x72 to 0x76, the same in Sun and
# Ultra Sun; pa3ds's own words, the grass as X and Y's is called. Wimpod's, 0x78, is
# named by the ROM.
sprite-0x72 = hierba que se agita
sprite-0x73 = nube de arena
sprite-0x74 = nube de polvo
sprite-0x75 = sombra
sprite-0x76 = chapoteo

## persons
# Somebody whose look a crowd shares, named by the shared script they run when talked to (a/0/9/2), as furniture is.
# Café owner: cases 5290 to 5304, behind the counter of each Pokémon Center's café in all four games and nobody else, drawn as model 0x3d, an old man; "Welcome to the Pokémon Center Café!" (Sun's story text 5 line 0); pa3ds's own words
person-0x14aa = Dueño de la cafetería
person-0x14ab = Dueño de la cafetería
person-0x14ac = Dueño de la cafetería
person-0x14ad = Dueño de la cafetería
person-0x14ae = Dueño de la cafetería
person-0x14af = Dueño de la cafetería
person-0x14b0 = Dueño de la cafetería
person-0x14b1 = Dueño de la cafetería
person-0x14b2 = Dueño de la cafetería
person-0x14b3 = Dueño de la cafetería
person-0x14b4 = Dueño de la cafetería
person-0x14b5 = Dueño de la cafetería
person-0x14b6 = Dueño de la cafetería
person-0x14b7 = Dueño de la cafetería
person-0x14b8 = Dueño de la cafetería

## furniture
# What a thing running one of the game's shared scripts (a/0/9/2, cases from 5000) is, by the case, the same thing wherever it stands, as ORAS's furniture is named. Every other thing runs its zone's own script and is said as an object.
# TV: case 5042, one in every house; facing it, the show on now plays ("There are mounds of malasada waitin' for you!" in an Iki Town house); pa3ds's own words
furniture-0x13b2 = televisor
# Berry tree: case 5165, a pile of Berries under a tree, 14 of them, from Route 2 and its Berry Fields to Poni Wilds' three; facing it, "It's a Berry tree!": the word of story text 3 line 0, the game's own in each language (said "fishing spot" until 2026-12-07, by a guessed line)
furniture-0x142d = árbol de bayas
# fitting room: cases 5450 to 5454, the story's steps and not things, the alcove behind a curtain in each of the five boutiques of Sun and the same five of Ultra Sun; walked into, "What would you like to try out now that you're in a fitting room?"; the words of X and Y's table
furniture-0x154a = probador
furniture-0x154b = probador
furniture-0x154c = probador
furniture-0x154d = probador
furniture-0x154e = probador
# den: cases 31360 to 31364, the five of Verdant Cavern's trial and nothing else in Sun or Ultra Sun; facing one, "There is a small den here... Will you look inside it?": the word of Sun's story text 95 line 0, the game's own in each language
furniture-0x7a80 = madriguera
furniture-0x7a81 = madriguera
furniture-0x7a82 = madriguera
furniture-0x7a83 = madriguera
furniture-0x7a84 = madriguera
# statue: cases 50861, 50881, 50901 and 51081, the guardian deity's on the altar of each island's ruins, and nothing else in Sun or Ultra Sun; facing it, "You reached out and touched the statue..." (Sun's story texts 461 to 463 and 469, line 0, the game's word in each language but French and Spanish, whose lines say the stone; sun_champion's_chamber)
furniture-0xc6ad = estatua
furniture-0xc6c1 = estatua
furniture-0xc6d5 = estatua
furniture-0xc789 = estatua
# rotate button: cases 38702 to 38705, the four at the corners of the Roller in Ultra Sun's Sophocles's trial and nothing else in Sun or Ultra Sun; facing one before the trial, "You probably shouldn’t mess with the rotate buttons...": the word of Ultra Sun's story text 478 line 0, the game's own in each language, by its corner
furniture-0x972e = botón noroeste
furniture-0x972f = botón noreste
furniture-0x9730 = botón suroeste
furniture-0x9731 = botón sureste
# warp hole: cases 5830, at both altars in the Ultra games, and 5833, the way back from each of the eleven worlds the Ultra Warp Ride comes out in, and nothing else in Ultra Sun, nothing in Sun; facing one, "Would you like to leap into the warp hole?" and "Would you like to go back to where you came from?" (us_nebby_story_finale_2): the word of Ultra Sun's story text 24 lines 0 and 6 and 362 line 19, the game's own in each language
furniture-0x16c6 = vórtice
furniture-0x16c9 = vórtice
# elevator: cases 5310 to 5323, in Heahea City's buildings, Aether Paradise and Mount Lanakila, whose script asks "Which floor would you like to go to?" or, on the mountain, takes the player up without asking (Ultra Sun's story text 11 and its script file 17); the word of its story text 295 line 7, the game's own in each language
furniture-0x14be = ascensor
furniture-0x14bf = ascensor
furniture-0x14c0 = ascensor
furniture-0x14c1 = ascensor
furniture-0x14c2 = ascensor
furniture-0x14c3 = ascensor
furniture-0x14c4 = ascensor
furniture-0x14c5 = ascensor
furniture-0x14c6 = ascensor
furniture-0x14c7 = ascensor
furniture-0x14c8 = ascensor
furniture-0x14c9 = ascensor
furniture-0x14ca = ascensor
furniture-0x14cb = ascensor
# pedestal: cases 35240, two on Exeggutor Island, "A flute is placed on a very old pedestal...", and 35440, one at the end of Vast Poni Canyon, "Will you take the Z-Crystal from the pedestal?" (Ultra Sun's story texts 343 line 1 and 353 line 0): the game's own in each language
furniture-0x89a8 = pedestal
furniture-0x8a70 = pedestal
# stone monument: case 35382, one at the end of Vast Poni Canyon, "Faint letters can just barely be made out, carved into the ancient stone monument." (Ultra Sun's story text 350 line 0): the game's own in each language but French, whose line says the stone
furniture-0x8a36 = losa
# meteor: case 5550, in Hokulani Observatory, "It's a meteor that fell from space..." (Ultra Sun's story text 7 line 8): the game's own in each language
furniture-0x15ae = meteorito
# report: cases 34685 and 34686, two in Aether Paradise, "Aether Report: ..." (Ultra Sun's story text 301 line 10): the game's own in each language
furniture-0x877d = informe
furniture-0x877e = informe
# book: case 36424, Malie Library's, which the story calls a very valuable book (Ultra Sun's story text 228 line 0, the game's own in each language); cases 5242 to 5248, 51261 and 52560, each a page of a book under its title, "An Alolan Picture Book", "On How to Heal Your Pokémon", all of the kind of Malie Library's shelves (0x6)
furniture-0x147a = libro
furniture-0x147b = libro
furniture-0x147c = libro
furniture-0x147d = libro
furniture-0x147e = libro
furniture-0x147f = libro
furniture-0x1480 = libro
furniture-0x8e48 = libro
furniture-0xc83d = libro
furniture-0xcd50 = libro
# PC: case 5785, in Festival Plaza's castle, "This is the PC that you can use for communication." (Ultra Sun's story text 1061 line 53): the game's own in each language
furniture-0x1699 = PC
# cardboard boxes: case 5600, in Professor Kukui's lab, "It's full of cardboard boxes containing electrical appliances." (Ultra Sun's story text 8 line 0): the game's own in each language
furniture-0x15e0 = cajas de cartón
# screen: case 5932, two in Hau'oli City in the Ultra games, "The screen says..." (Ultra Sun's story text 496 line 56): the game's own in each language
furniture-0x172c = pantalla
# tree: cases 38122 to 38124 and 38162 to 38166, eight in Lush Jungle in the Ultra games, "There's a tree that looks like it might be a Sudowoodo..." and "...the sap dripping from the tree trunk" (Ultra Sun's story texts 463 and 465): the game's own in each language; which of them is which is left to the player
furniture-0x94ea = árbol
furniture-0x94eb = árbol
furniture-0x94ec = árbol
furniture-0x9512 = árbol
furniture-0x9513 = árbol
furniture-0x9514 = árbol
furniture-0x9515 = árbol
furniture-0x9516 = árbol
# flowers: cases 38142 to 38145, four in Lush Jungle in the Ultra games, "...the flowers that are blooming here" (Ultra Sun's story text 464): the game's own in each language; how many there are is left to the player
furniture-0x94fe = flores
furniture-0x94ff = flores
furniture-0x9500 = flores
furniture-0x9501 = flores
# door: cases 38562, in Hokulani Observatory, 52762 and 52805, in the Trainers' School, in the Ultra games, "The door is locked by the security system!", "It's locked!" and "The door is locked.", all of kind 0x1 (Ultra Sun's story text 471 line 0): the game's own in each language
furniture-0x96a2 = puerta
furniture-0xce1a = puerta
furniture-0xce45 = puerta
# locker: case 52764, in the Trainers' School in the Ultra games (Ultra Sun's story text 687 line 8): the game's own in each language
furniture-0xce1c = taquilla
# bulletin board: case 52804, in the Trainers' School in the Ultra games, "Several pieces of paper are pinned to the bulletin board." (Ultra Sun's story text 689 line 2): the game's own in each language
furniture-0xce44 = tablón de anuncios
# letter in a bottle: cases 52500, 52540 and 52860, on three beaches in the Ultra games, "Do you want to read the letter in the bottle one more time?" (Ultra Sun's story text 673 line 12): the game's own in each language
furniture-0xcd14 = carta en una botella
furniture-0xcd3c = carta en una botella
furniture-0xce7c = carta en una botella
# trash can: case 52713, fifteen in Malie City's Kantonian Gym in the Ultra games, "The trash can is full of drinks and ice!" (Ultra Sun's story text 684 line 17): the game's own in each language but Italian, whose line names none
furniture-0xcde9 = papelera
# pond: case 52280, on Royal Avenue in the Ultra games, "It's filled with cold water.", and the man who was cleaning the pond (Ultra Sun's story text 662 lines 0 and 3): the game's own in each language but German, whose line names none
furniture-0xcc38 = fuente
# switch: cases 39323 and 39383, in the Ultra games, "The switch has already been pressed!" (Ultra Sun's story text 440 line 18): the game's own in each language
furniture-0x999b = interruptor
furniture-0x99d7 = interruptor
# machine: case 39443, in the Ultra games, "The machine has already been activated!" (Ultra Sun's story text 445 line 31): the game's own in each language
furniture-0x9a13 = dispositivo
# blue button: case 39503, in the Ultra games, "Do you want to press the blue button?" (Ultra Sun's story text 447 line 8): the game's own in each language
furniture-0x9a4f = interruptor azul
# red button: case 39504, in the Ultra games, "Do you want to press the red button?" (Ultra Sun's story text 447 line 10): the game's own in each language
furniture-0x9a50 = interruptor rojo
# rock: case 38625, three in the lot on Mount Hokulani while Charjabug are being looked for in the Ultra games, "There's...a Pokémon buried here...?" (Ultra Sun's story text 474 line 13, which names none): part of the map, named as they look (spike 370)
furniture-0x96e1 = roca
# car: case 52441, by the motel on Route 2 while a Meowth hides beneath it in the Ultra games, "Meowth is crouched beneath the car": part of the map (spike 370); the word the player's own car has
furniture-0xccd9 = coche
# sign: case 5481, the board on an easel at the ultimate moves' counter in Hau'oli City's Shopping Mall, "Pokémon that can learn the ultimate moves..."; pa3ds's word for every sign
furniture-0x1569 = cartel
# nectar: cases 5103 to 5110 in Sun and 5106 to 5113 in Ultra Sun, two in each of the four flower meadows, each handing the player its meadow's nectar once a day (items 853 to 856, drawn as model 0x24); the last word of the items' names, the game's own in each language
furniture-0x13ef = néctar
furniture-0x13f0 = néctar
furniture-0x13f1 = néctar
furniture-0x13f2 = néctar
furniture-0x13f3 = néctar
furniture-0x13f4 = néctar
furniture-0x13f5 = néctar
furniture-0x13f6 = néctar
furniture-0x13f7 = néctar
furniture-0x13f8 = néctar
furniture-0x13f9 = néctar
# traffic cones: case 30097, on Route 1 in Ultra Sun, "No entry! This area is under construction!" (its story text 30 line 15), whose French and Spanish lines say a row of traffic cones; the game's own word in those two and pa3ds's own in the rest
furniture-0x7591 = conos
# ranking board: case 5841, one on each of Ultra Sun's four Mantine Surf beaches, which shows the beach's three best scores and which the surfer beside it calls a ranking board (its story text 494 line 36), the game's own in each language
furniture-0x16d1 = tabla clasificatoria
# button: cases 39301 to 39303, the dark post with a red button on its top in the middle of each memory room of Team Rocket's Castle in the Ultra games, which the game says nothing of; the word its Meowth statues' button has (Ultra Sun's story text 446 line 1)
furniture-0x9985 = botón
furniture-0x9986 = botón
furniture-0x9987 = botón

## models
# What a thing that stands still in the player's way is, by the model the game draws it as, the same thing wherever it stands.
# sturdy-looking rock: models 0xb and 0xc, a big rock and a smaller one, 79 of them on land in Sun and 77 in Ultra Sun, from Route 1 on, each with an action record of type 1 at its place (findings, spike 335); facing one without Tauros Charge, "It's a sturdy-looking rock. Maybe a powerful Pokémon could break it...": the words of Sun's story text 11 line 4, the game's own in each language
model-0xb = roca muy dura
model-0xc = roca muy dura
model-0xd = roca muy dura
model-0xe = roca muy dura
# big heavy-looking boulder: models 0xcb and 0xcc, the boulders of the pushing puzzles: the first in six of Sun's areas and seven of Ultra Sun's, Ten Carat Hill's the first, and the second in three, the Ruins of Hope's among them (sun_machamp_shove); each named by a record of its area's 'PR' section (findings, spike 339); facing one without Machamp Shove, "It's a big heavy-looking boulder. Maybe a powerful Pokémon could move it...": the words of Sun's story text 11 line 6, the game's own in each language
model-0xcb = roca muy pesada
model-0xcc = roca muy pesada
# Zygarde Cell, Zygarde Core: models 0x23 and 0x22, Sun's 95 Cells and five Cores, each listed only while the game shows it, from when the player has the Zygarde Cube until it is picked up (sun_zygarde_cube); the words the game calls them by in Sina's lines as each is first picked up, Sun's story text 774 lines 2 and 6, the game's own in each language
model-0x22 = núcleo de Zygarde
model-0x23 = célula de Zygarde
# Totem Sticker: models 0x27 and 0x10027, Ultra Sun's, in place of Sun's Zygarde Cells, each listed while it is stuck where it is; the words the game calls them by as one is picked up, Ultra Sun's story text 507 lines 1 and 7, the game's own in each language
model-0x27 = Dominsignia
model-0x10027 = Dominsignia
model-0x20 = destello
# red, blue, green and yellow tile: models 0x135 to 0x138, one of each in every memory room of Team Rocket's Castle in the Ultra games, grey until they light, each in its colour (spike 371); pa3ds's own words
model-0x135 = placa roja
model-0x136 = placa azul
model-0x137 = placa verde
model-0x138 = placa amarilla

## places
# A thing running its own zone's script, which every other thing in the game does as well, so named by its slot as the player's names file names one: zone, furniture, and its cell, x times 65536 plus z. Sun's and Ultra Sun's zones differ, and neither key names a thing in the other game.
# your house sign: the sign outside the player's house on Route 1 (kind 0x33, case 15 in Sun and 16 in Ultra Sun), whose one line opens on the player's name, "...'s House", which pa3ds does not read; pa3ds's own words
place-0x0-furniture-36700527 = cartel de tu casa
# surfboard and car: outside the player's house on Route 1 in Ultra Sun (kind 0x33, cases 17 and 18): "It's your mom's beloved surfboard.", "It's your dad's car."; the game's own words in each language
place-0x0-furniture-35520871 = tabla de surf
place-0x0-furniture-35783012 = coche
# fence: the Trainers' School's, crossed by facing it and pressing A, the game moving the player to the far side (kind 0x2a, cases 12 and 13; the block's mesh f0102i0108_schoolfence); Sun's zone 0x35, Ultra Sun's 0x3e; pa3ds's own words
place-0x35-furniture-1376270 = valla
place-0x3e-furniture-1376270 = valla
# tunnel: Verdant Cavern's, its two ends, one at the top of the east ramp and one on the ledge over a den's terrace, gone through by facing an end and pressing A, the game moving the player to the other (kind 0x3c, the only two things of it in either game; findings, spike 334); Sun's zone 0x18, Ultra Sun's 0x21; pa3ds's own words, in the game's word for a tunnel in each language (Sun's story text 562 line 5)
place-0x18-furniture-3932189 = túnel
place-0x18-furniture-4063254 = túnel
place-0x21-furniture-3932189 = túnel
place-0x21-furniture-4063254 = túnel
# hedge: Po Town's southwest gap, crawled through by facing either end and pressing A, the game putting the player before the other, (21, 162) north of the hedge and (21, 165) south of it, in a row of clipped shrubs (seen in the rig, 2026-12-14); keyed by its north end, which the two ends listed as one keep (`sm.field.reader._ends`); Sun's zone 0x98, Ultra Sun's 0xb0; pa3ds's own words
place-0x98-warp-1376419 = seto
place-0xb0-warp-1376419 = seto
# conveyor belt, shopping cart, dolls: the three things of Acerola's trial in the Thrifty Megamart that move on their own, each faced to fire up the Poké Finder at it (kinds 0x40, 0x2b and 0x29, the global script's cases 36461, 36481 and 36501); Sun's zone 0xc0 and Ultra Sun's 0xdc, the two trials' things at the same places; Ultra Sun's 0xde is the store after the trial, where they are drawn still and do nothing (`sm.VersionLayout.scenery`); the words of Sun's story text 235 lines 0, 2 and 4, the game's own in each language
place-0xc0-furniture-2490434 = cinta de la caja
place-0xdc-furniture-2490434 = cinta de la caja
place-0xde-furniture-2490434 = cinta de la caja
place-0xc0-furniture-917560 = carrito
place-0xdc-furniture-917560 = carrito
place-0xde-furniture-917560 = carrito
place-0xc0-furniture-3473440 = peluches
place-0xdc-furniture-3473440 = peluches
place-0xde-furniture-3473440 = peluches
# lock: the Megamart's door to its back room, faced: "The door is locked!" until the three are photographed, and then "You didn't do a thing, but the lock clicked open!" (story text 235 lines 10 and 11; case 34002, its record's +0x24 940, and Ultra Sun's 34003 at the same place); Sun's zone 0xc0, Ultra Sun's 0xdc; the word of line 11 in English and Japanese, whose other languages say the door, pa3ds's own in those
place-0xc0-furniture-2228249 = cerradura
place-0xdc-furniture-2228249 = cerradura
# door to Fighting, Rock, Ghost and Flying chamber: the Pokémon League's four, round blue doors alike but for the round emblem over each, the symbol of the type met behind it: a fist on orange, a cut stone, a swirl on purple and a wing on green, west, northwest, northeast and east of the hall (kind 0x3e, cases 1 to 4; sun_elite4_hala); facing a beaten one, "The door has been barred..." (Sun's story text 700 line 0, the game's word for a door in each language); the types' words are the game's own, system text 107; Sun's zone 0xdb. Ultra Sun's, in its zone 0xfb, are left a door each: one of its Elite Four is another, and nobody has seen its emblems
place-0xdb-furniture-131106 = puerta a la sala Lucha
place-0xdb-furniture-1703936 = puerta a la sala Roca
place-0xdb-furniture-4456448 = puerta a la sala Fantasma
place-0xdb-furniture-6094882 = puerta a la sala Volador
# throne: the Champion's, a seat of pale crystal under a Poké Ball's sign before a peak of the same, facing the stairs up to the Champion's chamber, sat on with A once the Elite Four are beaten (kind 0x1b, case 1; sun_champion's_chamber); Sun's zone 0xe0, Ultra Sun's 0x100; pa3ds's own words
place-0xe0-furniture-2752539 = trono
place-0x100-furniture-2752539 = trono
# Pinger: Sophocles's machine at the north of his trial's room (case 2); Ultra Sun's zone 0xf5; the name of Ultra Sun's story text 472 line 1, the game's own in each language
place-0xf5-furniture-917510 = Invikador
# elevator: Megalo Tower's, double doors with a red arrow each side, faced and gone in by A, the game moving the player through the cabin to the other end (kind 0x42, model 0x105; us_nebby_story_finale_3); the Ultra games' zones 0x142 and 0x144; the word of their story text 295 line 7, the game's own in each language
place-0x142-furniture-2752547 = ascensor
place-0x144-furniture-2687036 = ascensor
# door: a building's in Ultra Megalopolis, faced: "Behind the door, you can barely make out people hiding in fear and apprehension..." (kind 0x31, case 9); the word of that line, the game's own in each language
place-0x142-furniture-3866707 = puerta
# sign: on each of Ultra Sun's four Mantine Surf beaches (kind 0x34), "You can Mantine Surf at special Surf Spots!"; pa3ds's word for every sign
place-0xb-furniture-5505187 = cartel
place-0x58-furniture-11797007 = cartel
place-0xa6-furniture-41419377 = cartel
place-0x10f-furniture-20644136 = cartel
# pedestal: a Z-Crystal's, "You reached out to grab the Z-Crystal from the pedestal!", on an area's own script (kind 3, case 1): Ten Carat Hill, Haina Desert and Mount Lanakila, Sun's zones and then Ultra Sun's, and its Plains Grotto; the word of the pedestals above
place-0x13-furniture-4587703 = pedestal
place-0xa0-furniture-36372518 = pedestal
place-0xb4-furniture-6488175 = pedestal
place-0x1b-furniture-4587703 = pedestal
place-0xb8-furniture-36372518 = pedestal
place-0xcd-furniture-6488175 = pedestal
place-0x123-furniture-2818080 = pedestal
# snapshot: three in Ultra Sun, "It's the snapshot of you, Hau, and Lillie!"; the word of that line, the game's own in each language
place-0x23-furniture-2752550 = fotografía
place-0x29-furniture-25231400 = fotografía
place-0x2e-furniture-2097187 = fotografía
# shelves: two in Heahea City's GAME FREAK office in Ultra Sun, "There are tons of game-development documents packing the shelves!" (kind 0x31, case 3); the game's own word where the line has one, pa3ds's own in the rest
place-0x86-furniture-2883615 = estanterías
place-0x86-furniture-3473458 = estanterías
# goods: the fifteen displays of the supermarket at Royal Avenue, six cases between them, each a list of what is for sale and its prices (kinds 0x33 and 0x35, cases 13 to 17 and 19); Sun's zone 0x79, Ultra Sun's 0x8c; pa3ds's own words
place-0x79-furniture-1179698 = artículos
place-0x79-furniture-1310781 = artículos
place-0x79-furniture-1703973 = artículos
place-0x79-furniture-1703986 = artículos
place-0x79-furniture-2228261 = artículos
place-0x79-furniture-2228274 = artículos
place-0x79-furniture-2752549 = artículos
place-0x79-furniture-2752562 = artículos
place-0x79-furniture-2883610 = artículos
place-0x79-furniture-3276837 = artículos
place-0x79-furniture-3407898 = artículos
place-0x79-furniture-3801129 = artículos
place-0x79-furniture-3801133 = artículos
place-0x79-furniture-3801142 = artículos
place-0x79-furniture-3801146 = artículos
place-0x8c-furniture-1179698 = artículos
place-0x8c-furniture-1310781 = artículos
place-0x8c-furniture-1703973 = artículos
place-0x8c-furniture-1703986 = artículos
place-0x8c-furniture-2228261 = artículos
place-0x8c-furniture-2228274 = artículos
place-0x8c-furniture-2752549 = artículos
place-0x8c-furniture-2752562 = artículos
place-0x8c-furniture-2883610 = artículos
place-0x8c-furniture-3276837 = artículos
place-0x8c-furniture-3407898 = artículos
place-0x8c-furniture-3801129 = artículos
place-0x8c-furniture-3801133 = artículos
place-0x8c-furniture-3801142 = artículos
place-0x8c-furniture-3801146 = artículos
# statue: two pairs on Mount Lanakila, the guardian deities', "It is a statue depicting the guardian deity that protects the island." (kind 0x24, cases 2 and 6); Sun's zones 0xb0 and 0xb3, Ultra Sun's 0xc8 and 0xcb; the word of that line in each language
place-0xb0-furniture-2555964 = estatua
place-0xb0-furniture-3014716 = estatua
place-0xc8-furniture-2555964 = estatua
place-0xc8-furniture-3014716 = estatua
place-0xb3-furniture-5439526 = estatua
place-0xb3-furniture-6488102 = estatua
place-0xcb-furniture-5439526 = estatua
place-0xcb-furniture-6488102 = estatua
# distortion: the altar's in Sun and Moon, "Beyond the distortion you can see what looks to be another world..." (case 2, zones 0xf7 and 0xf9); the word of that line, the game's own in each language
place-0xf7-furniture-3145809 = fisura dimensional
place-0xf9-furniture-3145809 = fisura dimensional
# path by 2 stones: a way out of one of Haina Desert's four crossroads, by how many stones are stacked beside it, 1 to 4, each once a crossroads; "keep a close eye on those stone stacks... Someone once said that the answer is 2-1-4-3" (Sun's story text 622 line 0). Keyed by zone, warp, and its cell, x times 65536 plus z: Sun's zones 0x99, 0x9a, 0x9d and 0x9e, then Ultra Sun's 0xb1, 0xb2, 0xb5 and 0xb6; the stones counted in the ROM's models (spike 379); pa3ds's own words
place-0x99-warp-2359370 = camino junto a 1 piedra
place-0x99-warp-4784165 = camino junto a 3 piedras
place-0x99-warp-2686986 = camino junto a 2 piedras
place-0x99-warp-589868 = camino junto a 4 piedras
place-0x9a-warp-13762633 = camino junto a 3 piedras
place-0x9a-warp-15794212 = camino junto a 1 piedra
place-0x9a-warp-13697034 = camino junto a 4 piedras
place-0x9a-warp-11665456 = camino junto a 2 piedras
place-0x9d-warp-2752586 = camino junto a 2 piedras
place-0x9d-warp-4849703 = camino junto a 4 piedras
place-0x9d-warp-2686986 = camino junto a 1 piedra
place-0x9d-warp-655404 = camino junto a 3 piedras
place-0x9e-warp-13762633 = camino junto a 4 piedras
place-0x9e-warp-15794215 = camino junto a 1 piedra
place-0x9e-warp-13697034 = camino junto a 3 piedras
place-0x9e-warp-11665452 = camino junto a 2 piedras
place-0xb1-warp-2359370 = camino junto a 1 piedra
place-0xb1-warp-4784165 = camino junto a 3 piedras
place-0xb1-warp-2686986 = camino junto a 2 piedras
place-0xb1-warp-589868 = camino junto a 4 piedras
place-0xb2-warp-13762633 = camino junto a 3 piedras
place-0xb2-warp-15794212 = camino junto a 1 piedra
place-0xb2-warp-13697034 = camino junto a 4 piedras
place-0xb2-warp-11665456 = camino junto a 2 piedras
place-0xb5-warp-2752586 = camino junto a 2 piedras
place-0xb5-warp-4849703 = camino junto a 4 piedras
place-0xb5-warp-2686986 = camino junto a 1 piedra
place-0xb5-warp-655404 = camino junto a 3 piedras
place-0xb6-warp-13762633 = camino junto a 4 piedras
place-0xb6-warp-15794215 = camino junto a 1 piedra
place-0xb6-warp-13697034 = camino junto a 3 piedras
place-0xb6-warp-11665452 = camino junto a 2 piedras
