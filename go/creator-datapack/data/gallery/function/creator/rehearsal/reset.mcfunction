scoreboard players operation #s dw.rh = @s dw.mark
scoreboard players reset @s dw.mark
scoreboard players operation #s dw.rh *= #kneg dw.rh
scoreboard players remove #s dw.rh 1
execute if score #s dw.rh matches 0..13 run function gallery:creator/rehearsal/reset_at
