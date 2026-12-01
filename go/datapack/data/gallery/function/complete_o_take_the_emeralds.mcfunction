execute if score #party dw.o_take_the_emeralds matches 1 run return 0
scoreboard players set #party dw.o_take_the_emeralds 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/take-the-emeralds]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Take the emeralds","translate":"delve.gallery.obj.near-hall.take-the-emeralds.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:hl_off_o_take_the_emeralds
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #party dw.s_labels_read 2
execute if score #party dw.f_hall_open matches 1 run function gallery:seq_near_hall_oc_take_the_emeralds_0
function gallery:asm_cue_arm_3
function gallery:check_q_near_hall
