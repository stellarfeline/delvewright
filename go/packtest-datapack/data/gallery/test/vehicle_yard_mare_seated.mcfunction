#> The Gallery: vehicle `vehicle/yard-mare` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_yard_mare
execute store result score #vh_yard_mare dw.sys if entity @e[tag=dw_vehicle_yard_mare]
assert score #vh_yard_mare dw.sys matches 1
assert entity @e[tag=dw_vehicle_yard_mare,x=519.5,y=65.0,z=154.5,distance=..2]
scoreboard players reset #vh_yard_mare dw.sys
