scoreboard players set #trig_dw_answer_trig_pull_the_sluice_not_yet dw.sys 1
title @s actionbar {"fallback":"The sluice lever is chained to its post.","translate":"delve.gallery.trigger.pull-the-sluice.answers.not_yet"}
scoreboard players set #ans_trig_pull_the_sluice dw.sys 1
execute positioned 17.5 67.5 1.5 store result score #heard_dw_answer_trig_pull_the_sluice_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
