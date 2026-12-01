scoreboard players set #trig_dw_answer_trig_pull_the_sluice_done dw.sys 1
title @s actionbar {"fallback":"The sluice is open; the lever stays down.","translate":"delve.gallery.trigger.pull-the-sluice.answers.done"}
scoreboard players set #ans_trig_pull_the_sluice dw.sys 3
execute positioned 17.5 67.5 1.5 store result score #heard_dw_answer_trig_pull_the_sluice_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
