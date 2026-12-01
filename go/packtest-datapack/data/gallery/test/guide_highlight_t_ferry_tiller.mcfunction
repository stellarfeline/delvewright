#> The Gallery: the highlight on `trigger/ferry-tiller` lights within 5 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_t_ferry_tiller
execute store result score #sv_hlt_ferry_tiller_0 dw.guide run scoreboard players get #party dw.f_boarded
scoreboard players set #party dw.f_boarded 1
scoreboard players set #hl_t_ferry_tiller dw.guide 1
function gallery:hl_off_t_ferry_tiller
tp @a[tag=dw_pt_t_ferry_tiller,limit=1] 8.5 69.0 21.5
scoreboard players set #party dw.f_boarded 0
function gallery:hl_poll_t_ferry_tiller
execute store result score #t_ferry_tiller_n dw.guide if entity @e[tag=dw_hl_t_ferry_tiller,nbt={Glowing:1b}]
assert score #t_ferry_tiller_n dw.guide matches 0
execute store result score #t_ferry_tiller_xu dw.guide if entity @e[tag=dw_hl_t_ferry_tiller]
assert score #t_ferry_tiller_xu dw.guide matches 0
scoreboard players set #party dw.f_boarded 1
function gallery:hl_poll_t_ferry_tiller
execute store result score #t_ferry_tiller_n dw.guide if entity @e[tag=dw_hl_t_ferry_tiller,nbt={Glowing:1b}]
assert score #t_ferry_tiller_n dw.guide matches 1..
execute store result score #t_ferry_tiller_p0 dw.guide if entity @e[type=minecraft:block_display,tag=dw_hl_t_ferry_tiller,x=13.0,y=69.0,z=21.0,distance=..0.001]
assert score #t_ferry_tiller_p0 dw.guide matches 1
execute store result score #t_ferry_tiller_pn dw.guide if entity @e[tag=dw_hl_t_ferry_tiller]
assert score #t_ferry_tiller_pn dw.guide matches 1
tp @a[tag=dw_pt_t_ferry_tiller,limit=1] 20.5 69.0 21.5
execute positioned 13.5 69.5 21.5 run tag @a[distance=..6,tag=!dw_cutscene] add dw_pt_hold_t_ferry_tiller
tag @a[tag=dw_pt_hold_t_ferry_tiller] add dw_cutscene
function gallery:hl_poll_t_ferry_tiller
tag @a[tag=dw_pt_hold_t_ferry_tiller] remove dw_cutscene
tag @a[tag=dw_pt_hold_t_ferry_tiller] remove dw_pt_hold_t_ferry_tiller
execute store result score #t_ferry_tiller_n dw.guide if entity @e[tag=dw_hl_t_ferry_tiller,nbt={Glowing:1b}]
assert score #t_ferry_tiller_n dw.guide matches 0
execute store result score #t_ferry_tiller_xf dw.guide if entity @e[tag=dw_hl_t_ferry_tiller]
assert score #t_ferry_tiller_xf dw.guide matches 0
function gallery:hl_off_t_ferry_tiller
scoreboard players operation #party dw.f_boarded = #sv_hlt_ferry_tiller_0 dw.guide
