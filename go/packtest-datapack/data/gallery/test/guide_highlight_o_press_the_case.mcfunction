#> The Gallery: the highlight on `obj/press-the-case` lights within 6 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_o_press_the_case
scoreboard players set #hl_o_press_the_case dw.guide 1
function gallery:hl_off_o_press_the_case
tp @a[tag=dw_pt_o_press_the_case,limit=1] 10.5 67.0 6.5
scoreboard players set #gs_press_the_case dw.guide 0
function gallery:hl_poll_o_press_the_case
execute store result score #o_press_the_case_n dw.guide if entity @e[tag=dw_hl_o_press_the_case,nbt={Glowing:1b}]
assert score #o_press_the_case_n dw.guide matches 0
execute store result score #o_press_the_case_xu dw.guide if entity @e[tag=dw_hl_o_press_the_case]
assert score #o_press_the_case_xu dw.guide matches 0
scoreboard players set #gs_press_the_case dw.guide 1
function gallery:hl_poll_o_press_the_case
execute store result score #o_press_the_case_n dw.guide if entity @e[tag=dw_hl_o_press_the_case,nbt={Glowing:1b}]
assert score #o_press_the_case_n dw.guide matches 1..
execute store result score #o_press_the_case_p0 dw.guide if entity @e[type=minecraft:block_display,tag=dw_hl_o_press_the_case,x=15.0,y=67.0,z=9.0,distance=..0.001]
assert score #o_press_the_case_p0 dw.guide matches 1
execute store result score #o_press_the_case_pn dw.guide if entity @e[tag=dw_hl_o_press_the_case]
assert score #o_press_the_case_pn dw.guide matches 1
tp @a[tag=dw_pt_o_press_the_case,limit=1] 23.5 67.0 9.5
execute positioned 15.5 67.5 9.5 run tag @a[distance=..7,tag=!dw_cutscene] add dw_pt_hold_o_press_the_case
tag @a[tag=dw_pt_hold_o_press_the_case] add dw_cutscene
function gallery:hl_poll_o_press_the_case
tag @a[tag=dw_pt_hold_o_press_the_case] remove dw_cutscene
tag @a[tag=dw_pt_hold_o_press_the_case] remove dw_pt_hold_o_press_the_case
execute store result score #o_press_the_case_n dw.guide if entity @e[tag=dw_hl_o_press_the_case,nbt={Glowing:1b}]
assert score #o_press_the_case_n dw.guide matches 0
execute store result score #o_press_the_case_xf dw.guide if entity @e[tag=dw_hl_o_press_the_case]
assert score #o_press_the_case_xf dw.guide matches 0
function gallery:hl_off_o_press_the_case
