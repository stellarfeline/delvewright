#> The Gallery: the kill reward for wave `wave/lane` decrements its OWN countdown and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kr_lane
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
assert score #lane dw.wave matches 2
execute as @a[tag=dw_t_kr_lane,limit=1] run advancement grant @s only gallery:k_lane
assert score #lane dw.wave matches 1
execute as @a[tag=dw_t_kr_lane,limit=1] if entity @s[advancements={gallery:k_lane=false}] run scoreboard players set #kr_lane dw.sys 1
assert score #kr_lane dw.sys matches 1
scoreboard players set #lane dw.wave 2
execute as @a[tag=dw_t_kr_lane,limit=1] run function gallery:k_reward_lane
assert score #lane dw.wave matches 1
kill @e[tag=dw_wave_lane]
scoreboard players set #lane dw.wave 2
