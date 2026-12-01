scoreboard players set #trig_dw_answer_obj_lay_the_toll_missing_item dw.sys 1
title @s actionbar {"fallback":"The rim's toll is a salmon, and your hand holds none.","translate":"delve.gallery.obj.long-hall.lay-the-toll.answers.missing_item"}
scoreboard players set #ans_obj_lay_the_toll dw.sys 2
execute positioned 519.5 66.5 140.5 store result score #heard_dw_answer_obj_lay_the_toll_missing_item dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
