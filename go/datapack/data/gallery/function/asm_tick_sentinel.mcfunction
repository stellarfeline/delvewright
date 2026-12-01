scoreboard players add #asm_sentinel_t dw.sys 1
execute if score #asm_sentinel_clip dw.sys matches 0.. unless score #asm_sentinel_done dw.sys matches 1 if score #asm_sentinel_t dw.sys >= #asm_sentinel_tpf dw.sys run function gallery:asm_adv_sentinel
execute if score #asm_sentinel_sm dw.sys matches 0 unless entity @a[x=23,dx=0,y=67,dy=0,z=12,dz=0,tag=!dw_cutscene] run scoreboard players set #asm_sentinel_step dw.sys 0
execute if score #asm_sentinel_sm dw.sys matches 0 if score #asm_sentinel_armed dw.sys matches 1 if entity @a[x=23,dx=0,y=67,dy=0,z=12,dz=0,tag=!dw_cutscene] run function gallery:asm_begin_sentinel
execute if score #asm_sentinel_sm dw.sys matches 2 run scoreboard players add #asm_sentinel_hold dw.sys 1
execute if score #asm_sentinel_sm dw.sys matches 2 if score #asm_sentinel_hold dw.sys >= #asm_sentinel_holdn dw.sys run function gallery:asm_swing_sentinel
execute if score #asm_sentinel_sm dw.sys matches 1 if score #asm_sentinel_done dw.sys matches 1 run function gallery:asm_hold_sentinel
execute if score #asm_sentinel_sm dw.sys matches 3 if score #asm_sentinel_done dw.sys matches 1 if score #asm_sentinel_t dw.sys >= #asm_sentinel_tpf dw.sys run function gallery:asm_land_sentinel
