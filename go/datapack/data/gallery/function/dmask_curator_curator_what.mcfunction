scoreboard players set @s dw.dmask 0
execute unless score #party dw.f_skipped_the_label matches 1 run scoreboard players add @s dw.dmask 1
