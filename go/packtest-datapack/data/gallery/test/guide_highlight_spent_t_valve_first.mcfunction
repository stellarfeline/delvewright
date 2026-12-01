#> The Gallery: the highlight on `trigger/valve-first` leaves the world when the trigger fires (spec-0104 §7.3)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_hs_t_valve_first
execute store result score #sv_t_valve_first_hsl dw.guide run scoreboard players get #trig_valve_first dw.sys
scoreboard players set #trig_valve_first dw.sys 0
scoreboard players set #hl_t_valve_first dw.guide 1
function gallery:hl_off_t_valve_first
tp @a[tag=dw_pt_hs_t_valve_first,limit=1] 14.5 67.0 1.5
function gallery:hl_poll_t_valve_first
execute store result score #t_valve_first_sl dw.guide if entity @e[tag=dw_hl_t_valve_first]
assert score #t_valve_first_sl dw.guide matches 1
scoreboard players set #trig_valve_first dw.sys 1
setblock 19 67 1 minecraft:lever[face=floor,facing=south,powered=true]
function gallery:hl_poll_t_valve_first
execute store result score #t_valve_first_sf dw.guide if entity @e[tag=dw_hl_t_valve_first]
assert score #t_valve_first_sf dw.guide matches 0
setblock 19 67 1 minecraft:lever[face=floor,facing=south,powered=false]
function gallery:hl_off_t_valve_first
scoreboard players operation #trig_valve_first dw.sys = #sv_t_valve_first_hsl dw.guide
# The pressables this template's drive may have written, laid back.
setblock 19 67 1 minecraft:lever[face=floor,facing=south]
