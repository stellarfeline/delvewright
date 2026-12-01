#> The Gallery: spawn-actor `actor/hall-sentry` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_sentry]
function gallery:spawn_actor_hall_sentry
execute store result score #sp_sdsp_hall_sentry dw.sys if entity @e[tag=dw_actor_hall_sentry]
assert score #sp_sdsp_hall_sentry dw.sys matches 1..
kill @e[tag=dw_actor_hall_sentry]
execute store result score #k_sdsp_hall_sentry dw.sys if entity @e[tag=dw_actor_hall_sentry]
assert score #k_sdsp_hall_sentry dw.sys matches 0
function gallery:spawn_actor_hall_sentry
tp @e[tag=dw_actor_hall_sentry] ~ -128 ~
kill @e[tag=dw_actor_hall_sentry]
execute store result score #v_sdsp_hall_sentry dw.sys if entity @e[tag=dw_actor_hall_sentry]
assert score #v_sdsp_hall_sentry dw.sys matches 0
