execute if score #party dw.o_stand_on_the_plate matches 1 run return 0
scoreboard players set #party dw.o_stand_on_the_plate 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/stand-on-the-plate]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Stand on the plate","translate":"delve.gallery.obj.long-hall.stand-on-the-plate.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_long_hall
