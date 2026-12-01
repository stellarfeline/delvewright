#> The Gallery: the kill reward for wave `wave/edge` decrements its OWN countdown and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kr_edge
kill @e[tag=dw_wave_edge]
function gallery:spawn_edge
assert score #edge dw.wave matches 1
execute as @a[tag=dw_t_kr_edge,limit=1] run advancement grant @s only gallery:k_edge
assert score #edge dw.wave matches 0
execute as @a[tag=dw_t_kr_edge,limit=1] if entity @s[advancements={gallery:k_edge=false}] run scoreboard players set #kr_edge dw.sys 1
assert score #kr_edge dw.sys matches 1
scoreboard players set #edge dw.wave 1
execute as @a[tag=dw_t_kr_edge,limit=1] run function gallery:k_reward_edge
assert score #edge dw.wave matches 0
kill @e[tag=dw_wave_edge]
scoreboard players set #edge dw.wave 1
