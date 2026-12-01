scoreboard players set #trig_dw_answer_trig_read_the_label_not_yet dw.sys 1
title @s actionbar {"fallback":"The label has gone dark behind the shut gate.","translate":"delve.gallery.trigger.read-the-label.answers.not_yet"}
scoreboard players set #ans_trig_read_the_label dw.sys 1
execute positioned 14.5 67.5 9.5 store result score #heard_dw_answer_trig_read_the_label_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
