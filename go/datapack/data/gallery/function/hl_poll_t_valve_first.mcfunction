scoreboard players set #hlin_t_valve_first dw.guide 0
execute if entity @a[x=14,y=67,z=1,dx=8,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_valve_first dw.guide 1
execute if entity @a[x=15,y=67,z=2,dx=7,dy=0,dz=2,tag=!dw_cutscene] run scoreboard players set #hlin_t_valve_first dw.guide 1
execute if entity @a[x=16,y=67,z=5,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_valve_first dw.guide 1
execute if entity @a[x=19,y=67,z=6,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_valve_first dw.guide 1
execute if score #hlin_t_valve_first dw.guide matches 1 unless score #hl_t_valve_first dw.guide matches 1 run function gallery:hl_on_t_valve_first
execute if score #hlin_t_valve_first dw.guide matches 0 if score #hl_t_valve_first dw.guide matches 1 run function gallery:hl_off_t_valve_first
execute if score #hl_t_valve_first dw.guide matches 1 run function gallery:hl_hold_t_valve_first
