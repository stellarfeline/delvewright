#> The Gallery: vehicle `vehicle/race-pig` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_race_pig
execute as @e[tag=dw_vehicle_race_pig] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_race_pig] 514 65 134
assert not entity @e[tag=dw_vehicle_race_pig,x=519.5,y=65.0,z=134.5,distance=..2]
schedule clear gallery:vehicle_reseat_race_pig
function gallery:vehicle_reseat_race_pig
execute store result score #vh_race_pig dw.sys if entity @e[tag=dw_vehicle_race_pig]
assert score #vh_race_pig dw.sys matches 1
assert entity @e[tag=dw_vehicle_race_pig,x=519.5,y=65.0,z=134.5,distance=..2]
execute store result score #vhc_race_pig dw.sys run schedule clear gallery:vehicle_reseat_race_pig
assert score #vhc_race_pig dw.sys matches 1
schedule function gallery:vehicle_reseat_race_pig 100t replace
scoreboard players reset #vh_race_pig dw.sys
scoreboard players reset #vhc_race_pig dw.sys
