execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 0 as @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] run data merge entity @s {teleport_duration:10}
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 0 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 9.5 -53.13 30.964
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 1 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 9.706 -55.066 31.586
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 11 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 10.182 -59.91 32.981
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 21 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 10.836 -67.417 34.702
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 31 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 11.575 -76.979 36.156
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 41 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 12.304 -87.198 36.837
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 51 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 12.93 -96.14 36.712
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 61 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 13.36 -102.127 36.251
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 71 run tp @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab] 17.5 70.5 13.5 -104.036 36.04
execute if score #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 1 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_cama_plinth_4_2_bca46816_then_a8fe46ab] @s
execute if score #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 2 as @a[predicate=!gallery:sneak_held] run spectate @n[type=minecraft:item_display,tag=dw_camb_plinth_4_2_bca46816_then_a8fe46ab] @s
execute if score #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 2 run scoreboard players set #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys 1
execute if score #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 1 run scoreboard players set #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys 2
scoreboard players add #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys 1
execute if score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 81.. run function gallery:cs_end_plinth_4_2_bca46816_then_a8fe46ab
execute unless score #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 81.. run schedule function gallery:cs_tick_plinth_4_2_bca46816_then_a8fe46ab 1t
