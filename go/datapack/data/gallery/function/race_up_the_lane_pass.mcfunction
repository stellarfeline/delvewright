tag @s add dw_rcg_up_the_lane
scoreboard players add @s dw.rc.up_the_lane 1
scoreboard players add @s dw.rn.up_the_lane 1
execute if score @s dw.rn.up_the_lane matches 1.. run scoreboard players set @s dw.rn.up_the_lane 0
tag @s[type=minecraft:player] add dw_caim_next
execute if score @s dw.rc.up_the_lane matches 1.. run return run function gallery:race_up_the_lane_finish
