### What to call the people and things on ORAS's maps in Japanese, when nothing better is known.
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
sprite-0x118 = ママ
# Professor Birch: "Did you get to meet Professor Birch?" (story 253:11)
sprite-0x13e = オダマキはかせ
# Professor Birch: the same Birch, on Route 101 and in his lab
sprite-0xb3 = オダマキはかせ
# Nurse: wally.ctm: "Welcome to the Pokémon Center", in two Centers on two saves
sprite-0x12a = ナース
# Mr. Briney: "Mr. Briney's Cottage" (system 33:383) and story 559:13
sprite-0x11b = ハギろうじん
# Captain Stern: "handed the Scanner to Captain Stern." (story 589:60)
sprite-0x135 = クスノキかんちょう
# Professor Cozmo: "Y-you see... Professor Cozmo..." (story 36:14)
sprite-0x136 = ソライシはかせ
# Lanette: "I'm Lanette." (story 40:2)
sprite-0x161 = マユミ
# Mr. Stone: "Mr. Stone updated your PokeNav Plus!" (story 559:2)
sprite-0x11a = ツワブキ
# Looker: the "Looker Ticket" (system 114:712)
sprite-0xd7 = ハンサム
# Tate: "Liza and Tate" (system 123:107), the boy named first but in English
sprite-0xc1 = フウ
# Liza: the same, the girl
sprite-0xc2 = ラン
# Lisia: "That performance by Lisia and Ali just now was amazing!" (story 39:7)
sprite-0xd2 = ルチア
# Mr. Bonding: "I'm Mr. Bonding, the expert on O-Powers!" (story 570:43)
sprite-0x134 = キズナおやじ
# Game Director: "I'm the Game Director." (story 530:0)
sprite-0x139 = ゲームディレクター
# Wailmer: its model names Nidoran♂ too, and draws Wailmer's body
sprite-0x1030 = ホエルコ

