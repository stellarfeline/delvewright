tag @e[tag=dw_caim] remove dw_caim
execute at @s run tag @e[tag=dw_wave_muster,sort=nearest,limit=1] add dw_caim
execute store result storage gallery:guide aim.x int 1 run data get entity @e[tag=dw_caim,limit=1] Pos[0]
execute store result storage gallery:guide aim.y int 1 run data get entity @e[tag=dw_caim,limit=1] Pos[1]
execute store result storage gallery:guide aim.z int 1 run data get entity @e[tag=dw_caim,limit=1] Pos[2]
execute if entity @e[tag=dw_caim,limit=1] run function gallery:compass_aim with storage gallery:guide aim
execute unless entity @e[tag=dw_caim,limit=1] run function gallery:compass_aim {x:15,y:67,z:19}
tag @e[tag=dw_caim] remove dw_caim
