scoreboard players set @s dw.cast 0
execute if score #party dw.qa_near_hall matches 1 run scoreboard players set @s dw.cast 1
scoreboard players operation #cast_carry dw.sys = @s dw.cast
execute if score #party dw.qa_long_hall matches 1 unless score #party dw.f_read_the_label matches 1 run scoreboard players set @s dw.cast 2
execute if score #party dw.qa_long_hall matches 1 if score #party dw.f_read_the_label matches 1 run scoreboard players operation @s dw.cast = #cast_carry dw.sys
