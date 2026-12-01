#> The Gallery: spawn-actor `actor/the-sleeper` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_the_sleeper]
function gallery:spawn_actor_the_sleeper
function gallery:spawn_actor_the_sleeper
execute store result score #n_sidm_the_sleeper dw.sys if entity @e[tag=dw_pup_the_sleeper]
assert score #n_sidm_the_sleeper dw.sys matches 1
kill @e[tag=dw_actor_the_sleeper]
