scoreboard players set #trig_dw_answer_trig_skip_the_label_not_yet dw.sys 1
title @s actionbar {"fallback":"The warden does not turn for that now.","translate":"delve.gallery.trigger.skip-the-label.answers.not_yet"}
scoreboard players set #ans_trig_skip_the_label dw.sys 1
execute at @s store result score #heard_dw_answer_trig_skip_the_label_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
