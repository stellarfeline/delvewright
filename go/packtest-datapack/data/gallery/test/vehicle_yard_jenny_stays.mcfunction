#> The Gallery: vehicle `vehicle/yard-jenny` left off its mark stays where it was left (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_yard_jenny
execute as @e[tag=dw_vehicle_yard_jenny] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_yard_jenny] 510.5 65 131.5
data merge entity @e[tag=dw_vehicle_yard_jenny,limit=1] {NoAI:0b}
schedule clear gallery:vehicle_reseat_yard_jenny
function gallery:vehicle_reseat_yard_jenny
execute store result score #vh_yard_jenny dw.sys if entity @e[tag=dw_vehicle_yard_jenny]
assert score #vh_yard_jenny dw.sys matches 1
assert entity @e[tag=dw_vehicle_yard_jenny,x=510.5,y=65.0,z=131.5,distance=..2]
assert not entity @e[tag=dw_vehicle_yard_jenny,x=514.5,y=65.0,z=131.5,distance=..2]
assert entity @e[tag=dw_vehicle_yard_jenny,nbt={NoAI:1b}]
execute store result score #vhc_yard_jenny dw.sys run schedule clear gallery:vehicle_reseat_yard_jenny
assert score #vhc_yard_jenny dw.sys matches 1
schedule function gallery:vehicle_reseat_yard_jenny 100t replace
scoreboard players reset #vh_yard_jenny dw.sys
scoreboard players reset #vhc_yard_jenny dw.sys
