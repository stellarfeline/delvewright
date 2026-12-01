#> The Gallery: spawn-actor `actor/hall-usher` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_usher]
function gallery:spawn_actor_hall_usher
execute store result score #sp_sdsp_hall_usher dw.sys if entity @e[tag=dw_actor_hall_usher]
assert score #sp_sdsp_hall_usher dw.sys matches 1..
kill @e[tag=dw_actor_hall_usher]
execute store result score #k_sdsp_hall_usher dw.sys if entity @e[tag=dw_actor_hall_usher]
assert score #k_sdsp_hall_usher dw.sys matches 0
function gallery:spawn_actor_hall_usher
tp @e[tag=dw_actor_hall_usher] ~ -128 ~
kill @e[tag=dw_actor_hall_usher]
execute store result score #v_sdsp_hall_usher dw.sys if entity @e[tag=dw_actor_hall_usher]
assert score #v_sdsp_hall_usher dw.sys matches 0
