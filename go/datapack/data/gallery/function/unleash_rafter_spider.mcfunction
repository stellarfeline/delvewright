execute at @e[tag=dw_pup_rafter_spider,limit=1] run summon minecraft:cave_spider ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_rafter_spider"],CustomName:{fallback:"The Rafter Spider",translate:"delve.gallery.actor.rafter-spider.name"},CustomNameVisible:1b}
execute unless entity @e[tag=dw_actor_rafter_spider] run summon minecraft:cave_spider 21.5 67.0 27.5 {Rotation:[270f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_rafter_spider"],CustomName:{fallback:"The Rafter Spider",translate:"delve.gallery.actor.rafter-spider.name"},CustomNameVisible:1b}
execute if entity @e[tag=dw_pup_rafter_spider] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_rafter_spider] on passengers run ride @s dismount
execute as @e[tag=dw_pup_rafter_spider] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_rafter_spider] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
