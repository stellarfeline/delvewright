scoreboard players set #trig_dw_answer_trig_ask_the_page_done dw.sys 1
title @s actionbar {"fallback":"The page has nothing left to hand over.","translate":"delve.gallery.trigger.ask-the-page.answers.done"}
scoreboard players set #ans_trig_ask_the_page dw.sys 3
execute at @s store result score #heard_dw_answer_trig_ask_the_page_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
