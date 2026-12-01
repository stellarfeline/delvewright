scoreboard players set #asm_arm_sm dw.sys 2
scoreboard players set #asm_arm_hold dw.sys 0
execute if score #asm_arm_step dw.sys matches 0 run scoreboard players set #asm_arm_holdn dw.sys 10
execute if score #asm_arm_step dw.sys matches 1 run scoreboard players set #asm_arm_holdn dw.sys 10
execute if score #asm_arm_step dw.sys matches 2 run scoreboard players set #asm_arm_holdn dw.sys 6
