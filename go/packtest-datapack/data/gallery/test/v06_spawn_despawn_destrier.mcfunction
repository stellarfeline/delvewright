#> The Gallery: spawn-actor `actor/destrier` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_destrier]
function gallery:spawn_actor_destrier
execute store result score #sp_sdsp_destrier dw.sys if entity @e[tag=dw_actor_destrier]
assert score #sp_sdsp_destrier dw.sys matches 1..
kill @e[tag=dw_actor_destrier]
execute store result score #k_sdsp_destrier dw.sys if entity @e[tag=dw_actor_destrier]
assert score #k_sdsp_destrier dw.sys matches 0
function gallery:spawn_actor_destrier
tp @e[tag=dw_actor_destrier] ~ -128 ~
kill @e[tag=dw_actor_destrier]
execute store result score #v_sdsp_destrier dw.sys if entity @e[tag=dw_actor_destrier]
assert score #v_sdsp_destrier dw.sys matches 0
