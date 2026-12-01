gamemode adventure @a
execute as @a unless score @s dw.cs_saved matches 1 run tp @s @e[tag=dw_csmark_stall_6_2_0002f4de_m02639136,limit=1]
execute as @a if score @s dw.cs_saved matches 1 run function gallery:cs_return
function gallery:cs_unpaint_stall_6_2_0002f4de_m02639136
kill @e[tag=dw_cam_stall_6_2_0002f4de_m02639136]
kill @e[tag=dw_csmark_stall_6_2_0002f4de_m02639136]
execute if entity @e[tag=dw_standin_stall_6_2_0002f4de_m02639136] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_standin_stall_6_2_0002f4de_m02639136] on passengers run ride @s dismount
execute as @e[tag=dw_standin_stall_6_2_0002f4de_m02639136] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_standin_stall_6_2_0002f4de_m02639136] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
tag @a remove dw_cutscene
scoreboard players set #run_stall_6_2_0002f4de_m02639136 dw.sys 0
scoreboard players remove #cs_live dw.sys 1
