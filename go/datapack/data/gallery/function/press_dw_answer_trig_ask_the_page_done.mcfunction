advancement revoke @s only gallery:press_dw_answer_trig_ask_the_page_done
function gallery:pst_trig_ask_the_page
execute if score #pst_trig_ask_the_page dw.sys matches 2 unless entity @s[tag=dw_acted_trig_ask_the_page] run function gallery:trig_dw_answer_trig_ask_the_page_done
