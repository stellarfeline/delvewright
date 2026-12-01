execute at @e[tag=dw_pup_destrier,limit=1] run summon minecraft:horse ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_destrier"],equipment:{body:{id:"minecraft:iron_horse_armor",count:1},saddle:{id:"minecraft:saddle",count:1}},drop_chances:{body:2.0f,saddle:2.0f},Variant:772}
execute unless entity @e[tag=dw_actor_destrier] run summon minecraft:horse 259.5 67.0 3.5 {Rotation:[180f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_destrier"],equipment:{body:{id:"minecraft:iron_horse_armor",count:1},saddle:{id:"minecraft:saddle",count:1}},drop_chances:{body:2.0f,saddle:2.0f},Variant:772}
execute as @e[tag=dw_pup_destrier] run data merge entity @s {drop_chances:{mainhand:0.0f,offhand:0.0f,head:0.0f,chest:0.0f,legs:0.0f,feet:0.0f,body:0.0f,saddle:0.0f},DeathLootTable:"minecraft:empty"}
execute if entity @e[tag=dw_pup_destrier] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_destrier] on passengers run ride @s dismount
execute as @e[tag=dw_pup_destrier] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_destrier] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
