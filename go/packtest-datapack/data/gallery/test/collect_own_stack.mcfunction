#> The Gallery: collect `obj/take-the-seal` is completed by its own holder's stack and `obj/take-the-second-seal`, of the same item, is not
# @environment gallery:solo/collect_own_stack
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_cown
clear @a[tag=!dw_t_cown] minecraft:paper[custom_data~{dw_collect:"obj/take-the-seal"}]
clear @a[tag=!dw_t_cown] minecraft:paper[custom_data~{dw_collect:"obj/take-the-second-seal"}]
scoreboard players set #party dw.o_take_the_seal 0
scoreboard players set #party dw.o_take_the_second_seal 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #party dw.f_mark_struck 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #party dw.f_mark_struck 1
scoreboard players set #party dw.f_hall_sealed 0
clear @a[tag=dw_t_cown,limit=1]
give @a[tag=dw_t_cown,limit=1] minecraft:paper[custom_name={"fallback":"Hall Seal","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-seal.item_name"},custom_data={dw_collect:"obj/take-the-seal"}] 1
function gallery:tick
assert score #party dw.o_take_the_seal matches 1
assert score #party dw.o_take_the_second_seal matches 0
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
