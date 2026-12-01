#> The Gallery: spawn-actor `actor/sergeant` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_sergeant]
function gallery:spawn_actor_sergeant
function gallery:spawn_actor_sergeant
execute store result score #n_sidm_sergeant dw.sys if entity @e[tag=dw_pup_sergeant]
assert score #n_sidm_sergeant dw.sys matches 1
kill @e[tag=dw_actor_sergeant]
