#> The Gallery: a player outside the region carrying `dw_cutscene` is never returned
# @dummy
# @timeout 100

scoreboard players reset @s
data modify storage dw:cp pos set value [15, 67, 2]
tp @s 1538 67 2
tag @s add dw_cutscene
function gallery:boundary_tick
tag @s remove dw_cutscene
execute store result score #bx_bex0 dw.sys run data get entity @s Pos[0] 1
assert score #bx_bex0 dw.sys matches 1538
