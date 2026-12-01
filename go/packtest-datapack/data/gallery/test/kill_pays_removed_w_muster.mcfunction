#> The Gallery: no removal the compiler performs on wave `wave/muster` pays its `on_kill` (spec-0074 §3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_w_muster
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
kill @e[tag=dw_wave_muster]
scoreboard players set #kf_w_muster dw.sys 0
kill @e[tag=dw_wave_muster]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
execute store result score #kpr_w_muster dw.sys if entity @e[tag=dw_wave_muster,nbt=!{Health:0.0f}]
assert score #kpr_w_muster dw.sys matches 1..
tag @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] add dw_kpr_w_muster
execute at @a[tag=dw_t_kp_w_muster,limit=1] run tp @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] ~ ~ ~
function gallery:bonfire_rest_0
execute at @a[tag=dw_t_kp_w_muster,limit=1] positioned ~ -128 ~ store result score #kpu_w_muster dw.sys if entity @e[tag=dw_unseen,distance=..1,nbt=!{Health:0.0f}]
assert score #kpu_w_muster dw.sys matches 1..
execute at @a[tag=dw_t_kp_w_muster,limit=1] positioned ~ -128 ~ run kill @e[tag=dw_unseen,distance=..1]
execute at @a[tag=dw_t_kp_w_muster,limit=1] positioned ~ -128 ~ store result score #kpu_w_muster dw.sys if entity @e[tag=dw_unseen,distance=..1,nbt=!{Health:0.0f}]
assert score #kpu_w_muster dw.sys matches 0
execute store result score #kpr_w_muster dw.sys if entity @e[tag=dw_kpr_w_muster,nbt=!{Health:0.0f}]
assert score #kpr_w_muster dw.sys matches 0
assert score #kf_w_muster dw.sys matches 0
kill @e[tag=dw_wave_muster]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
scoreboard players set #muster dw.wave 3
tag @a[tag=dw_t_kp_w_muster,limit=1] remove dw_t_kp_w_muster
