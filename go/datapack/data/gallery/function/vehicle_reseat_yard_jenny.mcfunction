tag @e[tag=dw_vehicle_yard_jenny] add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_yard_jenny,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute as @e[tag=dw_vehicle_yard_jenny,tag=dw_vehicle_reseat] run data merge entity @s {NoAI:1b}
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
execute unless entity @e[tag=dw_vehicle_yard_jenny] run function gallery:vehicle_seat_yard_jenny
schedule function gallery:vehicle_reseat_yard_jenny 100t replace
