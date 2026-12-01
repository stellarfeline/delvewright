#> The Gallery: vehicle `vehicle/yard-jenny` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_yard_jenny
execute store result score #vh_yard_jenny dw.sys if entity @e[tag=dw_vehicle_yard_jenny]
assert score #vh_yard_jenny dw.sys matches 1
assert entity @e[tag=dw_vehicle_yard_jenny,x=514.5,y=65.0,z=131.5,distance=..2]
scoreboard players reset #vh_yard_jenny dw.sys
