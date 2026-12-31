### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason
### to (`data/sm/en/words.ftl` says each message's use).

## The field

dex-caught = { $count } gefangen
dex-seen = { $count } gesehen
kind-PC = PC
kind-photo-spot = Fotospot
kind-fishing-spot = Angelplatz
kind-spray = Wasserwirbel
kind-shaking-bush = raschelnder Busch
kind-platform = Plattform

kind-bed = Bett
kind-vending-machine = Getränkeautomat

## The summary

move-category-status = Status
move-category-physical = Physisch
move-category-special = Speziell

## A boutique's clothes, and a fitting room's

# The categories its tabs turn between, drawn as pictures alone: the first eight lines of Ultra
# Sun's file of the clothes' names, which no screen shows and Sun's ROM has in Japanese in every
# language. Tops, bottoms, socks, shoes, bags, hats, eyewear, hair accessories.
clothes-0 = Oberteile
clothes-1 = Beinkleider
clothes-2 = Socken
clothes-3 = Schuhe
clothes-4 = Taschen
clothes-5 = Kopfbedeckungen
clothes-6 = Brillen
clothes-7 = Haarschmuck

# Beside the item being worn, which a tick alone marks on its row. X's and Y's fitting rooms write
# "Wearing" there.
clothes-worn = Trägst du gerade

## The PC Box

# The Box's three tabs, as X turns them: pictures alone, which the game's help describes and never
# names, "The second mode is to organize Pokémon's held items." (system text 10, lines 217 to 219).
# The words are the help's own in this language.
box-tab-boxes = Boxen
box-tab-items = getragene Items
box-tab-teams = Kampfteams
# A slot of the Battle Team on the Box's right, where the party is on the other tabs.
box-team-slot = Kampfteam-Platz { $number }
box-group-slot = Gruppen-Platz { $number }
# A box with no room left, in the view of every box.
box-full = { $box }, voll

## The Poké Finder

finder-pokemon = { $pokemon } { $where }
finder-crosshair = im Fadenkreuz
finder-gone = { $pokemon } nicht mehr im Bild
finder-facing-level = Richtung { $bearing } Grad
finder-facing-up = Richtung { $bearing } Grad { $degrees } nach oben
finder-facing-down = Richtung { $bearing } Grad { $degrees } nach unten
finder-compass-level = Blick nach { $way }
finder-compass-up = Blick nach { $way } und nach oben
finder-compass-down = Blick nach { $way } und nach unten
finder-toward-level = im { $way }
finder-toward-up = im { $way } oben
finder-toward-down = im { $way } unten
finder-left = { $degrees } links
finder-right = { $degrees } rechts
finder-up = { $degrees } oben
finder-down = { $degrees } unten
finder-ahead = geradeaus
finder-none = kein Pokémon
finder-aim-off = Pieptöne aus

## Mantine Surf

surf-flat = auf flachem Wasser
surf-low = unten auf der Welle
surf-middle = auf halber Höhe der Welle
surf-high = oben auf der Welle
surf-air = in der Luft
surf-climbing = aufwärts
surf-descending = abwärts
surf-straight = geradeaus
surf-place = { $where } { $way } Tempo { $percent }
surf-speed = Tempo { $percent }
surf-lip = Spitze
surf-trough = Tal
surf-spin = drehen
surf-land = landen
surf-wave-low = Wellen niedrig
surf-wave-rising = Wellen werden höher
surf-wave-high = Wellen hoch
surf-wave-falling = Wellen werden niedriger
surf-ahead = { $seconds ->
    [one] { $what } in { $seconds } Sekunde { $where }
   *[other] { $what } in { $seconds } Sekunden { $where }
}
surf-clear = nichts voraus
surf-in-the-way = { $what } voraus
surf-reef = Riff
surf-score = { $score } Punkte Rekord { $best }
surf-progress = { $percent } Prozent der Strecke
surf-crash = gestürzt bei { $move }
surf-fell = gestürzt
surf-spin-up = Rückwärtssalto
surf-spin-down = Vorwärtssalto
surf-spin-left = Rolle links
surf-spin-right = Rolle rechts
surf-landing = Landebonus
surf-move = Kunststück

## Poké Pelago

