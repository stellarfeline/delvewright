#> The Gallery: vehicle `vehicle/piglets` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_piglets_b0
execute store result score #vh_piglets_b0 dw.sys if entity @e[tag=dw_vehicle_piglets_b0]
assert score #vh_piglets_b0 dw.sys matches 1
assert entity @e[tag=dw_vehicle_piglets_b0,x=521.5,y=65.0,z=136.5,distance=..2]
scoreboard players reset #vh_piglets_b0 dw.sys
