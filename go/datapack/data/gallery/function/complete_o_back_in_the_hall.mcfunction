execute if score #party dw.o_back_in_the_hall matches 1 run return 0
scoreboard players set #party dw.o_back_in_the_hall 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/back-in-the-hall]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Return to the hall","translate":"delve.gallery.obj.far-hall.back-in-the-hall.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
spawnpoint @a 6 67 8
data modify storage dw:cp pos set value [6, 67, 8]
scoreboard players set #cp dw.sys 1
execute if score #party dw.mode matches 1 run function gallery:mode_off
function gallery:check_q_far_hall
