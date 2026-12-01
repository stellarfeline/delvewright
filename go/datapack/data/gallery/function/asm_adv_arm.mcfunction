scoreboard players set #asm_arm_t dw.sys 0
scoreboard players add #asm_arm_f dw.sys 1
execute if score #asm_arm_clip dw.sys matches 0 if score #asm_arm_f dw.sys matches 1.. run scoreboard players set #asm_arm_done dw.sys 1
execute if score #asm_arm_clip dw.sys matches 1 if score #asm_arm_f dw.sys matches 2.. run scoreboard players set #asm_arm_f dw.sys 0
execute if score #asm_arm_clip dw.sys matches 2 if score #asm_arm_f dw.sys matches 1.. run scoreboard players set #asm_arm_done dw.sys 1
execute if score #asm_arm_clip dw.sys matches 3 if score #asm_arm_f dw.sys matches 0.. run scoreboard players set #asm_arm_done dw.sys 1
execute if score #asm_arm_clip dw.sys matches 4 if score #asm_arm_f dw.sys matches 1.. run scoreboard players set #asm_arm_done dw.sys 1
execute if score #asm_arm_clip dw.sys matches 5 if score #asm_arm_f dw.sys matches 1.. run scoreboard players set #asm_arm_done dw.sys 1
execute if score #asm_arm_clip dw.sys matches 6 if score #asm_arm_f dw.sys matches 1.. run scoreboard players set #asm_arm_done dw.sys 1
execute if score #asm_arm_clip dw.sys matches 7 if score #asm_arm_f dw.sys matches 1.. run scoreboard players set #asm_arm_done dw.sys 1
execute store result storage dw:asm arm.c int 1 run scoreboard players get #asm_arm_clip dw.sys
execute store result storage dw:asm arm.f int 1 run scoreboard players get #asm_arm_f dw.sys
function gallery:asm_apply_arm with storage dw:asm arm
