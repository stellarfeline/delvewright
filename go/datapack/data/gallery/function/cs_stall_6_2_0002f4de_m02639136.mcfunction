execute if score #run_stall_6_2_0002f4de_m02639136 dw.sys matches 1 run return fail
scoreboard players set #run_stall_6_2_0002f4de_m02639136 dw.sys 1
scoreboard players add #cs_live dw.sys 1
scoreboard players set #t_stall_6_2_0002f4de_m02639136 dw.sys 0
scoreboard players set #p_stall_6_2_0002f4de_m02639136 dw.sys 1
execute as @a[tag=!dw_cutscene] unless score @s dw.cs_saved matches 1 at @s run function gallery:cs_save
execute at @p[tag=!dw_cutscene] run summon minecraft:marker ~ ~ ~ {Tags:["dw_fixture","dw_csmark_stall_6_2_0002f4de_m02639136"]}
execute as @a[tag=!dw_cutscene,gamemode=!spectator] at @s run function gallery:cs_standin
tag @e[type=minecraft:mannequin,tag=dw_standin_new] add dw_standin_stall_6_2_0002f4de_m02639136
tag @e[type=minecraft:mannequin,tag=dw_standin_new] remove dw_standin_new
tag @a add dw_cutscene
function gallery:cs_paint_stall_6_2_0002f4de_m02639136
gamemode spectator @a
summon minecraft:item_display 23.5 95.5 -6.5 {Tags:["dw_cam_stall_6_2_0002f4de_m02639136","dw_cama_stall_6_2_0002f4de_m02639136"]}
summon minecraft:item_display 23.5 95.5 -6.5 {Tags:["dw_cam_stall_6_2_0002f4de_m02639136","dw_camb_stall_6_2_0002f4de_m02639136"]}
schedule function gallery:cs_tick_stall_6_2_0002f4de_m02639136 1t
