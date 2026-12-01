scoreboard players set #trig_dw_answer_sc_side_door_done dw.sys 1
title @s actionbar {"fallback":"The bar is thrown; the side door stands open.","translate":"delve.gallery.shortcut.side-door.answers.done"}
scoreboard players set #ans_sc_side_door dw.sys 3
execute positioned 14.5 67.5 27.5 store result score #heard_dw_answer_sc_side_door_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
