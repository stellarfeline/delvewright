advancement revoke @s only gallery:press_dw_answer_trig_knock_the_bay_not_yet
function gallery:pst_trig_knock_the_bay
execute if score #pst_trig_knock_the_bay dw.sys matches 0 unless entity @s[tag=dw_acted_trig_knock_the_bay] run function gallery:trig_dw_answer_trig_knock_the_bay_not_yet
