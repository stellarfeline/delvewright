execute unless entity @e[tag=dw_wave_muster,nbt=!{Health:0.0f},limit=1] run return run bossbar set gallery:hb_wave_muster visible false
scoreboard players set #hbv_wave_muster dw.sys 0
execute as @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] run function gallery:hb_acc_wave_muster
execute store result bossbar gallery:hb_wave_muster value run scoreboard players get #hbv_wave_muster dw.sys
execute if score #hbm_wave_muster dw.sys matches 1.. store result bossbar gallery:hb_wave_muster max run scoreboard players get #hbm_wave_muster dw.sys
tag @a remove dw_hb_wave_muster
execute as @e[tag=dw_wave_muster,nbt=!{Health:0.0f}] at @s run tag @a[distance=..12,tag=!dw_cutscene,nbt=!{Health:0.0f}] add dw_hb_wave_muster
bossbar set gallery:hb_wave_muster players @a[tag=dw_hb_wave_muster]
bossbar set gallery:hb_wave_muster visible true
