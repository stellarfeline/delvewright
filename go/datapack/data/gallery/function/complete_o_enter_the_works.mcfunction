execute if score #party dw.o_enter_the_works matches 1 run return 0
scoreboard players set #party dw.o_enter_the_works 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/enter-the-works]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Enter the works","translate":"delve.gallery.obj.long-hall.enter-the-works.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:works/dress
function gallery:works/supply
function gallery:check_q_long_hall
