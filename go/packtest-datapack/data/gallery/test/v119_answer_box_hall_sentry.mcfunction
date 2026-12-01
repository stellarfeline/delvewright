#> The Gallery: actor `actor/hall-sentry`'s answer box stands with its puppet and is gone when the twin stands
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_sentry]
function gallery:spawn_actor_hall_sentry
execute store result score #abx_sp_hall_sentry dw.sys if entity @e[type=minecraft:interaction,tag=dw_abody_hall_sentry]
assert score #abx_sp_hall_sentry dw.sys matches 1
function gallery:spawn_actor_hall_sentry
execute store result score #abx_sp2_hall_sentry dw.sys if entity @e[type=minecraft:interaction,tag=dw_abody_hall_sentry]
assert score #abx_sp2_hall_sentry dw.sys matches 1
function gallery:unleash_hall_sentry
execute store result score #abx_un_hall_sentry dw.sys if entity @e[tag=dw_abody_hall_sentry]
assert score #abx_un_hall_sentry dw.sys matches 0
execute store result score #abx_tw_hall_sentry dw.sys if entity @e[type=minecraft:zombie,tag=dw_actor_hall_sentry]
assert score #abx_tw_hall_sentry dw.sys matches 1
kill @e[tag=dw_actor_hall_sentry]
