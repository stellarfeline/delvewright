kill @e[tag=dw_abody_hall_page]
execute at @e[tag=dw_pup_hall_page,limit=1] run summon minecraft:villager ~ ~ ~ {PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_hall_page"],equipment:{mainhand:{id:"minecraft:paper",count:1,components:{"minecraft:custom_name":{"fallback":"The Page's Pass","italic":false,"translate":"delve.gallery.actor.hall-page.equipment.main_hand.name"}}}},drop_chances:{mainhand:0.0f}}
execute unless entity @e[tag=dw_actor_hall_page] run summon minecraft:villager 17.5 67.0 5.5 {Rotation:[0f,0f],PersistenceRequired:1b,DeathLootTable:"minecraft:empty",Tags:["dw_actor","dw_actor_hall_page"],equipment:{mainhand:{id:"minecraft:paper",count:1,components:{"minecraft:custom_name":{"fallback":"The Page's Pass","italic":false,"translate":"delve.gallery.actor.hall-page.equipment.main_hand.name"}}}},drop_chances:{mainhand:0.0f}}
execute if entity @e[tag=dw_pup_hall_page] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_pup_hall_page] on passengers run ride @s dismount
execute as @e[tag=dw_pup_hall_page] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_pup_hall_page] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
