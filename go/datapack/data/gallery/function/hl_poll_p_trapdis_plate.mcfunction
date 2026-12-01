scoreboard players set #hlin_p_trapdis_plate dw.guide 0
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=9,y=67,z=27,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=10,y=67,z=25,dx=1,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=10,y=67,z=28,dx=6,dy=0,dz=1,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=11,y=67,z=24,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=12,y=68,z=25,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=13,y=67,z=23,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=16,y=68,z=27,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute unless score #trapdis_plate dw.sys matches 1 if entity @a[x=17,y=67,z=27,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_p_trapdis_plate dw.guide 1
execute if score #hlin_p_trapdis_plate dw.guide matches 1 unless score #hl_p_trapdis_plate dw.guide matches 1 run function gallery:hl_on_p_trapdis_plate
execute if score #hlin_p_trapdis_plate dw.guide matches 0 if score #hl_p_trapdis_plate dw.guide matches 1 run function gallery:hl_off_p_trapdis_plate
execute if score #hl_p_trapdis_plate dw.guide matches 1 run function gallery:hl_hold_p_trapdis_plate
