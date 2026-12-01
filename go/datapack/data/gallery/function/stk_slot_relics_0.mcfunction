scoreboard players operation @s dw.kv0_relics = #stk_amt dw.sys
scoreboard players set @s dw.kl0_relics 1
execute store result score @s dw.kx0_relics run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[0]
execute store result score @s dw.ky0_relics run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[1]
execute store result score @s dw.kz0_relics run data get entity @e[tag=dw_stk,limit=1,sort=nearest] Pos[2]
