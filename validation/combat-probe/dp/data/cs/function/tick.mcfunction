execute as @a[tag=t1] run item replace entity @s saddle with minecraft:air
tag @a[tag=t1] remove t1
tag @a[tag=t0] add t1
tag @a[tag=t0] remove t0
execute as @e[tag=jug] run data modify storage cs:log y append from entity @s Pos[1]
