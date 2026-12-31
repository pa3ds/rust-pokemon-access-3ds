### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason
### to (`data/sm/en/words.ftl` says each message's use).

## The field

dex-caught = { $count ->
    [one] { $count } capturé
   *[other] { $count } capturés
}
dex-seen = { $count ->
    [one] { $count } vu
   *[other] { $count } vus
}
kind-PC = PC
kind-photo-spot = point photo
kind-fishing-spot = coin de pêche
kind-spray = remous
kind-shaking-bush = buisson qui bouge
kind-platform = plateforme

kind-bed = lit
kind-vending-machine = distributeur

## The summary

move-category-status = Statut
move-category-physical = Physique
move-category-special = Spécial

## A boutique's clothes, and a fitting room's

# The categories its tabs turn between, drawn as pictures alone: the first eight lines of Ultra
# Sun's file of the clothes' names, which no screen shows and Sun's ROM has in Japanese in every
# language. Tops, bottoms, socks, shoes, bags, hats, eyewear, hair accessories.
# The eyewear is the shop's own word, "Aucune paire de lunettes disponible.", where that
# file has "Lentilles".
clothes-0 = Hauts
clothes-1 = Bas
clothes-2 = Chaussettes
clothes-3 = Chaussures
clothes-4 = Sacs
clothes-5 = Chapeaux
clothes-6 = Lunettes
clothes-7 = Accessoires pour cheveux

# Beside the item being worn, which a tick alone marks on its row. X's and Y's fitting rooms write
# "Wearing" there.
clothes-worn = Porté actuellement

## The PC Box

# The Box's three tabs, as X turns them: pictures alone, which the game's help describes and never
# names, "The second mode is to organize Pokémon's held items." (system text 10, lines 217 to 219).
# The words are the help's own in this language.
box-tab-boxes = Boîtes
box-tab-items = objets tenus
box-tab-teams = Équipes Combat
# A slot of the Battle Team on the Box's right, where the party is on the other tabs.
box-team-slot = Place { $number } de l’Équipe Combat
box-group-slot = Place { $number } du groupe
# A box with no room left, in the view of every box.
box-full = { $box }, pleine

## The Poké Finder

finder-pokemon = { $pokemon } { $where }
finder-crosshair = dans le viseur
finder-gone = { $pokemon } hors champ
finder-facing-level = cap { $bearing }
finder-facing-up = cap { $bearing } { $degrees } vers le haut
finder-facing-down = cap { $bearing } { $degrees } vers le bas
finder-compass-level = direction { $way }
finder-compass-up = direction { $way } vers le haut
finder-compass-down = direction { $way } vers le bas
finder-toward-level = direction { $way }
finder-toward-up = direction { $way } vers le haut
finder-toward-down = direction { $way } vers le bas
finder-left = { $degrees } à gauche
finder-right = { $degrees } à droite
finder-up = { $degrees } en haut
finder-down = { $degrees } en bas
finder-ahead = droit devant
finder-none = aucun Pokémon
finder-aim-off = bips désactivés

## Mantine Surf

surf-flat = en eau plate
surf-low = en bas de la vague
surf-middle = à mi-hauteur de la vague
surf-high = en haut de la vague
surf-air = en l’air
surf-climbing = en montée
surf-descending = en descente
surf-straight = tout droit
surf-place = { $where } { $way } vitesse { $percent }
surf-speed = vitesse { $percent }
surf-lip = crête
surf-trough = pied
surf-spin = vrille
surf-land = atterris
surf-wave-low = vagues basses
surf-wave-rising = les vagues montent
surf-wave-high = vagues hautes
surf-wave-falling = les vagues descendent
surf-ahead = { $seconds ->
    [one] { $what } dans { $seconds } seconde { $where }
   *[other] { $what } dans { $seconds } secondes { $where }
}
surf-clear = rien devant
surf-in-the-way = { $what } devant
surf-reef = récif
surf-score = { $score } points record { $best }
surf-progress = { $percent } pour cent du trajet
surf-crash = chute pendant { $move }
surf-fell = chute
surf-spin-up = salto arrière
surf-spin-down = salto avant
surf-spin-left = tonneau à gauche
surf-spin-right = tonneau à droite
surf-landing = bonus de réception
surf-move = figure

## Poké Pelago

