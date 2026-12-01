scoreboard players set #trig_dw_answer_tgdis_inner_door_done dw.sys 1
title @s actionbar {"fallback":"The portcullis is jammed open already.","translate":"delve.gallery.timed_gate.inner-door.disarm.answers.done"}
scoreboard players set #ans_tgdis_inner_door dw.sys 3
execute positioned 12.5 67.5 27.5 store result score #heard_dw_answer_tgdis_inner_door_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
