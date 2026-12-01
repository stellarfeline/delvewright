advancement revoke @s only gallery:press_dw_answer_obj_lay_an_emerald_missing_item
function gallery:pst_obj_lay_an_emerald
execute if score #pst_obj_lay_an_emerald dw.sys matches 1 unless entity @s[tag=dw_acted_obj_lay_an_emerald] unless items entity @s weapon.mainhand minecraft:emerald run function gallery:trig_dw_answer_obj_lay_an_emerald_missing_item
