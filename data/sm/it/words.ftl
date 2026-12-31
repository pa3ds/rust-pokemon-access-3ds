### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason
### to (`data/sm/en/words.ftl` says each message's use).

## The field

dex-caught = { $count ->
    [one] { $count } catturato
   *[other] { $count } catturati
}
dex-seen = { $count ->
    [one] { $count } visto
   *[other] { $count } visti
}
kind-PC = PC
kind-photo-spot = punto foto
kind-fishing-spot = punto di pesca
kind-spray = spruzzi
kind-shaking-bush = cespuglio che si muove
kind-platform = piattaforma

kind-bed = letto
kind-vending-machine = distributore

## The summary

move-category-status = Stato
move-category-physical = Fisico
move-category-special = Speciale

## A boutique's clothes, and a fitting room's

# The categories its tabs turn between, drawn as pictures alone: the first eight lines of Ultra
# Sun's file of the clothes' names, which no screen shows and Sun's ROM has in Japanese in every
# language. Tops, bottoms, socks, shoes, bags, hats, eyewear, hair accessories.
clothes-0 = Parte superiore
clothes-1 = Parte inferiore
clothes-2 = Calze
clothes-3 = Scarpe
clothes-4 = Borse
clothes-5 = Cappelli
clothes-6 = Occhiali
clothes-7 = Accessori per i capelli

# Beside the item being worn, which a tick alone marks on its row. X's and Y's fitting rooms write
# "Wearing" there.
clothes-worn = Indossato

## The PC Box

# The Box's three tabs, as X turns them: pictures alone, which the game's help describes and never
# names, "The second mode is to organize Pokémon's held items." (system text 10, lines 217 to 219).
# The words are the help's own in this language.
box-tab-boxes = Box
box-tab-items = strumenti tenuti
box-tab-teams = Squadre Lotta
# A slot of the Battle Team on the Box's right, where the party is on the other tabs.
box-team-slot = Posto { $number } della Squadra Lotta
box-group-slot = Posto { $number } del gruppo
# A box with no room left, in the view of every box.
box-full = { $box }, pieno

## The Poké Finder

finder-pokemon = { $pokemon } { $where }
finder-crosshair = nel mirino
finder-gone = { $pokemon } fuori campo
finder-facing-level = direzione { $bearing }
finder-facing-up = direzione { $bearing } { $degrees } in alto
finder-facing-down = direzione { $bearing } { $degrees } in basso
finder-compass-level = verso { $way }
finder-compass-up = verso { $way } in alto
finder-compass-down = verso { $way } in basso
finder-toward-level = verso { $way }
finder-toward-up = verso { $way } in alto
finder-toward-down = verso { $way } in basso
finder-left = { $degrees } a sinistra
finder-right = { $degrees } a destra
finder-up = { $degrees } in alto
finder-down = { $degrees } in basso
finder-ahead = dritto davanti
finder-none = nessun Pokémon
finder-aim-off = bip disattivati

## Mantine Surf

surf-flat = in acqua piatta
surf-low = in basso sull’onda
surf-middle = a metà dell’onda
surf-high = in alto sull’onda
surf-air = in aria
surf-climbing = in salita
surf-descending = in discesa
surf-straight = dritto
surf-place = { $where } { $way } velocità { $percent }
surf-speed = velocità { $percent }
surf-lip = cresta
surf-trough = base
surf-spin = ruota
surf-land = atterra
surf-wave-low = onde basse
surf-wave-rising = le onde crescono
surf-wave-high = onde alte
surf-wave-falling = le onde calano
surf-ahead = { $seconds ->
    [one] { $what } tra { $seconds } secondo { $where }
   *[other] { $what } tra { $seconds } secondi { $where }
}
surf-clear = niente davanti
surf-in-the-way = { $what } davanti
surf-reef = scogliera
surf-score = { $score } punti record { $best }
surf-progress = { $percent } per cento del percorso
surf-crash = caduta durante { $move }
surf-fell = caduta
surf-spin-up = salto all'indietro
surf-spin-down = salto in avanti
surf-spin-left = rotazione a sinistra
surf-spin-right = rotazione a destra
surf-landing = bonus atterraggio
surf-move = manovra

## Poké Pelago

