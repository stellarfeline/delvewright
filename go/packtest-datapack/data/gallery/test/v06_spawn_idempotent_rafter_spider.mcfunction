#> The Gallery: spawn-actor `actor/rafter-spider` is idempotent (one puppet, not two)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_rafter_spider]
function gallery:spawn_actor_rafter_spider
function gallery:spawn_actor_rafter_spider
execute store result score #n_sidm_rafter_spider dw.sys if entity @e[tag=dw_pup_rafter_spider]
assert score #n_sidm_rafter_spider dw.sys matches 1
kill @e[tag=dw_actor_rafter_spider]
