execute if entity @e[tag=dw_vehicle_usher_pig] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_usher_pig] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_usher_pig] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_usher_pig] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:pig 13.5 67.0 5.5 {Invulnerable:1b,PersistenceRequired:1b,Silent:1b,NoAI:1b,Rotation:[0f,0f],Tags:["dw_vehicle","dw_vehicle_usher_pig"],equipment:{saddle:{id:"minecraft:saddle",count:1}},drop_chances:{saddle:0.0f},attributes:[{id:"minecraft:movement_speed",base:0.2}]}
execute if entity @e[tag=dw_vehicle_usher_pig] as @e[tag=dw_pup_hall_usher,limit=1] run ride @s mount @e[tag=dw_vehicle_usher_pig,limit=1]
execute if entity @e[tag=dw_vehicle_usher_pig] as @e[tag=dw_actor_hall_usher,tag=!dw_pup_hall_usher,type=!minecraft:interaction,limit=1] run ride @s mount @e[tag=dw_vehicle_usher_pig,limit=1]
execute as @e[tag=dw_actor_hall_usher,tag=!dw_pup_hall_usher,type=!minecraft:interaction,limit=1] on vehicle run data merge entity @s[tag=dw_vehicle_usher_pig] {NoAI:0b}
