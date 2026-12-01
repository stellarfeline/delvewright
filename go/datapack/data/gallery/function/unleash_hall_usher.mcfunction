execute at @e[tag=dw_pup_hall_usher,limit=1] run summon minecraft:villager ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_hall_usher"]}
execute unless entity @e[tag=dw_actor_hall_usher] run summon minecraft:villager 13.5 67.0 5.5 {Rotation:[0f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_hall_usher"]}
execute if entity @e[tag=dw_pup_hall_usher] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_hall_usher] on passengers run ride @s dismount
execute as @e[tag=dw_pup_hall_usher] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_hall_usher] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
execute if entity @e[tag=dw_vehicle_usher_pig] as @e[tag=dw_pup_hall_usher,limit=1] run ride @s mount @e[tag=dw_vehicle_usher_pig,limit=1]
execute if entity @e[tag=dw_vehicle_usher_pig] as @e[tag=dw_actor_hall_usher,tag=!dw_pup_hall_usher,type=!minecraft:interaction,limit=1] run ride @s mount @e[tag=dw_vehicle_usher_pig,limit=1]
execute as @e[tag=dw_actor_hall_usher,tag=!dw_pup_hall_usher,type=!minecraft:interaction,limit=1] on vehicle run data merge entity @s[tag=dw_vehicle_usher_pig] {NoAI:0b}
