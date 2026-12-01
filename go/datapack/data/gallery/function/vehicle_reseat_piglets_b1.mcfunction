execute as @e[tag=dw_vehicle_piglets_b1] unless entity @s[x=521.5,y=65.0,z=137.5,distance=..1.5] run tag @s add dw_vehicle_reseat
execute as @e[tag=dw_vehicle_piglets_b1,tag=dw_vehicle_reseat] on passengers on vehicle run tag @s remove dw_vehicle_reseat
execute if entity @e[tag=dw_vehicle_piglets_b1,tag=dw_vehicle_reseat] run function gallery:vehicle_seat_piglets_b1
execute unless entity @e[tag=dw_vehicle_piglets_b1] if score #pn_v_piglets dw.sys matches 2.. run function gallery:vehicle_seat_piglets_b1
tag @e[tag=dw_vehicle_reseat] remove dw_vehicle_reseat
schedule function gallery:vehicle_reseat_piglets_b1 100t replace
