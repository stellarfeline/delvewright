scoreboard players set #hlin_o_hear_the_curator dw.guide 0
execute if score #gs_hear_the_curator dw.guide matches 1 as @e[tag=dw_npc_curator,type=!minecraft:interaction] at @s if entity @a[distance=..6,tag=!dw_cutscene] run scoreboard players set #hlin_o_hear_the_curator dw.guide 1
execute if score #hlin_o_hear_the_curator dw.guide matches 1 unless score #hl_o_hear_the_curator dw.guide matches 1 run function gallery:hl_on_o_hear_the_curator
execute if score #hlin_o_hear_the_curator dw.guide matches 0 if score #hl_o_hear_the_curator dw.guide matches 1 run function gallery:hl_off_o_hear_the_curator
execute if score #hl_o_hear_the_curator dw.guide matches 1 if entity @e[tag=dw_npc_curator,type=!minecraft:interaction,team=!dw_hl] run function gallery:hl_on_o_hear_the_curator
