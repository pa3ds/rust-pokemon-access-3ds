### What to call the people and things on Sun and Moon's maps that the ROM's own rules leave unnamed, in ko.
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
sprite-0x21 = 엄마
# Professor Kukui: model 0x5, tr0004, a lab coat, glasses and a cap, on Route 1 by his lab and at the Pokémon League, his battles drawn as 0x11b; "That's got to be Professor Kukui"
sprite-0x5 = 쿠쿠이박사
# Lillie: model 0x2, tr0001, the white dress, the sun hat and braided blond hair; "Please, you have to help save Nebby!" on Mahalo Trail; "You can call me Lillie."
sprite-0x2 = 릴리에
# Lillie: model 0x3, tr0002, her later outfit, a white top, a ponytail and a pink skirt, on Poni and at the altars
sprite-0x3 = 릴리에
# The story's people the ROM names, whose look it cannot tell from a crowd's: the ROM's words
# Ilima: class 151, no trainers, every byte but its model Ilima's class 38's; pink hair, at his trial in Verdant Cavern and in Hau'oli
sprite-0x14 = 캡틴 일리마
# Lana: class 152, no trainers, Lana's class 44's but its model; Brooklet Hill, her trial
sprite-0x16 = 캡틴 수련
# Kiawe: class 43, Kiawe the one trainer; Wela Volcano Park, Paniola
sprite-0x15 = 캡틴 키아웨
# Mallow: class 45, Mallow the one trainer; Lush Jungle, her trial
sprite-0x17 = 캡틴 마오
# Sophocles: class 142, Sophocles the one trainer; Hokulani Observatory
sprite-0x18 = 캡틴 마마네
# Mina: class 153, Mina the one trainer; Poni Gauntlet, Vast Poni Canyon
sprite-0x1a = 캡틴 말리화
# Nanu: class 50, no trainers, Nanu's class 141's but its model; Po Town, Malie, the altars
sprite-0x1d = 섬의 왕 나누
# Lusamine: class 71, Lusamine the one trainer; Aether Paradise, the altars
sprite-0x7 = 에테르대표 루자미네
# Guzma: class 140, Guzma the one trainer; Hau'oli, Route 2
sprite-0xf = 스컬단보스 구즈마
# Plumeria: class 79, Plumeria the one trainer; Route 13
sprite-0x11 = 스컬단간부 플루메리
# Ryuki: class 143, Ryuki the one trainer
sprite-0x20 = 용규
# Red: class 83, Red the one trainer; the Battle Tree
sprite-0x24 = 레드
# Blue: class 84, Blue the one trainer; the Battle Tree
sprite-0x25 = 그린
# Sina: class 166, Sina the one trainer; Heahea, Route 16
sprite-0x27 = 지나
# Anabel: class 171, Anabel the one trainer; Routes 2, 8 and 13, beside Looker
sprite-0x2a = 리라
# The Royal: class 92, The Royal the one trainer; the Battle Royal Dome
sprite-0x2e = 로열
# Looks many share: the ROM's word for the class
# Trial Guide: class 42, the Trial Guide Ben its one trainer, but standing at every island's trials
sprite-0x6b = 시련서포터
# Bellhop: class 55, the Bellhop Jody its one trainer, but in both hotels
sprite-0x60 = 벨보이
# Firefighter: class 56, the Firefighter Alex its one trainer, but in Heahea, Malie and Route 13
sprite-0x61 = 파이어맨
# Worker: class 58's word: a uniform; "we've compacted the soil with a good Bulldoze", the roads City Hall keeps
sprite-0x3f = 작업원
# Police Officer: class 52's word: a police uniform and a riding helmet; "I can patrol even the peak of a mountain"
sprite-0xbb = 경찰관
# Townsfolk, by their look and their words: ORAS's table's word
# Clerk: a blue uniform shirt; the shops', the mall's and the ferry terminals' staff
sprite-0x40 = 점원
# Receptionist: a dark suit and tie; "Welcome to the mall!", the hotel's, the Battle Royal Dome's
sprite-0x41 = 접수원
# Old man: white hair, a lined forehead; "Opening a window lets night come creeping in"
sprite-0x3d = 할아버지
# Old man: grey hair and a moustache; Iki Town's talk of "Old Hala"
sprite-0x102 = 할아버지
# Old woman: grey hair in a bun, a lined forehead; "Time to lend a hand, Meowth!"
sprite-0x3e = 할머니
# Woman: long brown hair, pink; "Our family is growing!"
sprite-0x36 = 여자
# Woman: long brown hair, red and pink; "Welcome to the Alola tourist bureau!"
sprite-0x37 = 여자
# Woman: brown hair, a pink cardigan; "But, honey, I heard you can fish up..."
sprite-0x38 = 여자
# Woman: "My son had his hair styled like a Pikipek", "that hubby of mine!"
sprite-0x3b = 여자
# Young woman: dark hair, a skirt; "It takes an adult to appreciate both the bitter and the sweet"
sprite-0x34 = 젊은 여자
# Young man: a light blue shirt; "My little brother...", "We're going to get married!"
sprite-0x35 = 청년
# Young man: 0x35's clothes and a riding helmet, on Route 2
sprite-0x8a = 청년
# Young man: "Everyone who works on the ranch loves a good Pokémon battle!"
sprite-0x33 = 청년
# Man: a flowered shirt; "When I see her roughhousing with my little girl"
sprite-0x3a = 남자
# Man: 0x3a's clothes and a riding helmet, in Hau'oli Cemetery
sprite-0xc5 = 남자
# Man: a cap; "My house is overrun with kids and Pokémon"
sprite-0x39 = 남자
# Middle-aged man: "I'd love to perform my best song up on stage someday", "Welcome to Malie City!"
sprite-0x3c = 아저씨
# Man in sunglasses: sunglasses, a flowered shirt and a watch
sprite-0x23 = 선글라스를 쓴 남자
# Little boy: a red cap; "Granny! Please! You've gotta buy me a Masked Royal mask!"
sprite-0x31 = 남자아이
# Little boy: 0x31's look; "I just got a Mewtwo through Wonder Trade!!!"
sprite-0x138 = 남자아이
# Little boy: spiky blond hair, sandals; "Wow! A Trainer!", "Pokémon are in space, too? Wow!"
sprite-0x30 = 남자아이
# Little boy: a cap; "I wanna get carried around in Pelipper's beak, too!"
sprite-0x32 = 남자아이
# Little boy: 0x32's look; "I really want your Psyduck! Come on, let's trade again!"
sprite-0x139 = 남자아이
# Little boy: 0x32's look and a riding helmet, in Heahea
sprite-0xb9 = 남자아이
# Others the ROM never names
# Wicke: purple hair; only at Aether Paradise; "My name is Wicke." (the story text's name in each language)
sprite-0xa = 비케
# Looker: a trench coat; Routes 2, 8 and 13, Seafolk Village, Aether Paradise, beside Anabel; "Mr. Looker?" (the story text's name in each language)
sprite-0x26 = 핸섬
# Café owner: a striped shirt and an apron, one in every Pokémon Center: "Welcome to the Pokémon Center Café!"; pa3ds's own words
sprite-0xb8 = 카페 마스터
# Poké Ball: tr1000, red and white, the three Hala carries in Iki Town and throws to send the starters out, drawn only through the throw (spike 321); the game's word for the item in this language
sprite-0xc8 = 몬스터볼

