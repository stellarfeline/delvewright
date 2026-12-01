execute if score #asm_sentinel_step dw.sys matches 0 if score #asm_sentinel_aim dw.sys matches 0 run function gallery:asm_land_sentinel_0_0
execute if score #asm_sentinel_step dw.sys matches 0 if score #asm_sentinel_aim dw.sys matches 1 run function gallery:asm_land_sentinel_0_1
execute if score #asm_sentinel_step dw.sys matches 0 if score #asm_sentinel_aim dw.sys matches 2 run function gallery:asm_land_sentinel_0_2
execute if score #asm_sentinel_step dw.sys matches 0 if score #asm_sentinel_aim dw.sys matches 3 run function gallery:asm_land_sentinel_0_3
scoreboard players add #asm_sentinel_lands dw.sys 1
scoreboard players add #asm_sentinel_step dw.sys 1
execute if score #asm_sentinel_step dw.sys matches 1.. run scoreboard players set #asm_sentinel_step dw.sys 0
scoreboard players set #asm_sentinel_sm dw.sys 0
function gallery:asm_resume_sentinel
