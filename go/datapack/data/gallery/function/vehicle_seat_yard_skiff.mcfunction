execute if entity @e[tag=dw_vehicle_yard_skiff] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_yard_skiff] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_yard_skiff] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_yard_skiff] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:oak_boat 519.5 65.52326049804688 142.5 {Invulnerable:1b,Rotation:[0f,0f],Tags:["dw_vehicle","dw_vehicle_yard_skiff"],CustomName:{fallback:"The Gull",translate:"delve.gallery.vehicle.yard-skiff.name"},CustomNameVisible:1b}
