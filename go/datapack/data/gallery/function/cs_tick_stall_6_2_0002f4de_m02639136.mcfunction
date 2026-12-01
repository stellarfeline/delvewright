execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 0 as @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] run data merge entity @s {teleport_duration:10}
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 0 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 95.5 -6.5 0.0 60.255
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 1 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 95.547 -6.5 0.0 60.297
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 11 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 95.662 -6.5 0.0 60.398
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 21 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 95.831 -6.5 0.0 60.545
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 31 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 96.041 -6.5 0.0 60.725
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 41 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 96.277 -6.5 0.0 60.926
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 51 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 96.525 -6.5 0.0 61.134
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 61 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 96.772 -6.5 0.0 61.339
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 71 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 97.004 -6.5 0.0 61.529
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 81 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 97.206 -6.5 0.0 61.693
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 91 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 97.365 -6.5 0.0 61.82
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 101 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 97.468 -6.5 0.0 61.902
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 111 run tp @e[tag=dw_cam_stall_6_2_0002f4de_m02639136] 23.5 97.5 -6.5 0.0 61.928
execute if score #p_stall_6_2_0002f4de_m02639136 dw.sys matches 1 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_cama_stall_6_2_0002f4de_m02639136] @s
execute if score #p_stall_6_2_0002f4de_m02639136 dw.sys matches 2 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_camb_stall_6_2_0002f4de_m02639136] @s
execute if score #p_stall_6_2_0002f4de_m02639136 dw.sys matches 2 run scoreboard players set #p_stall_6_2_0002f4de_m02639136 dw.sys 1
execute if score #p_stall_6_2_0002f4de_m02639136 dw.sys matches 1 run scoreboard players set #p_stall_6_2_0002f4de_m02639136 dw.sys 2
scoreboard players add #t_stall_6_2_0002f4de_m02639136 dw.sys 1
execute if score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 121.. run function gallery:cs_end_stall_6_2_0002f4de_m02639136
execute unless score #t_stall_6_2_0002f4de_m02639136 dw.sys matches 121.. run schedule function gallery:cs_tick_stall_6_2_0002f4de_m02639136 1t
