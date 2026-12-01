advancement revoke @s only gallery:press_dw_answer_obj_lay_an_emerald_done
function gallery:pst_obj_lay_an_emerald
execute if score #pst_obj_lay_an_emerald dw.sys matches 2 unless entity @s[tag=dw_acted_obj_lay_an_emerald] run function gallery:trig_dw_answer_obj_lay_an_emerald_done
