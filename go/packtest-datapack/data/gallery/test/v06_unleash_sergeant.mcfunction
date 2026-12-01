#> The Gallery: unleash-actor `actor/sergeant` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_sergeant]
function gallery:spawn_actor_sergeant
execute store result score #pup_unl_sergeant dw.sys if entity @e[tag=dw_pup_sergeant]
assert score #pup_unl_sergeant dw.sys matches 1
function gallery:unleash_sergeant
execute store result score #pup2_unl_sergeant dw.sys if entity @e[tag=dw_pup_sergeant]
assert score #pup2_unl_sergeant dw.sys matches 0
execute store result score #twin_unl_sergeant dw.sys if entity @e[type=minecraft:zombie,tag=dw_actor_sergeant]
assert score #twin_unl_sergeant dw.sys matches 1
kill @e[tag=dw_actor_sergeant]
function gallery:unleash_sergeant
execute store result score #mark_unl_sergeant dw.sys if entity @e[type=minecraft:zombie,tag=dw_actor_sergeant,x=16.5,y=67.0,z=19.5,distance=..0.5]
assert score #mark_unl_sergeant dw.sys matches 1
function gallery:unleash_sergeant
execute store result score #once_unl_sergeant dw.sys if entity @e[tag=dw_actor_sergeant]
assert score #once_unl_sergeant dw.sys matches 1
kill @e[tag=dw_actor_sergeant]
