execute if score #party dw.o_cross_the_strait matches 1 run return 0
scoreboard players set #party dw.o_cross_the_strait 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/cross-the-strait]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Cross to the ferry cabin","translate":"delve.gallery.obj.far-hall.cross-the-strait.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_far_hall
