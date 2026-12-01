#> The Gallery: spawn-actor `actor/hall-page` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_page]
function gallery:spawn_actor_hall_page
function gallery:spawn_actor_hall_page
execute store result score #n_sidm_hall_page dw.sys if entity @e[tag=dw_pup_hall_page]
assert score #n_sidm_hall_page dw.sys matches 1
kill @e[tag=dw_actor_hall_page]
