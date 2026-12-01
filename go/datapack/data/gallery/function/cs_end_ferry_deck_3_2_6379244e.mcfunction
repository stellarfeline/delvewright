gamemode adventure @a
execute as @a unless score @s dw.cs_saved matches 1 run tp @s @e[tag=dw_csmark_ferry_deck_3_2_6379244e,limit=1]
execute as @a if score @s dw.cs_saved matches 1 run function gallery:cs_return
kill @e[tag=dw_cam_ferry_deck_3_2_6379244e]
kill @e[tag=dw_csmark_ferry_deck_3_2_6379244e]
execute if entity @e[tag=dw_standin_ferry_deck_3_2_6379244e] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_standin_ferry_deck_3_2_6379244e] on passengers run ride @s dismount
execute as @e[tag=dw_standin_ferry_deck_3_2_6379244e] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_standin_ferry_deck_3_2_6379244e] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
tag @a remove dw_cutscene
scoreboard players set #run_ferry_deck_3_2_6379244e dw.sys 0
scoreboard players remove #cs_live dw.sys 1
