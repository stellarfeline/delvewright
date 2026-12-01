scoreboard players set #trig_dw_answer_trig_cabin_tiller_not_yet dw.sys 1
title @s actionbar {"fallback":"The cabin's lever does nothing ashore.","translate":"delve.gallery.trigger.cabin-tiller.answers.not_yet"}
scoreboard players set #ans_trig_cabin_tiller dw.sys 1
execute positioned 2.5 68.5 29.5 store result score #heard_dw_answer_trig_cabin_tiller_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
