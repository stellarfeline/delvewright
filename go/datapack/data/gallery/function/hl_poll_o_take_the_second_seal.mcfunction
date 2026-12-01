scoreboard players set #hlin_o_take_the_second_seal dw.guide 0
execute if score #gs_take_the_second_seal dw.guide matches 1 as @e[tag=dw_holder_second_seal_frame] at @s if entity @a[distance=..6,tag=!dw_cutscene] run scoreboard players set #hlin_o_take_the_second_seal dw.guide 1
execute if score #hlin_o_take_the_second_seal dw.guide matches 1 unless score #hl_o_take_the_second_seal dw.guide matches 1 run function gallery:hl_on_o_take_the_second_seal
execute if score #hlin_o_take_the_second_seal dw.guide matches 0 if score #hl_o_take_the_second_seal dw.guide matches 1 run function gallery:hl_off_o_take_the_second_seal
