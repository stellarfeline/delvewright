execute if score @s dw.kl0_toll matches 1 run function gallery:stk_evict_toll
scoreboard players operation #stk_amt dw.sys = @s dw.s_toll
execute if score #stk_amt dw.sys matches 3.. run scoreboard players set #stk_amt dw.sys 2
execute if score #stk_amt dw.sys matches ..-1 run scoreboard players set #stk_amt dw.sys 0
scoreboard players operation @s dw.s_toll -= #stk_amt dw.sys
function gallery:stk_route_toll