# Shared looks the game never names, called what the ROM's own id for the sprite says they are
# (file 94, `spikes/85_rom_names.py sprite`), since everyone drawn as one hears the same word:
# WOMAN_RS is Mrs. Birch in Littleroot and a woman in 27 other zones. A `_ROOM_RS` sprite is
# the same look indoors. Every one here stands on ORAS's maps; STOPPER3, an invisible blocker
# outside Mauville Gym, is left out.
# Young man: BROTHER_RS: Littleroot and Route 101
sprite-0x119 = おにいさん
# Little boy: CHILDBOY_RS
sprite-0x11c = おとこのこ
# Little boy: CHILDBOY_ROOM_RS
sprite-0x150 = おとこのこ
# Little girl: CHILDGIRL_RS
sprite-0x11d = おんなのこ
# Little girl: CHILDGIRL_ROOM_RS
sprite-0x151 = おんなのこ
# Old man: OLDMAN_RS
sprite-0x11e = おじいさん
# Old man: OLDMAN_ROOM_RS
sprite-0x152 = おじいさん
# Old woman: OLDWOMAN_RS
sprite-0x11f = おばあさん
# Old woman: OLDWOMAN_ROOM_RS
sprite-0x153 = おばあさん
# Big man: BIGMAN1_RS
sprite-0x120 = おおがらな　おとこ
# Big man: BIGMAN2_RS
sprite-0x121 = おおがらな　おとこ
# Big man: BIGMAN1_ROOM_RS
sprite-0x154 = おおがらな　おとこ
# Big man: BIGMAN2_ROOM_RS
sprite-0x155 = おおがらな　おとこ
# Big man: BIGMAN, X's sprite, once in ORAS
sprite-0x70 = おおがらな　おとこ
# Middle-aged man: OYAJI1_RS: Mauville, as are the four after it
sprite-0x122 = おじさん
# Middle-aged man: OYAJI2_RS
sprite-0x123 = おじさん
# Middle-aged man: OYAJI3_RS
sprite-0x124 = おじさん
# Middle-aged man: OYAJI4_RS
sprite-0x125 = おじさん
# Middle-aged man: OYAJI5_RS
sprite-0x126 = おじさん
# Woman: WOMAN_RS
sprite-0x128 = おんなのひと
# Woman: WOMAN2_RS
sprite-0x142 = おんなのひと
# Woman: WOMAN_ROOM_RS
sprite-0x156 = おんなのひと
# Man: MAN_RS
sprite-0x132 = おとこのひと
# Man: MAN_ROOM_RS
sprite-0x157 = おとこのひと
# Man: MAN1, X's sprite, once in ORAS
sprite-0x31 = おとこのひと
# Girl: GIRL_RS
sprite-0x131 = しょうじょ
# Young man: COUPLE_M_RS: the young couples' man
sprite-0x10c = おにいさん
# Young woman: COUPLE_F_RS: and woman
sprite-0x10d = おねえさん
# Twin: TWIN1_RS
sprite-0x10a = ふたご
# Twin: TWIN2_RS
sprite-0x10b = ふたご
# Trick Master: KARAKURI_RS, "They call me... The Trick Master!" (story 208:9)
sprite-0x127 = カラクリだいおう
# Man in sunglasses: SUNGLASS_RS
sprite-0x129 = サングラスの　おとこ
# Clerk: SHOP_M_RS
sprite-0x12b = てんいん
# Receptionist: INFORMATION_RS
sprite-0x12c = うけつけ
# Receptionist: INFORMATIONW, X's sprite
sprite-0x3e = うけつけ
# Gym guide: DANPEI_RS: in all eight Gym towns, as X's DANPEI is in all eight Gyms
sprite-0x12d = ジムガイド
# Delivery person: DELIVER1_RS: in all sixteen Pokémon Centers
sprite-0x12e = はいたついん
# Delivery person: DELIVER2_RS: likewise
sprite-0x12f = はいたついん
# Assistant: ASSISTANT_M_RS
sprite-0x133 = じょしゅ
# Assistant: ASSISTANTM, X's sprite
sprite-0x5f = じょしゅ
# Woman in a kimono: KIMONO3_RS
sprite-0x137 = きものの　おんなのひと
# Office worker: OFFICEWORKER_RS
sprite-0x140 = かいしゃいん
# Boy playing a game: GAMEBOY_RS
sprite-0x141 = ゲームを　する　おとこのこ
# Reporter: REPORTER_RS
sprite-0x108 = リポーター
# Cameraman: CAMERAMAN_RS
sprite-0x109 = カメラマン
# Older teammate: ELDER_RS: the elder of each pair of Teammates, Anna & Meg and three more (spike 193)
sprite-0x10e = せんぱい
# Younger teammate: JUNIOR_RS: and the younger
sprite-0x10f = こうはい

# Trainers' looks the ROM leaves unnamed, one trainer or none of a class standing as each, or a
# pair class beside the class (spike 90); called by the class their id and their trainers share.
# Schoolkid: text 21:135
sprite-0xdd = じゅくがえり
# Schoolkid: text 21:135
sprite-0x145 = じゅくがえり
# Schoolkid: text 21:136
sprite-0x146 = じゅくがえり
# Youngster: text 21:129
sprite-0x143 = たんぱんこぞう
# Lass: text 21:131
sprite-0x144 = ミニスカート
# Hiker: text 21:156
sprite-0x147 = やまおとこ
# Aroma Lady: text 21:132
sprite-0x148 = アロマなおねえさん
# Swimmer ♂: text 21:138
sprite-0xe5 = かいパンやろう
# Tuber: text 21:142
sprite-0x15c = うきわガール
# Pokémon Breeder: text 21:152
sprite-0xea = ポケモンブリーダー
# Pokémon Breeder: text 21:153
sprite-0xeb = ポケモンブリーダー
# Fisherman: text 21:134
sprite-0xef = つりびと
# Triathlete: text 21:143
sprite-0x101 = トライアスリート
# Ace Trainer: text 21:148
sprite-0x149 = エリートトレーナー
# Ace Trainer: text 21:149
sprite-0x14a = エリートトレーナー
# Expert: text 21:161
sprite-0x14b = たつじん
# Expert: text 21:189
sprite-0x14c = たつじん
# Street Thug: text 21:227
sprite-0x14d = こわいおじさん
# Delinquent: text 21:228
sprite-0x14e = こわいおねえさん

