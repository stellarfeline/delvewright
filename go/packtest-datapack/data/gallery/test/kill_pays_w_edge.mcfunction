#> The Gallery: a credited kill of wave `wave/edge` pays its `on_kill` once (spec-0074)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_w_edge
kill @e[tag=dw_wave_edge]
scoreboard players set #kf_w_edge dw.sys 0
scoreboard players set @a[tag=dw_t_kp_w_edge,limit=1] dw.s_relics 0
function gallery:spawn_edge
execute as @e[tag=dw_wave_edge,nbt=!{Health:0.0f},limit=1] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_edge,limit=1]
assert score #kf_w_edge dw.sys matches 1
assert score @a[tag=dw_t_kp_w_edge,limit=1] dw.s_relics matches 1
execute as @a[tag=dw_t_kp_w_edge,limit=1] run function gallery:on_kill_w_edge
assert score #kf_w_edge dw.sys matches 2
kill @e[tag=dw_wave_edge]
scoreboard players set #kf_w_edge dw.sys 0
scoreboard players set @a[tag=dw_t_kp_w_edge,limit=1] dw.s_relics 0
scoreboard players set #edge dw.wave 1
tag @a[tag=dw_t_kp_w_edge,limit=1] remove dw_t_kp_w_edge
