execute if score #party dw.o_answer_the_marshal matches 1 run return 0
scoreboard players set #party dw.o_answer_the_marshal 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/answer-the-marshal]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Report to the Marshal","translate":"delve.gallery.obj.far-hall.answer-the-marshal.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:spawn_muster
stopsound @a music
fillbiome -12 52 -12 15 91 15 gallery:atmosphere/the-reckoning
fillbiome -12 52 16 15 91 43 gallery:atmosphere/the-reckoning
fillbiome 16 52 -12 43 91 15 gallery:atmosphere/the-reckoning
fillbiome 16 52 16 43 91 43 gallery:atmosphere/the-reckoning
effect give @e[tag=dw_wave_muster] minecraft:glowing 10 0 false
function gallery:spawn_actor_rafter_spider
function gallery:check_q_far_hall
