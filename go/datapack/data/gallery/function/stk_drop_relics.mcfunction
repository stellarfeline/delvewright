execute if score @s dw.kl0_relics matches 1 run function gallery:stk_evict_relics
scoreboard players operation #stk_amt dw.sys = @s dw.s_relics
execute if score #stk_amt dw.sys matches ..-1 run scoreboard players set #stk_amt dw.sys 0
scoreboard players operation @s dw.s_relics -= #stk_amt dw.sys
function gallery:stk_route_relics
