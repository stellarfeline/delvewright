scoreboard players set #trig_dw_answer_obj_press_the_case_done dw.sys 1
title @s actionbar {"fallback":"The case stands open. What it held is out.","translate":"delve.gallery.obj.near-hall.press-the-case.answers.done"}
scoreboard players set #ans_obj_press_the_case dw.sys 3
execute positioned 15.5 67.5 9.5 store result score #heard_dw_answer_obj_press_the_case_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
