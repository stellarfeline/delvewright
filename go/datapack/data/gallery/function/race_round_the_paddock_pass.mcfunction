tag @s add dw_rcg_round_the_paddock
scoreboard players add @s dw.rc.round_the_paddock 1
scoreboard players add @s dw.rn.round_the_paddock 1
execute if score @s dw.rn.round_the_paddock matches 2.. run scoreboard players set @s dw.rn.round_the_paddock 0
tag @s[type=minecraft:player] add dw_caim_next
execute if score @s dw.rc.round_the_paddock matches 4.. run return run function gallery:race_round_the_paddock_finish
execute if entity @s[type=minecraft:player] run title @s actionbar [{"fallback":"Checkpoint","translate":"delve.gallery.race.round-the-paddock.passed"},{"text":" "},{"score":{"name":"@s","objective":"dw.rc.round_the_paddock"}},{"text":"/4"}]
