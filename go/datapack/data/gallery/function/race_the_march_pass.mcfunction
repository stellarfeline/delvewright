tag @s add dw_rcg_the_march
scoreboard players add @s dw.rc.the_march 1
scoreboard players add @s dw.rn.the_march 1
execute if score @s dw.rn.the_march matches 1.. run scoreboard players set @s dw.rn.the_march 0
execute if score @s dw.rc.the_march matches 1.. run return run function gallery:race_the_march_finish
