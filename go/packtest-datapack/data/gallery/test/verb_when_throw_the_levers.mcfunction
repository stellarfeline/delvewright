#> The Gallery: `when` objective `obj/throw-the-levers` completes when `condition/works-levers` holds, and not before
# @environment gallery:solo/verb_when_throw_the_levers
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_vwh_throw_the_levers
scoreboard players set #party dw.o_throw_the_levers 0
scoreboard players set #party dw.qa_long_hall 1
scoreboard players set #party dw.o_stand_on_the_plate 1
tag @a remove dw_cutscene
setblock 514 65 168 minecraft:lever[powered=false] strict
setblock 514 65 170 minecraft:lever[powered=false] strict
setblock 514 65 172 minecraft:lever[powered=true] strict
scoreboard players set #party dw.c_works_levers 0
function gallery:tick
assert score #party dw.o_throw_the_levers matches 0
tag @a remove dw_cutscene
setblock 514 65 168 minecraft:lever[powered=true] strict
setblock 514 65 170 minecraft:lever[powered=true] strict
setblock 514 65 172 minecraft:lever[powered=false] strict
function gallery:tick
assert score #party dw.o_throw_the_levers matches 1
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
