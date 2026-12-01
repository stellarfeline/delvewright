advancement revoke @s only gallery:press_strike_the_hearth
execute unless score #trig_strike_the_hearth dw.sys matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.f_muster_cleared matches 1 if score #party dw.s_labels_read matches 0 run tag @s add dw_acted_trig_strike_the_hearth
execute unless score #trig_strike_the_hearth dw.sys matches 1 unless score #party dw.f_hall_sealed matches 1 unless score #party dw.f_muster_cleared matches 1 if score #party dw.s_labels_read matches 0 run function gallery:trig_strike_the_hearth
