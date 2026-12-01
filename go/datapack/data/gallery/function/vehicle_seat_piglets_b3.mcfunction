execute if entity @e[tag=dw_vehicle_piglets_b3] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_piglets_b3] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_piglets_b3] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_piglets_b3] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:pig 521.5 65.0 139.5 {Invulnerable:1b,PersistenceRequired:1b,Silent:1b,NoAI:1b,Rotation:[0f,0f],Tags:["dw_vehicle","dw_vehicle_piglets","dw_vehicle_piglets_b3"],equipment:{saddle:{id:"minecraft:saddle",count:1}},drop_chances:{saddle:0.0f}}
