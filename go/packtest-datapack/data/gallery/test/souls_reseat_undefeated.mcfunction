#> The Gallery: a rest re-seats the undefeated boss wave `wave/lane` whole, and never resurrects a beaten one (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
kill @e[tag=dw_wave_lane]
function gallery:wave_unbrand_lane
function gallery:spawn_lane
function gallery:wave_brand_lane
kill @e[tag=dw_wave_lane,limit=1]
execute as @e[tag=dw_wave_lane,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
execute store result score #s_rsuw dw.sys if entity @e[tag=dw_wave_lane]
assert score #s_rsuw dw.sys matches 1
function gallery:bonfire_rest_0
execute store result score #n_rsuw dw.sys if entity @e[tag=dw_wave_lane]
assert score #n_rsuw dw.sys matches 2
execute store result score #b_rsuw dw.sys if entity @e[tag=dw_brand_lane]
assert score #b_rsuw dw.sys matches 0
kill @e[tag=dw_wave_lane]
function gallery:bonfire_rest_0
execute store result score #k_rsuw dw.sys if entity @e[tag=dw_wave_lane]
assert score #k_rsuw dw.sys matches 0
function gallery:wave_unbrand_lane
kill @e[tag=dw_wave_lane]
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
