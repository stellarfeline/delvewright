#> The Gallery: `when` objective `obj/hear-the-hall-fall-quiet` completes when `condition/muster-cleared` holds, and not before
# @environment gallery:solo/verb_when_hear_the_hall_fall_quiet
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_vwh_hear_the_hall_fall_quiet
scoreboard players set #party dw.o_hear_the_hall_fall_quiet 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_clear_the_muster 1
scoreboard players set #party dw.f_hall_open 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
scoreboard players set #party dw.s_labels_read 9
tag @a remove dw_cutscene
scoreboard players set #party dw.f_muster_cleared 0
function gallery:tick
assert score #party dw.o_hear_the_hall_fall_quiet matches 0
tag @a remove dw_cutscene
scoreboard players set #party dw.f_muster_cleared 1
function gallery:tick
assert score #party dw.o_hear_the_hall_fall_quiet matches 1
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
