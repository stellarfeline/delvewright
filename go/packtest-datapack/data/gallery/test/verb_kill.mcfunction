#> The Gallery: kill wave `wave/muster` -> countdown -> complete
# @environment gallery:solo/verb_kill
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_t_vkil
scoreboard players set #party dw.o_clear_the_muster 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_answer_the_marshal 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.s_labels_read 9
scoreboard players set #party dw.s_labels_read 9
kill @e[tag=dw_wave_muster]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
assert score #muster dw.wave matches 3
scoreboard players set #armed_vkil dw.sys 0
execute if items entity @e[tag=dw_wave_muster,type=minecraft:zombie,limit=1] weapon.mainhand minecraft:wooden_sword run scoreboard players set #armed_vkil dw.sys 1
assert score #armed_vkil dw.sys matches 1
kill @e[tag=dw_wave_muster]
execute as @a[tag=dw_t_vkil,limit=1] run function gallery:k_reward_muster
execute as @a[tag=dw_t_vkil,limit=1] run function gallery:k_reward_muster
execute as @a[tag=dw_t_vkil,limit=1] run function gallery:k_reward_muster
function gallery:tick
assert score #party dw.o_clear_the_muster matches 1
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
