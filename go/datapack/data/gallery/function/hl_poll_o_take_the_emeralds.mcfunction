scoreboard players set #hlin_o_take_the_emeralds dw.guide 0
execute if score #gs_take_the_emeralds dw.guide matches 1 positioned 16.5 67.5 9.5 if entity @a[distance=..6,tag=!dw_cutscene] run scoreboard players set #hlin_o_take_the_emeralds dw.guide 1
execute if score #hlin_o_take_the_emeralds dw.guide matches 1 unless score #hl_o_take_the_emeralds dw.guide matches 1 run function gallery:hl_on_o_take_the_emeralds
execute if score #hlin_o_take_the_emeralds dw.guide matches 0 if score #hl_o_take_the_emeralds dw.guide matches 1 run function gallery:hl_off_o_take_the_emeralds
execute if score #hl_o_take_the_emeralds dw.guide matches 1 run function gallery:hl_hold_o_take_the_emeralds
