#> The Gallery: class `class/wanderer` applies its own kit, tag and entry warp
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players reset @s dw.class
scoreboard players reset @s dw.classed
tp @s 47 67 2
execute as @s run function gallery:class_apply_wanderer
execute store success score #cap_wanderer dw.sys if score @s dw.classed matches 1
assert score #cap_wanderer dw.sys matches 1
execute store result score #capc_wanderer_0 dw.sys if items entity @s container.* minecraft:iron_sword[custom_data={"gallery_mark":1},custom_model_data={"floats":[1]},enchantment_glint_override=false,rarity="epic",!tooltip_display,use_cooldown={"seconds":2},weapon={"disable_blocking_for_seconds":0.5d,"item_damage_per_attack":1}]
assert score #capc_wanderer_0 dw.sys matches 1..
execute store success score #capt_wanderer dw.sys if entity @s[tag=dw_class_wanderer]
assert score #capt_wanderer dw.sys matches 1
execute store result score #capx_wanderer dw.sys run data get entity @s Pos[0] 1
assert score #capx_wanderer dw.sys matches 15
clear @s
tag @s remove dw_class_wanderer
scoreboard players reset @s dw.classed
scoreboard players reset #kit_wanderer_2 dw.sys
