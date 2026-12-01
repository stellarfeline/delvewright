#> The Gallery: completing `obj/walk-the-culvert` carries every member of the party into `area/hall`, each onto a seat of their own, and a member who was away is carried once they are back
# @environment gallery:solo/party_cross_hall
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_pcx0
dummy dwpcx0p1 spawn
tag @a[tag=dw_t_pcx0,limit=1] add dw_t_pcx0m
tag @a[name=dwpcx0p1,limit=1] add dw_t_pcx0m
scoreboard players set @a[tag=dw_t_pcx0,limit=1] dw.classed 1
scoreboard players set @a[name=dwpcx0p1,limit=1] dw.classed 1
tp @a[tag=dw_t_pcx0,limit=1] 63.5 67 2.5
tp @a[name=dwpcx0p1,limit=1] -32.5 67 2.5
execute positioned 15.5 67 2.5 store result score #pcx_0_near dw.sys if entity @a[tag=dw_t_pcx0m,distance=..8]
assert score #pcx_0_near dw.sys matches 0
scoreboard players set #party dw.o_walk_the_culvert 0
execute as @a[tag=dw_t_pcx0,limit=1] run function gallery:complete_o_walk_the_culvert
scoreboard players set #pcx_0_on dw.sys 0
execute positioned 15.5 67.0 2.5 as @a[tag=dw_t_pcx0m,distance=..0.25] run scoreboard players add #pcx_0_on dw.sys 1
execute positioned 14.5 67.0 2.5 as @a[tag=dw_t_pcx0m,distance=..0.25] run scoreboard players add #pcx_0_on dw.sys 1
execute positioned 15.5 67.0 1.5 as @a[tag=dw_t_pcx0m,distance=..0.25] run scoreboard players add #pcx_0_on dw.sys 1
execute positioned 15.5 67.0 3.5 as @a[tag=dw_t_pcx0m,distance=..0.25] run scoreboard players add #pcx_0_on dw.sys 1
assert score #pcx_0_on dw.sys matches 2
dummy dwpcx0p2 spawn
scoreboard players set @a[name=dwpcx0p2,limit=1] dw.classed 1
tp @a[name=dwpcx0p2,limit=1] -32.5 67 2.5
execute as @a[name=dwpcx0p2,limit=1] run function gallery:cross_owed
execute positioned 15.5 67.0 2.5 store result score #pcx_0_late dw.sys if entity @a[name=dwpcx0p2,limit=1,distance=..0.25]
assert score #pcx_0_late dw.sys matches 1
dummy dwpcx0p2 leave
dummy dwpcx0p1 leave
