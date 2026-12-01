gamemode adventure @a
execute as @a unless score @s dw.cs_saved matches 1 run tp @s @e[tag=dw_csmark_muster_3_2_5f56023b_absent,limit=1]
execute as @a if score @s dw.cs_saved matches 1 run function gallery:cs_return
kill @e[tag=dw_cam_muster_3_2_5f56023b_absent]
kill @e[tag=dw_csmark_muster_3_2_5f56023b_absent]
tag @a remove dw_cutscene
scoreboard players set #run_muster_3_2_5f56023b_absent dw.sys 0
scoreboard players remove #cs_live dw.sys 1
