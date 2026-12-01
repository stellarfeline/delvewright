gamemode adventure @a
execute as @a unless score @s dw.cs_saved matches 1 run tp @s @e[tag=dw_csmark_muster_10_2_9284e8c7,limit=1]
execute as @a if score @s dw.cs_saved matches 1 run function gallery:cs_return
kill @e[tag=dw_cam_muster_10_2_9284e8c7]
kill @e[tag=dw_csmark_muster_10_2_9284e8c7]
execute if entity @e[tag=dw_standin_muster_10_2_9284e8c7] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_standin_muster_10_2_9284e8c7] on passengers run ride @s dismount
execute as @e[tag=dw_standin_muster_10_2_9284e8c7] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_standin_muster_10_2_9284e8c7] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
tag @a remove dw_cutscene
scoreboard players set #run_muster_10_2_9284e8c7 dw.sys 0
scoreboard players remove #cs_live dw.sys 1
