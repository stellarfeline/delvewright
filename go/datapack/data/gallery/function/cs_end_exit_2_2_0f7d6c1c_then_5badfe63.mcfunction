gamemode adventure @a
execute as @a unless score @s dw.cs_saved matches 1 run tp @s @e[tag=dw_csmark_exit_2_2_0f7d6c1c_then_5badfe63,limit=1]
execute as @a if score @s dw.cs_saved matches 1 run function gallery:cs_return
kill @e[tag=dw_cam_exit_2_2_0f7d6c1c_then_5badfe63]
kill @e[tag=dw_csmark_exit_2_2_0f7d6c1c_then_5badfe63]
execute if entity @e[tag=dw_standin_exit_2_2_0f7d6c1c_then_5badfe63] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_standin_exit_2_2_0f7d6c1c_then_5badfe63] on passengers run ride @s dismount
execute as @e[tag=dw_standin_exit_2_2_0f7d6c1c_then_5badfe63] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_standin_exit_2_2_0f7d6c1c_then_5badfe63] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
tag @a remove dw_cutscene
scoreboard players set #run_exit_2_2_0f7d6c1c_then_5badfe63 dw.sys 0
scoreboard players remove #cs_live dw.sys 1
function gallery:teleport_95777af0985f72ea
fill 10 67 24 12 67 26 minecraft:moss_carpet
time set 108782
