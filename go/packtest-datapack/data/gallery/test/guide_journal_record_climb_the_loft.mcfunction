#> The Gallery: `obj/climb-the-loft`'s finished entry shows its head and exactly the lines the story wrote, once it settles (spec-0137 §5)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
execute store result score #sv_jrec_0 dw.guide run scoreboard players get #party dw.os_climb_the_loft
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #party dw.os_climb_the_loft 0
scoreboard players set #jr_climb_the_loft.1 dw.guide 1
scoreboard players set #jr_climb_the_loft.2 dw.guide 1
scoreboard players set #jr_climb_the_loft.3 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.os_climb_the_loft 1
scoreboard players set #jr_climb_the_loft.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.2 dw.guide 0
scoreboard players set #jr_climb_the_loft.3 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.os_climb_the_loft 1
scoreboard players set #jr_climb_the_loft.1 dw.guide 1
scoreboard players set #jr_climb_the_loft.2 dw.guide 0
scoreboard players set #jr_climb_the_loft.3 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.os_climb_the_loft 1
scoreboard players set #jr_climb_the_loft.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.2 dw.guide 1
scoreboard players set #jr_climb_the_loft.3 dw.guide 0
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
scoreboard players set #party dw.os_climb_the_loft 1
scoreboard players set #jr_climb_the_loft.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.2 dw.guide 0
scoreboard players set #jr_climb_the_loft.3 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 0
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
scoreboard players set #party dw.os_climb_the_loft 1
scoreboard players set #jr_climb_the_loft.1 dw.guide 1
scoreboard players set #jr_climb_the_loft.2 dw.guide 1
scoreboard players set #jr_climb_the_loft.3 dw.guide 1
function gallery:journal_rewrite
execute store result score #jrec_ha dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}}]
execute store result score #jrec_hb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{strikethrough:1b,translate:"delve.gallery.obj.far-hall.climb-the-loft.title",fallback:"Climb to the mezzanine"}]}]
scoreboard players operation #jrec_h dw.guide = #jrec_ha dw.guide
scoreboard players operation #jrec_h dw.guide += #jrec_hb dw.guide
assert score #jrec_h dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.oc.climb-the-loft.0.outcome",fallback:"We climbed while the lamps still burned."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.fx.far-hall.ox.climb-the-loft.3.outcome",fallback:"We were too slow; the lamps went out before we climbed."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
execute store result score #jrec_la dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{raw:{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}}]
execute store result score #jrec_lb dw.guide if data entity @s Inventory[{components:{"minecraft:custom_data":{dw_journal:1b}}}].components."minecraft:written_book_content".pages[{extra:[{translate:"delve.gallery.wave.loft-bat.on_kill.0.outcome",fallback:"We brought down the bat that kept the loft's lamps, and the mezzanine stayed dark to us."}]}]
scoreboard players operation #jrec_l dw.guide = #jrec_la dw.guide
scoreboard players operation #jrec_l dw.guide += #jrec_lb dw.guide
assert score #jrec_l dw.guide matches 1
scoreboard players set #jr_climb_the_loft.1 dw.guide 0
scoreboard players set #jr_climb_the_loft.2 dw.guide 0
scoreboard players set #jr_climb_the_loft.3 dw.guide 0
scoreboard players operation #party dw.os_climb_the_loft = #sv_jrec_0 dw.guide
clear @s
