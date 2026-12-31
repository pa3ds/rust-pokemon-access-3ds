### What pa3ds says in words of its own that only Sun, Moon and the Ultra games have reason
### to (`data/sm/en/words.ftl` says each message's use).

## The field

dex-caught = { $count ->
    [one] { $count } capturado
   *[other] { $count } capturados
}
dex-seen = { $count ->
    [one] { $count } visto
   *[other] { $count } vistos
}
kind-PC = PC
kind-photo-spot = punto de fotos
kind-fishing-spot = punto de pesca
kind-spray = salpicaduras
kind-shaking-bush = arbusto que se agita
kind-platform = plataforma

kind-bed = cama
kind-vending-machine = máquina expendedora

## The summary

move-category-status = Estado
move-category-physical = Físico
move-category-special = Especial

## A boutique's clothes, and a fitting room's

# The categories its tabs turn between, drawn as pictures alone: the first eight lines of Ultra
# Sun's file of the clothes' names, which no screen shows and Sun's ROM has in Japanese in every
# language. Tops, bottoms, socks, shoes, bags, hats, eyewear, hair accessories.
clothes-0 = Parte superior
clothes-1 = Parte inferior
clothes-2 = Calcetines
clothes-3 = Calzado
clothes-4 = Bolsas
clothes-5 = Sombreros
clothes-6 = Gafas
clothes-7 = Accesorios para el pelo

# Beside the item being worn, which a tick alone marks on its row. X's and Y's fitting rooms write
# "Wearing" there.
clothes-worn = Puesto

## The PC Box

# The Box's three tabs, as X turns them: pictures alone, which the game's help describes and never
# names, "The second mode is to organize Pokémon's held items." (system text 10, lines 217 to 219).
# The words are the help's own in this language.
box-tab-boxes = cajas
box-tab-items = objetos equipados
box-tab-teams = Equipos de Combate
# A slot of the Battle Team on the Box's right, where the party is on the other tabs.
box-team-slot = Puesto { $number } del equipo
box-group-slot = Puesto { $number } del grupo
# A box with no room left, in the view of every box.
box-full = { $box }, llena

## The Poké Finder

finder-pokemon = { $pokemon } { $where }
finder-crosshair = en el punto de mira
finder-gone = { $pokemon } fuera de la vista
finder-facing-level = rumbo { $bearing }
finder-facing-up = rumbo { $bearing } { $degrees } hacia arriba
finder-facing-down = rumbo { $bearing } { $degrees } hacia abajo
finder-compass-level = mirando al { $way }
finder-compass-up = mirando al { $way } hacia arriba
finder-compass-down = mirando al { $way } hacia abajo
finder-toward-level = al { $way }
finder-toward-up = al { $way } arriba
finder-toward-down = al { $way } abajo
finder-left = { $degrees } a la izquierda
finder-right = { $degrees } a la derecha
finder-up = { $degrees } arriba
finder-down = { $degrees } abajo
finder-ahead = justo delante
finder-none = ningún Pokémon
finder-aim-off = pitidos desactivados

## Mantine Surf

surf-flat = en aguas tranquilas
surf-low = en la parte baja de la ola
surf-middle = a media ola
surf-high = en la parte alta de la ola
surf-air = en el aire
surf-climbing = subiendo
surf-descending = bajando
surf-straight = recto
surf-place = { $where } { $way } velocidad { $percent }
surf-speed = velocidad { $percent }
surf-lip = cresta
surf-trough = valle
surf-spin = gira
surf-land = ameriza
surf-wave-low = olas bajas
surf-wave-rising = las olas crecen
surf-wave-high = olas altas
surf-wave-falling = las olas bajan
surf-ahead = { $seconds ->
    [one] { $what } a { $seconds } segundo { $where }
   *[other] { $what } a { $seconds } segundos { $where }
}
surf-clear = nada delante
surf-in-the-way = { $what } delante
surf-reef = arrecife
surf-score = { $score } puntos récord { $best }
surf-progress = { $percent } por ciento del recorrido
surf-crash = caída en { $move }
surf-fell = caída
surf-spin-up = mortal hacia atrás
surf-spin-down = mortal hacia delante
surf-spin-left = giro a la izquierda
surf-spin-right = giro a la derecha
surf-landing = bonificación por amerizaje
surf-move = acrobacia

## Poké Pelago

