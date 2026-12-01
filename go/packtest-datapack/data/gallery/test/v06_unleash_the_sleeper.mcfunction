#> The Gallery: unleash-actor `actor/the-sleeper` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_the_sleeper]
function gallery:spawn_actor_the_sleeper
execute store result score #pup_unl_the_sleeper dw.sys if entity @e[tag=dw_pup_the_sleeper]
assert score #pup_unl_the_sleeper dw.sys matches 1
function gallery:unleash_the_sleeper
execute store result score #pup2_unl_the_sleeper dw.sys if entity @e[tag=dw_pup_the_sleeper]
assert score #pup2_unl_the_sleeper dw.sys matches 0
execute store result score #twin_unl_the_sleeper dw.sys if entity @e[type=minecraft:warden,tag=dw_actor_the_sleeper]
assert score #twin_unl_the_sleeper dw.sys matches 1
kill @e[tag=dw_actor_the_sleeper]
function gallery:unleash_the_sleeper
execute store result score #mark_unl_the_sleeper dw.sys if entity @e[type=minecraft:warden,tag=dw_actor_the_sleeper,x=517.5,y=65.0,z=2.5,distance=..0.5]
assert score #mark_unl_the_sleeper dw.sys matches 1
function gallery:unleash_the_sleeper
execute store result score #once_unl_the_sleeper dw.sys if entity @e[tag=dw_actor_the_sleeper]
assert score #once_unl_the_sleeper dw.sys matches 1
kill @e[tag=dw_actor_the_sleeper]
