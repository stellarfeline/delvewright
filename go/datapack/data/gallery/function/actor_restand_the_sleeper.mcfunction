execute if entity @e[tag=dw_actor_the_sleeper] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_actor_the_sleeper] on passengers run ride @s dismount
execute as @e[tag=dw_actor_the_sleeper] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_actor_the_sleeper] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
summon minecraft:warden 517.5 65.0 2.5 {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_the_sleeper"],Brain:{memories:{"minecraft:dig_cooldown":{value:{},ttl:1200L}}}}
