#> The Gallery: vehicle `vehicle/piglets` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_piglets_b1
execute as @e[tag=dw_vehicle_piglets_b1] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_piglets_b1] 514 65 137
assert not entity @e[tag=dw_vehicle_piglets_b1,x=521.5,y=65.0,z=137.5,distance=..2]
schedule clear gallery:vehicle_reseat_piglets_b1
function gallery:vehicle_reseat_piglets_b1
execute store result score #vh_piglets_b1 dw.sys if entity @e[tag=dw_vehicle_piglets_b1]
assert score #vh_piglets_b1 dw.sys matches 1
assert entity @e[tag=dw_vehicle_piglets_b1,x=521.5,y=65.0,z=137.5,distance=..2]
execute store result score #vhc_piglets_b1 dw.sys run schedule clear gallery:vehicle_reseat_piglets_b1
assert score #vhc_piglets_b1 dw.sys matches 1
schedule function gallery:vehicle_reseat_piglets_b1 100t replace
scoreboard players reset #vh_piglets_b1 dw.sys
scoreboard players reset #vhc_piglets_b1 dw.sys
