scoreboard players operation #s dw.rh = @s dw.aim
scoreboard players reset @s dw.aim
scoreboard players remove #s dw.rh 1
execute if score #s dw.rh matches 0..13 run function gallery:creator/rehearsal/aim_cast
