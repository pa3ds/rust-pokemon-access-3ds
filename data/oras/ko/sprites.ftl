### What to call the people and things on ORAS's maps in Korean, when nothing better is known.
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
sprite-0x118 = 엄마
# Professor Birch: "Did you get to meet Professor Birch?" (story 253:11)
sprite-0x13e = 털보박사
# Professor Birch: the same Birch, on Route 101 and in his lab
sprite-0xb3 = 털보박사
# Nurse: wally.ctm: "Welcome to the Pokémon Center", in two Centers on two saves
sprite-0x12a = 간호사
# Mr. Briney: "Mr. Briney's Cottage" (system 33:383) and story 559:13
sprite-0x11b = 하기노인
# Captain Stern: "handed the Scanner to Captain Stern." (story 589:60)
sprite-0x135 = 해양관장
# Professor Cozmo: "Y-you see... Professor Cozmo..." (story 36:14)
sprite-0x136 = 공석박사
# Lanette: "I'm Lanette." (story 40:2)
sprite-0x161 = 보은
# Mr. Stone: "Mr. Stone updated your PokeNav Plus!" (story 559:2)
sprite-0x11a = 나발명
# Looker: the "Looker Ticket" (system 114:712)
sprite-0xd7 = 핸섬
# Tate: "Liza and Tate" (system 123:107), the boy named first but in English
sprite-0xc1 = 풍
# Liza: the same, the girl
sprite-0xc2 = 란
# Lisia: "That performance by Lisia and Ali just now was amazing!" (story 39:7)
sprite-0xd2 = 루티아
# Mr. Bonding: "I'm Mr. Bonding, the expert on O-Powers!" (story 570:43)
sprite-0x134 = 유대아저씨
# Game Director: "I'm the Game Director." (story 530:0)
sprite-0x139 = 게임 디렉터
# Wailmer: its model names Nidoran♂ too, and draws Wailmer's body
sprite-0x1030 = 고래왕자

