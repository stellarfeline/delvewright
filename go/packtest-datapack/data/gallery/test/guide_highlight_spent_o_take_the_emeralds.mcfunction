#> The Gallery: the highlight on `obj/take-the-emeralds` leaves the world when it completes (spec-0104 §7.3)
# @environment gallery:solo/guide_highlight_spent_o_take_the_emeralds
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_hs_o_take_the_emeralds
execute store result score #sv_hso_take_the_emeralds_0 dw.guide run scoreboard players get #party dw.o_take_the_emeralds
scoreboard players set #party dw.o_take_the_emeralds 0
scoreboard players set #gs_take_the_emeralds dw.guide 1
scoreboard players set #hl_o_take_the_emeralds dw.guide 1
function gallery:hl_off_o_take_the_emeralds
tp @a[tag=dw_pt_hs_o_take_the_emeralds,limit=1] 21.5 67.0 9.5
function gallery:hl_poll_o_take_the_emeralds
execute store result score #o_take_the_emeralds_sl dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds]
assert score #o_take_the_emeralds_sl dw.guide matches 1
execute as @a[tag=dw_pt_hs_o_take_the_emeralds,limit=1] at @s run function gallery:complete_o_take_the_emeralds
execute store result score #o_take_the_emeralds_sc dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds]
assert score #o_take_the_emeralds_sc dw.guide matches 0
function gallery:guide_scan
function gallery:hl_poll_o_take_the_emeralds
execute store result score #o_take_the_emeralds_st dw.guide if entity @e[tag=dw_hl_o_take_the_emeralds]
assert score #o_take_the_emeralds_st dw.guide matches 0
function gallery:hl_off_o_take_the_emeralds
scoreboard players operation #party dw.o_take_the_emeralds = #sv_hso_take_the_emeralds_0 dw.guide
function gallery:guide_scan
