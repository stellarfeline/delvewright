advancement revoke @s only gallery:press_dw_answer_sc_side_door_not_yet
function gallery:pst_sc_side_door
execute if score #pst_sc_side_door dw.sys matches 1 unless entity @s[x=6,y=59,z=7,dx=17,dy=18,dz=7] run function gallery:trig_dw_answer_sc_side_door_not_yet
