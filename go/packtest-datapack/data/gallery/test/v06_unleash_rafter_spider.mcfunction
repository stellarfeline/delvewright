#> The Gallery: unleash-actor `actor/rafter-spider` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_rafter_spider]
function gallery:spawn_actor_rafter_spider
execute store result score #pup_unl_rafter_spider dw.sys if entity @e[tag=dw_pup_rafter_spider]
assert score #pup_unl_rafter_spider dw.sys matches 1
function gallery:unleash_rafter_spider
execute store result score #pup2_unl_rafter_spider dw.sys if entity @e[tag=dw_pup_rafter_spider]
assert score #pup2_unl_rafter_spider dw.sys matches 0
execute store result score #twin_unl_rafter_spider dw.sys if entity @e[type=minecraft:cave_spider,tag=dw_actor_rafter_spider]
assert score #twin_unl_rafter_spider dw.sys matches 1
kill @e[tag=dw_actor_rafter_spider]
function gallery:unleash_rafter_spider
execute store result score #mark_unl_rafter_spider dw.sys if entity @e[type=minecraft:cave_spider,tag=dw_actor_rafter_spider,x=21.5,y=67.0,z=27.5,distance=..0.5]
assert score #mark_unl_rafter_spider dw.sys matches 1
function gallery:unleash_rafter_spider
execute store result score #once_unl_rafter_spider dw.sys if entity @e[tag=dw_actor_rafter_spider]
assert score #once_unl_rafter_spider dw.sys matches 1
kill @e[tag=dw_actor_rafter_spider]