# Shared looks the game never names, called what the ROM's own id for the sprite says they are
# (file 94, `spikes/85_rom_names.py sprite`), since everyone drawn as one hears the same word:
# WOMAN_RS is Mrs. Birch in Littleroot and a woman in 27 other zones. A `_ROOM_RS` sprite is
# the same look indoors. Every one here stands on ORAS's maps; STOPPER3, an invisible blocker
# outside Mauville Gym, is left out.
# Young man: BROTHER_RS: Littleroot and Route 101
sprite-0x119 = 청년
# Little boy: CHILDBOY_RS
sprite-0x11c = 남자아이
# Little boy: CHILDBOY_ROOM_RS
sprite-0x150 = 남자아이
# Little girl: CHILDGIRL_RS
sprite-0x11d = 여자아이
# Little girl: CHILDGIRL_ROOM_RS
sprite-0x151 = 여자아이
# Old man: OLDMAN_RS
sprite-0x11e = 할아버지
# Old man: OLDMAN_ROOM_RS
sprite-0x152 = 할아버지
# Old woman: OLDWOMAN_RS
sprite-0x11f = 할머니
# Old woman: OLDWOMAN_ROOM_RS
sprite-0x153 = 할머니
# Big man: BIGMAN1_RS
sprite-0x120 = 덩치 큰 남자
# Big man: BIGMAN2_RS
sprite-0x121 = 덩치 큰 남자
# Big man: BIGMAN1_ROOM_RS
sprite-0x154 = 덩치 큰 남자
# Big man: BIGMAN2_ROOM_RS
sprite-0x155 = 덩치 큰 남자
# Big man: BIGMAN, X's sprite, once in ORAS
sprite-0x70 = 덩치 큰 남자
# Middle-aged man: OYAJI1_RS: Mauville, as are the four after it
sprite-0x122 = 아저씨
# Middle-aged man: OYAJI2_RS
sprite-0x123 = 아저씨
# Middle-aged man: OYAJI3_RS
sprite-0x124 = 아저씨
# Middle-aged man: OYAJI4_RS
sprite-0x125 = 아저씨
# Middle-aged man: OYAJI5_RS
sprite-0x126 = 아저씨
# Woman: WOMAN_RS
sprite-0x128 = 여자
# Woman: WOMAN2_RS
sprite-0x142 = 여자
# Woman: WOMAN_ROOM_RS
sprite-0x156 = 여자
# Man: MAN_RS
sprite-0x132 = 남자
# Man: MAN_ROOM_RS
sprite-0x157 = 남자
# Man: MAN1, X's sprite, once in ORAS
sprite-0x31 = 남자
# Girl: GIRL_RS
sprite-0x131 = 소녀
# Young man: COUPLE_M_RS: the young couples' man
sprite-0x10c = 청년
# Young woman: COUPLE_F_RS: and woman
sprite-0x10d = 젊은 여자
# Twin: TWIN1_RS
sprite-0x10a = 쌍둥이
# Twin: TWIN2_RS
sprite-0x10b = 쌍둥이
# Trick Master: KARAKURI_RS, "They call me... The Trick Master!" (story 208:9)
sprite-0x127 = 미궁대왕
# Man in sunglasses: SUNGLASS_RS
sprite-0x129 = 선글라스를 쓴 남자
# Clerk: SHOP_M_RS
sprite-0x12b = 점원
# Receptionist: INFORMATION_RS
sprite-0x12c = 접수원
# Receptionist: INFORMATIONW, X's sprite
sprite-0x3e = 접수원
# Gym guide: DANPEI_RS: in all eight Gym towns, as X's DANPEI is in all eight Gyms
sprite-0x12d = 체육관 가이드
# Delivery person: DELIVER1_RS: in all sixteen Pokémon Centers
sprite-0x12e = 배달원
# Delivery person: DELIVER2_RS: likewise
sprite-0x12f = 배달원
# Assistant: ASSISTANT_M_RS
sprite-0x133 = 조수
# Assistant: ASSISTANTM, X's sprite
sprite-0x5f = 조수
# Woman in a kimono: KIMONO3_RS
sprite-0x137 = 기모노를 입은 여자
# Office worker: OFFICEWORKER_RS
sprite-0x140 = 회사원
# Boy playing a game: GAMEBOY_RS
sprite-0x141 = 게임하는 소년
# Reporter: REPORTER_RS
sprite-0x108 = 리포터
# Cameraman: CAMERAMAN_RS
sprite-0x109 = 카메라맨
# Older teammate: ELDER_RS: the elder of each pair of Teammates, Anna & Meg and three more (spike 193)
sprite-0x10e = 선배
# Younger teammate: JUNIOR_RS: and the younger
sprite-0x10f = 후배

# Trainers' looks the ROM leaves unnamed, one trainer or none of a class standing as each, or a
# pair class beside the class (spike 90); called by the class their id and their trainers share.
# Schoolkid: text 21:135
sprite-0xdd = 학원 끝난 아이
# Schoolkid: text 21:135
sprite-0x145 = 학원 끝난 아이
# Schoolkid: text 21:136
sprite-0x146 = 학원 끝난 아이
# Youngster: text 21:129
sprite-0x143 = 반바지 꼬마
# Lass: text 21:131
sprite-0x144 = 짧은 치마
# Hiker: text 21:156
sprite-0x147 = 등산가
# Aroma Lady: text 21:132
sprite-0x148 = 아로마 아가씨
# Swimmer ♂: text 21:138
sprite-0xe5 = 수영팬티소년
# Tuber: text 21:142
sprite-0x15c = 튜브걸
# Pokémon Breeder: text 21:152
sprite-0xea = 포켓몬 브리더
# Pokémon Breeder: text 21:153
sprite-0xeb = 포켓몬 브리더
# Fisherman: text 21:134
sprite-0xef = 낚시꾼
# Triathlete: text 21:143
sprite-0x101 = 트라이애슬리트
# Ace Trainer: text 21:148
sprite-0x149 = 엘리트 트레이너
# Ace Trainer: text 21:149
sprite-0x14a = 엘리트 트레이너
# Expert: text 21:161
sprite-0x14b = 달인
# Expert: text 21:189
sprite-0x14c = 달인
# Street Thug: text 21:227
sprite-0x14d = 무서운 아저씨
# Delinquent: text 21:228
sprite-0x14e = 무서운 아가씨

