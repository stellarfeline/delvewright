scoreboard players set #trig_dw_answer_obj_lay_the_toll_not_yet dw.sys 1
title @s actionbar {"fallback":"The rim wants nothing from you yet.","translate":"delve.gallery.obj.long-hall.lay-the-toll.answers.not_yet"}
scoreboard players set #ans_obj_lay_the_toll dw.sys 1
execute positioned 519.5 66.5 140.5 store result score #heard_dw_answer_obj_lay_the_toll_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
