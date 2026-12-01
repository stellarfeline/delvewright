execute if score #party dw.o_board_the_ferry matches 1 run return 0
scoreboard players set #party dw.o_board_the_ferry 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/board-the-ferry]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Step onto the ferry","translate":"delve.gallery.obj.far-hall.board-the-ferry.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
scoreboard players set #party dw.f_boarded 1
function gallery:fill_ferryman_stores
function gallery:check_q_far_hall
