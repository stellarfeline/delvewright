#> The Gallery: spawn-actor `actor/hall-sentry` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_sentry]
function gallery:spawn_actor_hall_sentry
function gallery:spawn_actor_hall_sentry
execute store result score #n_sidm_hall_sentry dw.sys if entity @e[tag=dw_pup_hall_sentry]
assert score #n_sidm_hall_sentry dw.sys matches 1
kill @e[tag=dw_actor_hall_sentry]
