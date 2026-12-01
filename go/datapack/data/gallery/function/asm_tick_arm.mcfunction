scoreboard players add #asm_arm_t dw.sys 1
execute if score #asm_arm_clip dw.sys matches 0.. unless score #asm_arm_done dw.sys matches 1 if score #asm_arm_t dw.sys >= #asm_arm_tpf dw.sys run function gallery:asm_adv_arm
execute if score #asm_arm_sm dw.sys matches 0 unless entity @a[x=3,dx=8,y=66,dy=2,z=9,dz=6,tag=!dw_cutscene] run scoreboard players set #asm_arm_step dw.sys 0
execute if score #asm_arm_sm dw.sys matches 0 if score #asm_arm_armed dw.sys matches 1 if score #asm_arm_step dw.sys matches 0 if entity @a[x=5,dx=4,y=67,dy=0,z=10,dz=4,tag=!dw_cutscene] run function gallery:asm_begin_arm
execute if score #asm_arm_sm dw.sys matches 0 if score #asm_arm_armed dw.sys matches 1 if score #asm_arm_step dw.sys matches 1 if entity @a[x=5,dx=4,y=67,dy=0,z=10,dz=4,tag=!dw_cutscene] run function gallery:asm_begin_arm
execute if score #asm_arm_sm dw.sys matches 0 if score #asm_arm_armed dw.sys matches 1 if score #asm_arm_step dw.sys matches 2 if entity @a[x=5,dx=4,y=67,dy=0,z=10,dz=4,tag=!dw_cutscene] run function gallery:asm_begin_arm
execute if score #asm_arm_sm dw.sys matches 2 run scoreboard players add #asm_arm_hold dw.sys 1
execute if score #asm_arm_sm dw.sys matches 2 if score #asm_arm_hold dw.sys >= #asm_arm_holdn dw.sys run function gallery:asm_swing_arm
execute if score #asm_arm_sm dw.sys matches 1 if score #asm_arm_done dw.sys matches 1 run function gallery:asm_hold_arm
execute if score #asm_arm_sm dw.sys matches 3 if score #asm_arm_done dw.sys matches 1 if score #asm_arm_t dw.sys >= #asm_arm_tpf dw.sys run function gallery:asm_land_arm
