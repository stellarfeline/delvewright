#> The Gallery: the census counts wave `wave/loft-bat` by TAG — a bystander beside it is not in it
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_loft_bat]
kill @e[tag=dw_cen_by_loft_bat]
function gallery:spawn_loft_bat
execute at @e[tag=dw_wave_loft_bat,limit=1] run summon minecraft:bat ~ ~ ~ {Tags:["dw_cen_by_loft_bat"],PersistenceRequired:1b}
function gallery:wave_census_loft_bat
scoreboard players operation #wcn_n_loft_bat dw.sys = #wcen_n dw.sys
assert score #wcn_n_loft_bat dw.sys matches 1
scoreboard players operation #wcn_b_loft_bat dw.sys = #wcen_b dw.sys
assert score #wcn_b_loft_bat dw.sys matches 0
scoreboard players operation #wcn_d_loft_bat dw.sys = #wcen_d dw.sys
assert score #wcn_d_loft_bat dw.sys matches 0
function gallery:wave_brand_loft_bat
function gallery:wave_census_loft_bat
scoreboard players operation #wcn_b_loft_bat dw.sys = #wcen_b dw.sys
assert score #wcn_b_loft_bat dw.sys matches 1
execute store result score #cen_by_loft_bat dw.sys if entity @e[tag=dw_cen_by_loft_bat,tag=dw_brand_loft_bat]
assert score #cen_by_loft_bat dw.sys matches 0
execute as @e[tag=dw_wave_loft_bat,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
function gallery:wave_census_loft_bat
scoreboard players operation #wcn_d_loft_bat dw.sys = #wcen_d dw.sys
assert score #wcn_d_loft_bat dw.sys matches 1
kill @e[tag=dw_wave_loft_bat]
function gallery:spawn_loft_bat
function gallery:wave_census_loft_bat
scoreboard players operation #wcn_n_loft_bat dw.sys = #wcen_n dw.sys
assert score #wcn_n_loft_bat dw.sys matches 1
scoreboard players operation #wcn_b_loft_bat dw.sys = #wcen_b dw.sys
assert score #wcn_b_loft_bat dw.sys matches 0
scoreboard players operation #wcn_d_loft_bat dw.sys = #wcen_d dw.sys
assert score #wcn_d_loft_bat dw.sys matches 0
function gallery:wave_unbrand_loft_bat
kill @e[tag=dw_wave_loft_bat]
kill @e[tag=dw_cen_by_loft_bat]
