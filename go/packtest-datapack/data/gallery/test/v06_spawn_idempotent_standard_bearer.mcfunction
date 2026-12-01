#> The Gallery: spawn-actor `actor/standard-bearer` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
function gallery:spawn_actor_standard_bearer
execute store result score #n_sidm_standard_bearer dw.sys if entity @e[tag=dw_pup_standard_bearer]
assert score #n_sidm_standard_bearer dw.sys matches 1
kill @e[tag=dw_actor_standard_bearer]
