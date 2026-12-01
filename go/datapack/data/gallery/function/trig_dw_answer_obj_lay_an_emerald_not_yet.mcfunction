scoreboard players set #trig_dw_answer_obj_lay_an_emerald_not_yet dw.sys 1
title @s actionbar {"fallback":"The Factor's bell is not for ringing yet.","translate":"delve.gallery.obj.near-hall.lay-an-emerald.answers.not_yet"}
scoreboard players set #ans_obj_lay_an_emerald dw.sys 1
execute positioned 20.5 67.5 9.5 store result score #heard_dw_answer_obj_lay_an_emerald_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