## furniture
# What a thing running one of the game's shared scripts (a/0/9/2, cases from 5000) is, by the case, the same thing wherever it stands, as ORAS's furniture is named. Every other thing runs its zone's own script and is said as an object.
# TV: case 5042, one in every house; facing it, the show on now plays ("There are mounds of malasada waitin' for you!" in an Iki Town house); pa3ds's own words
furniture-0x13b2 = 텔레비전
# Berry tree: case 5165, a pile of Berries under a tree, 14 of them, from Route 2 and its Berry Fields to Poni Wilds' three; facing it, "It's a Berry tree!": the word of story text 3 line 0, the game's own in each language (said "fishing spot" until 2026-12-07, by a guessed line)
furniture-0x142d = 나무열매가 열리는 나무
# fitting room: cases 5450 to 5454, the story's steps and not things, the alcove behind a curtain in each of the five boutiques of Sun and the same five of Ultra Sun; walked into, "What would you like to try out now that you're in a fitting room?"; the words of X and Y's table
furniture-0x154a = 피팅룸
furniture-0x154b = 피팅룸
furniture-0x154c = 피팅룸
furniture-0x154d = 피팅룸
furniture-0x154e = 피팅룸
# den: cases 31360 to 31364, the five of Verdant Cavern's trial and nothing else in Sun or Ultra Sun; facing one, "There is a small den here... Will you look inside it?": the word of Sun's story text 95 line 0, the game's own in each language
furniture-0x7a80 = 굴
furniture-0x7a81 = 굴
furniture-0x7a82 = 굴
furniture-0x7a83 = 굴
furniture-0x7a84 = 굴
# statue: cases 50861, 50881, 50901 and 51081, the guardian deity's on the altar of each island's ruins, and nothing else in Sun or Ultra Sun; facing it, "You reached out and touched the statue..." (Sun's story texts 461 to 463 and 469, line 0, the game's word in each language but French and Spanish, whose lines say the stone; sun_champion's_chamber)
furniture-0xc6ad = 석상
furniture-0xc6c1 = 석상
furniture-0xc6d5 = 석상
furniture-0xc789 = 석상
# rotate button: cases 38702 to 38705, the four at the corners of the Roller in Ultra Sun's Sophocles's trial and nothing else in Sun or Ultra Sun; facing one before the trial, "You probably shouldn’t mess with the rotate buttons...": the word of Ultra Sun's story text 478 line 0, the game's own in each language, by its corner
furniture-0x972e = 북서쪽 회전 버튼
furniture-0x972f = 북동쪽 회전 버튼
furniture-0x9730 = 남서쪽 회전 버튼
furniture-0x9731 = 남동쪽 회전 버튼

