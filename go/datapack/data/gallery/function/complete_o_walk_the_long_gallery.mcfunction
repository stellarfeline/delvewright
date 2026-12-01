execute if score #party dw.o_walk_the_long_gallery matches 1 run return 0
scoreboard players set #party dw.o_walk_the_long_gallery 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/walk-the-long-gallery]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Walk the long gallery","translate":"delve.gallery.obj.far-hall.walk-the-long-gallery.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:spawn_loft_bat
function gallery:check_q_far_hall
