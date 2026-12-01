#> The Gallery: `requires_item` is HELD — carried is not enough
# @environment gallery:solo/verb_interact_held
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_vheld
scoreboard players set #party dw.o_press_the_case 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
item replace entity @a[tag=dw_t_vheld,limit=1] weapon.mainhand with minecraft:iron_pickaxe
item replace entity @a[tag=dw_t_vheld,limit=1] weapon.mainhand with minecraft:air
item replace entity @a[tag=dw_t_vheld,limit=1] inventory.0 with minecraft:iron_pickaxe
scoreboard players set #carried_vheld dw.sys 0
execute as @a[tag=dw_t_vheld,limit=1] if items entity @s container.* minecraft:iron_pickaxe run scoreboard players set #carried_vheld dw.sys 1
assert score #carried_vheld dw.sys matches 1
scoreboard players set @a[tag=dw_t_vheld,limit=1] dw.i_press_the_case 1
function gallery:tick
assert score #party dw.o_press_the_case matches 0
item replace entity @a[tag=dw_t_vheld,limit=1] inventory.0 with minecraft:air
item replace entity @a[tag=dw_t_vheld,limit=1] weapon.mainhand with minecraft:iron_pickaxe
scoreboard players set @a[tag=dw_t_vheld,limit=1] dw.i_press_the_case 1
function gallery:tick
assert score #party dw.o_press_the_case matches 1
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
