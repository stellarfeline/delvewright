scoreboard players set #trig_dw_answer_trig_skip_the_label_done dw.sys 1
title @s actionbar {"fallback":"The warden has already been told.","translate":"delve.gallery.trigger.skip-the-label.answers.done"}
scoreboard players set #ans_trig_skip_the_label dw.sys 3
execute at @s store result score #heard_dw_answer_trig_skip_the_label_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
