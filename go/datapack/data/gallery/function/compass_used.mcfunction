advancement revoke @s only gallery:compass_use
execute unless entity @s[tag=dw_cutscene] unless score @s dw.cuse matches 1.. run function gallery:compass_menu
scoreboard players set @s dw.cuse 2
