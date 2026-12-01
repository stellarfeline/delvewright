#> The Gallery: spawn-actor `actor/hall-moth` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_moth]
function gallery:spawn_actor_hall_moth
function gallery:spawn_actor_hall_moth
execute store result score #n_sidm_hall_moth dw.sys if entity @e[tag=dw_pup_hall_moth]
assert score #n_sidm_hall_moth dw.sys matches 1
kill @e[tag=dw_actor_hall_moth]
