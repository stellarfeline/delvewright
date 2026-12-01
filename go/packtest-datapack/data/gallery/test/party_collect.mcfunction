#> The Gallery: collect `obj/take-the-emeralds` counts the party — 3 held by one member and 1 by another complete it (spec-0141)
# @environment gallery:solo/party_collect
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_pcol
dummy dwpcolp1 spawn
clear @a[tag=!dw_t_pcol] minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
clear @a[tag=dw_t_pcol,limit=1] minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
scoreboard players set #party dw.o_take_the_emeralds 0
give @a[tag=dw_t_pcol,limit=1] minecraft:emerald[custom_name={"fallback":"Hall Emerald","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-emeralds.item_name"},custom_data={dw_collect:"obj/take-the-emeralds"}] 3
give @a[name=dwpcolp1,limit=1] minecraft:emerald[custom_name={"fallback":"Hall Emerald","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-emeralds.item_name"},custom_data={dw_collect:"obj/take-the-emeralds"}] 1
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_press_the_case 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
function gallery:tick
assert score #party dw.o_take_the_emeralds matches 1
clear @a[tag=dw_t_pcol,limit=1] minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
clear @a[name=dwpcolp1,limit=1] minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
dummy dwpcolp1 leave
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
