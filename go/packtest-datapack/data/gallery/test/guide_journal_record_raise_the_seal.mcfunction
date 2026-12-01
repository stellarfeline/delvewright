#> The Gallery: `obj/raise-the-seal`'s finished entry shows its head and exactly the lines the story wrote, once it settles (spec-0137 §5)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_jrec_0 dw.guide run scoreboard players get #party dw.o_raise_the_seal
scoreboard players set #party dw.o_raise_the_seal 0
scoreboard players set #party dw.o_raise_the_seal 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.raise-the-seal.title",fallback:"Take the seal up in the hall"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.raise-the-seal.title",fallback:"Take the seal up in the hall"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 0
scoreboard players set #party dw.o_raise_the_seal 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.raise-the-seal.title",fallback:"Take the seal up in the hall"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.raise-the-seal.title",fallback:"Take the seal up in the hall"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
scoreboard players set #party dw.o_raise_the_seal 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.raise-the-seal.title",fallback:"Take the seal up in the hall"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.raise-the-seal.title",fallback:"Take the seal up in the hall"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
scoreboard players operation #party dw.o_raise_the_seal = #sv_jrec_0 dw.guide
clear @s
