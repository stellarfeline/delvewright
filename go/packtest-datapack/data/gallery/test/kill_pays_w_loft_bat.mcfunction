#> The Gallery: a credited kill of wave `wave/loft-bat` pays its `on_kill` once (spec-0074)
# @environment gallery:solo/kill_pays_w_loft_bat
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kp_w_loft_bat
kill @e[tag=dw_wave_loft_bat]
scoreboard players set #kf_w_loft_bat dw.sys 0
function gallery:spawn_loft_bat
execute as @e[tag=dw_wave_loft_bat,nbt=!{Health:0.0f},limit=1] run damage @s 1000 minecraft:player_attack by @a[tag=dw_t_kp_w_loft_bat,limit=1]
assert score #kf_w_loft_bat dw.sys matches 1
execute as @a[tag=dw_t_kp_w_loft_bat,limit=1] run function gallery:on_kill_w_loft_bat
assert score #kf_w_loft_bat dw.sys matches 2
kill @e[tag=dw_wave_loft_bat]
scoreboard players set #kf_w_loft_bat dw.sys 0
scoreboard players set #loft_bat dw.wave 1
tag @a[tag=dw_t_kp_w_loft_bat,limit=1] remove dw_t_kp_w_loft_bat
