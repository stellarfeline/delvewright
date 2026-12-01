#> The Gallery: the highlight on `trigger/valve-first` lights within 5 blocks while armed, and is dark beyond it and before it is armed (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_t_valve_first
scoreboard players set #hl_t_valve_first dw.guide 1
function gallery:hl_off_t_valve_first
tp @a[tag=dw_pt_t_valve_first,limit=1] 14.5 67.0 1.5
function gallery:hl_poll_t_valve_first
execute store result score #t_valve_first_n dw.guide if entity @e[tag=dw_hl_t_valve_first,nbt={Glowing:1b}]
assert score #t_valve_first_n dw.guide matches 1..
execute store result score #t_valve_first_p0 dw.guide if entity @e[type=minecraft:block_display,tag=dw_hl_t_valve_first,x=19.0,y=67.0,z=1.0,distance=..0.001]
assert score #t_valve_first_p0 dw.guide matches 1
execute store result score #t_valve_first_pn dw.guide if entity @e[tag=dw_hl_t_valve_first]
assert score #t_valve_first_pn dw.guide matches 1
tp @a[tag=dw_pt_t_valve_first,limit=1] 26.5 67.0 1.5
execute positioned 19.5 67.5 1.5 run tag @a[distance=..6,tag=!dw_cutscene] add dw_pt_hold_t_valve_first
tag @a[tag=dw_pt_hold_t_valve_first] add dw_cutscene
function gallery:hl_poll_t_valve_first
tag @a[tag=dw_pt_hold_t_valve_first] remove dw_cutscene
tag @a[tag=dw_pt_hold_t_valve_first] remove dw_pt_hold_t_valve_first
execute store result score #t_valve_first_n dw.guide if entity @e[tag=dw_hl_t_valve_first,nbt={Glowing:1b}]
assert score #t_valve_first_n dw.guide matches 0
execute store result score #t_valve_first_xf dw.guide if entity @e[tag=dw_hl_t_valve_first]
assert score #t_valve_first_xf dw.guide matches 0
function gallery:hl_off_t_valve_first
