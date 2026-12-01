#> The Gallery: the census counts wave `wave/lane` by TAG — a bystander beside it is not in it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_cen_by_lane]
function gallery:spawn_lane
execute at @e[tag=dw_wave_lane,limit=1] run summon minecraft:vindicator ~ ~ ~ {Tags:["dw_cen_by_lane"],PersistenceRequired:1b}
function gallery:wave_census_lane
scoreboard players operation #wcn_n_lane dw.sys = #wcen_n dw.sys
assert score #wcn_n_lane dw.sys matches 2
scoreboard players operation #wcn_b_lane dw.sys = #wcen_b dw.sys
assert score #wcn_b_lane dw.sys matches 0
scoreboard players operation #wcn_d_lane dw.sys = #wcen_d dw.sys
assert score #wcn_d_lane dw.sys matches 0
function gallery:wave_brand_lane
function gallery:wave_census_lane
scoreboard players operation #wcn_b_lane dw.sys = #wcen_b dw.sys
assert score #wcn_b_lane dw.sys matches 2
execute store result score #cen_by_lane dw.sys if entity @e[tag=dw_cen_by_lane,tag=dw_brand_lane]
assert score #cen_by_lane dw.sys matches 0
execute as @e[tag=dw_wave_lane,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
function gallery:wave_census_lane
scoreboard players operation #wcn_d_lane dw.sys = #wcen_d dw.sys
assert score #wcn_d_lane dw.sys matches 1
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
function gallery:wave_census_lane
scoreboard players operation #wcn_n_lane dw.sys = #wcen_n dw.sys
assert score #wcn_n_lane dw.sys matches 2
scoreboard players operation #wcn_b_lane dw.sys = #wcen_b dw.sys
assert score #wcn_b_lane dw.sys matches 0
scoreboard players operation #wcn_d_lane dw.sys = #wcen_d dw.sys
assert score #wcn_d_lane dw.sys matches 0
function gallery:wave_unbrand_lane
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_cen_by_lane]
