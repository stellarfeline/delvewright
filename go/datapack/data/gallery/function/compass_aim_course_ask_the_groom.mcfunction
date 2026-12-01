execute unless score #ron_down_the_yard dw.sys matches 1 run return run function gallery:compass_aim_body_ask_the_groom
scoreboard players add @s dw.rc.down_the_yard 0
scoreboard players add @s dw.rn.down_the_yard 0
execute if score @s dw.rc.down_the_yard matches 1.. run return run function gallery:compass_aim_body_ask_the_groom
execute if score @s dw.rn.down_the_yard matches 0 run return run function gallery:compass_aim {x:519,y:65,z:156}
function gallery:compass_aim_body_ask_the_groom
