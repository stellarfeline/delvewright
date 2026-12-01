execute if score #party dw.o_throw_the_levers matches 1 run return 0
scoreboard players set #party dw.o_throw_the_levers 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/throw-the-levers]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Throw two levers","translate":"delve.gallery.obj.long-hall.throw-the-levers.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:works/open-vault
function gallery:check_q_long_hall
