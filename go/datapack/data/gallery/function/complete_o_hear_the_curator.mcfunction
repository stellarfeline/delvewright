execute if score #party dw.o_hear_the_curator matches 1 run return 0
scoreboard players set #party dw.o_hear_the_curator 1
tellraw @a {"color":"dark_gray","text":"[dw:complete gallery obj/hear-the-curator]"}
tellraw @a {"color":"green","fallback":"Objective complete: %s","translate":"delve.gallery.delvewright.ui.objective.complete","with":[{"color":"white","fallback":"Talk to the Curator","translate":"delve.gallery.obj.near-hall.hear-the-curator.title"}]}
execute as @a at @s run playsound minecraft:entity.experience_orb.pickup player @s
function gallery:hl_off_o_hear_the_curator
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players add #party dw.s_labels_read 1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:grant_3
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:grant_1
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run title @a title {"fallback":"The Gallery","translate":"delve.gallery.fx.near-hall.oc.hear-the-curator.3.narrate"}
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 as @a at @s run playsound minecraft:block.note_block.chime player @s
function gallery:asm_spawn_sentinel
function gallery:asm_spawn_arm
scoreboard players set #party dw.f_lid_fell 1
fill 8 69 5 8 69 5 minecraft:air
function gallery:spawn_actor_standard_bearer
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:grant_0
execute unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run function gallery:grant_2
function gallery:seq_near_hall_oc_hear_the_curator_0
function gallery:count/open
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
function gallery:hazard/kindle
function gallery:check_q_near_hall
