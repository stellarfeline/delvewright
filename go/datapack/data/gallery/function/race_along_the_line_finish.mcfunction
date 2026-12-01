tag @s remove dw_rcg_along_the_line
scoreboard players set #r1st_along_the_line dw.sys 1
execute unless entity @a[tag=dw_rcg_along_the_line] run function gallery:race_along_the_line_end
