#> The Gallery: `teleport_0a958fa3aab7ae41` carries every member of the party, wherever they stand, each onto a seat of their own
# @environment gallery:solo/party_teleport_0a958fa3aab7ae41
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_ptp0
dummy dwptp0p1 spawn
tag @a[tag=dw_t_ptp0,limit=1] add dw_t_ptp0m
tag @a[name=dwptp0p1,limit=1] add dw_t_ptp0m
scoreboard players set @a[tag=dw_t_ptp0,limit=1] dw.classed 1
scoreboard players set @a[name=dwptp0p1,limit=1] dw.classed 1
tp @a[tag=dw_t_ptp0,limit=1] 54.5 67 9.5
tp @a[name=dwptp0p1,limit=1] -41.5 67 9.5
execute positioned 6.5 67 9.5 store result score #ptp_0_near dw.sys if entity @a[tag=dw_t_ptp0m,distance=..8]
assert score #ptp_0_near dw.sys matches 0
function gallery:teleport_0a958fa3aab7ae41
scoreboard players set #ptp_0_on dw.sys 0
execute positioned 6.5 67.0 9.5 as @a[tag=dw_t_ptp0m,distance=..0.25] run scoreboard players add #ptp_0_on dw.sys 1
execute positioned 6.5 67.0 8.5 as @a[tag=dw_t_ptp0m,distance=..0.25] run scoreboard players add #ptp_0_on dw.sys 1
execute positioned 6.5 67.0 10.5 as @a[tag=dw_t_ptp0m,distance=..0.25] run scoreboard players add #ptp_0_on dw.sys 1
execute positioned 5.5 67.0 8.5 as @a[tag=dw_t_ptp0m,distance=..0.25] run scoreboard players add #ptp_0_on dw.sys 1
assert score #ptp_0_on dw.sys matches 2
dummy dwptp0p1 leave
