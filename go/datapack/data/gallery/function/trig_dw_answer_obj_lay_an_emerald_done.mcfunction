scoreboard players set #trig_dw_answer_obj_lay_an_emerald_done dw.sys 1
title @s actionbar {"fallback":"The emerald is on the tray already.","translate":"delve.gallery.obj.near-hall.lay-an-emerald.answers.done"}
scoreboard players set #ans_obj_lay_an_emerald dw.sys 3
execute positioned 20.5 67.5 9.5 store result score #heard_dw_answer_obj_lay_an_emerald_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
