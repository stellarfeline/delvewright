execute unless entity @e[tag=dw_wave_lane,nbt=!{Health:0.0f},limit=1] run return run bossbar set gallery:hb_wave_lane visible false
scoreboard players set #hbv_wave_lane dw.sys 0
execute as @e[tag=dw_wave_lane,nbt=!{Health:0.0f}] run function gallery:hb_acc_wave_lane
execute store result bossbar gallery:hb_wave_lane value run scoreboard players get #hbv_wave_lane dw.sys
execute if score #hbm_wave_lane dw.sys matches 1.. store result bossbar gallery:hb_wave_lane max run scoreboard players get #hbm_wave_lane dw.sys
tag @a remove dw_hb_wave_lane
execute as @e[tag=dw_wave_lane,nbt=!{Health:0.0f}] at @s run tag @a[distance=..16,tag=!dw_cutscene,nbt=!{Health:0.0f}] add dw_hb_wave_lane
bossbar set gallery:hb_wave_lane players @a[tag=dw_hb_wave_lane]
bossbar set gallery:hb_wave_lane visible true
