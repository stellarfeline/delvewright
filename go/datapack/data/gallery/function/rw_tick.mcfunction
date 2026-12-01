gamemode spectator @s[gamemode=!spectator]
tag @s add dw_cutscene
execute if score @s dw.rwait matches 400.. run return run function gallery:rw_release
scoreboard players set #rw_left dw.sys 419
scoreboard players operation #rw_left dw.sys -= @s dw.rwait
scoreboard players set #rw_tps dw.sys 20
scoreboard players operation #rw_left dw.sys /= #rw_tps dw.sys
title @s actionbar {"color":"gray","fallback":"Back in %s","translate":"delve.gallery.delvewright.ui.respawn.wait","with":[{"color":"white","score":{"name":"#rw_left","objective":"dw.sys"}}]}
scoreboard players add @s dw.rwait 1
execute at @s unless predicate gallery:sneak_held run spectate @p[tag=!dw_cutscene,nbt=!{Health:0.0f}] @s
