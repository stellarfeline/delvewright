#> The Gallery: spawn-actor `actor/destrier` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_destrier]
function gallery:spawn_actor_destrier
function gallery:spawn_actor_destrier
execute store result score #n_sidm_destrier dw.sys if entity @e[tag=dw_pup_destrier]
assert score #n_sidm_destrier dw.sys matches 1
kill @e[tag=dw_actor_destrier]