# Things standing on the map that the game never names, called by a word of the line it shows.
# bush: story 254:3, the line Cut asks with
sprite-0x200b = トゲ
# cracked boulder: story 254:1, the line Rock Smash asks with
sprite-0x200c = ひびが　はいった　いわ
# big boulder: story 254:5, the line Strength asks with
sprite-0x2009 = おおきな　いわ

# Things standing on the map, by the model their sprite's record in a/1/3/7 draws (spike 211), and
# called what the game calls that thing among the Secret Base decorations (text 56) or the items
# (text 114).
# Mega Stone: story 330:64
sprite-0x203d = メガストーン
# BAG: story 202:23
sprite-0x2049 = オダマキはかせの かばん
# Azurill Doll: text 56:111
sprite-0x204a = ルリリドール
# Skitty Doll: text 56:112
sprite-0x204b = エネコドール
# Swablu Doll: text 56:113
sprite-0x204c = チルットドール
# Lapras Doll: text 56:120
sprite-0x204d = ラプラスドール
# Snorlax Doll: text 56:118
sprite-0x204e = カビゴンドール
# Blue Orb: text 114:535
sprite-0x204f = あいいろのたま
# Red Orb: text 114:534
sprite-0x2050 = べにいろのたま
# mysterious ring: story 141:0
sprite-0x2055 = ふしぎな　わっか
# Magma Suit: text 114:741
sprite-0x2056 = マグマスーツ
# Aqua Suit: text 114:742
sprite-0x2057 = アクアスーツ
# Shoal Salt: text 114:70
sprite-0x2058 = あさせのしお
# Shoal Shell: text 114:71
sprite-0x2059 = あさせのかいがら
# letter: LETTER: in Steven's house; the item, text 114:725, is the one to him
sprite-0x205b = てがみ

