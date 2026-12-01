scoreboard players set #pst_trig_skip_the_label dw.sys 0
execute unless score #trig_skip_the_label dw.sys matches 1 unless score #party dw.f_hall_sealed matches 1 run scoreboard players set #pst_trig_skip_the_label dw.sys 1
execute if score #trig_skip_the_label dw.sys matches 1 run scoreboard players set #pst_trig_skip_the_label dw.sys 2
