execute if score #run_muster_3_2_5f56023b_absent dw.sys matches 1 run return fail
scoreboard players set #run_muster_3_2_5f56023b_absent dw.sys 1
scoreboard players add #cs_live dw.sys 1
scoreboard players set #t_muster_3_2_5f56023b_absent dw.sys 0
scoreboard players set #p_muster_3_2_5f56023b_absent dw.sys 1
execute as @a[tag=!dw_cutscene] unless score @s dw.cs_saved matches 1 at @s run function gallery:cs_save
execute at @p[tag=!dw_cutscene] run summon minecraft:marker ~ ~ ~ {Tags:["dw_fixture","dw_csmark_muster_3_2_5f56023b_absent"]}
tag @a add dw_cutscene
gamemode spectator @a
summon minecraft:item_display 15.5 69.5 19.5 {Tags:["dw_cam_muster_3_2_5f56023b_absent","dw_cama_muster_3_2_5f56023b_absent"]}
summon minecraft:item_display 15.5 69.5 19.5 {Tags:["dw_cam_muster_3_2_5f56023b_absent","dw_camb_muster_3_2_5f56023b_absent"]}
schedule function gallery:cs_tick_muster_3_2_5f56023b_absent 1t
