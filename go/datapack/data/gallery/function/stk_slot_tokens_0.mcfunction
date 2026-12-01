scoreboard players operation @s dw.kv0_tokens = #stk_amt dw.sys
scoreboard players set @s dw.kl0_tokens 1
execute store result score @s dw.kx0_tokens run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[0]
execute store result score @s dw.ky0_tokens run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[1]
execute store result score @s dw.kz0_tokens run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[2]
