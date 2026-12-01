execute if score #party dw.o_climb_onto_the_cabin matches 1 run return 0
scoreboard players set #party dw.o_climb_onto_the_cabin 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/climb-onto-the-cabin]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Climb onto the cabin's roof","translate":"delve.gallery.obj.far-hall.climb-onto-the-cabin.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_far_hall
