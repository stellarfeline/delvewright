#> The Gallery: vehicle `vehicle/usher-pig` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_usher_pig
execute as @e[tag=dw_vehicle_usher_pig] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_usher_pig] 9 67 5
assert not entity @e[tag=dw_vehicle_usher_pig,x=13.5,y=67.0,z=5.5,distance=..2]
schedule clear gallery:vehicle_reseat_usher_pig
function gallery:vehicle_reseat_usher_pig
execute store result score #vh_usher_pig dw.sys if entity @e[tag=dw_vehicle_usher_pig]
assert score #vh_usher_pig dw.sys matches 1
assert entity @e[tag=dw_vehicle_usher_pig,x=13.5,y=67.0,z=5.5,distance=..2]
execute store result score #vhc_usher_pig dw.sys run schedule clear gallery:vehicle_reseat_usher_pig
assert score #vhc_usher_pig dw.sys matches 1
schedule function gallery:vehicle_reseat_usher_pig 100t replace
scoreboard players reset #vh_usher_pig dw.sys
scoreboard players reset #vhc_usher_pig dw.sys
