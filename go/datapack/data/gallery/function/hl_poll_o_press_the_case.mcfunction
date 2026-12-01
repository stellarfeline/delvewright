scoreboard players set #hlin_o_press_the_case dw.guide 0
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=10,y=67,z=6,dx=10,dy=0,dz=2,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=10,y=67,z=10,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=10,y=68,z=11,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=11,y=67,z=5,dx=8,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=12,y=67,z=4,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=12,y=67,z=9,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=12,y=67,z=10,dx=8,dy=0,dz=2,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=12,y=67,z=13,dx=5,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=15,y=67,z=3,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=15,y=67,z=15,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=16,y=68,z=9,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #gs_press_the_case dw.guide matches 1 if entity @a[x=17,y=67,z=9,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_o_press_the_case dw.guide 1
execute if score #hlin_o_press_the_case dw.guide matches 1 unless score #hl_o_press_the_case dw.guide matches 1 run function gallery:hl_on_o_press_the_case
execute if score #hlin_o_press_the_case dw.guide matches 0 if score #hl_o_press_the_case dw.guide matches 1 run function gallery:hl_off_o_press_the_case
execute if score #hl_o_press_the_case dw.guide matches 1 run function gallery:hl_hold_o_press_the_case
