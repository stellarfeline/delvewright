advancement revoke @s only gallery:press_dw_answer_obj_press_the_case_not_yet
function gallery:pst_obj_press_the_case
execute if score #pst_obj_press_the_case dw.sys matches 0 unless entity @s[tag=dw_acted_obj_press_the_case] run function gallery:trig_dw_answer_obj_press_the_case_not_yet
