advancement revoke @s only gallery:press_dw_answer_tgdis_inner_door_done
function gallery:pst_tgdis_inner_door
execute if score #pst_tgdis_inner_door dw.sys matches 2 unless entity @s[tag=dw_acted_tgdis_inner_door] run function gallery:trig_dw_answer_tgdis_inner_door_done