## models
# What a thing that stands still in the player's way is, by the model the game draws it as, the same thing wherever it stands.
# sturdy-looking rock: models 0xb and 0xc, a big rock and a smaller one, 79 of them on land in Sun and 77 in Ultra Sun, from Route 1 on, each with an action record of type 1 at its place (findings, spike 335); facing one without Tauros Charge, "It's a sturdy-looking rock. Maybe a powerful Pokémon could break it...": the words of Sun's story text 11 line 4, the game's own in each language
model-0xb = 튼튼해 보이는 바위
model-0xc = 튼튼해 보이는 바위
model-0xd = 튼튼해 보이는 바위
model-0xe = 튼튼해 보이는 바위
# big heavy-looking boulder: models 0xcb and 0xcc, the boulders of the pushing puzzles: the first in six of Sun's areas and seven of Ultra Sun's, Ten Carat Hill's the first, and the second in three, the Ruins of Hope's among them (sun_machamp_shove); each named by a record of its area's 'PR' section (findings, spike 339); facing one without Machamp Shove, "It's a big heavy-looking boulder. Maybe a powerful Pokémon could move it...": the words of Sun's story text 11 line 6, the game's own in each language
model-0xcb = 크고 무거워 보이는 바위
model-0xcc = 크고 무거워 보이는 바위
# Zygarde Cell, Zygarde Core: models 0x23 and 0x22, Sun's 95 Cells and five Cores, each listed only while the game shows it, from when the player has the Zygarde Cube until it is picked up (sun_zygarde_cube); the words the game calls them by in Sina's lines as each is first picked up, Sun's story text 774 lines 2 and 6, the game's own in each language
model-0x22 = 지가르데 코어
model-0x23 = 지가르데 셀
# Totem Sticker: models 0x27 and 0x10027, Ultra Sun's, in place of Sun's Zygarde Cells, each listed while it is stuck where it is; the words the game calls them by as one is picked up, Ultra Sun's story text 507 lines 1 and 7, the game's own in each language
model-0x27 = 주인실
model-0x10027 = 주인실
model-0x20 = 반짝임

