#> The Gallery: re-summoning lane `wave/lane` re-stations it — the feral release does not survive (spec-0016 §1/§6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
tag @p add dw_pt_tdrst
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
execute at @a[tag=dw_pt_tdrst,limit=1] run tp @e[tag=dw_wave_lane] ~ ~ ~
function gallery:lane_tick_lane
execute store result score #f_tdrst dw.sys if entity @e[tag=dw_wave_lane,nbt={Patrolling:0b}]
assert score #f_tdrst dw.sys matches 2
scoreboard players set #lane_lane dw.sys 1
kill @e[tag=dw_wave_lane]
function gallery:spawn_lane
execute store result score #n_tdrst dw.sys if entity @e[tag=dw_wave_lane,nbt={Patrolling:1b}]
assert score #n_tdrst dw.sys matches 2
execute store result score #t_tdrst dw.sys if entity @e[tag=dw_wave_lane,nbt={patrol_target:[I;25,67,29]}]
assert score #t_tdrst dw.sys matches 2
assert score #lane_lane dw.sys matches 0
kill @e[tag=dw_wave_lane]
tag @a[tag=dw_pt_tdrst,limit=1] remove dw_pt_tdrst
