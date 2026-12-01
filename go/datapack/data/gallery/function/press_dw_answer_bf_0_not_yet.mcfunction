advancement revoke @s only gallery:press_dw_answer_bf_0_not_yet
function gallery:pst_bf_0
execute if score #pst_bf_0 dw.sys matches 0 unless entity @s[tag=dw_acted_bf_0] run function gallery:trig_dw_answer_bf_0_not_yet
