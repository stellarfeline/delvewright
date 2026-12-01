#> The Gallery: a credited kill of actor `actor/hall-moth` pays its `on_kill` once (spec-0074)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_a_hall_moth
kill @e[tag=dw_actor_hall_moth]
scoreboard players set #kf_a_hall_moth dw.sys 0
scoreboard players set @a[tag=dw_t_kp_a_hall_moth,limit=1] dw.s_keepsake 0
function gallery:spawn_actor_hall_moth
function gallery:unleash_hall_moth
execute as @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f},limit=1] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_a_hall_moth,limit=1]
assert score #kf_a_hall_moth dw.sys matches 1
assert score @a[tag=dw_t_kp_a_hall_moth,limit=1] dw.s_keepsake matches 1
execute as @a[tag=dw_t_kp_a_hall_moth,limit=1] run function gallery:on_kill_a_hall_moth
assert score #kf_a_hall_moth dw.sys matches 2
kill @e[tag=dw_actor_hall_moth]
scoreboard players set #kf_a_hall_moth dw.sys 0
scoreboard players set @a[tag=dw_t_kp_a_hall_moth,limit=1] dw.s_keepsake 0
tag @a[tag=dw_t_kp_a_hall_moth,limit=1] remove dw_t_kp_a_hall_moth
