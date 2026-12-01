advancement revoke @s only gallery:stk_collect
tag @s add dw_stk_clicker
scoreboard players set #stk_best dw.sys -1
execute as @e[type=minecraft:interaction,tag=dw_stk] run function gallery:stk_pick
tag @s remove dw_stk_clicker
execute unless entity @e[tag=dw_stk_hit,limit=1] run return fail
execute store result score #stk_x dw.sys run data get entity @e[tag=dw_stk_hit,limit=1] Pos[0]
execute store result score #stk_y dw.sys run data get entity @e[tag=dw_stk_hit,limit=1] Pos[1]
execute store result score #stk_z dw.sys run data get entity @e[tag=dw_stk_hit,limit=1] Pos[2]
tag @e[tag=dw_stk_hit] remove dw_stk_hit
function gallery:stk_collect_tokens
function gallery:stk_collect_relics
function gallery:stk_collect_toll
function gallery:stk_collect_keepsake
