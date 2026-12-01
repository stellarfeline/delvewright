#> The Gallery: vehicle `vehicle/hall-cart` is seated at its mark, one body (spec-0135)
# @dummy
# @timeout 100

scoreboard players reset @s
function gallery:vehicle_seat_hall_cart
execute store result score #vh_hall_cart dw.sys if entity @e[tag=dw_vehicle_hall_cart]
assert score #vh_hall_cart dw.sys matches 1
assert entity @e[tag=dw_vehicle_hall_cart,x=514.5,y=65.0,z=150.5,distance=..2]
scoreboard players reset #vh_hall_cart dw.sys