## places
# A thing running its own zone's script, which every other thing in the game does as well, so named by its slot as the player's names file names one: zone, furniture, and its cell, x times 65536 plus z. Sun's and Ultra Sun's zones differ, and neither key names a thing in the other game.
# fence: the Trainers' School's, crossed by facing it and pressing A, the game moving the player to the far side (kind 0x2a, cases 12 and 13; the block's mesh f0102i0108_schoolfence); Sun's zone 0x35, Ultra Sun's 0x3e; pa3ds's own words
place-0x35-furniture-1376270 = 울타리
place-0x3e-furniture-1376270 = 울타리
# tunnel: Verdant Cavern's, its two ends, one at the top of the east ramp and one on the ledge over a den's terrace, gone through by facing an end and pressing A, the game moving the player to the other (kind 0x3c, the only two things of it in either game; findings, spike 334); Sun's zone 0x18, Ultra Sun's 0x21; pa3ds's own words, in the game's word for a tunnel in each language (Sun's story text 562 line 5)
place-0x18-furniture-3932189 = 터널
place-0x18-furniture-4063254 = 터널
place-0x21-furniture-3932189 = 터널
place-0x21-furniture-4063254 = 터널
# hedge: Po Town's southwest gap, crawled through by facing either end and pressing A, the game putting the player before the other, (21, 162) north of the hedge and (21, 165) south of it, in a row of clipped shrubs (seen in the rig, 2026-12-14); keyed by its north end, which the two ends listed as one keep (`sm.field.reader._ends`); Sun's zone 0x98, Ultra Sun's 0xb0; pa3ds's own words
place-0x98-warp-1376419 = 산울타리
place-0xb0-warp-1376419 = 산울타리
# conveyor belt, shopping cart, dolls: the three things of Acerola's trial in the Thrifty Megamart that move on their own, each faced to fire up the Poké Finder at it (kinds 0x40, 0x2b and 0x29, the global script's cases 36461, 36481 and 36501); Sun's zone 0xc0, which Moon shares, Ultra Sun's trial being another; the words of Sun's story text 235 lines 0, 2 and 4, the game's own in each language
place-0xc0-furniture-2490434 = 벨트컨베이어
place-0xc0-furniture-917560 = 쇼핑 카트
place-0xc0-furniture-3473440 = 봉제인형
# lock: the Megamart's door to its back room, faced: "The door is locked!" until the three are photographed, and then "You didn't do a thing, but the lock clicked open!" (story text 235 lines 10 and 11; case 34002, its record's +0x24 940); Sun's zone 0xc0; the word of line 11 in English and Japanese, whose other languages say the door, pa3ds's own in those
place-0xc0-furniture-2228249 = 자물쇠
# door to Fighting, Rock, Ghost and Flying chamber: the Pokémon League's four, round blue doors alike but for the round emblem over each, the symbol of the type met behind it: a fist on orange, a cut stone, a swirl on purple and a wing on green, west, northwest, northeast and east of the hall (kind 0x3e, cases 1 to 4; sun_elite4_hala); facing a beaten one, "The door has been barred..." (Sun's story text 700 line 0, the game's word for a door in each language); the types' words are the game's own, system text 107; Sun's zone 0xdb. Ultra Sun's, in its zone 0xfb, are left a door each: one of its Elite Four is another, and nobody has seen its emblems
place-0xdb-furniture-131106 = 격투 방으로 가는 문
place-0xdb-furniture-1703936 = 바위 방으로 가는 문
place-0xdb-furniture-4456448 = 고스트 방으로 가는 문
place-0xdb-furniture-6094882 = 비행 방으로 가는 문
# throne: the Champion's, a seat of pale crystal under a Poké Ball's sign before a peak of the same, facing the stairs up to the Champion's chamber, sat on with A once the Elite Four are beaten (kind 0x1b, case 1; sun_champion's_chamber); Sun's zone 0xe0, Ultra Sun's 0x100; pa3ds's own words
place-0xe0-furniture-2752539 = 왕좌
place-0x100-furniture-2752539 = 왕좌
# Pinger: Sophocles's machine at the north of his trial's room (case 2); Ultra Sun's zone 0xf5; the name of Ultra Sun's story text 472 line 1, the game's own in each language
place-0xf5-furniture-917510 = 이리온
