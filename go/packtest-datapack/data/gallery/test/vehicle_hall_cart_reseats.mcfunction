#> The Gallery: vehicle `vehicle/hall-cart` left outside its bounds is seated again (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_hall_cart
execute as @e[tag=dw_vehicle_hall_cart] on passengers run ride @s dismount
tp @e[tag=dw_vehicle_hall_cart] 509 65 150
assert not entity @e[tag=dw_vehicle_hall_cart,x=514.5,y=65.0,z=150.5,distance=..2]
schedule clear gallery:vehicle_reseat_hall_cart
function gallery:vehicle_reseat_hall_cart
execute store result score #vh_hall_cart dw.sys if entity @e[tag=dw_vehicle_hall_cart]
assert score #vh_hall_cart dw.sys matches 1
assert entity @e[tag=dw_vehicle_hall_cart,x=514.5,y=65.0,z=150.5,distance=..2]
execute store result score #vhc_hall_cart dw.sys run schedule clear gallery:vehicle_reseat_hall_cart
assert score #vhc_hall_cart dw.sys matches 1
schedule function gallery:vehicle_reseat_hall_cart 100t replace
scoreboard players reset #vh_hall_cart dw.sys
scoreboard players reset #vhc_hall_cart dw.sys
