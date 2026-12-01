execute if entity @e[tag=dw_vehicle_yard_jenny] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_yard_jenny] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_yard_jenny] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_yard_jenny] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:donkey 514.5 65.0 131.5 {Invulnerable:1b,PersistenceRequired:1b,Silent:1b,NoAI:1b,Tame:1b,Rotation:[0f,0f],Tags:["dw_vehicle","dw_vehicle_yard_jenny"],CustomName:{fallback:"Jenny",translate:"delve.gallery.vehicle.yard-jenny.name"},CustomNameVisible:1b,equipment:{saddle:{id:"minecraft:saddle",count:1}},drop_chances:{saddle:0.0f}}
