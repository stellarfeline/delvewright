scoreboard players set #trig_dw_answer_trig_strike_the_sentinel_not_yet dw.sys 1
title @s actionbar {"fallback":"The sentinel is sunk and takes no more blows.","translate":"delve.gallery.trigger.strike-the-sentinel.answers.not_yet"}
scoreboard players set #ans_trig_strike_the_sentinel dw.sys 1
execute at @s store result score #heard_dw_answer_trig_strike_the_sentinel_not_yet dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
