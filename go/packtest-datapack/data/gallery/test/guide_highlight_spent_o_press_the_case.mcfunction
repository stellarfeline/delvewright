#> The Gallery: the highlight on `obj/press-the-case` leaves the world when it completes (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_hs_o_press_the_case
execute store result score #sv_hso_press_the_case_0 dw.guide run scoreboard players get #party dw.o_press_the_case
scoreboard players set #party dw.o_press_the_case 0
scoreboard players set #gs_press_the_case dw.guide 1
scoreboard players set #hl_o_press_the_case dw.guide 1
function gallery:hl_off_o_press_the_case
tp @a[tag=dw_pt_hs_o_press_the_case,limit=1] 10.5 67.0 6.5
function gallery:hl_poll_o_press_the_case
execute store result score #o_press_the_case_sl dw.guide if entity @e[tag=dw_hl_o_press_the_case]
assert score #o_press_the_case_sl dw.guide matches 1
execute as @a[tag=dw_pt_hs_o_press_the_case,limit=1] at @s run function gallery:complete_o_press_the_case
execute store result score #o_press_the_case_sc dw.guide if entity @e[tag=dw_hl_o_press_the_case]
assert score #o_press_the_case_sc dw.guide matches 0
function gallery:guide_scan
function gallery:hl_poll_o_press_the_case
execute store result score #o_press_the_case_st dw.guide if entity @e[tag=dw_hl_o_press_the_case]
assert score #o_press_the_case_st dw.guide matches 0
function gallery:hl_off_o_press_the_case
scoreboard players operation #party dw.o_press_the_case = #sv_hso_press_the_case_0 dw.guide
function gallery:guide_scan
# The pressables this template's drive may have written, laid back.
setblock 15 67 9 minecraft:stone_button[face=floor,facing=north]
