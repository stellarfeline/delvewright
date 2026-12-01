#> The Gallery: a credited kill of wave `wave/muster` pays its `on_kill` once (spec-0074)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_w_muster
kill @e[tag=dw_wave_muster]
scoreboard players set #kf_w_muster dw.sys 0
scoreboard players set @a[tag=dw_t_kp_w_muster,limit=1] dw.s_tokens 0
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
execute as @e[tag=dw_wave_muster,nbt=!{Health:0.0f},limit=1] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_muster,limit=1]
assert score #kf_w_muster dw.sys matches 1
assert score @a[tag=dw_t_kp_w_muster,limit=1] dw.s_tokens matches 1
execute as @a[tag=dw_t_kp_w_muster,limit=1] run function gallery:on_kill_w_muster
assert score #kf_w_muster dw.sys matches 2
kill @e[tag=dw_wave_muster]
scoreboard players set #kf_w_muster dw.sys 0
scoreboard players set @a[tag=dw_t_kp_w_muster,limit=1] dw.s_tokens 0
scoreboard players set #muster dw.wave 3
tag @a[tag=dw_t_kp_w_muster,limit=1] remove dw_t_kp_w_muster
