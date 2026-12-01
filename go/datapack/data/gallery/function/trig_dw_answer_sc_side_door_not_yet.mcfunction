scoreboard players set #trig_dw_answer_sc_side_door_not_yet dw.sys 1
title @s actionbar {"fallback":"Barred. The bar is on the other side.","translate":"delve.gallery.shortcut.side-door.answers.not_yet"}
scoreboard players set #ans_sc_side_door dw.sys 1
execute at @s store result score #heard_dw_answer_sc_side_door_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
