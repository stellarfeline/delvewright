#> The Gallery: the census counts wave `wave/edge` by TAG — a bystander beside it is not in it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_edge]
kill @e[tag=dw_cen_by_edge]
function gallery:spawn_edge
execute at @e[tag=dw_wave_edge,limit=1] run summon minecraft:skeleton ~ ~ ~ {Tags:["dw_cen_by_edge"],PersistenceRequired:1b}
function gallery:wave_census_edge
scoreboard players operation #wcn_n_edge dw.sys = #wcen_n dw.sys
assert score #wcn_n_edge dw.sys matches 1
scoreboard players operation #wcn_b_edge dw.sys = #wcen_b dw.sys
assert score #wcn_b_edge dw.sys matches 0
scoreboard players operation #wcn_d_edge dw.sys = #wcen_d dw.sys
assert score #wcn_d_edge dw.sys matches 0
function gallery:wave_brand_edge
function gallery:wave_census_edge
scoreboard players operation #wcn_b_edge dw.sys = #wcen_b dw.sys
assert score #wcn_b_edge dw.sys matches 1
execute store result score #cen_by_edge dw.sys if entity @e[tag=dw_cen_by_edge,tag=dw_brand_edge]
assert score #cen_by_edge dw.sys matches 0
execute as @e[tag=dw_wave_edge,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
function gallery:wave_census_edge
scoreboard players operation #wcn_d_edge dw.sys = #wcen_d dw.sys
assert score #wcn_d_edge dw.sys matches 1
kill @e[tag=dw_wave_edge]
function gallery:spawn_edge
function gallery:wave_census_edge
scoreboard players operation #wcn_n_edge dw.sys = #wcen_n dw.sys
assert score #wcn_n_edge dw.sys matches 1
scoreboard players operation #wcn_b_edge dw.sys = #wcen_b dw.sys
assert score #wcn_b_edge dw.sys matches 0
scoreboard players operation #wcn_d_edge dw.sys = #wcen_d dw.sys
assert score #wcn_d_edge dw.sys matches 0
function gallery:wave_unbrand_edge
kill @e[tag=dw_wave_edge]
kill @e[tag=dw_cen_by_edge]
