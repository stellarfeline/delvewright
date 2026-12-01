advancement revoke @s only gallery:press_dw_answer_obj_lay_the_toll_not_yet
function gallery:pst_obj_lay_the_toll
execute if score #pst_obj_lay_the_toll dw.sys matches 0 unless entity @s[tag=dw_acted_obj_lay_the_toll] run function gallery:trig_dw_answer_obj_lay_the_toll_not_yet
