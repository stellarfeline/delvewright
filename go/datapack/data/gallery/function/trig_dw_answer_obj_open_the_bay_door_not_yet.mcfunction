scoreboard players set #trig_dw_answer_obj_open_the_bay_door_not_yet dw.sys 1
title @s actionbar {"fallback":"The bay door is barred from within.","translate":"delve.gallery.obj.the-reliquary.open-the-bay-door.answers.not_yet"}
scoreboard players set #ans_obj_open_the_bay_door dw.sys 1
execute positioned 27.5 67.5 26.5 store result score #heard_dw_answer_obj_open_the_bay_door_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
