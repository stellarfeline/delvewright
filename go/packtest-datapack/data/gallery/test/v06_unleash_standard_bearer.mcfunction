#> The Gallery: unleash-actor `actor/standard-bearer` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
execute store result score #pup_unl_standard_bearer dw.sys if entity @e[tag=dw_pup_standard_bearer]
assert score #pup_unl_standard_bearer dw.sys matches 1
function gallery:unleash_standard_bearer
execute store result score #pup2_unl_standard_bearer dw.sys if entity @e[tag=dw_pup_standard_bearer]
assert score #pup2_unl_standard_bearer dw.sys matches 0
execute store result score #twin_unl_standard_bearer dw.sys if entity @e[type=minecraft:husk,tag=dw_actor_standard_bearer]
assert score #twin_unl_standard_bearer dw.sys matches 1
kill @e[tag=dw_actor_standard_bearer]
function gallery:unleash_standard_bearer
execute store result score #mark_unl_standard_bearer dw.sys if entity @e[type=minecraft:husk,tag=dw_actor_standard_bearer,x=15.5,y=67.0,z=24.5,distance=..0.5]
assert score #mark_unl_standard_bearer dw.sys matches 1
function gallery:unleash_standard_bearer
execute store result score #once_unl_standard_bearer dw.sys if entity @e[tag=dw_actor_standard_bearer]
assert score #once_unl_standard_bearer dw.sys matches 1
kill @e[tag=dw_actor_standard_bearer]
