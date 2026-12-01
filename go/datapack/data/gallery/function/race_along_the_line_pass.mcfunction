tag @s add dw_rcg_along_the_line
scoreboard players add @s dw.rc.along_the_line 1
scoreboard players add @s dw.rn.along_the_line 1
execute if score @s dw.rn.along_the_line matches 1.. run scoreboard players set @s dw.rn.along_the_line 0
execute if score @s dw.rc.along_the_line matches 1.. run return run function gallery:race_along_the_line_finish
