#> The Gallery: timed gate `timed-gate/inner-door` kills exactly the players in its region (spec-0016 §4)
# @dummy
# @timeout 180

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #tgdis_inner_door dw.sys 0
await delay 80t
scoreboard players set #tgdis_inner_door dw.sys 0
function gallery:tgate_open_inner_door
tp @s 19.5 67.0 15.5
execute store success score #cr_in_inner_door dw.sys if entity @s[x=19,dx=1,y=67,dy=2,z=15,dz=0,tag=!dw_cutscene]
assert score #cr_in_inner_door dw.sys matches 1
tp @s 22.5 67.0 15.5
execute store success score #cr_out_inner_door dw.sys if entity @s[x=19,dx=1,y=67,dy=2,z=15,dz=0,tag=!dw_cutscene]
assert score #cr_out_inner_door dw.sys matches 0
function gallery:tgate_close_inner_door
execute store result score #cr_spared_inner_door dw.sys run data get entity @s Health
assert score #cr_spared_inner_door dw.sys matches 1..
function gallery:tgate_open_inner_door
tp @s 19.5 67.0 15.5
function gallery:tgate_close_inner_door
execute store result score #cr_hp_inner_door dw.sys run data get entity @s Health
assert score #cr_hp_inner_door dw.sys matches ..0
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
