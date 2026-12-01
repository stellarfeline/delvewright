#> The Gallery: lane `wave/lane` advances in march order, one waypoint at a time (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
scoreboard players set #lane_lane dw.sys 0
tp @e[tag=dw_wave_lane] 5.5 200.0 28.5
function gallery:lane_tick_lane
assert score #lane_lane dw.sys matches 0
tp @e[tag=dw_wave_lane] 25.5 67.0 29.5
function gallery:lane_tick_lane
assert score #lane_lane dw.sys matches 1
tp @e[tag=dw_wave_lane] 5.5 200.0 28.5
function gallery:lane_tick_lane
execute store result score #m_tdmar dw.sys if entity @e[tag=dw_wave_lane,nbt={patrol_target:[I;5,67,28]}]
assert score #m_tdmar dw.sys matches 2
kill @e[tag=dw_wave_lane]
