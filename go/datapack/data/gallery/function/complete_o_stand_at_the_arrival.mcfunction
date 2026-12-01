execute if score #party dw.o_stand_at_the_arrival matches 1 run return 0
scoreboard players set #party dw.o_stand_at_the_arrival 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/stand-at-the-arrival]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Look back from the entry","translate":"delve.gallery.obj.the-reliquary.stand-at-the-arrival.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
scoreboard players set #party dw.os_stand_at_the_arrival 1
scoreboard players set #q_lift_the_lid_0 dw.sys 0
execute if score #party dw.o_stand_at_the_arrival matches 1 run scoreboard players add #q_lift_the_lid_0 dw.sys 1
execute if score #party dw.o_stand_at_the_vantage matches 1 run scoreboard players add #q_lift_the_lid_0 dw.sys 1
execute if score #q_lift_the_lid_0 dw.sys matches 1.. run function gallery:lapse_q_o_lift_the_lid_0
function gallery:check_q_the_reliquary
