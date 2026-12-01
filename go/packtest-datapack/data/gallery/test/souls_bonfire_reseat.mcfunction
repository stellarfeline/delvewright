#> The Gallery: a bonfire rest re-seats wave `wave/muster` — but only once met (spec-0016 §1)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
function gallery:bonfire_rest_0
execute store result score #bu_bfs dw.sys if entity @e[tag=dw_wave_muster]
assert score #bu_bfs dw.sys matches 0
scoreboard players set #pn_muster dw.sys 1
function gallery:spawn_muster_party
assert score #wseat_muster dw.sys matches 1
kill @e[tag=dw_wave_muster]
execute store result score #bw_bfs dw.sys if entity @e[tag=dw_wave_muster]
assert score #bw_bfs dw.sys matches 0
function gallery:bonfire_rest_0
execute store result score #br_bfs dw.sys if entity @e[tag=dw_wave_muster]
assert score #br_bfs dw.sys matches 3
execute as @e[tag=dw_wave_muster,limit=1] store result entity @s Health float 0.005 run attribute @s minecraft:max_health get 100
tag @e[tag=dw_wave_muster,limit=1] add dw_bfchip
execute store result score #bp_bfs dw.sys if entity @e[tag=dw_bfchip]
assert score #bp_bfs dw.sys matches 1
function gallery:bonfire_rest_0
execute store result score #bc_bfs dw.sys if entity @e[tag=dw_bfchip]
assert score #bc_bfs dw.sys matches 0
execute store result score #bf_bfs dw.sys if entity @e[tag=dw_wave_muster]
assert score #bf_bfs dw.sys matches 3
kill @e[tag=dw_wave_muster]
scoreboard players set #wseat_muster dw.sys 0
