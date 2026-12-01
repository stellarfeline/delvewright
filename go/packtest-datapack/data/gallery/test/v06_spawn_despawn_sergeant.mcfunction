#> The Gallery: spawn-actor `actor/sergeant` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_sergeant]
function gallery:spawn_actor_sergeant
execute store result score #sp_sdsp_sergeant dw.sys if entity @e[tag=dw_actor_sergeant]
assert score #sp_sdsp_sergeant dw.sys matches 1..
kill @e[tag=dw_actor_sergeant]
execute store result score #k_sdsp_sergeant dw.sys if entity @e[tag=dw_actor_sergeant]
assert score #k_sdsp_sergeant dw.sys matches 0
function gallery:spawn_actor_sergeant
tp @e[tag=dw_actor_sergeant] ~ -128 ~
kill @e[tag=dw_actor_sergeant]
execute store result score #v_sdsp_sergeant dw.sys if entity @e[tag=dw_actor_sergeant]
assert score #v_sdsp_sergeant dw.sys matches 0
