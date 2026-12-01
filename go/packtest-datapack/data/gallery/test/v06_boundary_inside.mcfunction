#> The Gallery: a player inside the playable region is never moved
# @dummy
# @timeout 100

scoreboard players reset @s
data modify storage dw:cp pos set value [15, 67, 2]
tp @s 20 67 2
execute store result score #px_bins dw.sys run data get entity @s Pos[0] 1
assert score #px_bins dw.sys matches -16..538
function gallery:boundary_tick
execute store result score #bx_bins dw.sys run data get entity @s Pos[0] 1
assert score #bx_bins dw.sys matches 20