# The game's own words for the story's people, for kinds of trainer and for the Pokémon on
# the map, as `archives` reads them (findings, spikes 90 and 193):
# spikes/91_names_in_languages.py table ja.
sprite-0xb4 = ミツル
sprite-0xb5 = ミツル
sprite-0xb6 = ダイゴ
sprite-0xb7 = カゲツ
sprite-0xb8 = フヨウ
sprite-0xb9 = プリム
sprite-0xba = ゲンジ
sprite-0xbb = ツツジ
sprite-0xbc = トウキ
sprite-0xbd = テッセン
sprite-0xbe = アスナ
sprite-0xbf = センリ
sprite-0xc0 = ナギ
sprite-0xc3 = ミクリ
sprite-0xc4 = マツブサ
sprite-0xc5 = ホムラ
sprite-0xc6 = カガリ
sprite-0xc9 = アオギリ
sprite-0xca = ウシオ
sprite-0xcb = イズミ
sprite-0xd3 = ギリー
sprite-0xd4 = ヒガナ
sprite-0x13a = ハルカ
sprite-0x13b = ユウキ
sprite-0x13c = ハルカ
sprite-0x13d = ユウキ
sprite-0x13f = センリ
sprite-0x15d = トウキ
sprite-0x15e = フヨウ
sprite-0x15f = ナギ
sprite-0x160 = カゲツ
sprite-0xc7 = マグマだん したっぱ
sprite-0xc8 = マグマだん したっぱ
sprite-0xcc = アクアだん したっぱ
sprite-0xcd = アクアだん したっぱ
sprite-0xda = たんぱんこぞう
sprite-0xdb = ミニスカート
sprite-0xdc = むしとりしょうねん
sprite-0xde = じゅくがえり
sprite-0xdf = キャンプボーイ
sprite-0xe0 = ピクニックガール
sprite-0xe1 = おぼっちゃま
sprite-0xe2 = おじょうさま
sprite-0xe3 = うきわボーイ
sprite-0xe4 = うきわガール
sprite-0xe6 = ビキニのおねえさん
sprite-0xe7 = ジェントルマン
sprite-0xe8 = ふなのり
sprite-0xe9 = やまおとこ
sprite-0xed = バトルガール
sprite-0xee = ポケモンコレクター
sprite-0xf0 = かいじゅうマニア
sprite-0xf1 = こんちゅうマニア
sprite-0xf2 = いせきマニア
sprite-0xf3 = オカルトマニア
sprite-0xf4 = サイキッカー
sprite-0xf5 = ニンジャごっこ
sprite-0xf6 = キャンプファイヤー
sprite-0xf7 = とりつかい
sprite-0xf8 = ドラゴンつかい
sprite-0xf9 = ギタリスト
sprite-0xfa = ポケモンレンジャー
sprite-0xfb = ポケモンレンジャー
sprite-0xfc = おとなのおねえさん
sprite-0xfd = パラソルおねえさん
sprite-0xfe = アロマなおねえさん
sprite-0xff = だいすきクラブ
sprite-0x100 = だいすきクラブ
sprite-0x102 = トライアスリート
sprite-0x103 = トライアスリート
sprite-0x104 = エリートトレーナー
sprite-0x159 = ビキニのおねえさん
sprite-0xec = カラテおう
sprite-0x105 = エリートトレーナー
sprite-0x106 = たつじん
sprite-0x110 = メルヘンしょうじょ
sprite-0x107 = たつじん
sprite-0x111 = エリートトレーナー
sprite-0x112 = エリートトレーナー
sprite-0x113 = バックパッカー
sprite-0x114 = こわいおじさん
sprite-0x115 = こわいおねえさん
sprite-0x116 = ダイバー
sprite-0x117 = あまさん
sprite-0x158 = つりびと
sprite-0x15a = かいパンやろう
sprite-0x15b = うきわボーイ
sprite-0x1006 = サイホーン
sprite-0x1009 = ルカリオ
sprite-0x100f = サイホーン
sprite-0x1013 = マリル
sprite-0x1014 = サイホーン
sprite-0x101b = グラードン
sprite-0x101d = カイオーガ
sprite-0x101f = レックウザ
sprite-0x1021 = ラティアス
sprite-0x1022 = ラティオス
sprite-0x1023 = ラティアス
sprite-0x1024 = ラティオス
sprite-0x1025 = ゴーリキー
sprite-0x1026 = キャモメ
sprite-0x1029 = カクレオン
sprite-0x102a = レジロック
sprite-0x102b = レジアイス
sprite-0x102c = レジスチル
sprite-0x102d = ポチエナ
sprite-0x102e = エネコ
sprite-0x102f = ジグザグマ
sprite-0x1031 = プラスル
sprite-0x1032 = マイナン
sprite-0x1033 = アサナン
sprite-0x1034 = キノココ
sprite-0x1035 = ナマケロ
sprite-0x1036 = ロゼリア
sprite-0x1037 = スバメ
sprite-0x1039 = ゴニョニョ
sprite-0x103a = ラクライ
sprite-0x103b = チルタリス
sprite-0x103c = ポチエナ
sprite-0x103d = グラードン
sprite-0x103e = カイオーガ
sprite-0x103f = ゴーリキー

## tiles
# What each kind of use tile is: a cell of the map the player faces and presses A at, with no
# record behind it (spike 83). The game runs one script for each kind wherever it stands, and each
# of those shows one line of text file 155, which says what is there; the word here is taken from
# that line (spike 210). The PC's and the TV's are the game's own names for them. The PC's word is
# read from the ROM ahead of this one.
# the PC's own lines (archives.PC_LINES)
tile-0xd5 = パソコン
# text 56:138, the TV among the Secret Base decorations
tile-0xd7 = テレビ
# text 155:0
tile-0xd8 = ポケモン　グッズ
# text 155:9
tile-0xd9 = ポケモンざっし
# text 155:2
tile-0xda = しゅうのうかぐ
# text 155:3
tile-0xdb = べんりそうな　グッズ
# text 155:4
tile-0xdc = たくさんの　ポケモン　グッズ
# text 155:6
tile-0xdd = ゴミばこ
# text 155:7
tile-0xde = ポケモンえほん
# text 155:10
tile-0xdf = つぼ

