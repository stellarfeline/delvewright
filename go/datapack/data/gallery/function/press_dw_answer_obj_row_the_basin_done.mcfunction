advancement revoke @s only gallery:press_dw_answer_obj_row_the_basin_done
function gallery:pst_obj_row_the_basin
execute if score #pst_obj_row_the_basin dw.sys matches 2 unless entity @s[tag=dw_acted_obj_row_the_basin] run function gallery:trig_dw_answer_obj_row_the_basin_done
