#> The Gallery: the highlight on `obj/take-the-emeralds` lights within 6 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_o_take_the_emeralds
scoreboard players set #hl_o_take_the_emeralds dw.guide 1
function gallery:hl_off_o_take_the_emeralds
tp @a[tag=dw_pt_o_take_the_emeralds,limit=1] 21.5 67.0 9.5
scoreboard players set #gs_take_the_emeralds dw.guide 0
function gallery:hl_poll_o_take_the_emeralds
execute store result score #o_take_the_emeralds_n dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds,nbt={Glowing:1b}]
assert score #o_take_the_emeralds_n dw.guide matches 0
execute store result score #o_take_the_emeralds_xu dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds]
assert score #o_take_the_emeralds_xu dw.guide matches 0
scoreboard players set #gs_take_the_emeralds dw.guide 1
function gallery:hl_poll_o_take_the_emeralds
execute store result score #o_take_the_emeralds_n dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds,nbt={Glowing:1b}]
assert score #o_take_the_emeralds_n dw.guide matches 1..
execute store result score #o_take_the_emeralds_p0 dw.guide if entity @e[type=minecraft:item_display,tag=dw_hl_o_take_the_emeralds,x=16.5,y=67.5,z=9.5,distance=..0.001]
assert score #o_take_the_emeralds_p0 dw.guide matches 1
execute store result score #o_take_the_emeralds_pn dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds]
assert score #o_take_the_emeralds_pn dw.guide matches 1
tp @a[tag=dw_pt_o_take_the_emeralds,limit=1] 24.5 67.0 9.5
execute positioned 16.5 67.5 9.5 run tag @a[distance=..7,tag=!dw_cutscene] add dw_pt_hold_o_take_the_emeralds
tag @a[tag=dw_pt_hold_o_take_the_emeralds] add dw_cutscene
function gallery:hl_poll_o_take_the_emeralds
tag @a[tag=dw_pt_hold_o_take_the_emeralds] remove dw_cutscene
tag @a[tag=dw_pt_hold_o_take_the_emeralds] remove dw_pt_hold_o_take_the_emeralds
execute store result score #o_take_the_emeralds_n dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds,nbt={Glowing:1b}]
assert score #o_take_the_emeralds_n dw.guide matches 0
execute store result score #o_take_the_emeralds_xf dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds]
assert score #o_take_the_emeralds_xf dw.guide matches 0
function gallery:hl_off_o_take_the_emeralds
