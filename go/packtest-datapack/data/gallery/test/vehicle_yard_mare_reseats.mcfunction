#> The Gallery: vehicle `vehicle/yard-mare` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_yard_mare
execute as @e[tag=dw_vehicle_yard_mare] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_yard_mare] 515 65 154
assert not entity @e[tag=dw_vehicle_yard_mare,x=519.5,y=65.0,z=154.5,distance=..2]
schedule clear gallery:vehicle_reseat_yard_mare
function gallery:vehicle_reseat_yard_mare
execute store result score #vh_yard_mare dw.sys if entity @e[tag=dw_vehicle_yard_mare]
assert score #vh_yard_mare dw.sys matches 1
assert entity @e[tag=dw_vehicle_yard_mare,x=519.5,y=65.0,z=154.5,distance=..2]
execute store result score #vhc_yard_mare dw.sys run schedule clear gallery:vehicle_reseat_yard_mare
assert score #vhc_yard_mare dw.sys matches 1
schedule function gallery:vehicle_reseat_yard_mare 100t replace
scoreboard players reset #vh_yard_mare dw.sys
scoreboard players reset #vhc_yard_mare dw.sys
