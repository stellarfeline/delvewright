#> The Gallery: the kill reward for wave `wave/muster` decrements its OWN countdown and re-arms
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_kr_muster
kill @e[tag=dw_wave_muster]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
assert score #muster dw.wave matches 3
execute as @a[tag=dw_t_kr_muster,limit=1] run advancement grant @s only gallery:k_muster
assert score #muster dw.wave matches 2
execute as @a[tag=dw_t_kr_muster,limit=1] if entity @s[advancements={gallery:k_muster=false}] run scoreboard players set #kr_muster dw.sys 1
assert score #kr_muster dw.sys matches 1
scoreboard players set #muster dw.wave 3
execute as @a[tag=dw_t_kr_muster,limit=1] run function gallery:k_reward_muster
assert score #muster dw.wave matches 2
kill @e[tag=dw_wave_muster]
scoreboard players set #muster dw.wave 3
