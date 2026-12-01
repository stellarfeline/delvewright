advancement revoke @s only gallery:press_dw_answer_obj_lift_the_lid_not_yet
function gallery:pst_obj_lift_the_lid
execute if score #pst_obj_lift_the_lid dw.sys matches 0 unless entity @s[tag=dw_acted_obj_lift_the_lid] run function gallery:trig_dw_answer_obj_lift_the_lid_not_yet
