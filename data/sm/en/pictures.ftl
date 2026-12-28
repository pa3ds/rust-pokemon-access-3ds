### What pa3ds calls Sun's buttons that are pictures alone, which the game never names, by the
### name of the button's pane: `button-Btn_Fight`. A pane numbered as one of a row, `Btn_Pokemon_00`,
### is looked for by its whole name and then without its number, `button-Btn_Pokemon`. A pane with
### no entry is said in words made from its name, `Btn_Fight` "fight" (spike 124), and the log
### says so. A picture given one image or another goes by the image's file name,
### `texture-Battle_Kouka_00`.

# The battle's command menu (spike 124).
button-Btn_Fight = fight
button-Btn_Pokemon = pokémon
button-Btn_Bag = bag
button-Btn_Run = run

# The fight menu's button that turns the moves into Z-Moves. Its picture has the game's word
# drawn in it, "Z-POWER" in English (sun_battle_and_z_moves): each language's is that word as
# system text 1's line 133 writes it. Its pane is named in Japanese, and was said "zenryoku".
button-Btn_Zenryoku = Z-Power

# The button beside it that Mega Evolves the Pokémon. Its picture has its words drawn in it, and
# each language's here are those drawn in its own copy, `Battle_Megashinka_g.bflim` in archive
# a/0/6/7 of Sun's ROM.
button-Btn_Mega = Mega Evolution
# The button there for Ultra Burst, its words drawn the same way: `Grpfont_battleButtonUB_00.bflim`
# in archive a/0/6/7 of Ultra Sun's ROM.
button-Btn_UB = Ultra Burst

# How well a move works on the Pokémon facing the player's, a tag on the move's button once
# that Pokémon has been met. The words are drawn in the pictures, and each language's here are
# those drawn in its own copy of them, in archive a/0/6/7 of Sun's ROM.
texture-Battle_Kouka_00 = Super effective
texture-Battle_Kouka_01 = Not very effective
texture-Battle_Kouka_02 = No effect
texture-Battle_Kouka_03 = Effective

# The Trainer Passport's photo choice: eight Parts panes, Hero_00 to Hero_03 the top row (the boy)
# and Hero_04 to Hero_07 the bottom (the girl), each left to right (sun_1.ctm, 2026-09-30). Said in
# place of the pane's own name ("Hero_00" was "hero").
button-Hero_00 = Boy, fair skin, blond hair, blue eyes, black cap with a white logo, white T-shirt
button-Hero_01 = Boy, light skin, dark navy hair, grey eyes, black cap with a white logo, white T-shirt
button-Hero_02 = Boy, tan skin, brown hair, brown eyes, black cap with a white logo, white T-shirt
button-Hero_03 = Boy, dark skin, blue-grey hair, brown eyes, black cap with a white logo, white T-shirt
button-Hero_04 = Girl, fair skin, blond hair, blue eyes, red beanie with a white patterned band, yellow top
button-Hero_05 = Girl, light skin, black hair, grey eyes, red beanie with a white patterned band, yellow top
button-Hero_06 = Girl, tan skin, dark brown hair, brown eyes, red beanie with a white patterned band, yellow top
button-Hero_07 = Girl, dark skin, black hair, brown eyes, red beanie with a white patterned band, yellow top

# Buttons touch mode offers that are pictures, by the class of their view and their pane, or by the
# pane alone where every view has the same (spike 360). The Festival Plaza's bottom row: its lists of
# friends, VIPs and guests, the player's own profile, and connecting to the Internet.
button-JoinFestaSubScreenMainLowerView-ModeTub_00 = player lists
button-JoinFestaSubScreenMainLowerView-ModeTub_01 = your profile
button-JoinFestaSubScreenMainLowerView-ModeTub_04 = Internet connection

# The arrows beside the title of the Plaza's player lists.
button-JoinFestaPlayerListSelectLowerViewBase-Parts_04 = previous list
button-JoinFestaPlayerListSelectLowerViewBase-Parts_03 = next list

# An "i", which says what the screen is for.
button-InfoButton = help

# Poké Pelago's arrows to the isles either side.
button-LowerUIDraw-PageCursor_L = previous isle
button-LowerUIDraw-PageCursor_R = next isle

# An arrow on any other screen that turns a page or a choice.
button-PageCursor_L = previous
button-PageCursor_R = next

# The arrows of the pages that tell of a screen the first time it is opened, or from its help.
button-InfoWindowBookType-Cursor_L = previous page
button-InfoWindowBookType-Cursor_R = next page

# The X menu's arrows, which turn its page.
button-MenuDraw-Cursor_L = previous page
button-MenuDraw-Cursor_R = next page

# Pokémon Refresh: its tray of beans, and the Poké Ball that picks another Pokémon.
button-KawaigariUIManager-MameButton = Poké Beans
button-KawaigariUIManager-PokeSelectButton = change Pokémon
