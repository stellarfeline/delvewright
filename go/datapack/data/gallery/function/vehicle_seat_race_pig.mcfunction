execute if entity @e[tag=dw_vehicle_race_pig] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_race_pig] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_race_pig] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_race_pig] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:pig 519.5 65.0 134.5 {Invulnerable:1b,PersistenceRequired:1b,Silent:1b,NoAI:1b,Rotation:[90f,0f],Tags:["dw_vehicle","dw_vehicle_race_pig"],CustomName:{fallback:"Clover",translate:"delve.gallery.vehicle.race-pig.name"},CustomNameVisible:1b,equipment:{saddle:{id:"minecraft:saddle",count:1}},drop_chances:{saddle:0.0f},attributes:[{id:"minecraft:movement_speed",base:0.25}]}
