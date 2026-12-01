#> The Gallery: vehicle `vehicle/piglets` seats its count for a party of 1–4 (spec-0135 §13)
# @dummy
# @timeout 100

scoreboard players reset @s
scoreboard players set #pn_v_piglets dw.sys 1
function gallery:vehicle_seat_piglets_party
execute store result score #vhp_piglets dw.sys if entity @e[tag=dw_vehicle_piglets]
assert score #vhp_piglets dw.sys matches 1
scoreboard players set #pn_v_piglets dw.sys 2
function gallery:vehicle_seat_piglets_party
execute store result score #vhp_piglets dw.sys if entity @e[tag=dw_vehicle_piglets]
assert score #vhp_piglets dw.sys matches 2
scoreboard players set #pn_v_piglets dw.sys 3
function gallery:vehicle_seat_piglets_party
execute store result score #vhp_piglets dw.sys if entity @e[tag=dw_vehicle_piglets]
assert score #vhp_piglets dw.sys matches 3
scoreboard players set #pn_v_piglets dw.sys 4
function gallery:vehicle_seat_piglets_party
execute store result score #vhp_piglets dw.sys if entity @e[tag=dw_vehicle_piglets]
assert score #vhp_piglets dw.sys matches 4
execute if entity @e[tag=dw_vehicle_piglets] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_piglets] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_piglets] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_piglets] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
schedule clear gallery:vehicle_reseat_piglets_b0
schedule clear gallery:vehicle_reseat_piglets_b1
schedule clear gallery:vehicle_reseat_piglets_b2
schedule clear gallery:vehicle_reseat_piglets_b3
scoreboard players reset #vhp_piglets dw.sys
