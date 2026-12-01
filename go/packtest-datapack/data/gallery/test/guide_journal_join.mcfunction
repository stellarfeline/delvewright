#> The Gallery: a player who joins is given a journal written from the current state (spec-0104 §8.4)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
execute store result score #sv_jjn_0 dw.guide run scoreboard players get #party dw.qa_near_hall
execute store result score #sv_jjn_1 dw.guide run scoreboard players get #party dw.qa_far_hall
execute store result score #sv_jjn_2 dw.guide run scoreboard players get #party dw.qa_the_reliquary
execute store result score #sv_jjn_3 dw.guide run scoreboard players get #party dw.qa_long_hall
execute store result score #sv_jjn_4 dw.guide run scoreboard players get #party dw.mode
execute store result score #sv_jjn_5 dw.guide run scoreboard players get #party dw.o_hear_the_curator
execute store result score #sv_jjn_6 dw.guide run scoreboard players get #party dw.o_press_the_case
execute store result score #sv_jjn_7 dw.guide run scoreboard players get #party dw.o_take_the_emeralds
execute store result score #sv_jjn_8 dw.guide run scoreboard players get #party dw.o_reach_the_counter
execute store result score #sv_jjn_9 dw.guide run scoreboard players get #party dw.o_lay_an_emerald
execute store result score #sv_jjn_10 dw.guide run scoreboard players get #party dw.o_take_the_seal
execute store result score #sv_jjn_11 dw.guide run scoreboard players get #party dw.o_take_the_second_seal
execute store result score #sv_jjn_12 dw.guide run scoreboard players get #party dw.o_raise_the_seal
execute store result score #sv_jjn_13 dw.guide run scoreboard players get #party dw.f_mark_struck
execute store result score #sv_jjn_14 dw.guide run scoreboard players get #party dw.f_hall_sealed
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
scoreboard players set #party dw.o_take_the_second_seal 1
scoreboard players set #party dw.o_raise_the_seal 0
scoreboard players set #party dw.f_mark_struck 1
scoreboard players set #party dw.f_hall_sealed 0
tag @s remove dw_guide_seeded
function gallery:guide_seed
function gallery:guide_refresh
execute store result score #jjn_oa dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.delvewright.ui.journal.open",fallback:"To do"},{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}}]
execute store result score #jjn_ob dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.delvewright.ui.journal.open",fallback:"To do"},{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}]
scoreboard players operation #jjn_o dw.guide = #jjn_oa dw.guide
scoreboard players operation #jjn_o dw.guide += #jjn_ob dw.guide
assert score #jjn_o dw.guide matches 1
scoreboard players operation #party dw.qa_near_hall = #sv_jjn_0 dw.guide
scoreboard players operation #party dw.qa_far_hall = #sv_jjn_1 dw.guide
scoreboard players operation #party dw.qa_the_reliquary = #sv_jjn_2 dw.guide
scoreboard players operation #party dw.qa_long_hall = #sv_jjn_3 dw.guide
scoreboard players operation #party dw.mode = #sv_jjn_4 dw.guide
scoreboard players operation #party dw.o_hear_the_curator = #sv_jjn_5 dw.guide
scoreboard players operation #party dw.o_press_the_case = #sv_jjn_6 dw.guide
scoreboard players operation #party dw.o_take_the_emeralds = #sv_jjn_7 dw.guide
scoreboard players operation #party dw.o_reach_the_counter = #sv_jjn_8 dw.guide
scoreboard players operation #party dw.o_lay_an_emerald = #sv_jjn_9 dw.guide
scoreboard players operation #party dw.o_take_the_seal = #sv_jjn_10 dw.guide
scoreboard players operation #party dw.o_take_the_second_seal = #sv_jjn_11 dw.guide
scoreboard players operation #party dw.o_raise_the_seal = #sv_jjn_12 dw.guide
scoreboard players operation #party dw.f_mark_struck = #sv_jjn_13 dw.guide
scoreboard players operation #party dw.f_hall_sealed = #sv_jjn_14 dw.guide
clear @s
