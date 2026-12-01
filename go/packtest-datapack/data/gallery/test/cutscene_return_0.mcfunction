#> The Gallery: `cs_stall_6_2_0002f4de_m02639136` puts each of two players back where that player stood, facing where they faced — a cutscene moves nobody
# @environment gallery:solo/cutscene_return_0
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #run_stall_6_2_0002f4de_m02639136 dw.sys 0
dummy dwcsr0 spawn
kill @e[type=minecraft:marker,tag=dw_csr]
execute at @s run tp @s ~ ~ ~ 90 0
execute at @s run tp @a[name=dwcsr0,limit=1] ~4 ~ ~ -90 0
execute at @s run summon minecraft:marker ~ ~ ~ {Tags:["dw_csr","dw_csr_a"]}
execute at @a[name=dwcsr0,limit=1] run summon minecraft:marker ~ ~ ~ {Tags:["dw_csr","dw_csr_b"]}
function gallery:cs_stall_6_2_0002f4de_m02639136
schedule clear gallery:cs_tick_stall_6_2_0002f4de_m02639136
# the camera carries each body away from where it stood
execute at @s run tp @s ~ ~12 ~3
execute as @a[name=dwcsr0,limit=1] at @s run tp @s ~-6 ~12 ~
function gallery:cs_end_stall_6_2_0002f4de_m02639136
execute at @s store success score #csr0_a dw.sys if entity @e[type=minecraft:marker,tag=dw_csr_a,distance=..0.01]
assert score #csr0_a dw.sys matches 1
execute at @a[name=dwcsr0,limit=1] store success score #csr0_b dw.sys if entity @e[type=minecraft:marker,tag=dw_csr_b,distance=..0.01]
assert score #csr0_b dw.sys matches 1
execute store result score #csr0_ya dw.sys run data get entity @s Rotation[0]
assert score #csr0_ya dw.sys matches 90
execute store result score #csr0_yb dw.sys run data get entity @a[name=dwcsr0,limit=1] Rotation[0]
assert score #csr0_yb dw.sys matches -90
kill @e[type=minecraft:marker,tag=dw_csr]
dummy dwcsr0 leave
