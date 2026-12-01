tag @s add dw_rcg_down_the_yard
scoreboard players add @s dw.rc.down_the_yard 1
scoreboard players add @s dw.rn.down_the_yard 1
execute if score @s dw.rn.down_the_yard matches 1.. run scoreboard players set @s dw.rn.down_the_yard 0
tag @s[type=minecraft:player] add dw_caim_next
execute if score @s dw.rc.down_the_yard matches 1.. run return run function gallery:race_down_the_yard_finish
