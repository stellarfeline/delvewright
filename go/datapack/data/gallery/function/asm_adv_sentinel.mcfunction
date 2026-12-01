scoreboard players set #asm_sentinel_t dw.sys 0
scoreboard players add #asm_sentinel_f dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 0 if score #asm_sentinel_f dw.sys matches 1.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 1 if score #asm_sentinel_f dw.sys matches 2.. run scoreboard players set #asm_sentinel_f dw.sys 0
execute if score #asm_sentinel_clip dw.sys matches 2 if score #asm_sentinel_f dw.sys matches 0.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 3 if score #asm_sentinel_f dw.sys matches 1.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 4 if score #asm_sentinel_f dw.sys matches 1.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 5 if score #asm_sentinel_f dw.sys matches 1.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 6 if score #asm_sentinel_f dw.sys matches 1.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 7 if score #asm_sentinel_f dw.sys matches 1.. run scoreboard players set #asm_sentinel_done dw.sys 1
execute store result storage dw:asm sentinel.c int 1 run scoreboard players get #asm_sentinel_clip dw.sys
execute store result storage dw:asm sentinel.f int 1 run scoreboard players get #asm_sentinel_f dw.sys
function gallery:asm_apply_sentinel with storage dw:asm sentinel
