execute if score #party dw.o_lay_the_toll matches 1 run return 0
clear @s minecraft:salmon 1
scoreboard players set #party dw.o_lay_the_toll 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/lay-the-toll]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Lay a salmon on the rim","translate":"delve.gallery.obj.long-hall.lay-the-toll.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_long_hall
