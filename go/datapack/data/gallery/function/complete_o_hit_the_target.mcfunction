execute if score #party dw.o_hit_the_target matches 1 run return 0
scoreboard players set #party dw.o_hit_the_target 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/hit-the-target]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Hit the target","translate":"delve.gallery.obj.long-hall.hit-the-target.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_long_hall
