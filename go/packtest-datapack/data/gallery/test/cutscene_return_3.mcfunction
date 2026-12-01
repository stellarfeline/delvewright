#> The Gallery: `cs_muster_10_2_9284e8c7` puts each of two players back where that player stood, facing where they faced — a cutscene moves nobody
# @environment gallery:solo/cutscene_return_3
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
scoreboard players set #run_muster_10_2_9284e8c7 dw.sys 0
dummy dwcsr3 spawn
kill @e[type=minecraft:marker,tag=dw_csr]
execute at @s run tp @s ~ ~ ~ 90 0
execute at @s run tp @a[name=dwcsr3,limit=1] ~4 ~ ~ -90 0
execute at @s run summon minecraft:marker ~ ~ ~ {Tags:["dw_csr","dw_csr_a"]}
execute at @a[name=dwcsr3,limit=1] run summon minecraft:marker ~ ~ ~ {Tags:["dw_csr","dw_csr_b"]}
function gallery:cs_muster_10_2_9284e8c7
schedule clear gallery:cs_tick_muster_10_2_9284e8c7
# the camera carries each body away from where it stood
execute at @s run tp @s ~ ~12 ~3
execute as @a[name=dwcsr3,limit=1] at @s run tp @s ~-6 ~12 ~
function gallery:cs_end_muster_10_2_9284e8c7
execute at @s store success score #csr3_a dw.sys if entity @e[type=minecraft:marker,tag=dw_csr_a,distance=..0.01]
assert score #csr3_a dw.sys matches 1
execute at @a[name=dwcsr3,limit=1] store success score #csr3_b dw.sys if entity @e[type=minecraft:marker,tag=dw_csr_b,distance=..0.01]
assert score #csr3_b dw.sys matches 1
execute store result score #csr3_ya dw.sys run data get entity @s Rotation[0]
assert score #csr3_ya dw.sys matches 90
execute store result score #csr3_yb dw.sys run data get entity @a[name=dwcsr3,limit=1] Rotation[0]
assert score #csr3_yb dw.sys matches -90
kill @e[type=minecraft:marker,tag=dw_csr]
dummy dwcsr3 leave
