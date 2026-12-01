execute if score #party dw.o_hear_the_hall_fall_quiet matches 1 run return 0
scoreboard players set #party dw.o_hear_the_hall_fall_quiet 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/hear-the-hall-fall-quiet]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Hear the hall fall quiet","translate":"delve.gallery.obj.far-hall.hear-the-hall-fall-quiet.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_far_hall
