scoreboard players set #pulse_the_heart dw.sys 1
execute if score #party dw.f_lid_fell matches 1 unless score #party dw.f_boarded matches 1 if score #party dw.f_lid_fell matches 1 run playsound minecraft:entity.warden.heartbeat master @a[x=0,dx=30,y=64,dy=13,z=0,dz=30,tag=!dw_cutscene] 5.5 66.5 9.5 3.390099965749945 1.0
execute if score #party dw.f_lid_fell matches 1 unless score #party dw.f_boarded matches 1 if score #party dw.f_lid_fell matches 1 run schedule function gallery:pulse_the_heart 30t replace
execute unless score #party dw.f_lid_fell matches 1 run scoreboard players set #pulse_the_heart dw.sys 0
execute if score #party dw.f_boarded matches 1 run scoreboard players set #pulse_the_heart dw.sys 0
execute unless score #party dw.f_lid_fell matches 1 run scoreboard players set #pulse_the_heart dw.sys 0
