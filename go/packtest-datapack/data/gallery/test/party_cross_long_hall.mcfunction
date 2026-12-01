#> The Gallery: completing `obj/raise-the-seal` carries every member of the party into `area/long-hall`, each onto a seat of their own, and a member who was away is carried once they are back
# @environment gallery:solo/party_cross_long_hall
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_pcx1
dummy dwpcx1p1 spawn
tag @a[tag=dw_t_pcx1,limit=1] add dw_t_pcx1m
tag @a[name=dwpcx1p1,limit=1] add dw_t_pcx1m
scoreboard players set @a[tag=dw_t_pcx1,limit=1] dw.classed 1
scoreboard players set @a[name=dwpcx1p1,limit=1] dw.classed 1
tp @a[tag=dw_t_pcx1,limit=1] 565.5 65 4.5
tp @a[name=dwpcx1p1,limit=1] 469.5 65 4.5
execute positioned 517.5 65 4.5 store result score #pcx_1_near dw.sys if entity @a[tag=dw_t_pcx1m,distance=..8]
assert score #pcx_1_near dw.sys matches 0
scoreboard players set #party dw.o_raise_the_seal 0
execute as @a[tag=dw_t_pcx1,limit=1] run function gallery:complete_o_raise_the_seal
scoreboard players set #pcx_1_on dw.sys 0
execute positioned 517.5 65.0 4.5 as @a[tag=dw_t_pcx1m,distance=..0.25] run scoreboard players add #pcx_1_on dw.sys 1
execute positioned 516.5 65.0 4.5 as @a[tag=dw_t_pcx1m,distance=..0.25] run scoreboard players add #pcx_1_on dw.sys 1
execute positioned 517.5 65.0 3.5 as @a[tag=dw_t_pcx1m,distance=..0.25] run scoreboard players add #pcx_1_on dw.sys 1
execute positioned 517.5 65.0 5.5 as @a[tag=dw_t_pcx1m,distance=..0.25] run scoreboard players add #pcx_1_on dw.sys 1
assert score #pcx_1_on dw.sys matches 2
dummy dwpcx1p2 spawn
scoreboard players set @a[name=dwpcx1p2,limit=1] dw.classed 1
tp @a[name=dwpcx1p2,limit=1] 469.5 65 4.5
execute as @a[name=dwpcx1p2,limit=1] run function gallery:cross_owed
execute positioned 517.5 65.0 4.5 store result score #pcx_1_late dw.sys if entity @a[name=dwpcx1p2,limit=1,distance=..0.25]
assert score #pcx_1_late dw.sys matches 1
dummy dwpcx1p2 leave
dummy dwpcx1p1 leave
