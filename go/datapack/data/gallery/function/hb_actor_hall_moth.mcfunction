execute unless entity @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f},limit=1] run return run bossbar set gallery:hb_actor_hall_moth visible false
scoreboard players set #hbv_actor_hall_moth dw.sys 0
execute as @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] run function gallery:hb_acc_actor_hall_moth
execute store result bossbar gallery:hb_actor_hall_moth value run scoreboard players get #hbv_actor_hall_moth dw.sys
execute if score #hbm_actor_hall_moth dw.sys matches 1.. store result bossbar gallery:hb_actor_hall_moth max run scoreboard players get #hbm_actor_hall_moth dw.sys
tag @a remove dw_hb_actor_hall_moth
execute as @e[tag=dw_actor_hall_moth,nbt=!{Health:0.0f}] at @s run tag @a[distance=..24,tag=!dw_cutscene,nbt=!{Health:0.0f}] add dw_hb_actor_hall_moth
bossbar set gallery:hb_actor_hall_moth players @a[tag=dw_hb_actor_hall_moth]
bossbar set gallery:hb_actor_hall_moth visible true
