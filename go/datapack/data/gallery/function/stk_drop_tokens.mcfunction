execute if score @s dw.kl0_tokens matches 1 if score @s dw.kl1_tokens matches 1 run return fail
scoreboard players operation #stk_amt dw.sys = @s dw.s_tokens
scoreboard players operation #stk_amt dw.sys *= #stk_p50 dw.sys
scoreboard players operation #stk_amt dw.sys /= #stk_100 dw.sys
execute if score #stk_amt dw.sys matches ..-1 run scoreboard players set #stk_amt dw.sys 0
scoreboard players operation @s dw.s_tokens -= #stk_amt dw.sys
function gallery:stk_route_tokens