# Things standing on the map that the game never names, called by a word of the line it shows.
# bush: story 254:3, the line Cut asks with
sprite-0x200b = 가시
# cracked boulder: story 254:1, the line Rock Smash asks with
sprite-0x200c = 금이 간 바위
# big boulder: story 254:5, the line Strength asks with
sprite-0x2009 = 큰 바위

# Things standing on the map, by the model their sprite's record in a/1/3/7 draws (spike 211), and
# called what the game calls that thing among the Secret Base decorations (text 56) or the items
# (text 114).
# Mega Stone: story 330:64
sprite-0x203d = 메가스톤
# BAG: story 202:23
sprite-0x2049 = 털보박사 가방
# Azurill Doll: text 56:111
sprite-0x204a = 루리리인형
# Skitty Doll: text 56:112
sprite-0x204b = 에나비인형
# Swablu Doll: text 56:113
sprite-0x204c = 파비코인형
# Lapras Doll: text 56:120
sprite-0x204d = 라프라스인형
# Snorlax Doll: text 56:118
sprite-0x204e = 잠만보인형
# Blue Orb: text 114:535
sprite-0x204f = 쪽빛구슬
# Red Orb: text 114:534
sprite-0x2050 = 주홍구슬
# mysterious ring: story 141:0
sprite-0x2055 = 신비한 원
# Magma Suit: text 114:741
sprite-0x2056 = 마그마슈트
# Aqua Suit: text 114:742
sprite-0x2057 = 아쿠아슈트
# Shoal Salt: text 114:70
sprite-0x2058 = 여울소금
# Shoal Shell: text 114:71
sprite-0x2059 = 여울조개껍질
# letter: LETTER: in Steven's house; the item, text 114:725, is the one to him
sprite-0x205b = 편지