## furniture
# What a piece of furniture is, by the game's shared script it runs: a record's own number from
# 0x7d0 up, or the one its zone's script runs for it (spike 210). Every vending machine runs one of
# 0x28f0 to 0x28f4, and is called what the game calls the one among the Secret Base decorations
# (text 56:144); the wardrobes say so (story 460:35).
# text 56:144
furniture-0x28f0 = じどうはんばいき
# text 56:144
furniture-0x28f1 = じどうはんばいき
# text 56:144
furniture-0x28f2 = じどうはんばいき
# text 56:144
furniture-0x28f3 = じどうはんばいき
# text 56:144
furniture-0x28f4 = じどうはんばいき
# story 460:35
furniture-0x284e = いしょうケース
# The elevators' word is the Mauville Hills computer's, story 264:15; the bedrooms', the lines the
# player's room shows.
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27da = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27db = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dc = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dd = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27de = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27df = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e0 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e1 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e2 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e3 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e4 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e5 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e6 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e7 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e8 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e9 = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27ea = エレベーター
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27eb = エレベーター
# clock: story 253:36, the player's room and the neighbour's
furniture-0x2956 = とけい
# Wii U: story 253:43, both rooms
furniture-0x2961 = Ｗｉｉ Ｕ
# Town Map: text 114:442
furniture-0x2962 = タウンマップ
# notebook: story 253:41, both rooms
furniture-0x2963 = ノート
# notebook: Mom's, in both houses
furniture-0x2965 = ノート

