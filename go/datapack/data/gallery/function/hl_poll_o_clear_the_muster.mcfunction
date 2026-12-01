scoreboard players set #hlin_o_clear_the_muster dw.guide 0
execute if score #gs_clear_the_muster dw.guide matches 1 as @e[tag=dw_wave_muster] at @s if entity @a[distance=..8,tag=!dw_cutscene] run scoreboard players set #hlin_o_clear_the_muster dw.guide 1
execute if score #hlin_o_clear_the_muster dw.guide matches 1 unless score #hl_o_clear_the_muster dw.guide matches 1 run function gallery:hl_on_o_clear_the_muster
execute if score #hlin_o_clear_the_muster dw.guide matches 0 if score #hl_o_clear_the_muster dw.guide matches 1 run function gallery:hl_off_o_clear_the_muster
execute if score #hl_o_clear_the_muster dw.guide matches 1 if entity @e[tag=dw_wave_muster,team=!dw_hl] run function gallery:hl_on_o_clear_the_muster
