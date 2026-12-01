execute if score #party dw.o_lay_an_emerald matches 1 run return 0
clear @s minecraft:emerald 1
scoreboard players set #party dw.o_lay_an_emerald 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/lay-an-emerald]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Lay an emerald on the counter","translate":"delve.gallery.obj.near-hall.lay-an-emerald.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:check_q_near_hall
