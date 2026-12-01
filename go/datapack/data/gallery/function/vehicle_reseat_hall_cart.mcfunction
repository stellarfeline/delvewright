execute as @e[tag=dw_vehicle_hall_cart] unless entity @s[x=514.5,y=65.0,z=150.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_hall_cart,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_hall_cart,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_hall_cart
execute unless entity @e[tag=dw_vehicle_hall_cart] run function gallery:vehicle_seat_hall_cart
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_hall_cart 100t replace
