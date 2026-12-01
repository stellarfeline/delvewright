execute as @e[tag=dw_vehicle_yard_mare] unless entity @s[x=519.5,y=65.0,z=154.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_yard_mare,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_yard_mare,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_yard_mare
execute unless entity @e[tag=dw_vehicle_yard_mare] run function gallery:vehicle_seat_yard_mare
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_yard_mare 100t replace
