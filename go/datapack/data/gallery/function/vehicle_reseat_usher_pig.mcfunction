execute as @e[tag=dw_vehicle_usher_pig] unless entity @s[x=13.5,y=67.0,z=5.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_usher_pig,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_usher_pig,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_usher_pig
execute unless entity @e[tag=dw_vehicle_usher_pig] run function gallery:vehicle_seat_usher_pig
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_usher_pig 100t replace
