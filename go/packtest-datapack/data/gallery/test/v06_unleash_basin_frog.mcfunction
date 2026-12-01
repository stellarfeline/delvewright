#> The Gallery: unleash-actor `actor/basin-frog` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_basin_frog]
function gallery:spawn_actor_basin_frog
execute store result score #pup_unl_basin_frog dw.sys if entity @e[tag=dw_pup_basin_frog]
assert score #pup_unl_basin_frog dw.sys matches 1
function gallery:unleash_basin_frog
execute store result score #pup2_unl_basin_frog dw.sys if entity @e[tag=dw_pup_basin_frog]
assert score #pup2_unl_basin_frog dw.sys matches 0
execute store result score #twin_unl_basin_frog dw.sys if entity @e[type=minecraft:frog,tag=dw_actor_basin_frog]
assert score #twin_unl_basin_frog dw.sys matches 1
kill @e[tag=dw_actor_basin_frog]
function gallery:unleash_basin_frog
execute store result score #mark_unl_basin_frog dw.sys if entity @e[type=minecraft:frog,tag=dw_actor_basin_frog,x=517.5,y=66.0,z=146.5,distance=..0.5]
assert score #mark_unl_basin_frog dw.sys matches 1
function gallery:unleash_basin_frog
execute store result score #once_unl_basin_frog dw.sys if entity @e[tag=dw_actor_basin_frog]
assert score #once_unl_basin_frog dw.sys matches 1
kill @e[tag=dw_actor_basin_frog]
