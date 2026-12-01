#> The Gallery: unleash-actor `actor/bay-axolotl` swaps the puppet for a real-AI twin
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_actor_bay_axolotl]
function gallery:spawn_actor_bay_axolotl
execute store result score #pup_unl_bay_axolotl dw.sys if entity @e[tag=dw_pup_bay_axolotl]
assert score #pup_unl_bay_axolotl dw.sys matches 1
function gallery:unleash_bay_axolotl
execute store result score #pup2_unl_bay_axolotl dw.sys if entity @e[tag=dw_pup_bay_axolotl]
assert score #pup2_unl_bay_axolotl dw.sys matches 0
execute store result score #twin_unl_bay_axolotl dw.sys if entity @e[type=minecraft:axolotl,tag=dw_actor_bay_axolotl]
assert score #twin_unl_bay_axolotl dw.sys matches 1
kill @e[tag=dw_actor_bay_axolotl]
function gallery:unleash_bay_axolotl
execute store result score #mark_unl_bay_axolotl dw.sys if entity @e[type=minecraft:axolotl,tag=dw_actor_bay_axolotl,x=25.5,y=67.0,z=24.5,distance=..0.5]
assert score #mark_unl_bay_axolotl dw.sys matches 1
function gallery:unleash_bay_axolotl
execute store result score #once_unl_bay_axolotl dw.sys if entity @e[tag=dw_actor_bay_axolotl]
assert score #once_unl_bay_axolotl dw.sys matches 1
kill @e[tag=dw_actor_bay_axolotl]