pelago-bean-plain = Pokégiolo comune
pelago-bean-patterned = Pokégiolo chic
pelago-bean-rainbow = Pokégiolo iride
pelago-beans-plain = Pokégioli comuni
pelago-beans-patterned = Pokégioli chic
pelago-beans-rainbow = Pokégioli iride
# A number beside one of those kinds' picture, and one beside a Poké Ball's: "Plain Beans 133",
# "Pokémon 40".
pelago-beans = { $beans } { $count }
pelago-pokemon = Pokémon { $count }
# The beans put in an isle's crate, said last of what C says of the isle: "Poké Bean Crate: 20".
pelago-crate = { $crate }: { $count }
pelago-more-beans = { $count } { $beans } in più
pelago-fewer-beans = { $count } { $beans } in meno
pelago-more = { $count } in più
pelago-fewer = { $count } in meno
pelago-beanstalk = pianta di Pokégioli
pelago-bottle = Bottiglia di Pokégioli
pelago-ripe = { $berry } da raccogliere
pelago-take-out = togli { $berry }

## Pokémon Refresh

refresh-beans = { $beans } { $colour } { $count }
refresh-red = rossi
refresh-blue = blu
refresh-sky = azzurri
refresh-green = verdi
refresh-yellow = gialli
refresh-purple = viola
refresh-orange = arancioni
refresh-beans-left = scorri a sinistra
refresh-beans-right = scorri a destra
refresh-put-back = rimetti a posto
refresh-on = { $what }, { $part }
refresh-hair = nodo
refresh-mud = fango
refresh-dust = polvere
refresh-water = acqua
refresh-burn = scottatura
refresh-sleep = sonno
refresh-paralysis = paralisi
refresh-poison = veleno
refresh-freeze = congelato
refresh-has-hair = { $count ->
    [one] { $pokemon } ha un nodo
   *[other] { $pokemon } ha { $count } nodi
}
refresh-has-mud = { $count ->
    [one] { $pokemon } ha una macchia di fango
   *[other] { $pokemon } ha { $count } macchie di fango
}
refresh-has-dust = { $count ->
    [one] { $pokemon } ha una macchia di polvere
   *[other] { $pokemon } ha { $count } macchie di polvere
}
refresh-has-water = { $count ->
    [one] { $pokemon } ha una goccia d'acqua addosso
   *[other] { $pokemon } ha { $count } gocce d'acqua addosso
}
refresh-has-burn = { $pokemon } è scottato
refresh-has-sleep = { $pokemon } dorme
refresh-has-paralysis = { $pokemon } è paralizzato
refresh-has-poison = { $pokemon } è avvelenato
refresh-has-freeze = { $pokemon } è congelato
refresh-cleaned = { $count ->
    [0] tutto pulito
   *[other] pulito, ne restano { $count }
}
refresh-cured = { $pokemon } è guarito
# Where another Pokémon is chosen, one that is dirty or ill, which a picture of a soiled
# Pokémon shows beside its name.
refresh-needs-care = { $pokemon } ha bisogno di cure

## The Festival Plaza

plaza-facility = { $kind } { $name }
plaza-staff = { $person } che gestisce { $about }
plaza-guest = { $person } con { $about }

## Touch mode

touch-list-up = scorri in su
touch-list-down = scorri in giù

## The Ride Pager

ride-register = registra { $ride }

## The Rotom Dex

rotom-eyes = occhi di { $rotom }
rotom-flashing = Gli occhi di { $rotom } lampeggiano
rotom-sad = { $rotom } sembra triste

## The Roller, in Sophocles's trial in the Ultra games

# The panel in the middle, the others said by the compass.
roller-middle = centro
# The panels the Charjabug are on: "Charjabug west, east and south".
roller-charjabug = { $charjabug } { $panels }
# Panels and the way the Charjabug on them face, or the outline on an orange one.
roller-facing = { $panels } verso { $way }
# The panels that glow orange, to be filled, and where none does.
roller-orange = Pannelli arancioni { $panels }
roller-no-orange = Nessun pannello arancione
# What a button does, as the arrows on the panels show while they turn.
roller-buttons = Ogni pulsante ruota i quattro pannelli del suo angolo in senso antiorario
roller-press = Premi { $buttons }

x-menu-new = nuovo
x-menu-requests = richieste in sospeso
x-menu-waiting = qualcosa in attesa
x-menu-other-page = { $mark } nell'altra pagina

# Team Rocket's Castle in the Ultra games: the order a memory room's tiles light in, and a Meowth
# statue with the way it looks.
castle-order = Luci { $tiles }
castle-red = rosso
castle-blue = blu
castle-green = verde
castle-yellow = giallo
statue-looks = { $person } verso { $about }
statue-ways = { $way }, si gira verso { $other }
# With puzzle_aid on, what to go to next in a room of the statues, and a room to start over.
step-next = prossimo passo, { $person }
statue-next = prossimo passo, { $person } verso { $about }
statue-over = prossimo passo, ricomincia, passa davanti a { $person } verso { $about }
