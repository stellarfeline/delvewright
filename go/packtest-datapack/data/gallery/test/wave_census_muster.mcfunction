#> The Gallery: the census counts wave `wave/muster` by TAG — a bystander beside it is not in it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_muster]
kill @e[tag=dw_cen_by_muster]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
execute at @e[tag=dw_wave_muster,limit=1] run summon minecraft:zombie ~ ~ ~ {Tags:["dw_cen_by_muster"],PersistenceRequired:1b}
function gallery:wave_census_muster
scoreboard players operation #wcn_n_muster dw.sys = #wcen_n dw.sys
assert score #wcn_n_muster dw.sys matches 3
scoreboard players operation #wcn_b_muster dw.sys = #wcen_b dw.sys
assert score #wcn_b_muster dw.sys matches 0
scoreboard players operation #wcn_d_muster dw.sys = #wcen_d dw.sys
assert score #wcn_d_muster dw.sys matches 0
function gallery:wave_brand_muster
function gallery:wave_census_muster
scoreboard players operation #wcn_b_muster dw.sys = #wcen_b dw.sys
assert score #wcn_b_muster dw.sys matches 3
execute store result score #cen_by_muster dw.sys if entity @e[tag=dw_cen_by_muster,tag=dw_brand_muster]
assert score #cen_by_muster dw.sys matches 0
execute as @e[tag=dw_wave_muster,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
function gallery:wave_census_muster
scoreboard players operation #wcn_d_muster dw.sys = #wcen_d dw.sys
assert score #wcn_d_muster dw.sys matches 1
kill @e[tag=dw_wave_muster]
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
function gallery:wave_census_muster
scoreboard players operation #wcn_n_muster dw.sys = #wcen_n dw.sys
assert score #wcn_n_muster dw.sys matches 3
scoreboard players operation #wcn_b_muster dw.sys = #wcen_b dw.sys
assert score #wcn_b_muster dw.sys matches 0
scoreboard players operation #wcn_d_muster dw.sys = #wcen_d dw.sys
assert score #wcn_d_muster dw.sys matches 0
function gallery:wave_unbrand_muster
kill @e[tag=dw_wave_muster]
kill @e[tag=dw_cen_by_muster]
