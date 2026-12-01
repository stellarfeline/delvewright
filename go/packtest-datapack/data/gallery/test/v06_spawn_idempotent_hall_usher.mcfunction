#> The Gallery: spawn-actor `actor/hall-usher` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_usher]
function gallery:spawn_actor_hall_usher
function gallery:spawn_actor_hall_usher
execute store result score #n_sidm_hall_usher dw.sys if entity @e[tag=dw_pup_hall_usher]
assert score #n_sidm_hall_usher dw.sys matches 1
kill @e[tag=dw_actor_hall_usher]
