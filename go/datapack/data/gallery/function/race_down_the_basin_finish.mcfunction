tag @s remove dw_rcg_down_the_basin
scoreboard players set #r1st_down_the_basin dw.sys 1
execute unless entity @a[tag=dw_rcg_down_the_basin] run function gallery:race_down_the_basin_end