pelago-bean-plain = Pokéhaba Lisa
pelago-bean-patterned = Pokéhaba Decorada
pelago-bean-rainbow = Pokéhaba Irisada
pelago-beans-plain = Pokéhabas Lisas
pelago-beans-patterned = Pokéhabas Decoradas
pelago-beans-rainbow = Pokéhabas Irisadas
# A number beside one of those kinds' picture, and one beside a Poké Ball's: "Plain Beans 133",
# "Pokémon 40".
pelago-beans = { $beans } { $count }
pelago-pokemon = Pokémon { $count }
# The beans put in an isle's crate, said last of what C says of the isle: "Poké Bean Crate: 20".
pelago-crate = { $crate }: { $count }
pelago-more-beans = { $count } { $beans } más
pelago-fewer-beans = { $count } { $beans } menos
pelago-more = { $count } más
pelago-fewer = { $count } menos
pelago-beanstalk = árbol de Pokéhabas
pelago-bottle = Frasco de Pokéhabas
pelago-ripe = { $berry } por cosechar
pelago-take-out = quitar { $berry }

## Pokémon Refresh

refresh-beans = { $beans } { $colour } { $count }
refresh-red = roja
refresh-blue = azul
refresh-sky = celeste
refresh-green = verde
refresh-yellow = amarilla
refresh-purple = morada
refresh-orange = naranja
refresh-beans-left = desplazar a la izquierda
refresh-beans-right = desplazar a la derecha
refresh-put-back = devolver
refresh-on = { $what }, { $part }
refresh-hair = enredo
refresh-mud = barro
refresh-dust = polvo
refresh-water = agua
refresh-burn = quemadura
refresh-sleep = sueño
refresh-paralysis = parálisis
refresh-poison = veneno
refresh-freeze = congelado
refresh-has-hair = { $count ->
    [one] { $pokemon } tiene un enredo
   *[other] { $pokemon } tiene { $count } enredos
}
refresh-has-mud = { $count ->
    [one] { $pokemon } tiene una mancha de barro
   *[other] { $pokemon } tiene { $count } manchas de barro
}
refresh-has-dust = { $count ->
    [one] { $pokemon } tiene una mancha de polvo
   *[other] { $pokemon } tiene { $count } manchas de polvo
}
refresh-has-water = { $count ->
    [one] { $pokemon } tiene una gota de agua encima
   *[other] { $pokemon } tiene { $count } gotas de agua encima
}
refresh-has-burn = { $pokemon } tiene quemaduras
refresh-has-sleep = { $pokemon } está durmiendo
refresh-has-paralysis = { $pokemon } sufre parálisis
refresh-has-poison = { $pokemon } sufre envenenamiento
refresh-has-freeze = { $pokemon } sufre congelación
refresh-cleaned = { $count ->
    [0] todo limpio
   *[other] limpio, quedan { $count }
}
refresh-cured = { $pokemon } se ha curado
# Where another Pokémon is chosen, one that is dirty or ill, which a picture of a soiled
# Pokémon shows beside its name.
refresh-needs-care = { $pokemon } necesita cuidados

## The Festival Plaza

plaza-facility = { $kind } { $name }
plaza-staff = { $person } a cargo de { $about }
plaza-guest = { $person } con { $about }

## Touch mode

touch-list-up = desplazar arriba
touch-list-down = desplazar abajo

## The Ride Pager

ride-register = registrar { $ride }

## The Rotom Dex

rotom-eyes = ojos de { $rotom }
rotom-flashing = Los ojos de { $rotom } parpadean
rotom-sad = { $rotom } parece triste

## The Roller, in Sophocles's trial in the Ultra games

# The panel in the middle, the others said by the compass.
roller-middle = centro
# The panels the Charjabug are on: "Charjabug west, east and south".
roller-charjabug = { $charjabug } { $panels }
# Panels and the way the Charjabug on them face, or the outline on an orange one.
roller-facing = { $panels } mirando al { $way }
# The panels that glow orange, to be filled, and where none does.
roller-orange = Paneles naranjas { $panels }
roller-no-orange = Ningún panel naranja
# What a button does, as the arrows on the panels show while they turn.
roller-buttons = Cada botón gira los cuatro paneles de su esquina en sentido antihorario
roller-press = Pulsa { $buttons }

x-menu-new = nuevo
x-menu-requests = peticiones pendientes
x-menu-waiting = algo pendiente
x-menu-other-page = { $mark } en la otra página

# Team Rocket's Castle in the Ultra games: the order a memory room's tiles light in, and a Meowth
# statue with the way it looks.
castle-order = Luces { $tiles }
castle-red = rojo
castle-blue = azul
castle-green = verde
castle-yellow = amarillo
statue-looks = { $person } mirando al { $about }
statue-ways = { $way }, gira al { $other }
# With puzzle_aid on, what to go to next in a room of the statues, and a room to start over.
step-next = siguiente paso, { $person }
statue-next = siguiente paso, { $person } mirando al { $about }
statue-over = siguiente paso, vuelve a empezar, pasa por delante de { $person } mirando al { $about }
