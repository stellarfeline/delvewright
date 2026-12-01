scoreboard players set #hlin_p_tgdis_inner_door dw.guide 0
execute unless score #tgdis_inner_door dw.sys matches 1 if entity @a[x=9,y=67,z=25,dx=2,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_tgdis_inner_door dw.guide 1
execute unless score #tgdis_inner_door dw.sys matches 1 if entity @a[x=9,y=67,z=27,dx=6,dy=0,dz=2,tag=!dw_cutscene] run scoreboard players set #hlin_p_tgdis_inner_door dw.guide 1
execute unless score #tgdis_inner_door dw.sys matches 1 if entity @a[x=10,y=67,z=24,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_tgdis_inner_door dw.guide 1
execute unless score #tgdis_inner_door dw.sys matches 1 if entity @a[x=12,y=67,z=23,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_tgdis_inner_door dw.guide 1
execute unless score #tgdis_inner_door dw.sys matches 1 if entity @a[x=12,y=68,z=25,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_tgdis_inner_door dw.guide 1
execute if score #hlin_p_tgdis_inner_door dw.guide matches 1 unless score #hl_p_tgdis_inner_door dw.guide matches 1 run function gallery:hl_on_p_tgdis_inner_door
execute if score #hlin_p_tgdis_inner_door dw.guide matches 0 if score #hl_p_tgdis_inner_door dw.guide matches 1 run function gallery:hl_off_p_tgdis_inner_door
execute if score #hl_p_tgdis_inner_door dw.guide matches 1 run function gallery:hl_hold_p_tgdis_inner_door
