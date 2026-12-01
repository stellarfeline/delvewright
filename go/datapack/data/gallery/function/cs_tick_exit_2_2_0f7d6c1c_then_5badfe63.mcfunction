execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 0 as @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63] run data merge entity @s {teleport_duration:10}
execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 0 run tp @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63] 11.5 72.5 22.5 0.0 59.036
execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 1 run tp @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63] 11.5 72.5 21.944 0.0 54.581
execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 11 run tp @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63] 11.5 72.5 20.888 0.0 47.309
execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 21 run tp @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63] 11.5 72.5 19.887 0.0 41.696
execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 31 run tp @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63] 11.5 72.5 19.5 0.0 39.806
execute if score #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 1 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_cama_exit_2_2_0f7d6c1c_then_5badfe63] @s
execute if score #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 2 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_camb_exit_2_2_0f7d6c1c_then_5badfe63] @s
execute if score #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 2 run scoreboard players set #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 1
execute if score #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 1 run scoreboard players set #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 2
scoreboard players add #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 1
execute if score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 41.. run function gallery:cs_end_exit_2_2_0f7d6c1c_then_5badfe63
execute unless score #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 41.. run schedule function gallery:cs_tick_exit_2_2_0f7d6c1c_then_5badfe63 1t
