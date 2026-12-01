scoreboard players set #trig_dw_answer_trig_strike_the_hearth_done dw.sys 1
title @s actionbar {"fallback":"The hearth stone has already spoken.","translate":"delve.gallery.trigger.strike-the-hearth.answers.done"}
scoreboard players set #ans_trig_strike_the_hearth dw.sys 3
execute positioned 7.5 67.5 9.5 store result score #heard_dw_answer_trig_strike_the_hearth_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
