execute if score #party dw.o_take_the_second_seal matches 1 run return 0
scoreboard players set #party dw.o_take_the_second_seal 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/take-the-second-seal]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Take the second seal","translate":"delve.gallery.obj.near-hall.take-the-second-seal.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:hl_off_o_take_the_second_seal
function gallery:check_q_near_hall
