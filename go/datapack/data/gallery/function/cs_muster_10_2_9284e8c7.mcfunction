execute if score #run_muster_10_2_9284e8c7 dw.sys matches 1 run return fail
scoreboard players set #run_muster_10_2_9284e8c7 dw.sys 1
scoreboard players add #cs_live dw.sys 1
scoreboard players set #t_muster_10_2_9284e8c7 dw.sys 0
scoreboard players set #p_muster_10_2_9284e8c7 dw.sys 1
execute as @a[tag=!dw_cutscene] unless score @s dw.cs_saved matches 1 at @s run function gallery:cs_save
execute at @p[tag=!dw_cutscene] run summon minecraft:marker ~ ~ ~ {Tags:["dw_fixture","dw_csmark_muster_10_2_9284e8c7"]}
execute as @a[tag=!dw_cutscene,gamemode=!spectator] at @s run function gallery:cs_standin
tag @e[type=minecraft:mannequin,tag=dw_standin_new] add dw_standin_muster_10_2_9284e8c7
tag @e[type=minecraft:mannequin,tag=dw_standin_new] remove dw_standin_new
tag @a add dw_cutscene
gamemode spectator @a
summon minecraft:item_display -8.5 81.5 19.5 {Tags:["dw_cam_muster_10_2_9284e8c7","dw_cama_muster_10_2_9284e8c7"]}
summon minecraft:item_display -8.5 81.5 19.5 {Tags:["dw_cam_muster_10_2_9284e8c7","dw_camb_muster_10_2_9284e8c7"]}
schedule function gallery:cs_tick_muster_10_2_9284e8c7 1t
