execute as @e[tag=dw_vehicle_piglets_b0] unless entity @s[x=521.5,y=65.0,z=136.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_piglets_b0,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_piglets_b0,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_piglets_b0
execute unless entity @e[tag=dw_vehicle_piglets_b0] run function gallery:vehicle_seat_piglets_b0
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_piglets_b0 100t replace
