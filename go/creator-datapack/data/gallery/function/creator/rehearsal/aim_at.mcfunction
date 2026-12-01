execute store result score #x dw.rh run data get entity @e[tag=dw_rh_probe,limit=1] Pos[0] 1000
scoreboard players operation #x dw.rh /= #k1000 dw.rh
execute store result score #y dw.rh run data get entity @e[tag=dw_rh_probe,limit=1] Pos[1] 1000
scoreboard players operation #y dw.rh /= #k1000 dw.rh
execute store result score #z dw.rh run data get entity @e[tag=dw_rh_probe,limit=1] Pos[2] 1000
scoreboard players operation #z dw.rh /= #k1000 dw.rh
execute store result storage dw:rehearsal arg.s int 1 run scoreboard players get #s dw.rh
execute store result storage dw:rehearsal arg.x int 1 run scoreboard players get #x dw.rh
execute store result storage dw:rehearsal arg.y int 1 run scoreboard players get #y dw.rh
execute store result storage dw:rehearsal arg.z int 1 run scoreboard players get #z dw.rh
function gallery:creator/rehearsal/aim_apply with storage dw:rehearsal arg
