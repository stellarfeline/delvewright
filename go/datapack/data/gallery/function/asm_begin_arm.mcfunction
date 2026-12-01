scoreboard players set #asm_arm_sm dw.sys 1
execute if score #asm_arm_step dw.sys matches 0 run function gallery:asm_lock_arm_0
execute if score #asm_arm_step dw.sys matches 0 run function gallery:asm_play_arm_4
execute if score #asm_arm_step dw.sys matches 1 run function gallery:asm_lock_arm_1
execute if score #asm_arm_step dw.sys matches 1 run function gallery:asm_play_arm_4
execute if score #asm_arm_step dw.sys matches 2 run function gallery:asm_lock_arm_2
execute if score #asm_arm_step dw.sys matches 2 run function gallery:asm_play_arm_5
