scoreboard players set #party dw.q_near_hall 1
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run fill 4 67 15 5 69 15 minecraft:air replace minecraft:iron_bars
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run scoreboard players set #gseal_gate_main dw.sys 0
execute if score #party dw.f_hall_open matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 run kill @e[tag=dw_gate_gate_main]
scoreboard players set #bf_0 dw.sys 1
function gallery:spawn_npc_marshal
execute if score #party dw.s_labels_read matches ..9 if score #party dw.s_labels_read matches ..9 run function gallery:despawn_npc_warden
function gallery:count/mark
execute as @a at @s run function gallery:count/cheer
execute as @e[tag=dw_actor_hall_usher] at @s run function gallery:count/bow
scoreboard players set #party dw.qa_the_reliquary 1
scoreboard players set #party dw.qa_long_hall 1
