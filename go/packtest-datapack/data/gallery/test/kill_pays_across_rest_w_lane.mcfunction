#> The Gallery: wave `wave/lane` comes back after a rest and pays `first-kill` (spec-0074 §4)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_w_lane
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
kill @e[tag=dw_wave_lane]
scoreboard players set #kf_w_lane dw.sys 0
function gallery:spawn_lane
execute as @e[tag=dw_wave_lane,nbt=!{Health:0.0f},limit=1] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_lane,limit=1]
function gallery:bonfire_rest_0
execute store result score #kpa_w_lane dw.sys if entity @e[tag=dw_wave_lane,nbt=!{Health:0.0f}]
assert score #kpa_w_lane dw.sys matches 2
execute as @e[tag=dw_wave_lane,nbt=!{Health:0.0f}] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_lane,limit=1]
assert score #kf_w_lane dw.sys matches 2
kill @e[tag=dw_wave_lane]
scoreboard players set #kf_w_lane dw.sys 0
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_actor_hall_moth]
kill @e[tag=dw_actor_rafter_spider]
kill @e[tag=dw_actor_the_sleeper]
scoreboard players set #lane dw.wave 2
tag @a[tag=dw_t_kp_w_lane,limit=1] remove dw_t_kp_w_lane
