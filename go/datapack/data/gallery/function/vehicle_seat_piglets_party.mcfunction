execute if entity @e[tag=dw_vehicle_piglets] run schedule function gallery:unseen_sweep 5t replace
execute as @e[tag=dw_vehicle_piglets] on passengers run ride @s dismount
execute as @e[tag=dw_vehicle_piglets] at @s run tp @s ~ -128 ~
execute as @e[tag=dw_vehicle_piglets] run data merge entity @s {Tags:["dw_unseen"],NoGravity:1b,NoAI:1b,Silent:1b}
schedule clear gallery:vehicle_reseat_piglets_b0
schedule clear gallery:vehicle_reseat_piglets_b1
schedule clear gallery:vehicle_reseat_piglets_b2
schedule clear gallery:vehicle_reseat_piglets_b3
function gallery:vehicle_seat_piglets_b0
schedule function gallery:vehicle_reseat_piglets_b0 100t replace
execute if score #pn_v_piglets dw.sys matches 2.. run function gallery:vehicle_seat_piglets_b1
execute if score #pn_v_piglets dw.sys matches 2.. run schedule function gallery:vehicle_reseat_piglets_b1 100t replace
execute if score #pn_v_piglets dw.sys matches 3.. run function gallery:vehicle_seat_piglets_b2
execute if score #pn_v_piglets dw.sys matches 3.. run schedule function gallery:vehicle_reseat_piglets_b2 100t replace
execute if score #pn_v_piglets dw.sys matches 4.. run function gallery:vehicle_seat_piglets_b3
execute if score #pn_v_piglets dw.sys matches 4.. run schedule function gallery:vehicle_reseat_piglets_b3 100t replace
