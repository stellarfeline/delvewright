scoreboard players set #asm_sentinel_base dw.sys 5
scoreboard players set #asm_sentinel_armed dw.sys 0
execute if score #asm_sentinel_live dw.sys matches 1 if score #asm_sentinel_sm dw.sys matches 0 run function gallery:asm_play_sentinel_5
