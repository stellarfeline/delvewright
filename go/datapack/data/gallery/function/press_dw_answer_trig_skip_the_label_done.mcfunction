advancement revoke @s only gallery:press_dw_answer_trig_skip_the_label_done
function gallery:pst_trig_skip_the_label
execute if score #pst_trig_skip_the_label dw.sys matches 2 unless entity @s[tag=dw_acted_trig_skip_the_label] run function gallery:trig_dw_answer_trig_skip_the_label_done
