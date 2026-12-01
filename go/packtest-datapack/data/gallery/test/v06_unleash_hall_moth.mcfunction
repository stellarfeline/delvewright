#> The Gallery: unleash-actor `actor/hall-moth` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_hall_moth]
function gallery:spawn_actor_hall_moth
execute store result score #pup_unl_hall_moth dw.sys if entity @e[tag=dw_pup_hall_moth]
assert score #pup_unl_hall_moth dw.sys matches 1
function gallery:unleash_hall_moth
execute store result score #pup2_unl_hall_moth dw.sys if entity @e[tag=dw_pup_hall_moth]
assert score #pup2_unl_hall_moth dw.sys matches 0
execute store result score #twin_unl_hall_moth dw.sys if entity @e[type=minecraft:bat,tag=dw_actor_hall_moth]
assert score #twin_unl_hall_moth dw.sys matches 1
kill @e[tag=dw_actor_hall_moth]
function gallery:unleash_hall_moth
execute store result score #mark_unl_hall_moth dw.sys if entity @e[type=minecraft:bat,tag=dw_actor_hall_moth,x=25.5,y=67.0,z=22.5,distance=..0.5]
assert score #mark_unl_hall_moth dw.sys matches 1
function gallery:unleash_hall_moth
execute store result score #once_unl_hall_moth dw.sys if entity @e[tag=dw_actor_hall_moth]
assert score #once_unl_hall_moth dw.sys matches 1
kill @e[tag=dw_actor_hall_moth]
