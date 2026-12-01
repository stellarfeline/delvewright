execute at @e[tag=dw_pup_hall_moth,limit=1] run summon minecraft:bat ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"gallery:dw_drop/actor_hall_moth",Tags:["dw_actor","dw_actor_hall_moth"],CustomName:{fallback:"The Hall Moth",translate:"delve.gallery.actor.hall-moth.name"},CustomNameVisible:1b}
execute unless entity @e[tag=dw_actor_hall_moth] run summon minecraft:bat 25.5 67.0 22.5 {Rotation:[90f,0f],PersistenceRequired:1b,DeathLootTable:"gallery:dw_drop/actor_hall_moth",Tags:["dw_actor","dw_actor_hall_moth"],CustomName:{fallback:"The Hall Moth",translate:"delve.gallery.actor.hall-moth.name"},CustomNameVisible:1b}
execute as @e[tag=dw_pup_hall_moth] run data merge entity @s {drop_chances:{mainhand:0.0f,offhand:0.0f,head:0.0f,chest:0.0f,legs:0.0f,feet:0.0f,body:0.0f,saddle:0.0f},DeathLootTable:"minecraft:empty"}
execute if entity @e[tag=dw_pup_hall_moth] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_hall_moth] on passengers run ride @s dismount
execute as @e[tag=dw_pup_hall_moth] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_hall_moth] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
function gallery:hb_max_actor_hall_moth
