tag @s remove dw_rcg_up_the_lane
scoreboard players set #r1st_up_the_lane dw.sys 1
execute unless entity @a[tag=dw_rcg_up_the_lane] run function gallery:race_up_the_lane_end
