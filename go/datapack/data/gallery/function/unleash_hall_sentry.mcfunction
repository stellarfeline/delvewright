kill @e[tag=dw_abody_hall_sentry]
execute at @e[tag=dw_pup_hall_sentry,limit=1] run summon minecraft:zombie ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_hall_sentry"],equipment:{head:{id:"minecraft:iron_helmet",count:1},chest:{id:"minecraft:iron_chestplate",count:1}},drop_chances:{head:0.0f,chest:0.0f}}
execute unless entity @e[tag=dw_actor_hall_sentry] run summon minecraft:zombie 15.5 67.0 5.5 {Rotation:[0f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_hall_sentry"],equipment:{head:{id:"minecraft:iron_helmet",count:1},chest:{id:"minecraft:iron_chestplate",count:1}},drop_chances:{head:0.0f,chest:0.0f}}
execute if entity @e[tag=dw_pup_hall_sentry] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_hall_sentry] on passengers run ride @s dismount
execute as @e[tag=dw_pup_hall_sentry] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_hall_sentry] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
