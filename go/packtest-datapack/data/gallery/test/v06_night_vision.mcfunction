#> The Gallery: the declared night-vision mitigation really reaches a player in the area
# @dummy
# @timeout 100

scoreboard players reset @s
effect clear @s minecraft:night_vision
tp @s 15 70 15
function gallery:night_vision_tick
execute store success score #nv_nvis dw.sys run effect clear @s minecraft:night_vision
assert score #nv_nvis dw.sys matches 1
tp @s 1030 70 15
function gallery:night_vision_tick
execute store success score #nv_nvis dw.sys run effect clear @s minecraft:night_vision
assert score #nv_nvis dw.sys matches 0
