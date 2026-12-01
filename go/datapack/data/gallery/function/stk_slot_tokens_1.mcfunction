scoreboard players operation @s dw.kv1_tokens = #stk_amt dw.sys
scoreboard players set @s dw.kl1_tokens 1
execute store result score @s dw.kx1_tokens run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[0]
execute store result score @s dw.ky1_tokens run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[1]
execute store result score @s dw.kz1_tokens run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[2]
