#> The Gallery: lane `wave/lane` marches while distant and is released to native AI at aggro range (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_tdrel
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
scoreboard players set #lane_lane dw.sys 0
tp @e[tag=dw_wave_lane] 25.5 200.0 29.5
function gallery:lane_tick_lane
execute store result score #d_tdrel dw.sys if entity @e[tag=dw_wave_lane,nbt={Patrolling:1b}]
assert score #d_tdrel dw.sys matches 2
damage @e[tag=dw_lead_lane,limit=1] 1 minecraft:player_attack by @a[tag=dw_pt_tdrel,limit=1]
function gallery:lane_tick_lane
execute store result score #h_tdrel dw.sys if entity @e[tag=dw_lead_lane,nbt={Patrolling:0b}]
assert score #h_tdrel dw.sys matches 1
execute store result score #r_tdrel dw.sys run attribute @e[tag=dw_lead_lane,limit=1] minecraft:follow_range base get
assert score #r_tdrel dw.sys matches 8..
execute store result score #k_tdrel dw.sys if entity @e[tag=dw_wave_lane,nbt={Patrolling:1b}]
assert score #k_tdrel dw.sys matches 1
execute at @a[tag=dw_pt_tdrel,limit=1] run tp @e[tag=dw_wave_lane] ~ ~ ~
function gallery:lane_tick_lane
execute store result score #a_tdrel dw.sys if entity @e[tag=dw_wave_lane,nbt={Patrolling:1b}]
assert score #a_tdrel dw.sys matches 0
kill @e[tag=dw_wave_lane]
tag @a[tag=dw_pt_tdrel,limit=1] remove dw_pt_tdrel
