#> The Gallery: the highlight on `obj/hear-the-curator` lights within 6 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_o_hear_the_curator
scoreboard players set #hl_o_hear_the_curator dw.guide 1
function gallery:hl_off_o_hear_the_curator
tp @a[tag=dw_pt_o_hear_the_curator,limit=1] 15.5 67.0 5.5
scoreboard players set #gs_hear_the_curator dw.guide 0
function gallery:hl_poll_o_hear_the_curator
execute store result score #o_hear_the_curator_n dw.guide if entity @e[tag=dw_npc_curator,type=!minecraft:interaction,team=dw_hl]
assert score #o_hear_the_curator_n dw.guide matches 0
scoreboard players set #gs_hear_the_curator dw.guide 1
function gallery:hl_poll_o_hear_the_curator
execute store result score #o_hear_the_curator_n dw.guide if entity @e[tag=dw_npc_curator,type=!minecraft:interaction,team=dw_hl]
assert score #o_hear_the_curator_n dw.guide matches 1..
tp @a[tag=dw_pt_o_hear_the_curator,limit=1] 18.5 67.0 5.5
execute as @e[tag=dw_npc_curator,type=!minecraft:interaction] at @s run tag @a[distance=..7,tag=!dw_cutscene] add dw_pt_hold_o_hear_the_curator
tag @a[tag=dw_pt_hold_o_hear_the_curator] add dw_cutscene
function gallery:hl_poll_o_hear_the_curator
tag @a[tag=dw_pt_hold_o_hear_the_curator] remove dw_cutscene
tag @a[tag=dw_pt_hold_o_hear_the_curator] remove dw_pt_hold_o_hear_the_curator
execute store result score #o_hear_the_curator_n dw.guide if entity @e[tag=dw_npc_curator,type=!minecraft:interaction,team=dw_hl]
assert score #o_hear_the_curator_n dw.guide matches 0
function gallery:hl_off_o_hear_the_curator
