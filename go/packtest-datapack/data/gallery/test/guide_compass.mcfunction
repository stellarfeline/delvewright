#> The Gallery: the compass aims at the followed objective, lists the open ones in its menu, follows a pick, spins when nothing is open, and comes back when lost (spec-0104 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_cmp_0 dw.guide run scoreboard players get #party dw.qa_near_hall
execute store result score #sv_cmp_1 dw.guide run scoreboard players get #party dw.qa_far_hall
execute store result score #sv_cmp_2 dw.guide run scoreboard players get #party dw.qa_the_reliquary
execute store result score #sv_cmp_3 dw.guide run scoreboard players get #party dw.qa_long_hall
execute store result score #sv_cmp_4 dw.guide run scoreboard players get #party dw.mode
execute store result score #sv_cmp_5 dw.guide run scoreboard players get #party dw.o_hear_the_curator
execute store result score #sv_cmp_6 dw.guide run scoreboard players get #party dw.o_press_the_case
execute store result score #sv_cmp_7 dw.guide run scoreboard players get #party dw.o_take_the_emeralds
execute store result score #sv_cmp_8 dw.guide run scoreboard players get #party dw.o_reach_the_counter
execute store result score #sv_cmp_9 dw.guide run scoreboard players get #party dw.o_lay_an_emerald
execute store result score #sv_cmp_10 dw.guide run scoreboard players get #party dw.o_take_the_seal
execute store result score #sv_cmp_11 dw.guide run scoreboard players get #party dw.o_take_the_second_seal
execute store result score #sv_cmp_12 dw.guide run scoreboard players get #party dw.o_raise_the_seal
execute store result score #sv_cmp_13 dw.guide run scoreboard players get #party dw.f_mark_struck
execute store result score #sv_cmp_14 dw.guide run scoreboard players get #party dw.f_hall_sealed
scoreboard players set #party dw.qa_near_hall 0
scoreboard players set #party dw.qa_far_hall 0
scoreboard players set #party dw.qa_the_reliquary 0
scoreboard players set #party dw.qa_long_hall 0
scoreboard players set #party dw.qa_near_hall 1
scoreboard players set #party dw.mode 0
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #party dw.o_press_the_case 1
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #party dw.o_reach_the_counter 1
scoreboard players set #party dw.o_lay_an_emerald 1
scoreboard players set #party dw.o_take_the_seal 0
scoreboard players set #party dw.o_take_the_second_seal 0
scoreboard players set #party dw.o_raise_the_seal 0
scoreboard players set #party dw.f_mark_struck 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set #party dw.f_mark_struck 1
scoreboard players set #party dw.f_hall_sealed 0
scoreboard players set @s dw.track 0
function gallery:compass_give
function gallery:compass_refresh
assert score @s dw.track matches 6
execute store result score #cmp_aa dw.guide if items entity @s container.* minecraft:compass[minecraft:lodestone_tracker={target:{pos:[I;12,68,1],dimension:"minecraft:overworld"},tracked:false}]
execute store result score #cmp_ab dw.guide if items entity @s weapon.offhand minecraft:compass[minecraft:lodestone_tracker={target:{pos:[I;12,68,1],dimension:"minecraft:overworld"},tracked:false}]
scoreboard players operation #cmp_a dw.guide = #cmp_aa dw.guide
scoreboard players operation #cmp_a dw.guide += #cmp_ab dw.guide
assert score #cmp_a dw.guide matches 1
function gallery:compass_menu
execute store result score #cmp_m dw.guide run data get storage gallery:guide menu.dialog.actions
assert score #cmp_m dw.guide matches 2
execute store result score #cmp_k dw.guide if data storage gallery:guide menu.dialog.actions[{action:{command:"trigger dw.cpick set 6"}}]
assert score #cmp_k dw.guide matches 1
execute store result score #cmp_k dw.guide if data storage gallery:guide menu.dialog.actions[{action:{command:"trigger dw.cpick set 7"}}]
assert score #cmp_k dw.guide matches 1
scoreboard players set @s dw.cpick 7
function gallery:compass_pick
assert score @s dw.track matches 7
assert score @s dw.cpick matches 0
execute store result score #cmp_ba dw.guide if items entity @s container.* minecraft:compass[minecraft:lodestone_tracker={target:{pos:[I;14,68,1],dimension:"minecraft:overworld"},tracked:false}]
execute store result score #cmp_bb dw.guide if items entity @s weapon.offhand minecraft:compass[minecraft:lodestone_tracker={target:{pos:[I;14,68,1],dimension:"minecraft:overworld"},tracked:false}]
scoreboard players operation #cmp_b dw.guide = #cmp_ba dw.guide
scoreboard players operation #cmp_b dw.guide += #cmp_bb dw.guide
assert score #cmp_b dw.guide matches 1
scoreboard players set @s dw.cpick 6
function gallery:compass_pick
assert score @s dw.track matches 6
scoreboard players set #party dw.o_take_the_seal 1
scoreboard players set #party dw.o_take_the_second_seal 1
scoreboard players set #party dw.qa_near_hall 0
function gallery:compass_refresh
assert score @s dw.track matches 0
execute store result score #cmp_sa dw.guide if items entity @s container.* minecraft:compass[minecraft:lodestone_tracker={tracked:false}]
execute store result score #cmp_sb dw.guide if items entity @s weapon.offhand minecraft:compass[minecraft:lodestone_tracker={tracked:false}]
scoreboard players operation #cmp_s dw.guide = #cmp_sa dw.guide
scoreboard players operation #cmp_s dw.guide += #cmp_sb dw.guide
assert score #cmp_s dw.guide matches 1
clear @s
function gallery:compass_refresh
function gallery:compass_refresh
execute store result score #cmp_ga dw.guide if items entity @s container.* minecraft:compass[custom_data~{dw_compass:1b}]
execute store result score #cmp_gb dw.guide if items entity @s weapon.offhand minecraft:compass[custom_data~{dw_compass:1b}]
scoreboard players operation #cmp_g dw.guide = #cmp_ga dw.guide
scoreboard players operation #cmp_g dw.guide += #cmp_gb dw.guide
assert score #cmp_g dw.guide matches 1
scoreboard players operation #party dw.qa_near_hall = #sv_cmp_0 dw.guide
scoreboard players operation #party dw.qa_far_hall = #sv_cmp_1 dw.guide
scoreboard players operation #party dw.qa_the_reliquary = #sv_cmp_2 dw.guide
scoreboard players operation #party dw.qa_long_hall = #sv_cmp_3 dw.guide
scoreboard players operation #party dw.mode = #sv_cmp_4 dw.guide
scoreboard players operation #party dw.o_hear_the_curator = #sv_cmp_5 dw.guide
scoreboard players operation #party dw.o_press_the_case = #sv_cmp_6 dw.guide
scoreboard players operation #party dw.o_take_the_emeralds = #sv_cmp_7 dw.guide
scoreboard players operation #party dw.o_reach_the_counter = #sv_cmp_8 dw.guide
scoreboard players operation #party dw.o_lay_an_emerald = #sv_cmp_9 dw.guide
scoreboard players operation #party dw.o_take_the_seal = #sv_cmp_10 dw.guide
scoreboard players operation #party dw.o_take_the_second_seal = #sv_cmp_11 dw.guide
scoreboard players operation #party dw.o_raise_the_seal = #sv_cmp_12 dw.guide
scoreboard players operation #party dw.f_mark_struck = #sv_cmp_13 dw.guide
scoreboard players operation #party dw.f_hall_sealed = #sv_cmp_14 dw.guide
clear @s
