#> The Gallery: the kill reward for wave `wave/loft-bat` decrements its OWN countdown and re-arms
# @environment gallery:solo/wave_kill_reward_loft_bat
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kr_loft_bat
kill @e[tag=dw_wave_loft_bat]
function gallery:spawn_loft_bat
assert score #loft_bat dw.wave matches 1
execute as @a[tag=dw_t_kr_loft_bat,limit=1] run advancement grant @s only gallery:k_loft_bat
assert score #loft_bat dw.wave matches 0
execute as @a[tag=dw_t_kr_loft_bat,limit=1] if entity @s[advancements={gallery:k_loft_bat=false}] run scoreboard players set #kr_loft_bat dw.sys 1
assert score #kr_loft_bat dw.sys matches 1
scoreboard players set #loft_bat dw.wave 1
execute as @a[tag=dw_t_kr_loft_bat,limit=1] run function gallery:k_reward_loft_bat
assert score #loft_bat dw.wave matches 0
kill @e[tag=dw_wave_loft_bat]
scoreboard players set #loft_bat dw.wave 1
