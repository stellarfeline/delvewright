execute if score #run_plinth_4_2_bca46816_then_a8fe46ab dw.sys matches 1 run return fail
scoreboard players set #run_plinth_4_2_bca46816_then_a8fe46ab dw.sys 1
scoreboard players add #cs_live dw.sys 1
scoreboard players set #t_plinth_4_2_bca46816_then_a8fe46ab dw.sys 0
scoreboard players set #p_plinth_4_2_bca46816_then_a8fe46ab dw.sys 1
execute as @a[tag=!dw_cutscene] unless score @s dw.cs_saved matches 1 at @s run function gallery:cs_save
execute at @p[tag=!dw_cutscene] run summon minecraft:marker ~ ~ ~ {Tags:["dw_fixture","dw_csmark_plinth_4_2_bca46816_then_a8fe46ab"]}
execute as @a[tag=!dw_cutscene,gamemode=!spectator] at @s run function gallery:cs_standin
tag @e[type=minecraft:mannequin,tag=dw_standin_new] add dw_standin_plinth_4_2_bca46816_then_a8fe46ab
tag @e[type=minecraft:mannequin,tag=dw_standin_new] remove dw_standin_new
tag @a add dw_cutscene
gamemode spectator @a
summon minecraft:item_display 17.5 70.5 9.5 {Tags:["dw_cam_plinth_4_2_bca46816_then_a8fe46ab","dw_cama_plinth_4_2_bca46816_then_a8fe46ab"]}
summon minecraft:item_display 17.5 70.5 9.5 {Tags:["dw_cam_plinth_4_2_bca46816_then_a8fe46ab","dw_camb_plinth_4_2_bca46816_then_a8fe46ab"]}
schedule function gallery:cs_tick_plinth_4_2_bca46816_then_a8fe46ab 1t
