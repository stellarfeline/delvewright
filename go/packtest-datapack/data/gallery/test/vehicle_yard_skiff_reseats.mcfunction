#> The Gallery: vehicle `vehicle/yard-skiff` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_yard_skiff
execute as @e[tag=dw_vehicle_yard_skiff] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_yard_skiff] 508 65 142
assert not entity @e[tag=dw_vehicle_yard_skiff,x=519.5,y=65.0,z=142.5,distance=..2]
schedule clear gallery:vehicle_reseat_yard_skiff
function gallery:vehicle_reseat_yard_skiff
execute store result score #vh_yard_skiff dw.sys if entity @e[tag=dw_vehicle_yard_skiff]
assert score #vh_yard_skiff dw.sys matches 1
assert entity @e[tag=dw_vehicle_yard_skiff,x=519.5,y=65.0,z=142.5,distance=..2]
execute store result score #vhc_yard_skiff dw.sys run schedule clear gallery:vehicle_reseat_yard_skiff
assert score #vhc_yard_skiff dw.sys matches 1
schedule function gallery:vehicle_reseat_yard_skiff 100t replace
scoreboard players reset #vh_yard_skiff dw.sys
scoreboard players reset #vhc_yard_skiff dw.sys
