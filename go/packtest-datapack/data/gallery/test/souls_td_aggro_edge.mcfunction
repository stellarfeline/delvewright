#> The Gallery: aggro-edge wave `wave/edge` materializes on its perception ring, never on the defended point (spec-0016 §6)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:setup
scoreboard players set #placed dw.sys 1
kill @e[tag=dw_wave_edge]
function gallery:spawn_edge
execute store result score #n_tdedg dw.sys if entity @e[tag=dw_wave_edge]
assert score #n_tdedg dw.sys matches 1
execute positioned 25.5 67.0 29.5 store result score #r0_tdedg dw.sys if entity @e[tag=dw_wave_edge,type=minecraft:skeleton,distance=10.9..12.1]
assert score #r0_tdedg dw.sys matches 1
kill @e[tag=dw_wave_edge]
