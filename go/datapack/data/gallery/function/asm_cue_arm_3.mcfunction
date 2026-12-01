scoreboard players set #asm_arm_base dw.sys 3
scoreboard players set #asm_arm_armed dw.sys 0
execute if score #asm_arm_live dw.sys matches 1 if score #asm_arm_sm dw.sys matches 0 run function gallery:asm_play_arm_3
