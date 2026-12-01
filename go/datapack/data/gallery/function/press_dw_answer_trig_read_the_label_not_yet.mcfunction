advancement revoke @s only gallery:press_dw_answer_trig_read_the_label_not_yet
function gallery:pst_trig_read_the_label
execute if score #pst_trig_read_the_label dw.sys matches 0 unless entity @s[tag=dw_acted_trig_read_the_label] run function gallery:trig_dw_answer_trig_read_the_label_not_yet
