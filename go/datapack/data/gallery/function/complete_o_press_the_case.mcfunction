execute if score #party dw.o_press_the_case matches 1 run return 0
scoreboard players set #party dw.o_press_the_case 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/press-the-case]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Open the case","translate":"delve.gallery.obj.near-hall.press-the-case.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:hl_off_o_press_the_case
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run effect give @a[x=9,dx=12,y=63,dy=8,z=3,dz=12] minecraft:night_vision 30 0 true
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run setblock 15 67 9 minecraft:sea_lantern
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run playsound minecraft:block.chest.open block @a 15 67 9 0.8 1.2
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:seq_near_hall_oc_press_the_case_0
scoreboard players set #jr_press_the_case.1 dw.guide 1
scoreboard players add #epoch dw.guide 1
execute if score #party dw.f_read_the_label matches 1 run scoreboard players set #jr_hear_the_curator.1 dw.guide 1
execute if score #party dw.f_read_the_label matches 1 run scoreboard players add #epoch dw.guide 1
function gallery:check_q_near_hall