pelago-bean-plain = Poké Fève Simple
pelago-bean-patterned = Poké Fève à Motif
pelago-bean-rainbow = Poké Fève Arc-en-ciel
pelago-beans-plain = Poké Fèves Simples
pelago-beans-patterned = Poké Fèves à Motif
pelago-beans-rainbow = Poké Fèves Arc-en-ciel
# A number beside one of those kinds' picture, and one beside a Poké Ball's: "Plain Beans 133",
# "Pokémon 40".
pelago-beans = { $beans } { $count }
pelago-pokemon = Pokémon { $count }
# The beans put in an isle's crate, said last of what C says of the isle: "Poké Bean Crate: 20".
pelago-crate = { $crate } : { $count }
pelago-more-beans = { $count } { $beans } de plus
pelago-fewer-beans = { $count } { $beans } de moins
pelago-more = { $count } de plus
pelago-fewer = { $count } de moins
pelago-beanstalk = arbre à Poké Fèves
pelago-bottle = Bouteille de Fèves
pelago-ripe = { $berry } à récolter
pelago-take-out = retirer { $berry }

## Pokémon Refresh

refresh-beans = { $beans } { $colour } { $count }
refresh-red = rouges
refresh-blue = bleues
refresh-sky = bleu clair
refresh-green = vertes
refresh-yellow = jaunes
refresh-purple = violettes
refresh-orange = orange
refresh-beans-left = défiler à gauche
refresh-beans-right = défiler à droite
refresh-put-back = remettre
refresh-on = { $what }, { $part }
refresh-hair = nœud
refresh-mud = boue
refresh-dust = poussière
refresh-water = eau
refresh-burn = brûlure
refresh-sleep = sommeil
refresh-paralysis = paralysie
refresh-poison = poison
refresh-freeze = gel
refresh-has-hair = { $count ->
    [one] { $pokemon } a un nœud
   *[other] { $pokemon } a { $count } nœuds
}
refresh-has-mud = { $count ->
    [one] { $pokemon } a une tache de boue
   *[other] { $pokemon } a { $count } taches de boue
}
refresh-has-dust = { $count ->
    [one] { $pokemon } a une tache de poussière
   *[other] { $pokemon } a { $count } taches de poussière
}
refresh-has-water = { $count ->
    [one] { $pokemon } a une goutte d'eau sur lui
   *[other] { $pokemon } a { $count } gouttes d'eau sur lui
}
refresh-has-burn = { $pokemon } est brûlé
refresh-has-sleep = { $pokemon } dort
refresh-has-paralysis = { $pokemon } est paralysé
refresh-has-poison = { $pokemon } est empoisonné
refresh-has-freeze = { $pokemon } est gelé
refresh-cleaned = { $count ->
    [0] tout est propre
   *[other] propre, reste { $count }
}
refresh-cured = { $pokemon } est guéri
# Where another Pokémon is chosen, one that is dirty or ill, which a picture of a soiled
# Pokémon shows beside its name.
refresh-needs-care = { $pokemon } a besoin de soins

## The Festival Plaza

plaza-facility = { $kind } { $name }
plaza-staff = { $person } tenant { $about }
plaza-guest = { $person } avec { $about }

## Touch mode

touch-list-up = défiler vers le haut
touch-list-down = défiler vers le bas

## The Ride Pager

ride-register = enregistrer { $ride }

## The Rotom Dex

rotom-eyes = yeux de { $rotom }
rotom-flashing = Les yeux de { $rotom } clignotent
rotom-sad = { $rotom } a l'air triste

## The Roller, in Sophocles's trial in the Ultra games

# The panel in the middle, the others said by the compass.
roller-middle = centre
# The panels the Charjabug are on: "Charjabug west, east and south".
roller-charjabug = { $charjabug } { $panels }
# Panels and the way the Charjabug on them face, or the outline on an orange one.
roller-facing = { $panels } face vers { $way }
# The panels that glow orange, to be filled, and where none does.
roller-orange = Plaques orange { $panels }
roller-no-orange = Aucune plaque orange
# What a button does, as the arrows on the panels show while they turn.
roller-buttons = Chaque bouton fait tourner les quatre plaques de son coin dans le sens antihoraire
roller-press = Appuie sur { $buttons }

x-menu-new = nouveau
x-menu-requests = demandes en attente
x-menu-waiting = quelque chose t'attend
x-menu-other-page = { $mark } sur l'autre page

# Team Rocket's Castle in the Ultra games: the order a memory room's tiles light in, and a Meowth
# statue with the way it looks.
castle-order = Lumières { $tiles }
castle-red = rouge
castle-blue = bleu
castle-green = vert
castle-yellow = jaune
statue-looks = { $person } face vers { $about }
statue-ways = { $way }, tourne vers { $other }
# With puzzle_aid on, what to go to next in a room of the statues, and a room to start over.
step-next = étape suivante, { $person }
statue-next = étape suivante, { $person } face vers { $about }
statue-over = étape suivante, recommencez, passez devant { $person } face vers { $about }
