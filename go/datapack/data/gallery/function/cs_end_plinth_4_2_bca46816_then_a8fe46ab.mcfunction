gamemode adventure @a
execute as @a unless score @s dw.cs_saved matches 1 run tp @s @e[tag=dw_csmark_plinth_4_2_bca46816_then_a8fe46ab,limit=1]
execute as @a if score @s dw.cs_saved matches 1 run function gallery:cs_return
kill @e[tag=dw_cam_plinth_4_2_bca46816_then_a8fe46ab]
kill @e[tag=dw_csmark_plinth_4_2_bca46816_then_a8fe46ab]
execute if entity @e[tag=dw_standin_plinth_4_2_bca46816_then_a8fe46ab] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_standin_plinth_4_2_bca46816_then_a8fe46ab] on passengers run ride @s dismount
execute as @e[tag=dw_standin_plinth_4_2_bca46816_then_a8fe46ab] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_standin_plinth_4_2_bca46816_then_a8fe46ab] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
tag @a remove dw_cutscene
scoreboard players set #run_plinth_4_2_bca46816_then_a8fe46ab dw.sys 0
scoreboard players remove #cs_live dw.sys 1
function gallery:asm_despawn_sentinel
