advancement revoke @s only gallery:press_dw_answer_trig_ferry_tiller_not_yet
function gallery:pst_trig_ferry_tiller
execute if score #pst_trig_ferry_tiller dw.sys matches 0 unless entity @s[tag=dw_acted_trig_ferry_tiller] run function gallery:trig_dw_answer_trig_ferry_tiller_not_yet
