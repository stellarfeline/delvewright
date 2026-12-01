scoreboard players set #trig_dw_answer_obj_lift_the_lid_done dw.sys 1
title @s actionbar {"fallback":"Empty. What it held is gone.","translate":"delve.gallery.obj.the-reliquary.lift-the-lid.answers.done"}
scoreboard players set #ans_obj_lift_the_lid dw.sys 3
execute positioned 29.5 67.5 22.5 store result score #heard_dw_answer_obj_lift_the_lid_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
