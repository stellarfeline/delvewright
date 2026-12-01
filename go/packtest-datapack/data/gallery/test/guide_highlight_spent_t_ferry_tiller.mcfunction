#> The Gallery: the highlight on `trigger/ferry-tiller` leaves the world when the trigger fires (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_hs_t_ferry_tiller
execute store result score #sv_t_ferry_tiller_hsl dw.guide run scoreboard players get #trig_ferry_tiller dw.sys
execute store result score #sv_hst_ferry_tiller_0 dw.guide run scoreboard players get #party dw.f_boarded
scoreboard players set #party dw.f_boarded 1
scoreboard players set #trig_ferry_tiller dw.sys 0
scoreboard players set #hl_t_ferry_tiller dw.guide 1
function gallery:hl_off_t_ferry_tiller
tp @a[tag=dw_pt_hs_t_ferry_tiller,limit=1] 8.5 69.0 21.5
function gallery:hl_poll_t_ferry_tiller
execute store result score #t_ferry_tiller_sl dw.guide if entity @e[tag=dw_hl_t_ferry_tiller]
assert score #t_ferry_tiller_sl dw.guide matches 1
scoreboard players set #trig_ferry_tiller dw.sys 1
setblock 13 69 21 minecraft:lever[face=floor,facing=north,powered=true]
function gallery:hl_poll_t_ferry_tiller
execute store result score #t_ferry_tiller_sf dw.guide if entity @e[tag=dw_hl_t_ferry_tiller]
assert score #t_ferry_tiller_sf dw.guide matches 0
setblock 13 69 21 minecraft:lever[face=floor,facing=north,powered=false]
function gallery:hl_off_t_ferry_tiller
scoreboard players operation #trig_ferry_tiller dw.sys = #sv_t_ferry_tiller_hsl dw.guide
scoreboard players operation #party dw.f_boarded = #sv_hst_ferry_tiller_0 dw.guide
# The pressables this template's drive may have written, laid back.
setblock 13 69 21 minecraft:lever[face=floor,facing=north]
