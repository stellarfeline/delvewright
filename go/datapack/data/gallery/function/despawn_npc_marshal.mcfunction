execute if entity @e[tag=dw_npc_marshal] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_npc_marshal] on passengers run ride @s dismount
execute as @e[tag=dw_npc_marshal] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_npc_marshal] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
