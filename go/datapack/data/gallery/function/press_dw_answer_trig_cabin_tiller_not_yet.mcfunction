advancement revoke @s only gallery:press_dw_answer_trig_cabin_tiller_not_yet
function gallery:pst_trig_cabin_tiller
execute if score #pst_trig_cabin_tiller dw.sys matches 0 unless entity @s[tag=dw_acted_trig_cabin_tiller] run function gallery:trig_dw_answer_trig_cabin_tiller_not_yet