## places
# Furniture the game shows alike in many zones, each with a message of its own zone's, so named by
# its slot as the player's names file names one: zone, furniture, index (spike 211). A slot is in a
# group where its message opens as the group's does in any one language; Omega Ruby and Alpha
# Sapphire have the same.
# bed: story 341:8, "There's a bed.", in the Magma Hideout
place-0xaa-furniture-0 = ベッド
# bed
place-0xaa-furniture-1 = ベッド
# bed
place-0xaa-furniture-2 = ベッド
# bed
place-0xaa-furniture-3 = ベッド
# bed
place-0xaa-furniture-4 = ベッド
# bed
place-0xaa-furniture-5 = ベッド
# bed
place-0xaa-furniture-6 = ベッド
# bed
place-0xaa-furniture-7 = ベッド
# bed: story 420:16, in the Aqua Hideout
place-0x5d-furniture-0 = ベッド
# bed
place-0x5d-furniture-1 = ベッド
# bed
place-0x5d-furniture-2 = ベッド
# bed
place-0x5d-furniture-3 = ベッド
# bed
place-0x5d-furniture-4 = ベッド
# bed
place-0x5d-furniture-5 = ベッド
# bed
place-0x5d-furniture-6 = ベッド
# bed
place-0x5d-furniture-7 = ベッド
# bed: story 169:14, at the Weather Institute
place-0x188-furniture-0 = ベッド
# bed
place-0x188-furniture-1 = ベッド
# bed: story 70:0, "It's a bed.", on the S.S. Tidal
place-0xda-furniture-0 = ベッド
# Pokémon Journal: story 58:5, "Aha! Pokémon Journal", in the Pokémon Centers
place-0xe4-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0xe8-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0xec-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0xf0-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0xf6-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0xfd-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x103-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x109-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x116-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x11c-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x12d-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x135-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x14a-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x155-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x161-furniture-0 = ポケモンジャーナル
# Pokémon Journal
place-0x206-furniture-0 = ポケモンジャーナル
# Hoenn Rangers: story 587:13, "Hoenn's Local Heroes / The Hoenn Rangers Coexistence Force!": posters, figures, a face board
place-0x115-furniture-5 = ホウエンジャー
# Hoenn Rangers
place-0x115-furniture-6 = ホウエンジャー
# Hoenn Rangers
place-0x143-furniture-4 = ホウエンジャー
# Hoenn Rangers
place-0x143-furniture-5 = ホウエンジャー
# Hoenn Rangers
place-0x148-furniture-0 = ホウエンジャー
# Hoenn Rangers
place-0x151-furniture-1 = ホウエンジャー
# Hoenn Rangers
place-0x151-furniture-2 = ホウエンジャー
# Hoenn Rangers
place-0x188-furniture-4 = ホウエンジャー
# Hoenn Rangers
place-0x188-furniture-5 = ホウエンジャー
# Hoenn Rangers
place-0x1c2-furniture-10 = ホウエンジャー
# Hoenn Rangers
place-0x1c2-furniture-11 = ホウエンジャー
# Hoenn Rangers
place-0x20d-furniture-0 = ホウエンジャー
# locked door: story 206:0, the Trick House's scroll doors
place-0x175-furniture-0 = カギの　かかった　とびら
# locked door
place-0x176-furniture-0 = カギの　かかった　とびら
# locked door
place-0x177-furniture-0 = カギの　かかった　とびら
# locked door
place-0x178-furniture-0 = カギの　かかった　とびら
# locked door
place-0x179-furniture-0 = カギの　かかった　とびら
# locked door
place-0x17a-furniture-0 = カギの　かかった　とびら
# Project AZOTH: story 341:0, "PROJECT AZOTH / File No. 1", in both hideouts
place-0xaa-furniture-8 = プロジェクト　AZOTH
# Project AZOTH
place-0xaa-furniture-9 = プロジェクト　AZOTH
# Project AZOTH
place-0xaa-furniture-10 = プロジェクト　AZOTH
# Project AZOTH
place-0xaa-furniture-11 = プロジェクト　AZOTH
# Project AZOTH
place-0xab-furniture-1 = プロジェクト　AZOTH
# Project AZOTH
place-0x5d-furniture-8 = プロジェクト　AZOTH
# Project AZOTH
place-0x5d-furniture-9 = プロジェクト　AZOTH
# Project AZOTH
place-0x5d-furniture-10 = プロジェクト　AZOTH
# Project AZOTH
place-0x5d-furniture-11 = プロジェクト　AZOTH
# Project AZOTH
place-0x5e-furniture-1 = プロジェクト　AZOTH
# Team Magma flag: story 338:0, "It's the Team Magma flag!"
place-0xad-furniture-0 = マグマだんの　だんき
# Team Magma flag
place-0xad-furniture-1 = マグマだんの　だんき
# Team Magma flag
place-0xae-furniture-2 = マグマだんの　だんき
# Team Aqua flag: story 417:4, "It's the Team Aqua flag!"
place-0x60-furniture-4 = アクアだんの　だんき
# Team Aqua flag
place-0x60-furniture-5 = アクアだんの　だんき
# Team Aqua flag
place-0x61-furniture-2 = アクアだんの　だんき
# Azurill Doll: text 56:111
place-0xdf-furniture-0 = ルリリドール
# Azurill Doll: text 56:111
place-0xe1-furniture-0 = ルリリドール
# TV: text 56:138
place-0xdf-furniture-2 = テレビ
# TV: text 56:138
place-0xe1-furniture-1 = テレビ
# Azurill Doll: text 56:111
place-0x18f-furniture-0 = ルリリドール
# ice rock: story 378:0, "It's a rock that is covered in ice.", in Shoal Cave
place-0x86-furniture-0 = こおりで　おおわれた　いわ
# moss rock: story 432:45, "The surface is covered with moss.", in Petalburg Woods
place-0x52-furniture-2 = コケで　おおわれた　いわ
# tree house: story 536:0, "The tree houses of Fortree are great!", each language's
# word from it: Fortree City's houses up its trees, zone 0x11, warps 3 to 8, the Secret Base
# Guild's among them, which the game names nowhere and were said "passage"
place-0x11-warp-3 = ツリーハウス
place-0x11-warp-4 = ツリーハウス
place-0x11-warp-5 = ツリーハウス
place-0x11-warp-6 = ツリーハウス
place-0x11-warp-7 = ツリーハウス
place-0x11-warp-8 = ツリーハウス
