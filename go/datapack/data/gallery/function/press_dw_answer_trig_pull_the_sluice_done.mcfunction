advancement revoke @s only gallery:press_dw_answer_trig_pull_the_sluice_done
function gallery:pst_trig_pull_the_sluice
execute if score #pst_trig_pull_the_sluice dw.sys matches 2 unless entity @s[tag=dw_acted_trig_pull_the_sluice] run function gallery:trig_dw_answer_trig_pull_the_sluice_done
