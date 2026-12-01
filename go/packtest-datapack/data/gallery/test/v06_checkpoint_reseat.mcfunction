#> The Gallery: an environmental death re-seats the player ON the checkpoint, once (spec-0012)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_cpseat
scoreboard players set #cp dw.sys 0
scoreboard players set @a[tag=dw_t_cpseat,limit=1] dw.death_ack 0
scoreboard players set @a[tag=dw_t_cpseat,limit=1] dw.deaths 1
tp @a[tag=dw_t_cpseat,limit=1] 15.5 67 2.5
scoreboard players set #present dw.sys 2
scoreboard players set #alive dw.sys 1
tag @a[tag=dw_t_cpseat,limit=1] remove dw_wiped
execute as @a[tag=dw_t_cpseat,limit=1] run function gallery:cp_respawn_check
execute store result score #x_cpseat dw.sys run data get entity @a[tag=dw_t_cpseat,limit=1] Pos[0] 100
execute store result score #y_cpseat dw.sys run data get entity @a[tag=dw_t_cpseat,limit=1] Pos[1] 100
execute store result score #z_cpseat dw.sys run data get entity @a[tag=dw_t_cpseat,limit=1] Pos[2] 100
assert score #x_cpseat dw.sys matches 650
assert score #y_cpseat dw.sys matches 6700
assert score #z_cpseat dw.sys matches 850
assert score @a[tag=dw_t_cpseat,limit=1] dw.death_ack matches 1
tp @a[tag=dw_t_cpseat,limit=1] 15.5 67 2.5
execute as @a[tag=dw_t_cpseat,limit=1] run function gallery:cp_respawn_check
execute store result score #x2_cpseat dw.sys run data get entity @a[tag=dw_t_cpseat,limit=1] Pos[0] 100
assert score #x2_cpseat dw.sys matches 1550
