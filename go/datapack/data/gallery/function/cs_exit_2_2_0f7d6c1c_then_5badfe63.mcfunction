execute if score #run_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys matches 1 run return fail
scoreboard players set #run_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 1
scoreboard players add #cs_live dw.sys 1
scoreboard players set #t_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 0
scoreboard players set #p_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 1
execute as @a[tag=!dw_cutscene] unless score @s dw.cs_saved matches 1 at @s run function gallery:cs_save
execute at @p[tag=!dw_cutscene] run summon minecraft:marker ~ ~ ~ {Tags:["dw_fixture","dw_csmark_exit_2_2_0f7d6c1c_then_5badfe63"]}
execute as @a[tag=!dw_cutscene,gamemode=!spectator] at @s run function gallery:cs_standin
tag @e[type=minecraft:mannequin,tag=dw_standin_new] add dw_standin_exit_2_2_0f7d6c1c_then_5badfe63
tag @e[type=minecraft:mannequin,tag=dw_standin_new] remove dw_standin_new
tag @a add dw_cutscene
gamemode spectator @a
summon minecraft:item_display 11.5 72.5 22.5 {Tags:["dw_cam_exit_2_2_0f7d6c1c_then_5badfe63","dw_cama_exit_2_2_0f7d6c1c_then_5badfe63"]}
summon minecraft:item_display 11.5 72.5 22.5 {Tags:["dw_cam_exit_2_2_0f7d6c1c_then_5badfe63","dw_camb_exit_2_2_0f7d6c1c_then_5badfe63"]}
schedule function gallery:cs_tick_exit_2_2_0f7d6c1c_then_5badfe63 1t
