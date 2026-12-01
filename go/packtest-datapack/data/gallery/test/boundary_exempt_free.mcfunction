#> The Gallery: a player outside the region carrying `dw_free` is never returned
# @dummy
# @timeout 100

scoreboard players reset @s
data modify storage dw:cp pos set value [15, 67, 2]
tp @s 1538 67 2
tag @s add dw_free
function gallery:boundary_tick
tag @s remove dw_free
execute store result score #bx_bex1 dw.sys run data get entity @s Pos[0] 1
assert score #bx_bex1 dw.sys matches 1538
