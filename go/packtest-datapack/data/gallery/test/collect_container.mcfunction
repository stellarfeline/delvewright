#> The Gallery: collect `obj/take-the-emeralds` fills the adopted container and completes on the named stack
# @environment gallery:solo/collect_container
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
setblock 16 67 9 minecraft:chest[facing=north,type=single]
scoreboard players set #placed dw.sys 1
tag @p add dw_t_cadp
clear @a[tag=!dw_t_cadp] minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
scoreboard players set #party dw.o_take_the_emeralds 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_press_the_case 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
item replace block 16 67 9 container.11 with minecraft:air
item replace block 16 67 9 container.12 with minecraft:air
item replace block 16 67 9 container.13 with minecraft:air
item replace block 16 67 9 container.14 with minecraft:air
item replace block 16 67 9 container.15 with minecraft:air
function gallery:activate_o_take_the_emeralds
execute store result score #cadp dw.sys if items block 16 67 9 container.* minecraft:emerald[custom_data~{dw_collect:"obj/take-the-emeralds"}]
assert score #cadp dw.sys matches 20
item replace entity @a[tag=dw_t_cadp,limit=1] inventory.0 with minecraft:emerald[custom_name={"fallback":"Hall Emerald","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-emeralds.item_name"}] 4
function gallery:tick
assert score #party dw.o_take_the_emeralds matches 0
item replace entity @a[tag=dw_t_cadp,limit=1] inventory.0 with minecraft:emerald[custom_name={"fallback":"Hall Emerald","italic":false,"translate":"delve.gallery.obj.near-hall.take-the-emeralds.item_name"},custom_data={dw_collect:"obj/take-the-emeralds"}] 4
function gallery:tick
assert score #party dw.o_take_the_emeralds matches 1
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