pelago-bean-plain = Standard-Pokébohne
pelago-bean-patterned = Muster-Pokébohne
pelago-bean-rainbow = Regenbogen-Pokébohne
pelago-beans-plain = Standard-Pokébohnen
pelago-beans-patterned = Muster-Pokébohnen
pelago-beans-rainbow = Regenbogen-Pokébohnen
# A number beside one of those kinds' picture, and one beside a Poké Ball's: "Plain Beans 133",
# "Pokémon 40".
pelago-beans = { $beans } { $count }
pelago-pokemon = Pokémon { $count }
# The beans put in an isle's crate, said last of what C says of the isle: "Poké Bean Crate: 20".
pelago-crate = { $crate }: { $count }
pelago-more-beans = { $count } { $beans } mehr
pelago-fewer-beans = { $count } { $beans } weniger
pelago-more = { $count } mehr
pelago-fewer = { $count } weniger
pelago-beanstalk = Pokébohnen-Baum
pelago-bottle = Bohnenflasche
pelago-ripe = reife { $berry }
pelago-take-out = { $berry } entfernen

## Pokémon Refresh

refresh-beans = { $beans } { $colour } { $count }
refresh-red = rot
refresh-blue = blau
refresh-sky = hellblau
refresh-green = grün
refresh-yellow = gelb
refresh-purple = lila
refresh-orange = orange
refresh-beans-left = nach links blättern
refresh-beans-right = nach rechts blättern
refresh-put-back = zurücklegen
refresh-on = { $what }, { $part }
refresh-hair = Zottel
refresh-mud = Matsch
refresh-dust = Staub
refresh-water = Wasser
refresh-burn = Verbrennung
refresh-sleep = Schlaf
refresh-paralysis = Paralyse
refresh-poison = Gift
refresh-freeze = eingefroren
refresh-has-hair = { $count ->
    [one] { $pokemon } hat ein zerzaustes Büschel
   *[other] { $pokemon } hat { $count } zerzauste Büschel
}
refresh-has-mud = { $count ->
    [one] { $pokemon } hat einen Matschfleck
   *[other] { $pokemon } hat { $count } Matschflecken
}
refresh-has-dust = { $count ->
    [one] { $pokemon } hat einen Staubfleck
   *[other] { $pokemon } hat { $count } Staubflecken
}
refresh-has-water = { $count ->
    [one] { $pokemon } hat einen Wassertropfen auf sich
   *[other] { $pokemon } hat { $count } Wassertropfen auf sich
}
refresh-has-burn = { $pokemon } hat Verbrennungen
refresh-has-sleep = { $pokemon } schläft
refresh-has-paralysis = { $pokemon } ist paralysiert
refresh-has-poison = { $pokemon } ist vergiftet
refresh-has-freeze = { $pokemon } ist eingefroren
refresh-cleaned = { $count ->
    [0] alles sauber
   *[other] sauber, noch { $count }
}
refresh-cured = { $pokemon } ist geheilt
# Where another Pokémon is chosen, one that is dirty or ill, which a picture of a soiled
# Pokémon shows beside its name.
refresh-needs-care = { $pokemon } braucht Pflege

## The Festival Plaza

plaza-facility = { $kind } { $name }
plaza-staff = { $person } bei { $about }
plaza-guest = { $person } mit { $about }

## Touch mode

touch-list-up = nach oben blättern
touch-list-down = nach unten blättern

## The Ride Pager

ride-register = { $ride } registrieren

## The Rotom Dex

rotom-eyes = Augen von { $rotom }
rotom-flashing = Die Augen von { $rotom } blinken
rotom-sad = { $rotom } sieht traurig aus

## The Roller, in Sophocles's trial in the Ultra games

# The panel in the middle, the others said by the compass.
roller-middle = Mitte
# The panels the Charjabug are on: "Charjabug west, east and south".
roller-charjabug = { $charjabug } { $panels }
# Panels and the way the Charjabug on them face, or the outline on an orange one.
roller-facing = { $panels } mit Blick nach { $way }
# The panels that glow orange, to be filled, and where none does.
roller-orange = Orange Felder { $panels }
roller-no-orange = Keine orangen Felder
# What a button does, as the arrows on the panels show while they turn.
roller-buttons = Jeder Knopf dreht die vier Felder an seiner Ecke gegen den Uhrzeigersinn
roller-press = Drücke { $buttons }

x-menu-new = neu
x-menu-requests = offene Anfragen
x-menu-waiting = etwas wartet
x-menu-other-page = { $mark } auf der anderen Seite

# Team Rocket's Castle in the Ultra games: the order a memory room's tiles light in, and a Meowth
# statue with the way it looks.
castle-order = Reihenfolge { $tiles }
castle-red = Rot
castle-blue = Blau
castle-green = Grün
castle-yellow = Gelb
statue-looks = { $person } mit Blick nach { $about }
statue-ways = { $way }, dreht sich nach { $other }
# With puzzle_aid on, what to go to next in a room of the statues, and a room to start over.
step-next = nächster Schritt, { $person }
statue-next = nächster Schritt, { $person } mit Blick nach { $about }
statue-over = nächster Schritt, von vorn beginnen, vor { $person } mit Blick nach { $about } treten