# The game's own words for the story's people, for kinds of trainer and for the Pokémon on
# the map, as `archives` reads them (findings, spikes 90 and 193):
# spikes/91_names_in_languages.py table ko.
sprite-0xb4 = 민진
sprite-0xb5 = 민진
sprite-0xb6 = 성호
sprite-0xb7 = 혁진
sprite-0xb8 = 회연
sprite-0xb9 = 미혜
sprite-0xba = 권수
sprite-0xbb = 원규
sprite-0xbc = 철구
sprite-0xbd = 암페어
sprite-0xbe = 민지
sprite-0xbf = 종길
sprite-0xc0 = 은송
sprite-0xc3 = 윤진
sprite-0xc4 = 마적
sprite-0xc5 = 호걸
sprite-0xc6 = 구열
sprite-0xc9 = 아강
sprite-0xca = 해조
sprite-0xcb = 이연
sprite-0xd3 = 성한
sprite-0xd4 = 피아나
sprite-0x13a = 봄이
sprite-0x13b = 휘웅
sprite-0x13c = 봄이
sprite-0x13d = 휘웅
sprite-0x13f = 종길
sprite-0x15d = 철구
sprite-0x15e = 회연
sprite-0x15f = 은송
sprite-0x160 = 혁진
sprite-0xc7 = 마그마단 조무래기
sprite-0xc8 = 마그마단 조무래기
sprite-0xcc = 아쿠아단 조무래기
sprite-0xcd = 아쿠아단 조무래기
sprite-0xda = 반바지 꼬마
sprite-0xdb = 짧은 치마
sprite-0xdc = 곤충채집소년
sprite-0xde = 학원 끝난 아이
sprite-0xdf = 캠프보이
sprite-0xe0 = 피크닉걸
sprite-0xe1 = 도련님
sprite-0xe2 = 아기씨
sprite-0xe3 = 튜브보이
sprite-0xe4 = 튜브걸
sprite-0xe6 = 비키니 아가씨
sprite-0xe7 = 신사
sprite-0xe8 = 선원
sprite-0xe9 = 등산가
sprite-0xed = 배틀걸
sprite-0xee = 포켓몬 컬렉터
sprite-0xf0 = 포켓몬 매니아
sprite-0xf1 = 곤충마니아
sprite-0xf2 = 유적마니아
sprite-0xf3 = 오컬트마니아
sprite-0xf4 = 초능력자
sprite-0xf5 = 닌자놀이
sprite-0xf6 = 캠프파이어
sprite-0xf7 = 새 조련사
sprite-0xf8 = 드래곤 조련사
sprite-0xf9 = 기타리스트
sprite-0xfa = 포켓몬 레인저
sprite-0xfb = 포켓몬 레인저
sprite-0xfc = 아가씨
sprite-0xfd = 파라솔 아가씨
sprite-0xfe = 아로마 아가씨
sprite-0xff = 애호가클럽
sprite-0x100 = 애호가클럽
sprite-0x102 = 트라이애슬리트
sprite-0x103 = 트라이애슬리트
sprite-0x104 = 엘리트 트레이너
sprite-0x159 = 비키니 아가씨
sprite-0xec = 태권왕
sprite-0x105 = 엘리트 트레이너
sprite-0x106 = 달인
sprite-0x110 = 메르헨소녀
sprite-0x107 = 달인
sprite-0x111 = 엘리트 트레이너
sprite-0x112 = 엘리트 트레이너
sprite-0x113 = 백팩커
sprite-0x114 = 무서운 아저씨
sprite-0x115 = 무서운 아가씨
sprite-0x116 = 다이버
sprite-0x117 = 해녀
sprite-0x158 = 낚시꾼
sprite-0x15a = 수영팬티소년
sprite-0x15b = 튜브보이
sprite-0x1006 = 뿔카노
sprite-0x1009 = 루카리오
sprite-0x100f = 뿔카노
sprite-0x1013 = 마릴
sprite-0x1014 = 뿔카노
sprite-0x101b = 그란돈
sprite-0x101d = 가이오가
sprite-0x101f = 레쿠쟈
sprite-0x1021 = 라티아스
sprite-0x1022 = 라티오스
sprite-0x1023 = 라티아스
sprite-0x1024 = 라티오스
sprite-0x1025 = 근육몬
sprite-0x1026 = 갈모매
sprite-0x1029 = 켈리몬
sprite-0x102a = 레지락
sprite-0x102b = 레지아이스
sprite-0x102c = 레지스틸
sprite-0x102d = 포챠나
sprite-0x102e = 에나비
sprite-0x102f = 지그제구리
sprite-0x1031 = 플러시
sprite-0x1032 = 마이농
sprite-0x1033 = 요가랑
sprite-0x1034 = 버섯꼬
sprite-0x1035 = 게을로
sprite-0x1036 = 로젤리아
sprite-0x1037 = 테일로
sprite-0x1039 = 소곤룡
sprite-0x103a = 썬더라이
sprite-0x103b = 파비코리
sprite-0x103c = 포챠나
sprite-0x103d = 그란돈
sprite-0x103e = 가이오가
sprite-0x103f = 근육몬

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
tile-0xd8 = 포켓몬 상품
# text 155:9
tile-0xd9 = 포켓몬 잡지
# text 155:2
tile-0xda = 수납 가구
# text 155:3
tile-0xdb = 편리해 보이는 상품
# text 155:4
tile-0xdc = 많은 포켓몬 상품
# text 155:6
tile-0xdd = 쓰레기통
# text 155:7
tile-0xde = 포켓몬 그림책
# text 155:10
tile-0xdf = 항아리

