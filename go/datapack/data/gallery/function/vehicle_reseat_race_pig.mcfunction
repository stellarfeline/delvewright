execute as @e[tag=dw_vehicle_race_pig] unless entity @s[x=519.5,y=65.0,z=134.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_race_pig,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_race_pig,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_race_pig
execute unless entity @e[tag=dw_vehicle_race_pig] run function gallery:vehicle_seat_race_pig
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_race_pig 100t replace
