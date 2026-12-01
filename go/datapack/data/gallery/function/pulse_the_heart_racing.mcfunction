scoreboard players set #pulse_the_heart_racing dw.sys 1
execute if score #party dw.f_boarded matches 1 run playsound minecraft:entity.warden.heartbeat master @a[x=0,dx=30,y=64,dy=13,z=0,dz=30,tag=!dw_cutscene] 5.5 66.5 9.5 3.390099965749945 1.2
execute if score #party dw.f_boarded matches 1 run schedule function gallery:pulse_the_heart_racing 14t replace
execute unless score #party dw.f_boarded matches 1 run scoreboard players set #pulse_the_heart_racing dw.sys 0
