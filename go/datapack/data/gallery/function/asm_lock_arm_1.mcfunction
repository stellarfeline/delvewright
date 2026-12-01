tag @a[tag=dw_asm_arm_target] remove dw_asm_arm_target
tag @a[x=5,dx=4,y=67,dy=0,z=10,dz=4,tag=!dw_cutscene] add dw_asm_arm_target_c
execute positioned 2.5 67 12.5 run tag @a[tag=dw_asm_arm_target_c,sort=furthest,limit=1] add dw_asm_arm_target
tag @a[tag=dw_asm_arm_target_c] remove dw_asm_arm_target_c
execute store result score #asm_arm_l0 dw.sys run data get entity @a[tag=dw_asm_arm_target,limit=1] Pos[0]
scoreboard players set #asm_arm_c dw.sys 5
scoreboard players operation #asm_arm_l0 dw.sys -= #asm_arm_c dw.sys
scoreboard players set #asm_arm_c dw.sys 0
scoreboard players operation #asm_arm_l0 dw.sys > #asm_arm_c dw.sys
scoreboard players set #asm_arm_c dw.sys 4
scoreboard players operation #asm_arm_l0 dw.sys < #asm_arm_c dw.sys
execute store result storage dw:asm arm.l0 int 1 run scoreboard players get #asm_arm_l0 dw.sys
execute store result score #asm_arm_l1 dw.sys run data get entity @a[tag=dw_asm_arm_target,limit=1] Pos[1]
scoreboard players set #asm_arm_c dw.sys 67
scoreboard players operation #asm_arm_l1 dw.sys -= #asm_arm_c dw.sys
scoreboard players set #asm_arm_c dw.sys 0
scoreboard players operation #asm_arm_l1 dw.sys > #asm_arm_c dw.sys
scoreboard players set #asm_arm_c dw.sys 0
scoreboard players operation #asm_arm_l1 dw.sys < #asm_arm_c dw.sys
execute store result storage dw:asm arm.l1 int 1 run scoreboard players get #asm_arm_l1 dw.sys
execute store result score #asm_arm_l2 dw.sys run data get entity @a[tag=dw_asm_arm_target,limit=1] Pos[2]
scoreboard players set #asm_arm_c dw.sys 10
scoreboard players operation #asm_arm_l2 dw.sys -= #asm_arm_c dw.sys
scoreboard players set #asm_arm_c dw.sys 0
scoreboard players operation #asm_arm_l2 dw.sys > #asm_arm_c dw.sys
scoreboard players set #asm_arm_c dw.sys 4
scoreboard players operation #asm_arm_l2 dw.sys < #asm_arm_c dw.sys
execute store result storage dw:asm arm.l2 int 1 run scoreboard players get #asm_arm_l2 dw.sys
function gallery:asm_lockat_arm_1 with storage dw:asm arm
tag @a[tag=dw_asm_arm_target] remove dw_asm_arm_target
