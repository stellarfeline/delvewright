#> The Gallery: a credited kill of wave `wave/lane` pays its `on_kill` once (spec-0074)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_w_lane
kill @e[tag=dw_wave_lane]
scoreboard players set #kf_w_lane dw.sys 0
scoreboard players set #party dw.s_bounty 0
function gallery:spawn_lane
execute as @e[tag=dw_wave_lane,nbt=!{Health:0.0f},limit=1] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_lane,limit=1]
assert score #kf_w_lane dw.sys matches 1
assert score #party dw.s_bounty matches 1
execute as @a[tag=dw_t_kp_w_lane,limit=1] run function gallery:on_kill_w_lane
assert score #kf_w_lane dw.sys matches 2
kill @e[tag=dw_wave_lane]
scoreboard players set #kf_w_lane dw.sys 0
scoreboard players set #party dw.s_bounty 0
scoreboard players set #lane dw.wave 2
tag @a[tag=dw_t_kp_w_lane,limit=1] remove dw_t_kp_w_lane
