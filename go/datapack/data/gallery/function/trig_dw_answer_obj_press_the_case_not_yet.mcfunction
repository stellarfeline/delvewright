scoreboard players set #trig_dw_answer_obj_press_the_case_not_yet dw.sys 1
title @s actionbar {"fallback":"The case is shut, and nothing in it is yours yet.","translate":"delve.gallery.obj.near-hall.press-the-case.answers.not_yet"}
scoreboard players set #ans_obj_press_the_case dw.sys 1
execute positioned 15.5 67.5 9.5 store result score #heard_dw_answer_obj_press_the_case_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
