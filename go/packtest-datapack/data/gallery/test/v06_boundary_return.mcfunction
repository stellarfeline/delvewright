#> The Gallery: a player outside the playable region returns to the last checkpoint
# @dummy
# @timeout 100

scoreboard players reset @s
data modify storage dw:cp pos set value [15, 67, 2]
tp @s 1538 67 2
function gallery:boundary_tick
execute store result score #bx_bret dw.sys run data get entity @s Pos[0] 1
assert score #bx_bret dw.sys matches 15
