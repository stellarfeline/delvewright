execute unless entity @e[tag=dw_wave_edge,nbt=!{Health:0.0f},limit=1] run return run bossbar set gallery:hb_wave_edge visible false
scoreboard players set #hbv_wave_edge dw.sys 0
execute as @e[tag=dw_wave_edge,nbt=!{Health:0.0f}] run function gallery:hb_acc_wave_edge
execute store result bossbar gallery:hb_wave_edge value run scoreboard players get #hbv_wave_edge dw.sys
execute if score #hbm_wave_edge dw.sys matches 1.. store result bossbar gallery:hb_wave_edge max run scoreboard players get #hbm_wave_edge dw.sys
tag @a remove dw_hb_wave_edge
execute as @e[tag=dw_wave_edge,nbt=!{Health:0.0f}] at @s run tag @a[distance=..12,tag=!dw_cutscene,nbt=!{Health:0.0f}] add dw_hb_wave_edge
bossbar set gallery:hb_wave_edge players @a[tag=dw_hb_wave_edge]
bossbar set gallery:hb_wave_edge visible true
