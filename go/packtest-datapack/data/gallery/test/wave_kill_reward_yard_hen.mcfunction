#> The Gallery: the kill reward for wave `wave/yard-hen` decrements its OWN countdown and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kr_yard_hen
kill @e[tag=dw_wave_yard_hen]
function gallery:spawn_yard_hen
assert score #yard_hen dw.wave matches 1
execute as @a[tag=dw_t_kr_yard_hen,limit=1] run advancement grant @s only gallery:k_yard_hen
assert score #yard_hen dw.wave matches 0
execute as @a[tag=dw_t_kr_yard_hen,limit=1] if entity @s[advancements={gallery:k_yard_hen=false}] run scoreboard players set #kr_yard_hen dw.sys 1
assert score #kr_yard_hen dw.sys matches 1
scoreboard players set #yard_hen dw.wave 1
execute as @a[tag=dw_t_kr_yard_hen,limit=1] run function gallery:k_reward_yard_hen
assert score #yard_hen dw.wave matches 0
kill @e[tag=dw_wave_yard_hen]
scoreboard players set #yard_hen dw.wave 1
