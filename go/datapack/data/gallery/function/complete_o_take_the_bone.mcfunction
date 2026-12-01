execute if score #party dw.o_take_the_bone matches 1 run return 0
scoreboard players set #party dw.o_take_the_bone 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/take-the-bone]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Take the muster's bone","translate":"delve.gallery.obj.far-hall.take-the-bone.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches 0.. run fill 19 67 22 20 67 22 minecraft:stone_bricks
execute if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches 0.. run fill 19 68 21 20 68 21 minecraft:stone_bricks
execute if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 run scoreboard players set #party dw.s_labels_read 2
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:teleport_17cfe175ebaae483
execute if score #party dw.f_muster_cleared matches 1 unless score #party dw.f_hall_sealed matches 1 run scoreboard players set #party dw.f_flight_relaid 1
function gallery:check_q_far_hall
