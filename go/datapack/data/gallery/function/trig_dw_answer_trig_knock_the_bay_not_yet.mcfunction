scoreboard players set #trig_dw_answer_trig_knock_the_bay_not_yet dw.sys 1
title @s actionbar {"fallback":"No one would hear a knock from here yet.","translate":"delve.gallery.trigger.knock-the-bay.answers.not_yet"}
scoreboard players set #ans_trig_knock_the_bay dw.sys 1
execute positioned 5.5 67.5 26.5 store result score #heard_dw_answer_trig_knock_the_bay_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
