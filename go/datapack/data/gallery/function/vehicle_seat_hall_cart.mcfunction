execute if entity @e[tag=dw_vehicle_hall_cart] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_hall_cart] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_hall_cart] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_hall_cart] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:minecart 514.5 65.0 150.5 {Invulnerable:1b,Rotation:[0f,0f],Tags:["dw_vehicle","dw_vehicle_hall_cart"]}
