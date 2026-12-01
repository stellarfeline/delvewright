#> The Gallery: wave `wave/muster` comes back after a rest and pays `every-kill` (spec-0074 §4)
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
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
execute as @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_muster,limit=1]
function gallery:bonfire_rest_0
execute store result score #kpa_w_muster dw.sys if entity @e[tag=dw_wave_muster,nbt=!{Health:0.0f}]
assert score #kpa_w_muster dw.sys matches 3
execute as @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_muster,limit=1]
assert score #kf_w_muster dw.sys matches 6
kill @e[tag=dw_wave_muster]
scoreboard players set #kf_w_muster dw.sys 0
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
scoreboard players set #muster dw.wave 3
tag @a[tag=dw_t_kp_w_muster,limit=1] remove dw_t_kp_w_muster
