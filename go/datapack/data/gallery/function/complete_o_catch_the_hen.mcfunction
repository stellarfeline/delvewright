execute if score #party dw.o_catch_the_hen matches 1 run return 0
scoreboard players set #party dw.o_catch_the_hen 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/catch-the-hen]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Clear the lane of the hen","translate":"delve.gallery.obj.long-hall.catch-the-hen.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:race_round_the_paddock_start
function gallery:check_q_long_hall
