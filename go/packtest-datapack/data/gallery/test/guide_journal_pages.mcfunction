#> The Gallery: the journal lists `obj/take-the-seal` while it is open, marks it when followed, and strikes it through when done (spec-0104 §8)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_jnl_0 dw.guide run scoreboard players get #party dw.qa_near_hall
execute store result score #sv_jnl_1 dw.guide run scoreboard players get #party dw.qa_far_hall
execute store result score #sv_jnl_2 dw.guide run scoreboard players get #party dw.qa_the_reliquary
execute store result score #sv_jnl_3 dw.guide run scoreboard players get #party dw.qa_long_hall
execute store result score #sv_jnl_4 dw.guide run scoreboard players get #party dw.mode
execute store result score #sv_jnl_5 dw.guide run scoreboard players get #party dw.o_hear_the_curator
execute store result score #sv_jnl_6 dw.guide run scoreboard players get #party dw.o_press_the_case
execute store result score #sv_jnl_7 dw.guide run scoreboard players get #party dw.o_take_the_emeralds
execute store result score #sv_jnl_8 dw.guide run scoreboard players get #party dw.o_reach_the_counter
execute store result score #sv_jnl_9 dw.guide run scoreboard players get #party dw.o_lay_an_emerald
execute store result score #sv_jnl_10 dw.guide run scoreboard players get #party dw.o_take_the_seal
execute store result score #sv_jnl_11 dw.guide run scoreboard players get #party dw.o_take_the_second_seal
execute store result score #sv_jnl_12 dw.guide run scoreboard players get #party dw.o_raise_the_seal
execute store result score #sv_jnl_13 dw.guide run scoreboard players get #party dw.f_mark_struck
execute store result score #sv_jnl_14 dw.guide run scoreboard players get #party dw.f_hall_sealed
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
scoreboard players set @s dw.track 0
function gallery:journal_rewrite
execute store result score #jnl_h dw.guide if items entity @s container.* minecraft:written_book[custom_data~{dw_journal:1b}]
assert score #jnl_h dw.guide matches 1
execute store result score #jnl_oa dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.delvewright.ui.journal.open",fallback:"To do"},{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}}]
execute store result score #jnl_ob dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.delvewright.ui.journal.open",fallback:"To do"},{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}]
scoreboard players operation #jnl_o dw.guide = #jnl_oa dw.guide
scoreboard players operation #jnl_o dw.guide += #jnl_ob dw.guide
assert score #jnl_o dw.guide matches 1
execute store result score #jnl_da dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}}]
execute store result score #jnl_db dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}]
scoreboard players operation #jnl_d dw.guide = #jnl_da dw.guide
scoreboard players operation #jnl_d dw.guide += #jnl_db dw.guide
assert score #jnl_d dw.guide matches 0
execute store result score #jnl_ma dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"},{translate:"delve.gallery.delvewright.ui.journal.following",fallback:"◆ You are following this."}]}}]
execute store result score #jnl_mb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"},{translate:"delve.gallery.delvewright.ui.journal.following",fallback:"◆ You are following this."}]}]
scoreboard players operation #jnl_m dw.guide = #jnl_ma dw.guide
scoreboard players operation #jnl_m dw.guide += #jnl_mb dw.guide
assert score #jnl_m dw.guide matches 0
scoreboard players set @s dw.track 6
function gallery:journal_rewrite
execute store result score #jnl_ma dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"},{translate:"delve.gallery.delvewright.ui.journal.following",fallback:"◆ You are following this."}]}}]
execute store result score #jnl_mb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"},{translate:"delve.gallery.delvewright.ui.journal.following",fallback:"◆ You are following this."}]}]
scoreboard players operation #jnl_m dw.guide = #jnl_ma dw.guide
scoreboard players operation #jnl_m dw.guide += #jnl_mb dw.guide
assert score #jnl_m dw.guide matches 1
scoreboard players set #party dw.o_take_the_seal 1
function gallery:journal_rewrite
execute store result score #jnl_oa dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.delvewright.ui.journal.open",fallback:"To do"},{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}}]
execute store result score #jnl_ob dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.delvewright.ui.journal.open",fallback:"To do"},{bold:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}]
scoreboard players operation #jnl_o dw.guide = #jnl_oa dw.guide
scoreboard players operation #jnl_o dw.guide += #jnl_ob dw.guide
assert score #jnl_o dw.guide matches 0
execute store result score #jnl_da dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}}]
execute store result score #jnl_db dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-seal.title",fallback:"Take the seal"}]}]
scoreboard players operation #jnl_d dw.guide = #jnl_da dw.guide
scoreboard players operation #jnl_d dw.guide += #jnl_db dw.guide
assert score #jnl_d dw.guide matches 1
scoreboard players operation #party dw.qa_near_hall = #sv_jnl_0 dw.guide
scoreboard players operation #party dw.qa_far_hall = #sv_jnl_1 dw.guide
scoreboard players operation #party dw.qa_the_reliquary = #sv_jnl_2 dw.guide
scoreboard players operation #party dw.qa_long_hall = #sv_jnl_3 dw.guide
scoreboard players operation #party dw.mode = #sv_jnl_4 dw.guide
scoreboard players operation #party dw.o_hear_the_curator = #sv_jnl_5 dw.guide
scoreboard players operation #party dw.o_press_the_case = #sv_jnl_6 dw.guide
scoreboard players operation #party dw.o_take_the_emeralds = #sv_jnl_7 dw.guide
scoreboard players operation #party dw.o_reach_the_counter = #sv_jnl_8 dw.guide
scoreboard players operation #party dw.o_lay_an_emerald = #sv_jnl_9 dw.guide
scoreboard players operation #party dw.o_take_the_seal = #sv_jnl_10 dw.guide
scoreboard players operation #party dw.o_take_the_second_seal = #sv_jnl_11 dw.guide
scoreboard players operation #party dw.o_raise_the_seal = #sv_jnl_12 dw.guide
scoreboard players operation #party dw.f_mark_struck = #sv_jnl_13 dw.guide
scoreboard players operation #party dw.f_hall_sealed = #sv_jnl_14 dw.guide
clear @s
