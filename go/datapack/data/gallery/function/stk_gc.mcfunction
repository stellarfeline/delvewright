execute store result score #stk_x dw.sys run data get entity @s Pos[0]
execute store result score #stk_y dw.sys run data get entity @s Pos[1]
execute store result score #stk_z dw.sys run data get entity @s Pos[2]
scoreboard players set #stk_ref dw.sys 0
execute as @a run function gallery:stk_ref
execute if score #stk_ref dw.sys matches 0 run kill @e[tag=dw_stk_display,limit=1,sort=nearest]
execute if score #stk_ref dw.sys matches 0 run kill @s
