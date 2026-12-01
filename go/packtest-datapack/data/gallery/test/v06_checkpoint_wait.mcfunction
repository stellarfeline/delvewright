#> The Gallery: a death in a party with somebody in play waits, and the release seats the player on the checkpoint (spec-0077)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_cpwait
scoreboard players set #cp dw.sys 0
scoreboard players set @a[tag=dw_t_cpwait,limit=1] dw.death_ack 0
scoreboard players set @a[tag=dw_t_cpwait,limit=1] dw.deaths 1
tag @a[tag=dw_t_cpwait,limit=1] remove dw_wiped
tp @a[tag=dw_t_cpwait,limit=1] 15.5 67 2.5
scoreboard players set #present dw.sys 2
scoreboard players set #alive dw.sys 2
execute as @a[tag=dw_t_cpwait,limit=1] run function gallery:cp_respawn_check
execute store success score #w_cpwait dw.sys if entity @a[tag=dw_t_cpwait,limit=1,gamemode=spectator,tag=dw_cutscene,scores={dw.rwait=1}]
assert score #w_cpwait dw.sys matches 1
execute store result score #x_cpwait dw.sys run data get entity @a[tag=dw_t_cpwait,limit=1] Pos[0] 100
assert score #x_cpwait dw.sys matches 1550
execute as @a[tag=dw_t_cpwait,limit=1] run function gallery:rw_release
execute store success score #r_cpwait dw.sys if entity @a[tag=dw_t_cpwait,limit=1,gamemode=adventure,tag=!dw_cutscene]
assert score #r_cpwait dw.sys matches 1
execute store success score #c_cpwait dw.sys if score @a[tag=dw_t_cpwait,limit=1] dw.rwait matches 1..
assert score #c_cpwait dw.sys matches 0
execute store result score #xs_cpwait dw.sys run data get entity @a[tag=dw_t_cpwait,limit=1] Pos[0] 100
execute store result score #zs_cpwait dw.sys run data get entity @a[tag=dw_t_cpwait,limit=1] Pos[2] 100
assert score #xs_cpwait dw.sys matches 650
assert score #zs_cpwait dw.sys matches 850
