scoreboard players reset @s dw.dlg_curator
scoreboard players enable @s dw.dlg_curator
execute if score #party dw.f_skipped_the_label matches 1 run return fail
function gallery:show_curator_curator_root
