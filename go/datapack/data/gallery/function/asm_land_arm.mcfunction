execute if score #asm_arm_step dw.sys matches 0 run function gallery:asm_landat_arm_0 with storage dw:asm arm
execute if score #asm_arm_step dw.sys matches 1 run function gallery:asm_landat_arm_1 with storage dw:asm arm
execute if score #asm_arm_step dw.sys matches 2 run function gallery:asm_landat_arm_2 with storage dw:asm arm
scoreboard players add #asm_arm_lands dw.sys 1
scoreboard players add #asm_arm_step dw.sys 1
execute if score #asm_arm_step dw.sys matches 3.. run scoreboard players set #asm_arm_step dw.sys 0
scoreboard players set #asm_arm_sm dw.sys 0
function gallery:asm_resume_arm
