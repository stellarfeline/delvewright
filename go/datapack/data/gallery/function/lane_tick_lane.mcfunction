execute if score #lane_lane dw.sys matches 0 positioned 25.5 67.0 29.5 if entity @e[tag=dw_wave_lane,distance=..8] run scoreboard players set #lane_lane dw.sys 1
execute as @e[tag=dw_wave_lane] at @s if function gallery:lane_engaged_lane run function gallery:lane_release_lane
execute as @e[tag=dw_wave_lane] at @s unless function gallery:lane_engaged_lane run function gallery:lane_route_lane
execute if entity @e[tag=dw_wave_lane] run schedule function gallery:lane_tick_lane 30t
