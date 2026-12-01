#> The Gallery: spawn-actor `actor/the-sleeper` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_the_sleeper]
function gallery:spawn_actor_the_sleeper
execute store result score #sp_sdsp_the_sleeper dw.sys if entity @e[tag=dw_actor_the_sleeper]
assert score #sp_sdsp_the_sleeper dw.sys matches 1..
kill @e[tag=dw_actor_the_sleeper]
execute store result score #k_sdsp_the_sleeper dw.sys if entity @e[tag=dw_actor_the_sleeper]
assert score #k_sdsp_the_sleeper dw.sys matches 0
function gallery:spawn_actor_the_sleeper
tp @e[tag=dw_actor_the_sleeper] ~ -128 ~
kill @e[tag=dw_actor_the_sleeper]
execute store result score #v_sdsp_the_sleeper dw.sys if entity @e[tag=dw_actor_the_sleeper]
assert score #v_sdsp_the_sleeper dw.sys matches 0