## furniture
# What a piece of furniture is, by the game's shared script it runs: a record's own number from
# 0x7d0 up, or the one its zone's script runs for it (spike 210). Every vending machine runs one of
# 0x28f0 to 0x28f4, and is called what the game calls the one among the Secret Base decorations
# (text 56:144); the wardrobes say so (story 460:35).
# text 56:144
furniture-0x28f0 = 자동판매기
# text 56:144
furniture-0x28f1 = 자동판매기
# text 56:144
furniture-0x28f2 = 자동판매기
# text 56:144
furniture-0x28f3 = 자동판매기
# text 56:144
furniture-0x28f4 = 자동판매기
# story 460:35
furniture-0x284e = 의상케이스
# The elevators' word is the Mauville Hills computer's, story 264:15; the bedrooms', the lines the
# player's room shows.
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27da = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27db = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dc = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27dd = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27de = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27df = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e0 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e1 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e2 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e3 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e4 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e5 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e6 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e7 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e8 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27e9 = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27ea = 엘리베이터
# elevator: Mauville's and the Lilycove Department Store's doors
furniture-0x27eb = 엘리베이터
# clock: story 253:36, the player's room and the neighbour's
furniture-0x2956 = 시계
# Wii U: story 253:43, both rooms
furniture-0x2961 = Wii U
# Town Map: text 114:442
furniture-0x2962 = 타운맵
# notebook: story 253:41, both rooms
furniture-0x2963 = 노트
# notebook: Mom's, in both houses
furniture-0x2965 = 노트

