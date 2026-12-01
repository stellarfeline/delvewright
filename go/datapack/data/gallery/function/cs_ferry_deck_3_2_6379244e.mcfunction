execute if score #run_ferry_deck_3_2_6379244e dw.sys matches 1 run return fail
scoreboard players set #run_ferry_deck_3_2_6379244e dw.sys 1
scoreboard players add #cs_live dw.sys 1
scoreboard players set #t_ferry_deck_3_2_6379244e dw.sys 0
scoreboard players set #p_ferry_deck_3_2_6379244e dw.sys 1
execute as @a[tag=!dw_cutscene] unless score @s dw.cs_saved matches 1 at @s run function gallery:cs_save
execute at @p[tag=!dw_cutscene] run summon minecraft:marker ~ ~ ~ {Tags:["dw_fixture","dw_csmark_ferry_deck_3_2_6379244e"]}
execute as @a[tag=!dw_cutscene,gamemode=!spectator] at @s run function gallery:cs_standin
tag @e[type=minecraft:mannequin,tag=dw_standin_new] add dw_standin_ferry_deck_3_2_6379244e
tag @e[type=minecraft:mannequin,tag=dw_standin_new] remove dw_standin_new
tag @a add dw_cutscene
gamemode spectator @a
summon minecraft:item_display 9.5 70.5 23.5 {Tags:["dw_cam_ferry_deck_3_2_6379244e","dw_cama_ferry_deck_3_2_6379244e"]}
summon minecraft:item_display 9.5 70.5 23.5 {Tags:["dw_cam_ferry_deck_3_2_6379244e","dw_camb_ferry_deck_3_2_6379244e"]}
schedule function gallery:cs_tick_ferry_deck_3_2_6379244e 1t
