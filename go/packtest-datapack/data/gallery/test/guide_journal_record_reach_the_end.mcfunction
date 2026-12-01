#> The Gallery: `obj/reach-the-end`'s finished entry shows its head and exactly the lines the story wrote, once it settles (spec-0137 §5)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_jrec_0 dw.guide run scoreboard players get #party dw.o_reach_the_end
scoreboard players set #party dw.o_reach_the_end 0
scoreboard players set #party dw.o_reach_the_end 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.reach-the-end.title",fallback:"Reach the end of the hall"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.reach-the-end.title",fallback:"Reach the end of the hall"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 0
scoreboard players set #party dw.o_reach_the_end 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.reach-the-end.title",fallback:"Reach the end of the hall"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.reach-the-end.title",fallback:"Reach the end of the hall"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
scoreboard players set #party dw.o_reach_the_end 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.reach-the-end.title",fallback:"Reach the end of the hall"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.reach-the-end.title",fallback:"Reach the end of the hall"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
scoreboard players operation #party dw.o_reach_the_end = #sv_jrec_0 dw.guide
clear @s
