### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason
### to (`data/sm/en/words.ftl` says each message's use).

## The field

dex-caught = 잡은 수 { $count }
dex-seen = 발견한 수 { $count }
kind-PC = PC
kind-photo-spot = 촬영스폿
kind-fishing-spot = 낚시 포인트
kind-spray = 물보라
kind-shaking-bush = 흔들리는 덤불
kind-platform = 받침대

kind-bed = 침대
kind-vending-machine = 자동판매기

## The summary

move-category-status = 변화
move-category-physical = 물리
move-category-special = 특수

## A boutique's clothes, and a fitting room's

# The categories its tabs turn between, drawn as pictures alone: the first eight lines of Ultra
# Sun's file of the clothes' names, which no screen shows and Sun's ROM has in Japanese in every
# language. Tops, bottoms, socks, shoes, bags, hats, eyewear, hair accessories.
clothes-0 = 상의
clothes-1 = 하의
clothes-2 = 양말
clothes-3 = 신발
clothes-4 = 가방
clothes-5 = 모자
clothes-6 = 아이웨어
clothes-7 = 머리장식

# Beside the item being worn, which a tick alone marks on its row. X's and Y's fitting rooms write
# "Wearing" there.
clothes-worn = 착용 중

## The PC Box

# The Box's three tabs, as X turns them: pictures alone, which the game's help describes and never
# names, "The second mode is to organize Pokémon's held items." (system text 10, lines 217 to 219).
# The words are the help's own in this language.
box-tab-boxes = 박스
box-tab-items = 지닌물건
box-tab-teams = 배틀팀
# A slot of the Battle Team on the Box's right, where the party is on the other tabs.
box-team-slot = 배틀팀 { $number }번째
box-group-slot = 그룹 { $number }번째
# A box with no room left, in the view of every box.
box-full = { $box }, 가득 참

## The Poké Finder

finder-pokemon = { $pokemon } { $where }
finder-crosshair = 조준점 위
finder-gone = { $pokemon } 시야에서 사라짐
finder-facing-level = 방위 { $bearing }도
finder-facing-up = 방위 { $bearing }도 위로 { $degrees }도
finder-facing-down = 방위 { $bearing }도 아래로 { $degrees }도
finder-compass-level = { $way } 방향
finder-compass-up = { $way } 방향 위쪽
finder-compass-down = { $way } 방향 아래쪽
finder-toward-level = { $way } 방향
finder-toward-up = { $way } 방향 위쪽
finder-toward-down = { $way } 방향 아래쪽
finder-left = 왼쪽 { $degrees }도
finder-right = 오른쪽 { $degrees }도
finder-up = 위 { $degrees }도
finder-down = 아래 { $degrees }도
finder-ahead = 정면
finder-none = 포켓몬 없음
finder-aim-off = 신호음 끔

## Mantine Surf

surf-flat = 잔잔한 물 위
surf-low = 파도 아래쪽
surf-middle = 파도 중간
surf-high = 파도 위쪽
surf-air = 공중
surf-climbing = 올라가는 중
surf-descending = 내려가는 중
surf-straight = 직진 중
surf-place = { $where } { $way } 속도 { $percent }
surf-speed = 속도 { $percent }
surf-lip = 꼭대기
surf-trough = 바닥
surf-spin = 회전
surf-land = 착수
surf-wave-low = 파도 낮음
surf-wave-rising = 파도가 높아지는 중
surf-wave-high = 파도 높음
surf-wave-falling = 파도가 낮아지는 중
surf-ahead = { $what } { $seconds }초 앞 { $where }
surf-clear = 앞에 아무것도 없음
surf-in-the-way = 앞에 { $what }
surf-reef = 암초
surf-score = 스코어 { $score } 최고 { $best }
surf-progress = 코스의 { $percent }퍼센트
surf-crash = { $move }에서 착수 실패
surf-fell = 착수 실패
surf-spin-up = 백플립
surf-spin-down = 프런트플립
surf-spin-left = 왼쪽 롤
surf-spin-right = 오른쪽 롤
surf-landing = 착수 보너스
surf-move = 기술

## Poké Pelago

