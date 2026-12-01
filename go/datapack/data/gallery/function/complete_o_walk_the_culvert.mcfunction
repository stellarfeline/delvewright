execute if score #party dw.o_walk_the_culvert matches 1 run return 0
scoreboard players set #party dw.o_walk_the_culvert 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/walk-the-culvert]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Walk the culvert","translate":"delve.gallery.obj.long-hall.walk-the-culvert.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:cross_hall
function gallery:check_q_long_hall
