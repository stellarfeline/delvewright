attribute @s minecraft:follow_range base set 8
execute if score #lane_lane dw.sys matches 0 run data merge entity @s {Patrolling:1b,patrol_target:[I;25,67,29]}
execute if score #lane_lane dw.sys matches 1 run data merge entity @s {Patrolling:1b,patrol_target:[I;5,67,28]}
