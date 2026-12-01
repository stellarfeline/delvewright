#> The Gallery: vehicle `vehicle/yard-skiff` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_yard_skiff
execute store result score #vh_yard_skiff dw.sys if entity @e[tag=dw_vehicle_yard_skiff]
assert score #vh_yard_skiff dw.sys matches 1
assert entity @e[tag=dw_vehicle_yard_skiff,x=519.5,y=65.0,z=142.5,distance=..2]
scoreboard players reset #vh_yard_skiff dw.sys
