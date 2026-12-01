#> The Gallery: a class taken while checkpoint 0 is armed arrives on its seat (spec-0141)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players reset @s dw.class
scoreboard players reset @s dw.classed
scoreboard players set #cp dw.sys 0
tp @s 47 67 2
execute as @s run function gallery:class_apply_wanderer
execute store result score #pcl_x dw.sys run data get entity @s Pos[0] 1
assert score #pcl_x dw.sys matches 6
execute store result score #pcl_z dw.sys run data get entity @s Pos[2] 1
assert score #pcl_z dw.sys matches 8
scoreboard players set #cp dw.sys -1
clear @s
tag @s remove dw_class_wanderer
scoreboard players reset @s dw.classed
scoreboard players reset #kit_wanderer_2 dw.sys
