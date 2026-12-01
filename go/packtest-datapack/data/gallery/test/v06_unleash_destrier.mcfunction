#> The Gallery: unleash-actor `actor/destrier` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_destrier]
function gallery:spawn_actor_destrier
execute store result score #pup_unl_destrier dw.sys if entity @e[tag=dw_pup_destrier]
assert score #pup_unl_destrier dw.sys matches 1
function gallery:unleash_destrier
execute store result score #pup2_unl_destrier dw.sys if entity @e[tag=dw_pup_destrier]
assert score #pup2_unl_destrier dw.sys matches 0
execute store result score #twin_unl_destrier dw.sys if entity @e[type=minecraft:horse,tag=dw_actor_destrier]
assert score #twin_unl_destrier dw.sys matches 1
kill @e[tag=dw_actor_destrier]
function gallery:unleash_destrier
execute store result score #mark_unl_destrier dw.sys if entity @e[type=minecraft:horse,tag=dw_actor_destrier,x=259.5,y=67.0,z=3.5,distance=..0.5]
assert score #mark_unl_destrier dw.sys matches 1
function gallery:unleash_destrier
execute store result score #once_unl_destrier dw.sys if entity @e[tag=dw_actor_destrier]
assert score #once_unl_destrier dw.sys matches 1
kill @e[tag=dw_actor_destrier]
