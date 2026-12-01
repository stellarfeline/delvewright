kill @e[tag=dw_abody_bay_axolotl]
execute at @e[tag=dw_pup_bay_axolotl,limit=1] run summon minecraft:axolotl ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_bay_axolotl"]}
execute unless entity @e[tag=dw_actor_bay_axolotl] run summon minecraft:axolotl 25.5 67.0 24.5 {Rotation:[90f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_bay_axolotl"]}
execute if entity @e[tag=dw_pup_bay_axolotl] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_bay_axolotl] on passengers run ride @s dismount
execute as @e[tag=dw_pup_bay_axolotl] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_bay_axolotl] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
