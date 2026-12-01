scoreboard players set #asm_sentinel_sm dw.sys 1
tag @a[tag=dw_asm_sentinel_target] remove dw_asm_sentinel_target
tag @a[x=23,dx=0,y=67,dy=0,z=12,dz=0,tag=!dw_cutscene] add dw_asm_sentinel_target_c
execute positioned 23.5 67 12.5 run tag @a[tag=dw_asm_sentinel_target_c,sort=nearest,limit=1] add dw_asm_sentinel_target
tag @a[tag=dw_asm_sentinel_target_c] remove dw_asm_sentinel_target_c
execute as @e[tag=dw_asm_sentinel_root,limit=1] at @s facing entity @a[tag=dw_asm_sentinel_target,limit=1] feet run tp @s ~ ~ ~ ~ 0
tag @a[tag=dw_asm_sentinel_target,limit=1] remove dw_asm_sentinel_target
execute store result score #asm_sentinel_yaw dw.sys run data get entity @e[tag=dw_asm_sentinel_root,limit=1] Rotation[0] 4
scoreboard players set #asm_sentinel_c dw.sys -1
scoreboard players operation #asm_sentinel_yaw dw.sys *= #asm_sentinel_c dw.sys
scoreboard players set #asm_sentinel_c dw.sys 540
scoreboard players operation #asm_sentinel_yaw dw.sys += #asm_sentinel_c dw.sys
scoreboard players set #asm_sentinel_c dw.sys 360
scoreboard players operation #asm_sentinel_yaw dw.sys /= #asm_sentinel_c dw.sys
scoreboard players set #asm_sentinel_c dw.sys 4
scoreboard players operation #asm_sentinel_yaw dw.sys %= #asm_sentinel_c dw.sys
execute if score #asm_sentinel_yaw dw.sys matches 0 run function gallery:asm_aim_sentinel_0
execute if score #asm_sentinel_yaw dw.sys matches 1 run function gallery:asm_aim_sentinel_1
execute if score #asm_sentinel_yaw dw.sys matches 2 run function gallery:asm_aim_sentinel_2
execute if score #asm_sentinel_yaw dw.sys matches 3 run function gallery:asm_aim_sentinel_3
execute if score #asm_sentinel_step dw.sys matches 0 run function gallery:asm_play_sentinel_6
