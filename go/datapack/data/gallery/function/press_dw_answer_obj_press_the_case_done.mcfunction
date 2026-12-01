advancement revoke @s only gallery:press_dw_answer_obj_press_the_case_done
function gallery:pst_obj_press_the_case
execute if score #pst_obj_press_the_case dw.sys matches 2 unless entity @s[tag=dw_acted_obj_press_the_case] run function gallery:trig_dw_answer_obj_press_the_case_done
