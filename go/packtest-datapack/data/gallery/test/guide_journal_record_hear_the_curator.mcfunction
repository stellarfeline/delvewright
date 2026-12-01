#> The Gallery: `obj/hear-the-curator`'s finished entry shows its head and exactly the lines the story wrote, once it settles (spec-0137 §5)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_jrec_0 dw.guide run scoreboard players get #party dw.o_hear_the_curator
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #party dw.o_hear_the_curator 0
scoreboard players set #jr_hear_the_curator.2 dw.guide 1
scoreboard players set #jr_hear_the_curator.1 dw.guide 1
scoreboard players set #jr_hear_the_curator.3 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #jr_hear_the_curator.2 dw.guide 0
scoreboard players set #jr_hear_the_curator.1 dw.guide 0
scoreboard players set #jr_hear_the_curator.3 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #jr_hear_the_curator.2 dw.guide 1
scoreboard players set #jr_hear_the_curator.1 dw.guide 0
scoreboard players set #jr_hear_the_curator.3 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #jr_hear_the_curator.2 dw.guide 0
scoreboard players set #jr_hear_the_curator.1 dw.guide 1
scoreboard players set #jr_hear_the_curator.3 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #jr_hear_the_curator.2 dw.guide 0
scoreboard players set #jr_hear_the_curator.1 dw.guide 0
scoreboard players set #jr_hear_the_curator.3 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
scoreboard players set #party dw.o_hear_the_curator 1
scoreboard players set #jr_hear_the_curator.2 dw.guide 1
scoreboard players set #jr_hear_the_curator.1 dw.guide 1
scoreboard players set #jr_hear_the_curator.3 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.near-hall.hear-the-curator.title",fallback:"Talk to the Curator"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.1.fx.7.outcome",fallback:"We stopped and read the label, as the Curator asked."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.near-hall.oc.press-the-case.5.outcome",fallback:"We left the label's words with her, and she nodded as if we had paid."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.dlg.curator.curator-root.opt.2.fx.7.outcome",fallback:"We walked past the label without reading it."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
scoreboard players set #jr_hear_the_curator.2 dw.guide 0
scoreboard players set #jr_hear_the_curator.1 dw.guide 0
scoreboard players set #jr_hear_the_curator.3 dw.guide 0
scoreboard players operation #party dw.o_hear_the_curator = #sv_jrec_0 dw.guide
clear @s
