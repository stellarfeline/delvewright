execute store result score #x dw.rh run data get entity @s Pos[0] 1000
execute store result score #y dw.rh run data get entity @s Pos[1] 1000
execute store result score #z dw.rh run data get entity @s Pos[2] 1000
scoreboard players add #y dw.rh 1620
scoreboard players operation #x dw.rh /= #k1000 dw.rh
scoreboard players operation #y dw.rh /= #k1000 dw.rh
scoreboard players operation #z dw.rh /= #k1000 dw.rh
execute store result storage dw:rehearsal arg.s int 1 run scoreboard players get #s dw.rh
execute store result storage dw:rehearsal arg.x int 1 run scoreboard players get #x dw.rh
execute store result storage dw:rehearsal arg.y int 1 run scoreboard players get #y dw.rh
execute store result storage dw:rehearsal arg.z int 1 run scoreboard players get #z dw.rh
function gallery:creator/rehearsal/mark_apply with storage dw:rehearsal arg
