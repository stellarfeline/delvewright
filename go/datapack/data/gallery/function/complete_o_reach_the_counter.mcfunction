execute if score #party dw.o_reach_the_counter matches 1 run return 0
scoreboard players set #party dw.o_reach_the_counter 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/reach-the-counter]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Reach the counter","translate":"delve.gallery.obj.near-hall.reach-the-counter.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute if score #party dw.s_labels_read matches ..9 run function gallery:mv_curator_pedestal
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run time set 102000
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run weather rain
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players add @s dw.s_tokens 1
function gallery:mv_warden_pocket
fillbiome -12 52 -12 15 91 15 gallery:atmosphere/frost-hall
fillbiome -12 52 16 15 91 43 gallery:atmosphere/frost-hall
fillbiome 16 52 -12 43 91 15 gallery:atmosphere/frost-hall
fillbiome 16 52 16 43 91 43 gallery:atmosphere/frost-hall
function gallery:edit_light_the_floor_lamps
function gallery:check_q_near_hall
