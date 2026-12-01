execute at @e[tag=dw_pup_basin_frog,limit=1] run summon minecraft:frog ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_basin_frog"]}
execute unless entity @e[tag=dw_actor_basin_frog] run summon minecraft:frog 517.5 66.0 146.5 {Rotation:[270f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_basin_frog"]}
execute if entity @e[tag=dw_pup_basin_frog] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_basin_frog] on passengers run ride @s dismount
execute as @e[tag=dw_pup_basin_frog] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_basin_frog] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
