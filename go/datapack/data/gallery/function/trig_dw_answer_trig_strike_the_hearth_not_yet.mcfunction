scoreboard players set #trig_dw_answer_trig_strike_the_hearth_not_yet dw.sys 1
title @s actionbar {"fallback":"The hearth stone gives back nothing yet.","translate":"delve.gallery.trigger.strike-the-hearth.answers.not_yet"}
scoreboard players set #ans_trig_strike_the_hearth dw.sys 1
execute positioned 7.5 67.5 9.5 store result score #heard_dw_answer_trig_strike_the_hearth_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
