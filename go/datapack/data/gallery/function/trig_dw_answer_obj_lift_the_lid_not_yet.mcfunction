scoreboard players set #trig_dw_answer_obj_lift_the_lid_not_yet dw.sys 1
title @s actionbar {"fallback":"The lid will not lift while the bay door is barred.","translate":"delve.gallery.obj.the-reliquary.lift-the-lid.answers.not_yet"}
scoreboard players set #ans_obj_lift_the_lid dw.sys 1
execute positioned 29.5 67.5 22.5 store result score #heard_dw_answer_obj_lift_the_lid_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
