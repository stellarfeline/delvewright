advancement revoke @s only gallery:press_dw_answer_obj_press_the_case_missing_item
function gallery:pst_obj_press_the_case
execute if score #pst_obj_press_the_case dw.sys matches 1 unless entity @s[tag=dw_acted_obj_press_the_case] unless items entity @s weapon.mainhand minecraft:iron_pickaxe run function gallery:trig_dw_answer_obj_press_the_case_missing_item
