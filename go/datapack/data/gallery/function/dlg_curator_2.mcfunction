scoreboard players reset @s dw.dlg_curator
scoreboard players enable @s dw.dlg_curator
execute unless score #party dw.s_labels_read matches ..5 run return fail
execute unless score #party dw.s_labels_read matches ..9 run return fail
scoreboard players set #party dw.f_hall_open 1
scoreboard players set #party dw.f_read_the_label 1
time set 119218
weather clear
spawnpoint @a 6 67 8
data modify storage dw:cp pos set value [6, 67, 8]
scoreboard players set #cp dw.sys 5
function gallery:spawn_npc_marshal
scoreboard players set #jr_hear_the_curator.2 dw.guide 1
scoreboard players add #epoch dw.guide 1
execute if score #party dw.qa_near_hall matches 1 unless score #party dw.mode matches 1 unless score #party dw.f_hall_sealed matches 1 if score #party dw.s_labels_read matches ..9 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.o_hear_the_curator matches 1 run function gallery:complete_o_hear_the_curator
