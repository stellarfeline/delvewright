#> The Gallery: the census counts wave `wave/yard-hen` by TAG — a bystander beside it is not in it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_cen_by_yard_hen]
function gallery:spawn_yard_hen
execute at @e[tag=dw_wave_yard_hen,limit=1] run summon minecraft:chicken ~ ~ ~ {Tags:["dw_cen_by_yard_hen"],PersistenceRequired:1b}
function gallery:wave_census_yard_hen
scoreboard players operation #wcn_n_yard_hen dw.sys = #wcen_n dw.sys
assert score #wcn_n_yard_hen dw.sys matches 1
scoreboard players operation #wcn_b_yard_hen dw.sys = #wcen_b dw.sys
assert score #wcn_b_yard_hen dw.sys matches 0
scoreboard players operation #wcn_d_yard_hen dw.sys = #wcen_d dw.sys
assert score #wcn_d_yard_hen dw.sys matches 0
function gallery:wave_brand_yard_hen
function gallery:wave_census_yard_hen
scoreboard players operation #wcn_b_yard_hen dw.sys = #wcen_b dw.sys
assert score #wcn_b_yard_hen dw.sys matches 1
execute store result score #cen_by_yard_hen dw.sys if entity @e[tag=dw_cen_by_yard_hen,tag=dw_brand_yard_hen]
assert score #cen_by_yard_hen dw.sys matches 0
execute as @e[tag=dw_wave_yard_hen,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
function gallery:wave_census_yard_hen
scoreboard players operation #wcn_d_yard_hen dw.sys = #wcen_d dw.sys
assert score #wcn_d_yard_hen dw.sys matches 1
kill @e[tag=dw_wave_yard_hen]
function gallery:spawn_yard_hen
function gallery:wave_census_yard_hen
scoreboard players operation #wcn_n_yard_hen dw.sys = #wcen_n dw.sys
assert score #wcn_n_yard_hen dw.sys matches 1
scoreboard players operation #wcn_b_yard_hen dw.sys = #wcen_b dw.sys
assert score #wcn_b_yard_hen dw.sys matches 0
scoreboard players operation #wcn_d_yard_hen dw.sys = #wcen_d dw.sys
assert score #wcn_d_yard_hen dw.sys matches 0
function gallery:wave_unbrand_yard_hen
kill @e[tag=dw_wave_yard_hen]
kill @e[tag=dw_cen_by_yard_hen]
