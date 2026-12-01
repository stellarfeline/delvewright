execute store result storage gallery:guide aim.x int 1 run data get entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] Pos[0]
execute store result storage gallery:guide aim.y int 1 run data get entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] Pos[1]
execute store result storage gallery:guide aim.z int 1 run data get entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] Pos[2]
execute if entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] run function gallery:compass_aim with storage gallery:guide aim
execute unless entity @e[tag=dw_npc_marshal,type=!minecraft:interaction,limit=1] run function gallery:compass_spin
