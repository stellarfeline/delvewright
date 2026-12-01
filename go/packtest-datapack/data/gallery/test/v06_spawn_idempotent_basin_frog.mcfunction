#> The Gallery: spawn-actor `actor/basin-frog` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_basin_frog]
function gallery:spawn_actor_basin_frog
function gallery:spawn_actor_basin_frog
execute store result score #n_sidm_basin_frog dw.sys if entity @e[tag=dw_pup_basin_frog]
assert score #n_sidm_basin_frog dw.sys matches 1
kill @e[tag=dw_actor_basin_frog]
