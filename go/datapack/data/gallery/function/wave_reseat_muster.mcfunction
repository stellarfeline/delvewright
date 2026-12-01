execute as @e[tag=dw_wave_muster] run data merge entity @s {drop_chances:{mainhand:0.0f,offhand:0.0f,head:0.0f,chest:0.0f,legs:0.0f,feet:0.0f,body:0.0f,saddle:0.0f},DeathLootTable:"minecraft:empty"}
execute if entity @e[tag=dw_wave_muster] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_wave_muster] on passengers run ride @s dismount
execute as @e[tag=dw_wave_muster] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_wave_muster] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
execute if entity @e[tag=dw_wmount_muster] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_wmount_muster] on passengers run ride @s dismount
execute as @e[tag=dw_wmount_muster] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_wmount_muster] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
function gallery:spawn_muster_party
