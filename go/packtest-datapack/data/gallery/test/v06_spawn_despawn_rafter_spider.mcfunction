#> The Gallery: spawn-actor `actor/rafter-spider` appears; despawn kill & vanish both remove it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_rafter_spider]
function gallery:spawn_actor_rafter_spider
execute store result score #sp_sdsp_rafter_spider dw.sys if entity @e[tag=dw_actor_rafter_spider]
assert score #sp_sdsp_rafter_spider dw.sys matches 1..
kill @e[tag=dw_actor_rafter_spider]
execute store result score #k_sdsp_rafter_spider dw.sys if entity @e[tag=dw_actor_rafter_spider]
assert score #k_sdsp_rafter_spider dw.sys matches 0
function gallery:spawn_actor_rafter_spider
tp @e[tag=dw_actor_rafter_spider] ~ -128 ~
kill @e[tag=dw_actor_rafter_spider]
execute store result score #v_sdsp_rafter_spider dw.sys if entity @e[tag=dw_actor_rafter_spider]
assert score #v_sdsp_rafter_spider dw.sys matches 0
