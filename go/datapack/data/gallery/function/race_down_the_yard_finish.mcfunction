tag @s remove dw_rcg_down_the_yard
scoreboard players set #r1st_down_the_yard dw.sys 1
execute unless entity @a[tag=dw_rcg_down_the_yard] run function gallery:race_down_the_yard_end
