scoreboard players set #hlin_p_bf_0 dw.guide 0
execute if score #bf_0 dw.sys matches 1 if entity @a[x=1,y=67,z=9,dx=7,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #bf_0 dw.sys matches 1 if entity @a[x=2,y=67,z=7,dx=6,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #bf_0 dw.sys matches 1 if entity @a[x=2,y=67,z=10,dx=5,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #bf_0 dw.sys matches 1 if entity @a[x=2,y=67,z=11,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #bf_0 dw.sys matches 1 if entity @a[x=3,y=67,z=12,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #bf_0 dw.sys matches 1 if entity @a[x=5,y=67,z=13,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #bf_0 dw.sys matches 1 if entity @a[x=8,y=68,z=10,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_bf_0 dw.guide 1
execute if score #hlin_p_bf_0 dw.guide matches 1 unless score #hl_p_bf_0 dw.guide matches 1 run function gallery:hl_on_p_bf_0
execute if score #hlin_p_bf_0 dw.guide matches 0 if score #hl_p_bf_0 dw.guide matches 1 run function gallery:hl_off_p_bf_0
execute if score #hl_p_bf_0 dw.guide matches 1 run function gallery:hl_hold_p_bf_0
