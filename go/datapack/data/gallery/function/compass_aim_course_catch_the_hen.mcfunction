execute unless score #ron_up_the_lane dw.sys matches 1 run return run function gallery:compass_aim_wave_catch_the_hen
scoreboard players add @s dw.rc.up_the_lane 0
scoreboard players add @s dw.rn.up_the_lane 0
execute if score @s dw.rc.up_the_lane matches 1.. run return run function gallery:compass_aim_wave_catch_the_hen
execute if score @s dw.rn.up_the_lane matches 0 run return run function gallery:compass_aim {x:514,y:65,z:133}
function gallery:compass_aim_wave_catch_the_hen