## places
# Furniture the game shows alike in many zones, each with a message of its own zone's, so named by
# its slot as the player's names file names one: zone, furniture, index (spike 211). A slot is in a
# group where its message opens as the group's does in any one language; Omega Ruby and Alpha
# Sapphire have the same.
# bed: story 341:8, "There's a bed.", in the Magma Hideout
place-0xaa-furniture-0 = 침대
# bed
place-0xaa-furniture-1 = 침대
# bed
place-0xaa-furniture-2 = 침대
# bed
place-0xaa-furniture-3 = 침대
# bed
place-0xaa-furniture-4 = 침대
# bed
place-0xaa-furniture-5 = 침대
# bed
place-0xaa-furniture-6 = 침대
# bed
place-0xaa-furniture-7 = 침대
# bed: story 420:16, in the Aqua Hideout
place-0x5d-furniture-0 = 침대
# bed
place-0x5d-furniture-1 = 침대
# bed
place-0x5d-furniture-2 = 침대
# bed
place-0x5d-furniture-3 = 침대
# bed
place-0x5d-furniture-4 = 침대
# bed
place-0x5d-furniture-5 = 침대
# bed
place-0x5d-furniture-6 = 침대
# bed
place-0x5d-furniture-7 = 침대
# bed: story 169:14, at the Weather Institute
place-0x188-furniture-0 = 침대
# bed
place-0x188-furniture-1 = 침대
# bed: story 70:0, "It's a bed.", on the S.S. Tidal
place-0xda-furniture-0 = 침대
# Pokémon Journal: story 58:5, "Aha! Pokémon Journal", in the Pokémon Centers
place-0xe4-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0xe8-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0xec-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0xf0-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0xf6-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0xfd-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x103-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x109-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x116-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x11c-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x12d-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x135-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x14a-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x155-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x161-furniture-0 = 포켓몬 저널
# Pokémon Journal
place-0x206-furniture-0 = 포켓몬 저널
# Hoenn Rangers: story 587:13, "Hoenn's Local Heroes / The Hoenn Rangers Coexistence Force!": posters, figures, a face board
place-0x115-furniture-5 = 호연레인저
# Hoenn Rangers
place-0x115-furniture-6 = 호연레인저
# Hoenn Rangers
place-0x143-furniture-4 = 호연레인저
# Hoenn Rangers
place-0x143-furniture-5 = 호연레인저
# Hoenn Rangers
place-0x148-furniture-0 = 호연레인저
# Hoenn Rangers
place-0x151-furniture-1 = 호연레인저
# Hoenn Rangers
place-0x151-furniture-2 = 호연레인저
# Hoenn Rangers
place-0x188-furniture-4 = 호연레인저
# Hoenn Rangers
place-0x188-furniture-5 = 호연레인저
# Hoenn Rangers
place-0x1c2-furniture-10 = 호연레인저
# Hoenn Rangers
place-0x1c2-furniture-11 = 호연레인저
# Hoenn Rangers
place-0x20d-furniture-0 = 호연레인저
# locked door: story 206:0, the Trick House's scroll doors
place-0x175-furniture-0 = 잠긴 문
# locked door
place-0x176-furniture-0 = 잠긴 문
# locked door
place-0x177-furniture-0 = 잠긴 문
# locked door
place-0x178-furniture-0 = 잠긴 문
# locked door
place-0x179-furniture-0 = 잠긴 문
# locked door
place-0x17a-furniture-0 = 잠긴 문
# Project AZOTH: story 341:0, "PROJECT AZOTH / File No. 1", in both hideouts
place-0xaa-furniture-8 = 프로젝트 AZOTH
# Project AZOTH
place-0xaa-furniture-9 = 프로젝트 AZOTH
# Project AZOTH
place-0xaa-furniture-10 = 프로젝트 AZOTH
# Project AZOTH
place-0xaa-furniture-11 = 프로젝트 AZOTH
# Project AZOTH
place-0xab-furniture-1 = 프로젝트 AZOTH
# Project AZOTH
place-0x5d-furniture-8 = 프로젝트 AZOTH
# Project AZOTH
place-0x5d-furniture-9 = 프로젝트 AZOTH
# Project AZOTH
place-0x5d-furniture-10 = 프로젝트 AZOTH
# Project AZOTH
place-0x5d-furniture-11 = 프로젝트 AZOTH
# Project AZOTH
place-0x5e-furniture-1 = 프로젝트 AZOTH
# Team Magma flag: story 338:0, "It's the Team Magma flag!"
place-0xad-furniture-0 = 마그마단의 단기
# Team Magma flag
place-0xad-furniture-1 = 마그마단의 단기
# Team Magma flag
place-0xae-furniture-2 = 마그마단의 단기
# Team Aqua flag: story 417:4, "It's the Team Aqua flag!"
place-0x60-furniture-4 = 아쿠아단의 단기
# Team Aqua flag
place-0x60-furniture-5 = 아쿠아단의 단기
# Team Aqua flag
place-0x61-furniture-2 = 아쿠아단의 단기
# Azurill Doll: text 56:111
place-0xdf-furniture-0 = 루리리인형
# Azurill Doll: text 56:111
place-0xe1-furniture-0 = 루리리인형
# TV: text 56:138
place-0xdf-furniture-2 = TV
# TV: text 56:138
place-0xe1-furniture-1 = TV
# Azurill Doll: text 56:111
place-0x18f-furniture-0 = 루리리인형
# ice rock: story 378:0, "It's a rock that is covered in ice.", in Shoal Cave
place-0x86-furniture-0 = 얼음바위
# moss rock: story 432:45, "The surface is covered with moss.", in Petalburg Woods
place-0x52-furniture-2 = 이끼바위
# tree house: story 536:0, "The tree houses of Fortree are great!", each language's
# word from it: Fortree City's houses up its trees, zone 0x11, warps 3 to 8, the Secret Base
# Guild's among them, which the game names nowhere and were said "passage"
place-0x11-warp-3 = 트리하우스
place-0x11-warp-4 = 트리하우스
place-0x11-warp-5 = 트리하우스
place-0x11-warp-6 = 트리하우스
place-0x11-warp-7 = 트리하우스
place-0x11-warp-8 = 트리하우스
