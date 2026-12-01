execute unless score #ron_round_the_paddock dw.sys matches 1 run return run function gallery:compass_aim {x:514,y:65,z:138}
scoreboard players add @s dw.rc.round_the_paddock 0
scoreboard players add @s dw.rn.round_the_paddock 0
execute if score @s dw.rc.round_the_paddock matches 4.. run return run function gallery:compass_aim {x:514,y:65,z:138}
execute if score @s dw.rn.round_the_paddock matches 0 run return run function gallery:compass_aim {x:518,y:65,z:134}
execute if score @s dw.rn.round_the_paddock matches 1 run return run function gallery:compass_aim {x:517,y:65,z:135}
function gallery:compass_aim {x:514,y:65,z:138}
