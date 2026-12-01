scoreboard players set #hlin_p_sc_side_door dw.guide 0
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=9,y=67,z=24,dx=10,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=9,y=67,z=25,dx=2,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=9,y=67,z=27,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=9,y=67,z=28,dx=10,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=10,y=67,z=23,dx=8,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=12,y=68,z=25,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=12,y=69,z=22,dx=1,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=14,y=67,z=21,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=14,y=67,z=22,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=16,y=68,z=27,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=17,y=67,z=27,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute unless score #sc_side_door dw.sys matches 1 if entity @a[x=19,y=67,z=25,dx=0,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_sc_side_door dw.guide 1
execute if score #hlin_p_sc_side_door dw.guide matches 1 unless score #hl_p_sc_side_door dw.guide matches 1 run function gallery:hl_on_p_sc_side_door
execute if score #hlin_p_sc_side_door dw.guide matches 0 if score #hl_p_sc_side_door dw.guide matches 1 run function gallery:hl_off_p_sc_side_door
execute if score #hl_p_sc_side_door dw.guide matches 1 run function gallery:hl_hold_p_sc_side_door
