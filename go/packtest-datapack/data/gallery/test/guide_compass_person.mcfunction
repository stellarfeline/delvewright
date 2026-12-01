#> The Gallery: a compass following `obj/answer-the-marshal` points at the person where they stand (spec-0104 §6.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_cmpn_0 dw.guide run scoreboard players get #party dw.qa_near_hall
execute store result score #sv_cmpn_1 dw.guide run scoreboard players get #party dw.qa_far_hall
execute store result score #sv_cmpn_2 dw.guide run scoreboard players get #party dw.qa_the_reliquary
execute store result score #sv_cmpn_3 dw.guide run scoreboard players get #party dw.qa_long_hall
execute store result score #sv_cmpn_4 dw.guide run scoreboard players get #party dw.mode
execute store result score #sv_cmpn_5 dw.guide run scoreboard players get #party dw.o_answer_the_marshal
execute store result score #sv_cmpn_6 dw.guide run scoreboard players get #party dw.o_clear_the_muster
execute store result score #sv_cmpn_7 dw.guide run scoreboard players get #party dw.o_take_the_bone
execute store result score #sv_cmpn_8 dw.guide run scoreboard players get #party dw.o_climb_the_loft
execute store result score #sv_cmpn_9 dw.guide run scoreboard players get #party dw.os_climb_the_loft
execute store result score #sv_cmpn_10 dw.guide run scoreboard players get #party dw.x_climb_the_loft
execute store result score #sv_cmpn_11 dw.guide run scoreboard players get #party dw.of_climb_the_loft
execute store result score #sv_cmpn_12 dw.guide run scoreboard players get #party dw.o_reach_the_end
execute store result score #sv_cmpn_13 dw.guide run scoreboard players get #party dw.o_board_the_ferry
execute store result score #sv_cmpn_14 dw.guide run scoreboard players get #party dw.o_cross_the_strait
execute store result score #sv_cmpn_15 dw.guide run scoreboard players get #party dw.o_climb_onto_the_cabin
execute store result score #sv_cmpn_16 dw.guide run scoreboard players get #party dw.o_walk_the_long_gallery
execute store result score #sv_cmpn_17 dw.guide run scoreboard players get #party dw.o_back_in_the_hall
execute store result score #sv_cmpn_18 dw.guide run scoreboard players get #party dw.o_hear_the_hall_fall_quiet
execute store result score #sv_cmpn_19 dw.guide run scoreboard players get #party dw.f_hall_sealed
scoreboard players set #party dw.qa_near_hall 0
scoreboard players set #party dw.qa_far_hall 0
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.qa_far_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_answer_the_marshal 0
scoreboard players set #party dw.o_clear_the_muster 0
scoreboard players set #party dw.o_take_the_bone 1
scoreboard players set #party dw.o_climb_the_loft 1
scoreboard players set #party dw.os_climb_the_loft 1
scoreboard players set #party dw.x_climb_the_loft 0
scoreboard players set #party dw.of_climb_the_loft 0
scoreboard players set #party dw.o_reach_the_end 1
scoreboard players set #party dw.o_board_the_ferry 1
scoreboard players set #party dw.o_cross_the_strait 1
scoreboard players set #party dw.o_climb_onto_the_cabin 1
scoreboard players set #party dw.o_walk_the_long_gallery 1
scoreboard players set #party dw.o_back_in_the_hall 1
scoreboard players set #party dw.o_hear_the_hall_fall_quiet 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set @s dw.track 0
function gallery:compass_give
summon minecraft:armor_stand 16.5 67.0 19.5 {Invisible:1b,NoGravity:1b,Marker:1b,Tags:["dw_npc_marshal","dw_pt_cmpn"]}
execute store result score #cmpn_n dw.guide if entity @e[tag=dw_npc_marshal,type=!minecraft:interaction]
assert score #cmpn_n dw.guide matches 1..
function gallery:compass_refresh
execute store result score #cmpn_bx dw.guide run data get entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] Pos[0]
execute store result score #cmpn_cx dw.guide run data get entity @s Inventory[{components:{"minecraft:custom_data":{dw_compass:1b}}}].components."minecraft:lodestone_tracker".target.pos[0]
execute store success score #cmpn_ex dw.guide if score #cmpn_bx dw.guide = #cmpn_cx dw.guide
assert score #cmpn_ex dw.guide matches 1
execute store result score #cmpn_by dw.guide run data get entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] Pos[1]
execute store result score #cmpn_cy dw.guide run data get entity @s Inventory[{components:{"minecraft:custom_data":{dw_compass:1b}}}].components."minecraft:lodestone_tracker".target.pos[1]
execute store success score #cmpn_ey dw.guide if score #cmpn_by dw.guide = #cmpn_cy dw.guide
assert score #cmpn_ey dw.guide matches 1
execute store result score #cmpn_bz dw.guide run data get entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] Pos[2]
execute store result score #cmpn_cz dw.guide run data get entity @s Inventory[{components:{"minecraft:custom_data":{dw_compass:1b}}}].components."minecraft:lodestone_tracker".target.pos[2]
execute store success score #cmpn_ez dw.guide if score #cmpn_bz dw.guide = #cmpn_cz dw.guide
assert score #cmpn_ez dw.guide matches 1
kill @e[tag=dw_pt_cmpn]
scoreboard players operation #party dw.qa_near_hall = #sv_cmpn_0 dw.guide
scoreboard players operation #party dw.qa_far_hall = #sv_cmpn_1 dw.guide
scoreboard players operation #party dw.qa_the_reliquary = #sv_cmpn_2 dw.guide
scoreboard players operation #party dw.qa_long_hall = #sv_cmpn_3 dw.guide
scoreboard players operation #party dw.mode = #sv_cmpn_4 dw.guide
scoreboard players operation #party dw.o_answer_the_marshal = #sv_cmpn_5 dw.guide
scoreboard players operation #party dw.o_clear_the_muster = #sv_cmpn_6 dw.guide
scoreboard players operation #party dw.o_take_the_bone = #sv_cmpn_7 dw.guide
scoreboard players operation #party dw.o_climb_the_loft = #sv_cmpn_8 dw.guide
scoreboard players operation #party dw.os_climb_the_loft = #sv_cmpn_9 dw.guide
scoreboard players operation #party dw.x_climb_the_loft = #sv_cmpn_10 dw.guide
scoreboard players operation #party dw.of_climb_the_loft = #sv_cmpn_11 dw.guide
scoreboard players operation #party dw.o_reach_the_end = #sv_cmpn_12 dw.guide
scoreboard players operation #party dw.o_board_the_ferry = #sv_cmpn_13 dw.guide
scoreboard players operation #party dw.o_cross_the_strait = #sv_cmpn_14 dw.guide
scoreboard players operation #party dw.o_climb_onto_the_cabin = #sv_cmpn_15 dw.guide
scoreboard players operation #party dw.o_walk_the_long_gallery = #sv_cmpn_16 dw.guide
scoreboard players operation #party dw.o_back_in_the_hall = #sv_cmpn_17 dw.guide
scoreboard players operation #party dw.o_hear_the_hall_fall_quiet = #sv_cmpn_18 dw.guide
scoreboard players operation #party dw.f_hall_sealed = #sv_cmpn_19 dw.guide
clear @s
