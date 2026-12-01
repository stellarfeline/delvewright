execute if score #party dw.o_enter_the_cistern matches 1 run return 0
scoreboard players set #party dw.o_enter_the_cistern 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/enter-the-cistern]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Enter the cistern","translate":"delve.gallery.obj.long-hall.enter-the-cistern.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:cistern/flood
function gallery:check_q_long_hall
