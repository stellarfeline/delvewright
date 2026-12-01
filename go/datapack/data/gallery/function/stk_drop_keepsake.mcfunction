execute if score @s dw.kl0_keepsake matches 1 run function gallery:stk_evict_keepsake
scoreboard players set #stk_amt dw.sys 0
execute if score #stk_amt dw.sys matches ..-1 run scoreboard players set #stk_amt dw.sys 0
scoreboard players operation @s dw.s_keepsake -= #stk_amt dw.sys
function gallery:stk_route_keepsake
