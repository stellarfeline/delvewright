#> The Gallery: the highlight on `obj/clear-the-muster` lights within 8 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_o_clear_the_muster
summon minecraft:armor_stand 15.5 67.0 19.5 {Invisible:1b,NoGravity:1b,Tags:["dw_wave_muster","dw_pt_hlw"]}
scoreboard players set #hl_o_clear_the_muster dw.guide 1
function gallery:hl_off_o_clear_the_muster
tp @a[tag=dw_pt_o_clear_the_muster,limit=1] 22.5 67.0 19.5
scoreboard players set #gs_clear_the_muster dw.guide 0
function gallery:hl_poll_o_clear_the_muster
execute store result score #o_clear_the_muster_n dw.guide if entity @e[tag=dw_wave_muster,type=!minecraft:interaction,team=dw_hl]
assert score #o_clear_the_muster_n dw.guide matches 0
scoreboard players set #gs_clear_the_muster dw.guide 1
function gallery:hl_poll_o_clear_the_muster
execute store result score #o_clear_the_muster_n dw.guide if entity @e[tag=dw_wave_muster,type=!minecraft:interaction,team=dw_hl]
assert score #o_clear_the_muster_n dw.guide matches 1..
tp @a[tag=dw_pt_o_clear_the_muster,limit=1] 25.5 67.0 19.5
execute as @e[tag=dw_wave_muster] at @s run tag @a[distance=..9,tag=!dw_cutscene] add dw_pt_hold_o_clear_the_muster
tag @a[tag=dw_pt_hold_o_clear_the_muster] add dw_cutscene
function gallery:hl_poll_o_clear_the_muster
tag @a[tag=dw_pt_hold_o_clear_the_muster] remove dw_cutscene
tag @a[tag=dw_pt_hold_o_clear_the_muster] remove dw_pt_hold_o_clear_the_muster
execute store result score #o_clear_the_muster_n dw.guide if entity @e[tag=dw_wave_muster,type=!minecraft:interaction,team=dw_hl]
assert score #o_clear_the_muster_n dw.guide matches 0
function gallery:hl_off_o_clear_the_muster
kill @e[tag=dw_pt_hlw]
