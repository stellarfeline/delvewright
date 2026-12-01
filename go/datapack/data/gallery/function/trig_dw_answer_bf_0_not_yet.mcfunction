scoreboard players set #trig_dw_answer_bf_0_not_yet dw.sys 1
title @s actionbar {"fallback":"The hearth is cold; nothing has been lit here yet.","translate":"delve.gallery.fx.near-hall.done.1.answers.not_yet"}
scoreboard players set #ans_bf_0 dw.sys 1
execute positioned 5.5 67.5 9.5 store result score #heard_dw_answer_bf_0_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
