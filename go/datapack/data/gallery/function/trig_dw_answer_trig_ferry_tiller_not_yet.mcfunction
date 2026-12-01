scoreboard players set #trig_dw_answer_trig_ferry_tiller_not_yet dw.sys 1
title @s actionbar {"fallback":"The tiller is lashed until the party is aboard.","translate":"delve.gallery.trigger.ferry-tiller.answers.not_yet"}
scoreboard players set #ans_trig_ferry_tiller dw.sys 1
execute positioned 13.5 69.5 21.5 store result score #heard_dw_answer_trig_ferry_tiller_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
