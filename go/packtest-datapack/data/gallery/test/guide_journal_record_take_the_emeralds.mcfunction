#> The Gallery: `obj/take-the-emeralds`'s finished entry shows its head and exactly the lines the story wrote, once it settles (spec-0137 §5)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_jrec_0 dw.guide run scoreboard players get #party dw.o_take_the_emeralds
scoreboard players set #party dw.o_take_the_emeralds 0
scoreboard players set #party dw.o_take_the_emeralds 0
scoreboard players set #jr_take_the_emeralds.1 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #jr_take_the_emeralds.1 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #jr_take_the_emeralds.1 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
scoreboard players set #party dw.o_take_the_emeralds 1
scoreboard players set #jr_take_the_emeralds.1 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.take-the-emeralds.title",fallback:"Take the emeralds"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.trig.read-the-label.1.outcome",fallback:"We read the label under the case before we took a single stone."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
scoreboard players set #jr_take_the_emeralds.1 dw.guide 0
scoreboard players operation #party dw.o_take_the_emeralds = #sv_jrec_0 dw.guide
clear @s
