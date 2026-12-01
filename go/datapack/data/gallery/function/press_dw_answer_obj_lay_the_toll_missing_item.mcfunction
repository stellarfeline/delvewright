advancement revoke @s only gallery:press_dw_answer_obj_lay_the_toll_missing_item
function gallery:pst_obj_lay_the_toll
execute if score #pst_obj_lay_the_toll dw.sys matches 1 unless entity @s[tag=dw_acted_obj_lay_the_toll] unless items entity @s weapon.mainhand minecraft:salmon run function gallery:trig_dw_answer_obj_lay_the_toll_missing_item
