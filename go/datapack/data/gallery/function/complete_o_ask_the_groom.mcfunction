execute if score #party dw.o_ask_the_groom matches 1 run return 0
scoreboard players set #party dw.o_ask_the_groom 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/ask-the-groom]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Ask the groom","translate":"delve.gallery.obj.long-hall.ask-the-groom.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:race_along_the_line_start
function gallery:check_q_long_hall
