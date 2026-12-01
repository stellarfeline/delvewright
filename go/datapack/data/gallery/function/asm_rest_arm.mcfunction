execute as @e[tag=dw_asm_arm_p0,limit=1] run data merge entity @s {start_interpolation:0,interpolation_duration:5,transformation:{translation:[-0.4000f,0.0000f,0.4000f],left_rotation:[0.0000f,0.7071f,0.0000f,0.7071f],scale:[0.8000f,1.6000f,0.8000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]}}
execute as @e[tag=dw_asm_arm_p1,limit=1] run data merge entity @s {start_interpolation:0,interpolation_duration:5,transformation:{translation:[-0.9000f,1.8000f,0.2500f],left_rotation:[0.0000f,0.7071f,0.0000f,0.7071f],scale:[0.5000f,2.8000f,0.5000f],right_rotation:[0.0000f,0.0000f,0.0000f,1.0000f]}}
scoreboard players set #asm_arm_clip dw.sys -1
scoreboard players set #asm_arm_done dw.sys 1
