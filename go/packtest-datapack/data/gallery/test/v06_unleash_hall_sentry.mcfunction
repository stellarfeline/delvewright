#> The Gallery: unleash-actor `actor/hall-sentry` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_sentry]
function gallery:spawn_actor_hall_sentry
execute store result score #pup_unl_hall_sentry dw.sys if entity @e[tag=dw_pup_hall_sentry]
assert score #pup_unl_hall_sentry dw.sys matches 1
function gallery:unleash_hall_sentry
execute store result score #pup2_unl_hall_sentry dw.sys if entity @e[tag=dw_pup_hall_sentry]
assert score #pup2_unl_hall_sentry dw.sys matches 0
execute store result score #twin_unl_hall_sentry dw.sys if entity @e[type=minecraft:zombie,tag=dw_actor_hall_sentry]
assert score #twin_unl_hall_sentry dw.sys matches 1
kill @e[tag=dw_actor_hall_sentry]
function gallery:unleash_hall_sentry
execute store result score #mark_unl_hall_sentry dw.sys if entity @e[type=minecraft:zombie,tag=dw_actor_hall_sentry,x=15.5,y=67.0,z=5.5,distance=..0.5]
assert score #mark_unl_hall_sentry dw.sys matches 1
function gallery:unleash_hall_sentry
execute store result score #once_unl_hall_sentry dw.sys if entity @e[tag=dw_actor_hall_sentry]
assert score #once_unl_hall_sentry dw.sys matches 1
kill @e[tag=dw_actor_hall_sentry]
