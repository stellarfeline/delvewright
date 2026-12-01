execute if score #party dw.o_climb_to_the_ledge matches 1 run return 0
scoreboard players set #party dw.o_climb_to_the_ledge 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/climb-to-the-ledge]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Swim to the ledge","translate":"delve.gallery.obj.long-hall.climb-to-the-ledge.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:cistern/drain
function gallery:check_q_long_hall
