scoreboard players set #trig_dw_answer_trig_knock_the_bay_done dw.sys 1
title @s actionbar {"fallback":"The bar is already off the bay door.","translate":"delve.gallery.trigger.knock-the-bay.answers.done"}
scoreboard players set #ans_trig_knock_the_bay dw.sys 3
execute positioned 5.5 67.5 26.5 store result score #heard_dw_answer_trig_knock_the_bay_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
