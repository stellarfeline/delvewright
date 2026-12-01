execute if score #party dw.o_reach_the_end matches 1 run return 0
scoreboard players set #party dw.o_reach_the_end 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/reach-the-end]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Reach the end of the hall","translate":"delve.gallery.obj.far-hall.reach-the-end.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_far_hall
