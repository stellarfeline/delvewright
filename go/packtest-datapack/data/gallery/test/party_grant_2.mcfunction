#> The Gallery: grant 2 (`minecraft:potion` × 1) is owed to a member who arrives after it was issued (spec-0141)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
function gallery:grant_2
dummy dwpg2p1 spawn
clear @a[name=dwpg2p1,limit=1] minecraft:potion
scoreboard players operation @a[name=dwpg2p1,limit=1] dw.gr.0 = #all dw.gr.0
scoreboard players operation @a[name=dwpg2p1,limit=1] dw.gr.1 = #all dw.gr.1
scoreboard players operation @a[name=dwpg2p1,limit=1] dw.gr.2 = #all dw.gr.2
scoreboard players operation @a[name=dwpg2p1,limit=1] dw.gr.3 = #all dw.gr.3
scoreboard players remove @a[name=dwpg2p1,limit=1] dw.gr.2 1
execute as @a[name=dwpg2p1,limit=1] run function gallery:grant_owed
execute store result score #pg_2_a dw.sys run clear @a[name=dwpg2p1,limit=1] minecraft:potion 0
assert score #pg_2_a dw.sys matches 1
execute store success score #pg_2_l dw.sys if score @a[name=dwpg2p1,limit=1] dw.gr.2 = #all dw.gr.2
assert score #pg_2_l dw.sys matches 1
execute as @a[name=dwpg2p1,limit=1] run function gallery:grant_owed
execute store result score #pg_2_b dw.sys run clear @a[name=dwpg2p1,limit=1] minecraft:potion 0
assert score #pg_2_b dw.sys matches 1
clear @a[name=dwpg2p1,limit=1]
dummy dwpg2p1 leave
# hands over through gallery:grant_owed_2
