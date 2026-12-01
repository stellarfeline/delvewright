#> The Gallery: `obj/climb-the-loft` expires when its window runs out (spec-0133 §8)
# @environment gallery:solo/limit_o_climb_the_loft_expires
# @dummy
# @timeout 801

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #party dw.o_climb_the_loft 0
scoreboard players set #party dw.x_climb_the_loft 0
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #party dw.q_far_hall 0
scoreboard players set #act_climb_the_loft dw.sys 0
scoreboard players set #lx_climb_the_loft dw.sys 0
scoreboard players set #party dw.of_climb_the_loft 0
scoreboard players set #party dw.o_answer_the_marshal 1
scoreboard players set #party dw.o_clear_the_muster 1
scoreboard players set #party dw.o_take_the_bone 1
scoreboard players set #party dw.o_walk_the_long_gallery 1
scoreboard players set #party dw.o_back_in_the_hall 1
scoreboard players set #party dw.f_muster_cleared 1
scoreboard players set #party dw.f_treads_held 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.qa_near_hall 0
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.mode 0
function gallery:activate_o_climb_the_loft
await delay 701t
assert score #party dw.x_climb_the_loft matches 1
execute store success score #lim_done_climb_the_loft dw.sys if score #party dw.o_climb_the_loft matches 1
assert score #lim_done_climb_the_loft dw.sys matches 0
assert score #party dw.f_loft_went_dark matches 1
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.o_answer_the_marshal 1
scoreboard players set #party dw.o_clear_the_muster 1
scoreboard players set #party dw.o_take_the_bone 1
scoreboard players set #party dw.o_walk_the_long_gallery 1
scoreboard players set #party dw.o_back_in_the_hall 1
scoreboard players set #party dw.f_muster_cleared 1
scoreboard players set #party dw.f_treads_held 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #lim_open_climb_the_loft dw.sys 0
execute if score #party dw.qa_far_hall matches 1 unless score #party dw.mode matches 1 if score #party dw.o_walk_the_long_gallery matches 1 if score #party dw.f_muster_cleared matches 1 if score #party dw.f_treads_held matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_climb_the_loft matches 1 unless score #party dw.x_climb_the_loft matches 1 unless score #party dw.of_climb_the_loft matches 1 run scoreboard players set #lim_open_climb_the_loft dw.sys 1
assert score #lim_open_climb_the_loft dw.sys matches 0
scoreboard players set #party dw.qa_far_hall 0
scoreboard players set #party dw.o_climb_the_loft 0
scoreboard players set #party dw.x_climb_the_loft 0
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #party dw.q_far_hall 0
scoreboard players set #act_climb_the_loft dw.sys 0
scoreboard players set #lx_climb_the_loft dw.sys 0
scoreboard players set #party dw.of_climb_the_loft 0
scoreboard players set #party dw.o_answer_the_marshal 0
scoreboard players set #party dw.o_clear_the_muster 0
scoreboard players set #party dw.o_take_the_bone 0
scoreboard players set #party dw.o_walk_the_long_gallery 0
scoreboard players set #party dw.o_back_in_the_hall 0
scoreboard players set #party dw.f_muster_cleared 0
scoreboard players set #party dw.f_treads_held 0
scoreboard players set #party dw.f_loft_went_dark 0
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
