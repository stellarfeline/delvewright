#> The Gallery: vehicle `vehicle/race-pig` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_race_pig
execute store result score #vh_race_pig dw.sys if entity @e[tag=dw_vehicle_race_pig]
assert score #vh_race_pig dw.sys matches 1
assert entity @e[tag=dw_vehicle_race_pig,x=519.5,y=65.0,z=134.5,distance=..2]
scoreboard players reset #vh_race_pig dw.sys
