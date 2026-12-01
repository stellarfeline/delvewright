execute as @e[tag=dw_vehicle_yard_skiff] unless entity @s[x=519.5,y=65.52326049804688,z=142.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_yard_skiff,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_yard_skiff,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_yard_skiff
execute unless entity @e[tag=dw_vehicle_yard_skiff] run function gallery:vehicle_seat_yard_skiff
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_yard_skiff 100t replace
