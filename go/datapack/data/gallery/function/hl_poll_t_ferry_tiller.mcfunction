scoreboard players set #hlin_t_ferry_tiller dw.guide 0
execute if score #party dw.f_boarded matches 1 if entity @a[x=8,y=69,z=21,dx=5,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=9,y=69,z=20,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=9,y=69,z=22,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=10,y=67,z=18,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=10,y=67,z=24,dx=6,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=11,y=67,z=17,dx=4,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=11,y=67,z=25,dx=0,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=12,y=68,z=25,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=13,y=67,z=19,dx=3,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=13,y=67,z=20,dx=2,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=14,y=67,z=21,dx=3,dy=0,dz=2,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #party dw.f_boarded matches 1 if entity @a[x=16,y=69,z=20,dx=1,dy=0,dz=0,tag=!dw_cutscene] run scoreboard players set #hlin_t_ferry_tiller dw.guide 1
execute if score #hlin_t_ferry_tiller dw.guide matches 1 unless score #hl_t_ferry_tiller dw.guide matches 1 run function gallery:hl_on_t_ferry_tiller
execute if score #hlin_t_ferry_tiller dw.guide matches 0 if score #hl_t_ferry_tiller dw.guide matches 1 run function gallery:hl_off_t_ferry_tiller
execute if score #hl_t_ferry_tiller dw.guide matches 1 run function gallery:hl_hold_t_ferry_tiller
