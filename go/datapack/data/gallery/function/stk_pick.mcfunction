scoreboard players set #stk_mine dw.sys 0
execute store success score #stk_mine dw.sys on target if entity @s[tag=dw_stk_clicker]
execute unless score #stk_mine dw.sys matches 1 run return 0
execute store result score #stk_t dw.sys run data get entity @s interaction.timestamp
execute unless score #stk_t dw.sys > #stk_best dw.sys run return 0
scoreboard players operation #stk_best dw.sys = #stk_t dw.sys
tag @e[tag=dw_stk_hit] remove dw_stk_hit
tag @s add dw_stk_hit
