#> The Gallery: a dropped journal is removed and given back (spec-0104 §8.4)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
clear @s
function gallery:guide_seed
summon minecraft:item ~ ~1 ~ {Item:{id:"minecraft:written_book",count:1,components:{"minecraft:custom_data":{dw_journal:1b}}},Tags:["dw_pt_jdrop"]}
function gallery:guide_strays
execute store result score #jdrop_e dw.guide if entity @e[type=minecraft:item,tag=dw_pt_jdrop]
assert score #jdrop_e dw.guide matches 0
function gallery:journal_rewrite
execute store result score #jdrop_h dw.guide if items entity @s container.* minecraft:written_book[custom_data~{dw_journal:1b}]
assert score #jdrop_h dw.guide matches 1
clear @s