pelago-bean-plain = 일반포켓콩
pelago-bean-patterned = 무늬포켓콩
pelago-bean-rainbow = 무지개포켓콩
pelago-beans-plain = 일반포켓콩
pelago-beans-patterned = 무늬포켓콩
pelago-beans-rainbow = 무지개포켓콩
# A number beside one of those kinds' picture, and one beside a Poké Ball's: "Plain Beans 133",
# "Pokémon 40".
pelago-beans = { $beans } { $count }
pelago-pokemon = 포켓몬 { $count }
# The beans put in an isle's crate, said last of what C says of the isle: "Poké Bean Crate: 20".
pelago-crate = { $crate }: { $count }
pelago-more-beans = { $beans } { $count }개 더하기
pelago-fewer-beans = { $beans } { $count }개 빼기
pelago-more = { $count } 더하기
pelago-fewer = { $count } 빼기
pelago-beanstalk = 포켓콩트리
pelago-bottle = 콩병
pelago-ripe = 수확할 수 있는 { $berry }
pelago-take-out = { $berry } 빼기

## Pokémon Refresh

refresh-beans = { $beans } { $colour } { $count }
refresh-red = 빨강
refresh-blue = 파랑
refresh-sky = 하늘색
refresh-green = 초록
refresh-yellow = 노랑
refresh-purple = 보라
refresh-orange = 주황
refresh-beans-left = 왼쪽으로 넘기기
refresh-beans-right = 오른쪽으로 넘기기
refresh-put-back = 되돌리기
refresh-on = { $what } { $part }
refresh-hair = 엉킨 털
refresh-mud = 진흙
refresh-dust = 모래 먼지
refresh-water = 물
refresh-burn = 화상
refresh-sleep = 잠듦
refresh-paralysis = 마비
refresh-poison = 독
refresh-freeze = 얼음
refresh-has-hair = { $pokemon } 털이 { $count }곳 엉킴
refresh-has-mud = { $pokemon } 진흙이 { $count }곳 묻음
refresh-has-dust = { $pokemon } 모래 먼지가 { $count }곳 묻음
refresh-has-water = { $pokemon } 물이 { $count }곳 묻음
refresh-has-burn = { $pokemon } 화상 상태
refresh-has-sleep = { $pokemon } 잠듦
refresh-has-paralysis = { $pokemon } 마비 상태
refresh-has-poison = { $pokemon } 독 상태
refresh-has-freeze = { $pokemon } 얼음 상태
refresh-cleaned = { $count ->
    [0] 모두 깨끗해짐
   *[other] 깨끗해짐, { $count }곳 남음
}
refresh-cured = { $pokemon } 나음
# Where another Pokémon is chosen, one that is dirty or ill, which a picture of a soiled
# Pokémon shows beside its name.
refresh-needs-care = { $pokemon } 손질이 필요함

## The Festival Plaza

plaza-facility = { $kind } { $name }
plaza-staff = { $about } 담당 { $person }
plaza-guest = { $about } 차림의 { $person }

## Touch mode

touch-list-up = 위로 스크롤
touch-list-down = 아래로 스크롤

## The Ride Pager

ride-register = { $ride } 등록

## The Rotom Dex

rotom-eyes = { $rotom }의 눈
rotom-flashing = { $rotom }의 눈이 깜박인다
rotom-sad = { $rotom }의 표정이 슬퍼 보인다

## The Roller, in Sophocles's trial in the Ultra games

# The panel in the middle, the others said by the compass.
roller-middle = 가운데
# The panels the Charjabug are on: "Charjabug west, east and south".
roller-charjabug = { $charjabug } { $panels }
# Panels and the way the Charjabug on them face, or the outline on an orange one.
roller-facing = { $panels } { $way } 방향을 봄
# The panels that glow orange, to be filled, and where none does.
roller-orange = 주황색 패널 { $panels }
roller-no-orange = 주황색 패널 없음
# What a button does, as the arrows on the panels show while they turn.
roller-buttons = 각 버튼은 자기 모서리의 패널 4개를 시계 반대 방향으로 돌림
roller-press = 누를 순서 { $buttons }

x-menu-new = 새로움
x-menu-requests = 부탁 있음
x-menu-waiting = 확인할 것 있음
x-menu-other-page = 다른 페이지 { $mark }

# Team Rocket's Castle in the Ultra games: the order a memory room's tiles light in, and a Meowth
# statue with the way it looks.
castle-order = 켜진 순서 { $tiles }
castle-red = 빨강
castle-blue = 파랑
castle-green = 초록
castle-yellow = 노랑
statue-looks = { $person }, { $about }
statue-ways = { $way } 방향, 누르면 { $other } 방향
# With puzzle_aid on, what to go to next in a room of the statues, and a room to start over.
step-next = 다음 단계, { $person }
statue-next = 다음 단계, { $person }, { $about }
statue-over = 다음 단계, 다시 시작하려면 앞을 지나가기, { $person }, { $about }
