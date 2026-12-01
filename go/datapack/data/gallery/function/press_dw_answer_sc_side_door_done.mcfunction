advancement revoke @s only gallery:press_dw_answer_sc_side_door_done
function gallery:pst_sc_side_door
execute if score #pst_sc_side_door dw.sys matches 2 unless entity @s[tag=dw_acted_sc_side_door] run function gallery:trig_dw_answer_sc_side_door_done
