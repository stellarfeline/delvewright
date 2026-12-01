#> The Gallery: `actor/standard-bearer` watches — it turns to face a player wearing `dw_class_warder` within 6 block(s) at [15, 67, 18] (yaw -180.00, home 0.00), holds that facing once the player is out of reach, and the root tick reaches the watch
# @environment gallery:solo/watch_actor_standard_bearer
# @dummy
# @timeout 100

scoreboard players reset @s
tag @s add dw_wt_5
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
tag @a[tag=!dw_wt_5,tag=!dw_cutscene] add dw_wh_5
tag @a[tag=dw_wh_5] add dw_cutscene
tag @s remove dw_cutscene
tag @s add dw_joined
tag @s remove dw_class_warder
tp @s 15.5 67.0 18.5
execute store result score #wh_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,y_rotation=-1.00..1.00]
function gallery:watch_tick
execute store result score #wc_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,y_rotation=-1.00..1.00]
tag @s add dw_class_warder
function gallery:watch_tick
execute store result score #wt_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,y_rotation=179.00..-179.00]
tp @s 15.5 76.0 18.5
function gallery:watch_tick
execute store result score #wk_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,y_rotation=179.00..-179.00]
execute as @e[tag=dw_pup_standard_bearer,limit=1] at @s anchored eyes positioned ^ ^ ^ run tp @a[tag=dw_wt_5,limit=1] ~2.0 ~-1.62 ~
function gallery:watch_tick
execute store result score #wpl_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,x_rotation=-1.00..1.00]
execute as @e[tag=dw_pup_standard_bearer,limit=1] at @s anchored eyes positioned ^ ^ ^ run tp @a[tag=dw_wt_5,limit=1] ~2.0 ~-0.6200000000000001 ~
function gallery:watch_tick
execute store result score #wpu_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,x_rotation=-27.57..-25.57]
kill @e[tag=dw_actor_standard_bearer]
function gallery:spawn_actor_standard_bearer
tp @e[tag=dw_pup_standard_bearer] 15.5 400.0 24.5
tp @s 15.5 400.0 18.5
execute store result score #wcl_5 dw.sys run scoreboard players get #cs_live dw.sys
scoreboard players set #cs_live dw.sys 1
tag @s add dw_free
effect give @s minecraft:resistance 1 4 true
function gallery:tick
effect clear @s minecraft:resistance
tag @s remove dw_free
scoreboard players operation #cs_live dw.sys = #wcl_5 dw.sys
execute store result score #wr_5 dw.sys if entity @e[tag=dw_pup_standard_bearer,y_rotation=179.00..-179.00]
tag @a[tag=dw_wh_5] remove dw_cutscene
tag @a[tag=dw_wh_5] remove dw_wh_5
tag @s remove dw_class_warder
kill @e[tag=dw_actor_standard_bearer]
assert score #wh_5 dw.sys matches 1
assert score #wc_5 dw.sys matches 1
assert score #wt_5 dw.sys matches 1
assert score #wk_5 dw.sys matches 1
assert score #wpl_5 dw.sys matches 1
assert score #wpu_5 dw.sys matches 1
assert score #wr_5 dw.sys matches 1
# The pressables this template's drive may have written, laid back.
setblock 15 67 9 minecraft:stone_button[face=floor,facing=north]
setblock 20 67 9 minecraft:bell[attachment=floor,facing=south]
setblock 27 67 26 minecraft:spruce_door[facing=north,half=lower,hinge=left,open=false]
setblock 27 68 26 minecraft:spruce_door[facing=north,half=upper,hinge=left,open=false]
setblock 29 67 22 minecraft:chest[facing=west]
setblock 521 65 150 minecraft:lever[face=wall,facing=west,powered=false]
setblock 14 67 9 minecraft:stone_button[face=floor,facing=north]
setblock 7 67 9 minecraft:smooth_stone_slab[type=bottom]
setblock 13 69 21 minecraft:lever[face=floor,facing=north]
setblock 2 68 29 minecraft:lever[face=floor,facing=north]
setblock 23 67 1 minecraft:oak_button[face=floor,facing=south]
setblock 21 67 1 minecraft:stone_button[face=floor,facing=south]
setblock 19 67 1 minecraft:lever[face=floor,facing=south]
setblock 17 67 1 minecraft:lever[face=floor,facing=north,powered=false]
setblock 5 67 26 minecraft:oak_button[face=floor,facing=west]
setblock 7 67 9 minecraft:smooth_stone_slab[type=bottom]
setblock 14 67 27 minecraft:stone_button[face=floor,facing=north]
setblock 5 67 9 minecraft:campfire[facing=north,lit=true,signal_fire=false,waterlogged=false]
setblock 26 67 9 minecraft:oak_button[face=floor,facing=north]
setblock 13 67 27 minecraft:lever[face=floor,facing=north,powered=false]
setblock 12 67 27 minecraft:stone_button[face=floor,facing=north]
