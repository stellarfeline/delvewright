scoreboard players set #trig_dw_answer_obj_lay_an_emerald_missing_item dw.sys 1
title @s actionbar {"fallback":"The tray takes an emerald, and your hand is empty of one.","translate":"delve.gallery.obj.near-hall.lay-an-emerald.answers.missing_item"}
scoreboard players set #ans_obj_lay_an_emerald dw.sys 2
execute positioned 20.5 67.5 9.5 store result score #heard_dw_answer_obj_lay_an_emerald_missing_item dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
