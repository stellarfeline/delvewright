#> The Gallery: vehicle `vehicle/usher-pig` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_usher_pig
execute store result score #vh_usher_pig dw.sys if entity @e[tag=dw_vehicle_usher_pig]
assert score #vh_usher_pig dw.sys matches 1
assert entity @e[tag=dw_vehicle_usher_pig,x=13.5,y=67.0,z=5.5,distance=..2]
scoreboard players reset #vh_usher_pig dw.sys
