execute unless score #ron_down_the_basin dw.sys matches 1 run return run function gallery:compass_aim {x:521,y:65,z:150}
scoreboard players add @s dw.rc.down_the_basin 0
scoreboard players add @s dw.rn.down_the_basin 0
execute if score @s dw.rc.down_the_basin matches 1.. run return run function gallery:compass_aim {x:521,y:65,z:150}
execute if score @s dw.rn.down_the_basin matches 0 run return run function gallery:compass_aim {x:519,y:65,z:144}
function gallery:compass_aim {x:521,y:65,z:150}
