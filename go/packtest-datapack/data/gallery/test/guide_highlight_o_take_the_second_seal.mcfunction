#> The Gallery: the highlight on `obj/take-the-second-seal` lights within 6 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_o_take_the_second_seal
function gallery:holder_second_seal_frame
scoreboard players set #hl_o_take_the_second_seal dw.guide 1
function gallery:hl_off_o_take_the_second_seal
tp @a[tag=dw_pt_o_take_the_second_seal,limit=1] 19.5 68.0 1.5
scoreboard players set #gs_take_the_second_seal dw.guide 0
function gallery:hl_poll_o_take_the_second_seal
execute store result score #o_take_the_second_seal_n dw.guide if entity @e[tag=dw_holder_second_seal_frame,team=dw_hl,nbt={Glowing:1b}]
assert score #o_take_the_second_seal_n dw.guide matches 0
scoreboard players set #gs_take_the_second_seal dw.guide 1
function gallery:hl_poll_o_take_the_second_seal
execute store result score #o_take_the_second_seal_n dw.guide if entity @e[tag=dw_holder_second_seal_frame,team=dw_hl,nbt={Glowing:1b}]
assert score #o_take_the_second_seal_n dw.guide matches 1..
tp @a[tag=dw_pt_o_take_the_second_seal,limit=1] 22.5 68.0 1.5
execute positioned 14.5 68.5 1.5 run tag @a[distance=..7,tag=!dw_cutscene] add dw_pt_hold_o_take_the_second_seal
tag @a[tag=dw_pt_hold_o_take_the_second_seal] add dw_cutscene
function gallery:hl_poll_o_take_the_second_seal
tag @a[tag=dw_pt_hold_o_take_the_second_seal] remove dw_cutscene
tag @a[tag=dw_pt_hold_o_take_the_second_seal] remove dw_pt_hold_o_take_the_second_seal
execute store result score #o_take_the_second_seal_n dw.guide if entity @e[tag=dw_holder_second_seal_frame,team=dw_hl,nbt={Glowing:1b}]
assert score #o_take_the_second_seal_n dw.guide matches 0
function gallery:hl_off_o_take_the_second_seal
