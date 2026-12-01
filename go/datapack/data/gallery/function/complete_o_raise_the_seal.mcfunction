execute if score #party dw.o_raise_the_seal matches 1 run return 0
scoreboard players set #party dw.o_raise_the_seal 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/raise-the-seal]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Take the seal up in the hall","translate":"delve.gallery.obj.near-hall.raise-the-seal.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:cross_long_hall
function gallery:check_q_near_hall
