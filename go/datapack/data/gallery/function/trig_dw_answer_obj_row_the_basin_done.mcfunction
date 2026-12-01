scoreboard players set #trig_dw_answer_obj_row_the_basin_done dw.sys 1
title @s actionbar {"fallback":"The lever is thrown; water mutters somewhere under the flags.","translate":"delve.gallery.obj.long-hall.row-the-basin.answers.done"}
scoreboard players set #ans_obj_row_the_basin dw.sys 3
execute positioned 521.5 65.5 150.5 store result score #heard_dw_answer_obj_row_the_basin_done dw.sys run playsound minecraft:block.chest.locked block @a ~ ~ ~
