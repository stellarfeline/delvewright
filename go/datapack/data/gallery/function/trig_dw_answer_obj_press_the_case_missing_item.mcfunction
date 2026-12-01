scoreboard players set #trig_dw_answer_obj_press_the_case_missing_item dw.sys 1
title @s actionbar {"fallback":"The Curator gave you the case key. It only opens the case from your hand.","translate":"delve.gallery.obj.near-hall.press-the-case.answers.missing_item"}
scoreboard players set #ans_obj_press_the_case dw.sys 2
execute positioned 15.5 67.5 9.5 store result score #heard_dw_answer_obj_press_the_case_missing_item dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
