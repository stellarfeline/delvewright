scoreboard players set #trig_dw_answer_obj_lay_the_toll_done dw.sys 1
title @s actionbar {"fallback":"Your salmon already lies on the rim.","translate":"delve.gallery.obj.long-hall.lay-the-toll.answers.done"}
scoreboard players set #ans_obj_lay_the_toll dw.sys 3
execute positioned 519.5 66.5 140.5 store result score #heard_dw_answer_obj_lay_the_toll_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
