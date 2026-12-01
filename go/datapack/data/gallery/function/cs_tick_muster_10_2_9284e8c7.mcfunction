execute if score #t_muster_10_2_9284e8c7 dw.sys matches 0 as @e[tag=dw_cam_muster_10_2_9284e8c7] run data merge entity @s {teleport_duration:10}
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 0 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.5 19.5 -90.0 30.256
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 1 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.517 19.5 -90.0 30.288
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 11 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.562 19.5 -90.0 30.366
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 21 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.629 19.5 -90.0 30.486
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 31 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.718 19.5 -90.0 30.643
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 41 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.824 19.5 -90.0 30.83
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 51 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 81.945 19.5 -90.0 31.042
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 61 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.077 19.5 -90.0 31.274
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 71 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.218 19.5 -90.0 31.519
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 81 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.365 19.5 -90.0 31.774
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 91 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.515 19.5 -90.0 32.031
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 101 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.664 19.5 -90.0 32.287
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 111 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.81 19.5 -90.0 32.535
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 121 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 82.95 19.5 -90.0 32.772
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 131 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.081 19.5 -90.0 32.991
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 141 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.199 19.5 -90.0 33.189
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 151 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.302 19.5 -90.0 33.361
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 161 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.386 19.5 -90.0 33.501
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 171 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.449 19.5 -90.0 33.606
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 181 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.488 19.5 -90.0 33.671
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 191 run tp @e[tag=dw_cam_muster_10_2_9284e8c7] -8.5 83.5 19.5 -90.0 33.69
execute if score #p_muster_10_2_9284e8c7 dw.sys matches 1 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_cama_muster_10_2_9284e8c7] @s
execute if score #p_muster_10_2_9284e8c7 dw.sys matches 2 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_camb_muster_10_2_9284e8c7] @s
execute if score #p_muster_10_2_9284e8c7 dw.sys matches 2 run scoreboard players set #p_muster_10_2_9284e8c7 dw.sys 1
execute if score #p_muster_10_2_9284e8c7 dw.sys matches 1 run scoreboard players set #p_muster_10_2_9284e8c7 dw.sys 2
scoreboard players add #t_muster_10_2_9284e8c7 dw.sys 1
execute if score #t_muster_10_2_9284e8c7 dw.sys matches 201.. run function gallery:cs_end_muster_10_2_9284e8c7
execute unless score #t_muster_10_2_9284e8c7 dw.sys matches 201.. run schedule function gallery:cs_tick_muster_10_2_9284e8c7 1t
