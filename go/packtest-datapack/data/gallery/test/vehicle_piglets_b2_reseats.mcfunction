#> The Gallery: vehicle `vehicle/piglets` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_piglets_b2
execute as @e[tag=dw_vehicle_piglets_b2] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_piglets_b2] 514 65 138
assert not entity @e[tag=dw_vehicle_piglets_b2,x=521.5,y=65.0,z=138.5,distance=..2]
schedule clear gallery:vehicle_reseat_piglets_b2
function gallery:vehicle_reseat_piglets_b2
execute store result score #vh_piglets_b2 dw.sys if entity @e[tag=dw_vehicle_piglets_b2]
assert score #vh_piglets_b2 dw.sys matches 1
assert entity @e[tag=dw_vehicle_piglets_b2,x=521.5,y=65.0,z=138.5,distance=..2]
execute store result score #vhc_piglets_b2 dw.sys run schedule clear gallery:vehicle_reseat_piglets_b2
assert score #vhc_piglets_b2 dw.sys matches 1
schedule function gallery:vehicle_reseat_piglets_b2 100t replace
scoreboard players reset #vh_piglets_b2 dw.sys
scoreboard players reset #vhc_piglets_b2 dw.sys
